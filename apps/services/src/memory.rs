//! Test-only adapter. The manual clock and reset are absent from production builds.
use crate::application::{Records, Store, decide, project};
use contracts::{Published, Request, parse};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Mutex,
};

#[derive(Default)]
struct Data {
    records: Records,
    receipts: BTreeMap<(String, String, String), (Value, Value)>,
    delivered: BTreeSet<String>,
    pending: Vec<Published>,
    now: i64,
    sequence: u64,
}
#[derive(Default)]
struct Memory(Mutex<Data>);
impl Store for Memory {
    async fn execute(&self, actor: &str, request: &Request) -> anyhow::Result<Value> {
        let mut state = self.0.lock().unwrap();
        let args = request.args();
        let key = (
            actor.to_owned(),
            request.op().id.to_owned(),
            args["intent"].as_str().unwrap_or_default().to_owned(),
        );
        if let Some((fingerprint, result)) = state.receipts.get(&key) {
            return Ok(if args == *fingerprint {
                result.clone()
            } else {
                json!({"error":"intent_conflict"})
            });
        }
        state.sequence += 1;
        let now = state.now;
        let id = state.sequence.to_string();
        let result = decide(&mut state.records, actor, request, now, id.clone())
            .unwrap_or_else(|error| json!({"error":error}));
        if let Request::Publish(command) = request
            && result.get("error").is_none()
        {
            let event = state.records[&command.workshop_id].event(id);
            state.pending.push(event);
        }
        if request.op().write {
            state.receipts.insert(key, (args, result.clone()));
        }
        Ok(result)
    }
    async fn receive(&self, event: Published) -> anyhow::Result<()> {
        let mut state = self.0.lock().unwrap();
        if state.delivered.insert(event.event_id.clone()) {
            state
                .records
                .insert(event.workshop_id.clone(), project(event));
        }
        Ok(())
    }
}
impl Memory {
    async fn run(&self, actor: &str, id: &str, args: Value) -> Value {
        self.execute(actor, &parse(id, args).unwrap())
            .await
            .unwrap()
    }
}
#[tokio::test]
/// Covers ENR-CUTOFF#boundary ENR-AVAILABILITY#projection
async fn cross_context_receipts_and_cutoff() {
    let scheduling = Memory::default();
    let enrollments = Memory::default();
    let draft = scheduling
        .run(
            "organizer",
            "create_draft",
            json!({"title":"Printmaking","starts_at":10,"capacity":1,"intent":"draft"}),
        )
        .await;
    let id = &draft["workshop_id"];
    let publication = json!({"workshop_id":id,"intent":"publish"});
    assert_eq!(
        scheduling
            .run("other", "publish", publication.clone())
            .await["error"],
        "forbidden"
    );
    let receipt = scheduling
        .run("organizer", "publish", publication.clone())
        .await;
    assert_eq!(receipt["published"], true);
    assert_eq!(
        scheduling.run("organizer", "publish", publication).await,
        receipt
    );
    let lookup = json!({"workshop_id":id});
    assert_eq!(
        enrollments.run("a", "get_workshop", lookup.clone()).await["error"],
        "not_found"
    );
    let events = std::mem::take(&mut scheduling.0.lock().unwrap().pending);
    assert_eq!(events.len(), 1);
    let event = events.into_iter().next().unwrap();
    enrollments.receive(event.clone()).await.unwrap();
    enrollments.0.lock().unwrap().now = 9;
    let first = json!({"workshop_id":id,"allow_waitlist":false,"intent":"seat"});
    let enrollment = enrollments.run("a", "enroll", first.clone()).await;
    assert_eq!(enrollment["status"], "confirmed");
    enrollments.receive(event).await.unwrap();
    assert_eq!(
        enrollments.run("b", "enroll", first.clone()).await["error"],
        "workshop_full"
    );
    let wait = json!({"workshop_id":id,"allow_waitlist":true,"intent":"wait"});
    let waiting = enrollments.run("b", "enroll", wait.clone()).await;
    assert_eq!(waiting["position"], 1);
    let cancel = json!({"enrollment_id":enrollment["enrollment_id"],"intent":"cancel"});
    let cancelled = enrollments
        .run("a", "cancel_enrollment", cancel.clone())
        .await;
    assert_eq!(cancelled["status"], "cancelled");
    for t in [10, 11] {
        enrollments.0.lock().unwrap().now = t;
        assert_eq!(
            enrollments
                .run("a", "cancel_enrollment", cancel.clone())
                .await,
            cancelled
        );
        assert_eq!(enrollments.run("b", "enroll", wait.clone()).await, waiting);
        assert_eq!(
            enrollments.run("b", "list_my_enrollments", json!({})).await["items"][0]["status"],
            "confirmed"
        );
        assert_eq!(
            enrollments
                .run(&format!("new-{t}"), "enroll", first.clone())
                .await["error"],
            "closed"
        );
    }
}

impl Memory {
    fn advance_to(&self, instant: i64) {
        self.0.lock().unwrap().now = instant;
    }
    fn reset(&self) {
        *self.0.lock().unwrap() = Data::default();
    }
    async fn add(&self, id: &str, starts_at: i64) {
        self.receive(Published {
            event_id: format!("event-{id}"),
            workshop_id: id.into(),
            version: "WorkshopPublished.v1".into(),
            title: format!("Printmaking {id}"),
            organizer: "owner".into(),
            starts_at,
            capacity: 1,
        })
        .await
        .unwrap();
    }
}

#[tokio::test]
/// Covers ENR-AVAILABILITY#projection
async fn search_excludes_started_workshops_and_reset_clears_test_data() {
    let store = Memory::default();
    for (id, start) in [("past", 9), ("starting", 10), ("next", 11)] {
        store.add(id, start).await;
    }
    store.advance_to(10);
    let list = store.run("reader", "search_workshops", json!({})).await;
    let expected = store
        .run("reader", "get_workshop", json!({"workshop_id":"next"}))
        .await;
    assert_eq!(list, json!({"items":[expected],"cursor":null}));
    store.reset();
    assert_eq!(
        store.run("reader", "search_workshops", json!({})).await,
        json!({"items":[],"cursor":null})
    );
    let data = store.0.lock().unwrap();
    assert!(data.receipts.is_empty() && data.delivered.is_empty() && data.pending.is_empty());
    assert_eq!(data.now, 0);
}

#[tokio::test]
/// Covers ENR-QUEUE#promotion ENR-OWNERSHIP#visibility
async fn only_active_waiters_count_and_only_the_organizer_sees_them() {
    let store = Memory::default();
    store.add("art", 10).await;
    let args = json!({"workshop_id":"art","allow_waitlist":true,"intent":"enroll"});
    let mut bookings = vec![];
    for actor in ["first", "leaving", "next", "last"] {
        bookings.push(store.run(actor, "enroll", args.clone()).await);
    }
    assert_eq!(bookings[1]["position"], 1);
    assert_eq!(bookings[3]["position"], 3);
    let cancel = json!({"enrollment_id":bookings[1]["enrollment_id"],"intent":"leave"});
    let receipt = store.run("leaving", "cancel_enrollment", cancel).await;
    assert_eq!(receipt["status"], "cancelled");
    let workshop = json!({"workshop_id":"art"});
    assert_eq!(
        store.run("other", "roster", workshop.clone()).await,
        json!({"error":"forbidden"})
    );
    bookings[2]["position"] = json!(1);
    bookings[3]["position"] = json!(2);
    assert_eq!(
        store.run("owner", "roster", workshop).await,
        json!({"items":[
            {"actor":"first","booking":bookings[0]},
            {"actor":"next","booking":bookings[2]},
            {"actor":"last","booking":bookings[3]}
        ]})
    );
    for (actor, expected) in [
        ("first", &bookings[0]),
        ("leaving", &receipt),
        ("last", &bookings[3]),
    ] {
        assert_eq!(
            store.run(actor, "list_my_enrollments", json!({})).await,
            json!({"items":[expected]})
        );
    }
    assert_eq!(
        store.run("other", "list_my_enrollments", json!({})).await,
        json!({"items":[]})
    );
}

#[tokio::test]
/// Covers REQUEST-RECEIPTS#delayed
async fn early_enrollment_keeps_its_missing_workshop_receipt() {
    let store = Memory::default();
    let mut args = json!({"workshop_id":"art","intent":"early","allow_waitlist":false});
    let first = store.run("participant", "enroll", args.clone()).await;
    assert_eq!(first, json!({"error":"not_found"}));
    store.add("art", 10).await;
    assert_eq!(
        store.run("participant", "enroll", args.clone()).await,
        first
    );
    args["intent"] = json!("after");
    assert_eq!(
        store.run("participant", "enroll", args).await["status"],
        "confirmed"
    );
}
