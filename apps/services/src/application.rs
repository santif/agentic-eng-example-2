//! The application receives records from the storage adapter.
use contracts::*;
use enrollment::{Enrollment, EnrollmentStatus, WorkshopRecord};
use serde_json::{Value, json};
use std::collections::BTreeMap;

pub trait Store {
    fn execute(
        &self,
        actor: &str,
        request: &Request,
    ) -> impl Future<Output = anyhow::Result<Value>> + Send;
    fn receive(&self, event: Published) -> impl Future<Output = anyhow::Result<()>> + Send;
}

#[derive(Clone)]
pub struct Record {
    pub card: Card,
    pub owner: String,
    pub rows: Vec<(String, Enrollment)>,
}
impl Record {
    pub fn booking(&self, i: usize) -> Booking {
        let (id, a) = &self.rows[i];
        Booking {
            enrollment_id: id.clone(),
            workshop: self.card.clone(),
            status: match a.status {
                EnrollmentStatus::Confirmed => Status::Confirmed,
                EnrollmentStatus::Waiting => Status::Waiting,
                EnrollmentStatus::Cancelled => Status::Cancelled,
            },
            position: (a.status == EnrollmentStatus::Waiting).then(|| {
                self.rows[..=i]
                    .iter()
                    .filter(|(_, a)| a.status == EnrollmentStatus::Waiting)
                    .count() as u32
            }),
        }
    }
    pub fn event(&self, id: String) -> Published {
        let card = &self.card;
        Published {
            event_id: id,
            version: "WorkshopPublished.v1".into(),
            organizer: self.owner.clone(),
            workshop_id: card.workshop_id.clone(),
            title: card.title.clone(),
            starts_at: card.starts_at,
            capacity: card.capacity,
        }
    }
}
pub fn status(s: EnrollmentStatus) -> &'static str {
    match s {
        EnrollmentStatus::Confirmed => "confirmed",
        EnrollmentStatus::Waiting => "waiting",
        EnrollmentStatus::Cancelled => "cancelled",
    }
}
pub type Records = BTreeMap<String, Record>;
pub fn decide(
    data: &mut Records,
    actor: &str,
    req: &Request,
    now: i64,
    id: String,
) -> Result<Value, Code> {
    match req {
        Request::Draft(d) => {
            let title = scheduling::draft(&d.title, d.capacity).map_err(scheduling_error)?;
            let card = Card {
                workshop_id: id.clone(),
                title: title.into(),
                starts_at: d.starts_at,
                capacity: d.capacity,
                published: false,
                available: None,
            };
            data.insert(
                id,
                Record {
                    card: card.clone(),
                    owner: actor.into(),
                    rows: vec![],
                },
            );
            Ok(json!(card))
        }
        Request::Publish(p) => {
            let r = data.get_mut(&p.workshop_id).ok_or(Code::NotFound)?;
            scheduling::publish(actor, &r.owner, r.card.published, r.card.starts_at, now)
                .map_err(scheduling_error)?;
            r.card.published = true;
            Ok(json!(r.card))
        }
        Request::Managed(_) => Ok(json!(Page {
            items: data
                .values()
                .filter(|r| r.owner == actor)
                .map(|r| r.card.clone())
                .collect(),
            cursor: None
        })),
        Request::Search(q) => {
            let mut items: Vec<_> = data
                .values()
                .map(|r| &r.card)
                .filter(|c| {
                    c.published
                        && c.starts_at > now
                        && c.starts_at >= q.from.unwrap_or(i64::MIN)
                        && (!q.available.unwrap_or(false) || c.available.unwrap_or_default() > 0)
                        && c.title
                            .to_lowercase()
                            .contains(q.q.as_deref().unwrap_or(""))
                })
                .cloned()
                .collect();
            items.sort_by_key(|c| c.starts_at);
            let start = q.cursor.unwrap_or_default() as usize;
            let cursor = (items.len() > start + 12).then(|| (start + 12) as u32);
            Ok(json!(Page {
                items: items.into_iter().skip(start).take(12).collect(),
                cursor
            }))
        }
        Request::Get(w) => Ok(json!(data.get(&w.workshop_id).ok_or(Code::NotFound)?.card)),
        Request::Roster(w) => {
            let r = data.get(&w.workshop_id).ok_or(Code::NotFound)?;
            if r.owner != actor {
                return Err(Code::Forbidden);
            }
            Ok(json!(Roster {
                items: (0..r.rows.len())
                    .filter(|&i| r.rows[i].1.status != EnrollmentStatus::Cancelled)
                    .map(|i| Member {
                        actor: r.rows[i].1.actor.clone(),
                        booking: r.booking(i)
                    })
                    .collect()
            }))
        }
        Request::Mine(_) => {
            let mut items = vec![];
            for r in data.values() {
                for (i, (_, a)) in r.rows.iter().enumerate() {
                    if a.actor == actor {
                        items.push(r.booking(i))
                    }
                }
            }
            Ok(json!(Bookings { items }))
        }
        Request::Enroll(_) | Request::Cancel(_) => {
            let (r, index) = match req {
                Request::Enroll(e) => {
                    let r = data.get_mut(&e.workshop_id).ok_or(Code::NotFound)?;
                    let i = r.rows.len();
                    (r, i)
                }
                Request::Cancel(c) => data
                    .values_mut()
                    .find_map(|r| {
                        r.rows
                            .iter()
                            .position(|(id, _)| id == &c.enrollment_id)
                            .map(|i| (r, i))
                    })
                    .ok_or(Code::NotFound)?,
                _ => unreachable!(),
            };
            let mut f = WorkshopRecord::new(
                r.card.starts_at,
                r.card.capacity,
                r.rows.iter().map(|(_, a)| a.clone()).collect(),
            )
            .map_err(enrollment_error)?;
            if let Request::Enroll(e) = req {
                f.enroll(now, actor, &id, e.allow_waitlist)
                    .map_err(enrollment_error)?;
            } else if let Request::Cancel(c) = req {
                f.cancel(now, actor, &c.enrollment_id)
                    .map_err(enrollment_error)?;
            }
            r.card.available = Some(f.available());
            r.rows = f
                .entries()
                .iter()
                .map(|a| (a.id.clone(), a.clone()))
                .collect();
            Ok(json!(r.booking(index)))
        }
    }
}
pub fn project(e: Published) -> Record {
    Record {
        owner: e.organizer,
        card: Card {
            workshop_id: e.workshop_id,
            title: e.title,
            starts_at: e.starts_at,
            published: true,
            capacity: e.capacity,
            available: Some(e.capacity),
        },
        rows: vec![],
    }
}

fn scheduling_error(e: scheduling::Error) -> Code {
    use scheduling::Error::*;
    match e {
        InvalidDraft => Code::InvalidDraft,
        Forbidden => Code::Forbidden,
        Closed => Code::Closed,
        AlreadyPublished => Code::AlreadyPublished,
    }
}
fn enrollment_error(e: enrollment::Error) -> Code {
    use enrollment::Error::*;
    match e {
        InvalidCapacity => Code::InvalidCapacity,
        Closed => Code::Closed,
        AlreadyEnrolled => Code::AlreadyEnrolled,
        WorkshopFull => Code::WorkshopFull,
        AlreadyCancelled => Code::AlreadyCancelled,
        NotFound => Code::NotFound,
    }
}
#[test]
fn declared_errors() {
    use enrollment::Error as I;
    use scheduling::Error as P;
    for (name, errors) in [
        ("create_draft", vec![scheduling_error(P::InvalidDraft)]),
        (
            "publish",
            vec![
                scheduling_error(P::AlreadyPublished),
                scheduling_error(P::Forbidden),
                scheduling_error(P::Closed),
            ],
        ),
        (
            "enroll",
            vec![
                enrollment_error(I::InvalidCapacity),
                enrollment_error(I::WorkshopFull),
                enrollment_error(I::AlreadyEnrolled),
                enrollment_error(I::Closed),
            ],
        ),
        (
            "cancel_enrollment",
            vec![
                enrollment_error(I::AlreadyCancelled),
                enrollment_error(I::NotFound),
                enrollment_error(I::Closed),
            ],
        ),
    ] {
        let o = find(name).unwrap();
        for error in errors {
            assert!(error == Code::Forbidden || o.errors.contains(&error))
        }
    }
}
