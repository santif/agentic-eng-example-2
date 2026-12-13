//! Expiring records and fixed-window quotas with a per-call deadline.
use redis::{Client, Cmd, ErrorKind, RedisError, RedisResult};
use std::time::Duration;

#[derive(Clone)]
pub struct Store {
    client: Client,
    prefix: String,
    timeout: Duration,
}
impl Store {
    pub fn new(url: &str, prefix: &str, timeout: Duration) -> RedisResult<Self> {
        Ok(Self {
            client: Client::open(url)?,
            prefix: prefix.into(),
            timeout,
        })
    }
    fn key(&self, key: &str) -> String {
        format!("{}:{key}", self.prefix)
    }
    async fn run<T: redis::FromRedisValue>(&self, cmd: &mut Cmd) -> RedisResult<T> {
        tokio::time::timeout(self.timeout, async {
            let mut c = self.client.get_multiplexed_async_connection().await?;
            cmd.query_async(&mut c).await
        })
        .await
        .map_err(|_| RedisError::from((ErrorKind::IoError, "deadline")))?
    }
    pub async fn put(&self, key: &str, value: &str, ttl: u64) -> RedisResult<()> {
        self.run(
            redis::cmd("SET")
                .arg(self.key(key))
                .arg(value)
                .arg("EX")
                .arg(ttl),
        )
        .await
    }
    pub async fn get(&self, key: &str) -> RedisResult<Option<String>> {
        self.run(redis::cmd("GET").arg(self.key(key))).await
    }
    pub async fn take(&self, key: &str) -> RedisResult<Option<String>> {
        self.run(redis::cmd("GETDEL").arg(self.key(key))).await
    }
    pub async fn delete(&self, key: &str) -> RedisResult<()> {
        self.run(redis::cmd("DEL").arg(self.key(key))).await
    }
    pub async fn limit(&self, key: &str, max: u64, seconds: u64) -> RedisResult<Option<u64>> {
        let (count,ttl):(u64,i64)=self.run(redis::cmd("EVAL").arg("local n=redis.call('INCR',KEYS[1]); if n==1 then redis.call('EXPIRE',KEYS[1],ARGV[1]) end; return {n,redis.call('TTL',KEYS[1])}").arg(1).arg(self.key(key)).arg(seconds.max(1))).await?;
        Ok((count > max).then_some(ttl.max(1) as u64))
    }
}
#[tokio::test]
#[ignore = "requires SESSION_URL and RATE_URL"]
async fn records_and_limits() {
    let s = Store::new(
        &std::env::var("SESSION_URL").unwrap(),
        "session",
        Duration::from_secs(1),
    )
    .unwrap();
    let q = Store::new(
        &std::env::var("RATE_URL").unwrap(),
        "quota",
        Duration::from_secs(1),
    )
    .unwrap();
    let key = &format!("sample-{}", std::process::id());
    s.put(key, "item", 10).await.unwrap();
    assert_eq!(s.take(key).await.unwrap().as_deref(), Some("item"));
    assert_eq!(s.take(key).await.unwrap(), None);
    s.put(key, "item", 1).await.unwrap();
    assert!(s.limit(key, 2, 1).await.is_err());
    assert!(q.get(key).await.is_err());
    assert_eq!(q.limit(key, 1, 1).await.unwrap(), None);
    assert_eq!(q.limit(key, 1, 1).await.unwrap(), Some(1));
    tokio::time::sleep(Duration::from_millis(1100)).await;
    assert!(s.get(key).await.unwrap().is_none());
    assert_eq!(q.limit(key, 1, 1).await.unwrap(), None);
}
