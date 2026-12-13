//! The consumer controls when to acknowledge a durable delivery.
use anyhow::{Result, anyhow};
use async_nats::jetstream::{
    self as js,
    consumer::{AckPolicy, PullConsumer, pull},
    context::Publish,
    stream::{Config, StorageType},
};
use futures_util::StreamExt;
use std::time::Duration;

#[derive(Clone)]
pub struct Bus {
    context: js::Context,
    stream: js::stream::Stream,
}
pub struct Queue(PullConsumer);
pub struct Delivery(js::Message);
impl Bus {
    pub async fn connect(url: &str, name: &str, subjects: Vec<String>) -> Result<Self> {
        let addr: async_nats::ServerAddr = url.parse()?;
        let opts = match (addr.username(), addr.password()) {
            (Some(u), Some(p)) => {
                async_nats::ConnectOptions::with_user_and_password(u.into(), p.into())
            }
            _ => async_nats::ConnectOptions::new(),
        };
        let client = opts.connect(addr).await?;
        let context = js::new(client);
        let stream = context
            .get_or_create_stream(Config {
                name: name.into(),
                subjects,
                storage: StorageType::File,
                duplicate_window: Duration::from_secs(5),
                ..Default::default()
            })
            .await?;
        Ok(Self { context, stream })
    }
    pub async fn delete_stream(self) -> Result<()> {
        let name = self.stream.cached_info().config.name.clone();
        self.context.delete_stream(name).await?;
        Ok(())
    }
    pub async fn publish(&self, subject: &str, id: &str, body: &[u8]) -> Result<bool> {
        let ack = self
            .context
            .send_publish(
                subject.to_string(),
                Publish::build()
                    .message_id(id)
                    .payload(body.to_vec().into()),
            )
            .await?
            .await?;
        Ok(ack.duplicate)
    }
    pub async fn queue(&self, durable: &str, subject: &str) -> Result<Queue> {
        Ok(Queue(
            self.stream
                .get_or_create_consumer(
                    durable,
                    pull::Config {
                        durable_name: Some(durable.into()),
                        filter_subject: subject.into(),
                        ack_policy: AckPolicy::Explicit,
                        ack_wait: Duration::from_secs(3),
                        ..Default::default()
                    },
                )
                .await?,
        ))
    }
}
impl Queue {
    pub async fn next(&self) -> Result<Option<Delivery>> {
        let mut batch = self
            .0
            .batch()
            .max_messages(1)
            .expires(Duration::from_secs(2))
            .messages()
            .await?;
        Ok(batch
            .next()
            .await
            .transpose()
            .map_err(|_| anyhow!("pull"))?
            .map(Delivery))
    }
    pub async fn metrics(&mut self) -> Result<(u64, usize)> {
        let i = self.0.info().await?;
        Ok((i.num_pending, i.num_redelivered))
    }
}
pub fn delay(attempt: u32) -> Duration {
    Duration::from_millis(200 << attempt.min(6))
}
impl Delivery {
    pub fn payload(&self) -> &[u8] {
        &self.0.payload
    }
    pub fn header(&self, key: &str) -> Option<&str> {
        let headers = self.0.headers.as_ref()?;
        if key == "Nats-Msg-Id" {
            headers.get(async_nats::header::NATS_MESSAGE_ID)
        } else {
            headers.get(key)
        }
        .map(|v| v.as_str())
    }
    pub async fn ack(self) -> Result<()> {
        self.0.double_ack().await.map_err(|_| anyhow!("ack"))
    }
    pub async fn retry(self) -> Result<()> {
        let attempt = self.0.info().map_err(|_| anyhow!("metadata"))?.delivered;
        self.0
            .ack_with(js::AckKind::Nak(Some(delay(attempt as u32))))
            .await
            .map_err(|_| anyhow!("nak"))
    }
    pub async fn quarantine(self, bus: &Bus, subject: &str, reason: &str) -> Result<()> {
        let seq = self
            .0
            .info()
            .map_err(|_| anyhow!("metadata"))?
            .stream_sequence;
        let id = self.header("Nats-Msg-Id").unwrap_or("unknown");
        let msg = Publish::build()
            .message_id(format!("quarantine-{seq}"))
            .header("Reason", reason)
            .header("Original-Id", id)
            .payload(self.0.payload.clone());
        bus.context
            .send_publish(subject.to_string(), msg)
            .await?
            .await?;
        self.ack().await
    }
    pub async fn replay(self, bus: &Bus, subject: &str, corrected: &[u8]) -> Result<()> {
        let id = self
            .header("Original-Id")
            .ok_or_else(|| anyhow!("missing identity"))?;
        anyhow::ensure!(
            !bus.publish(subject, id, corrected).await?,
            "deduplication window"
        );
        self.ack().await
    }
}
#[tokio::test]
#[ignore = "requires BUS_URL"]
async fn delivery() -> Result<()> {
    let name = format!(
        "TEST{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    );
    let topic = format!("{name}.items");
    let dead = format!("{name}.dead");
    let b = Bus::connect(
        &std::env::var("BUS_URL")?,
        &name,
        vec![topic.clone(), dead.clone()],
    )
    .await?;
    let mut q = b.queue("sample", &topic).await?;
    assert!(!b.publish(&topic, "A", b"one").await?);
    assert!(b.publish(&topic, "A", b"one").await?);
    assert_eq!(q.metrics().await?.0, 1);
    q.next().await?.unwrap().retry().await?;
    let item = q.next().await?.unwrap();
    assert_eq!(item.payload(), b"one");
    item.quarantine(&b, &dead, "invalid").await?;
    let d = b.queue("review", &dead).await?.next().await?.unwrap();
    assert_eq!(d.header("Reason"), Some("invalid"));
    tokio::time::sleep(Duration::from_secs(6)).await;
    d.replay(&b, &topic, b"two").await?;
    let item = q.next().await?.unwrap();
    assert_eq!(item.header("Nats-Msg-Id"), Some("A"));
    assert_eq!(item.payload(), b"two");
    item.ack().await?;
    b.context.delete_stream(&name).await?;
    Ok(())
}

#[tokio::test]
#[ignore = "requires BUS_URL"]
async fn failed_quarantine_leaves_the_original_unacknowledged() -> Result<()> {
    let name = format!(
        "ACK{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    );
    let topic = format!("{name}.events");
    let dead = format!("{name}.dead");
    let bus = Bus::connect(
        &std::env::var("BUS_URL")?,
        &name,
        vec![topic.clone(), dead.clone()],
    )
    .await?;
    let mut queue = bus.queue("reader", &topic).await?;
    bus.publish(&topic, "one", b"original").await?;
    let event = queue.next().await?.unwrap();
    let missing = format!("{name}.unbound");
    assert!(event.quarantine(&bus, &missing, "invalid").await.is_err());
    let retry = tokio::time::timeout(Duration::from_secs(8), async {
        loop {
            if let Some(item) = queue.next().await? {
                break Ok::<_, anyhow::Error>(item);
            }
        }
    })
    .await??;
    assert_eq!(retry.payload(), b"original");
    assert!(queue.metrics().await?.1 > 0);
    retry.quarantine(&bus, &dead, "invalid").await?;
    let saved = bus.queue("review", &dead).await?.next().await?.unwrap();
    assert_eq!(saved.header("Original-Id"), Some("one"));
    saved.ack().await?;
    bus.delete_stream().await?;
    Ok(())
}
