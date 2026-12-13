//! Confirmation boundary for a participant agent. The host presents the
//! prompt and obtains a decision before asking for a write grant.
use contracts::{Booking, Card, Code, Status};
use rmcp::model::{CallToolRequestParams, CallToolResult};
use serde_json::json;
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

enum Change {
    Seat,
    Waitlist,
    Cancel(String),
}
pub struct Proposal {
    card: Card,
    change: Change,
}
pub struct Confirmed {
    proposal: Proposal,
    intent: String,
}
impl Proposal {
    pub fn seat(card: Card) -> Self {
        Self {
            card,
            change: Change::Seat,
        }
    }
    pub fn cancellation(booking: Booking) -> Option<Self> {
        (booking.status != Status::Cancelled).then_some(Self {
            card: booking.workshop,
            change: Change::Cancel(booking.enrollment_id),
        })
    }
    /// Display as plain text. Invalid timestamps cannot be approved.
    pub fn prompt(&self) -> Option<String> {
        let time = OffsetDateTime::from_unix_timestamp(self.card.starts_at)
            .ok()?
            .format(&Rfc3339)
            .ok()?;
        let effect = match self.change {
            Change::Seat => "Take a free seat only. If full, stop and ask me.",
            Change::Waitlist => "Take a free seat if one opens. Otherwise join the waitlist.",
            Change::Cancel(_) => {
                "Cancel my enrollment. I will lose my seat or waitlist position and another person may be promoted."
            }
        };
        Some(format!("{} · {time}\n{effect}", self.card.title))
    }
    pub fn decide(self, accepted: bool) -> Option<Confirmed> {
        self.prompt()?;
        accepted.then(|| Confirmed {
            proposal: self,
            intent: Uuid::new_v4().to_string(),
        })
    }
}
impl Confirmed {
    /// Retry the same confirmed action by asking for its request again.
    pub fn request(&self) -> CallToolRequestParams {
        let (id, args) = match &self.proposal.change {
            Change::Cancel(id) => (
                "cancel_enrollment",
                json!({"enrollment_id":id,"intent":self.intent}),
            ),
            choice => (
                "enroll",
                json!({"workshop_id":self.proposal.card.workshop_id,"intent":self.intent,"allow_waitlist":matches!(choice,Change::Waitlist)}),
            ),
        };
        CallToolRequestParams::new(id).with_arguments(args.as_object().unwrap().clone())
    }
    pub fn waitlist_offer(&self, reply: &CallToolResult) -> Option<Proposal> {
        let body = reply.structured_content.as_ref()?;
        if !matches!(self.proposal.change, Change::Seat)
            || reply.is_error != Some(true)
            || body.get("error") != Some(&json!(Code::WorkshopFull))
        {
            return None;
        }
        Some(Proposal {
            card: self.proposal.card.clone(),
            change: Change::Waitlist,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn card() -> Card {
        Card {
            workshop_id: "art".into(),
            title: "Printmaking".into(),
            starts_at: 1800000000,
            capacity: 1,
            available: Some(0),
            published: true,
        }
    }
    #[test]
    /// Covers REQUEST-RECEIPTS#consent
    fn no_request_without_approval_and_new_key_for_waiting() {
        assert!(Proposal::seat(card()).decide(false).is_none());
        let first = Proposal::seat(card()).decide(true).unwrap();
        assert_eq!(first.request().arguments, first.request().arguments);
        let full = CallToolResult::structured_error(json!({"error":"workshop_full"}));
        assert!(
            first
                .waitlist_offer(&CallToolResult::structured_error(json!({"error":"closed"})))
                .is_none()
        );
        assert!(first.waitlist_offer(&full).unwrap().decide(false).is_none());
        let waiting = first.waitlist_offer(&full).unwrap().decide(true).unwrap();
        let before = first.request().arguments.unwrap();
        let after = waiting.request().arguments.unwrap();
        assert_ne!(before["intent"], after["intent"]);
        assert_eq!(before["allow_waitlist"], false);
        assert_eq!(after["allow_waitlist"], true);
        assert!(waiting.waitlist_offer(&full).is_none());
    }
    #[test]
    fn cancellation_explains_the_consequence_and_uses_only_the_booking_id() {
        let booking = Booking {
            workshop: card(),
            enrollment_id: "entry".into(),
            status: Status::Waiting,
            position: Some(1),
        };
        let proposed = Proposal::cancellation(booking.clone()).unwrap();
        let prompt = proposed.prompt().unwrap();
        for expected in [
            "Printmaking",
            "2027-01-15T08:00:00Z",
            "lose my seat or waitlist position",
        ] {
            assert!(prompt.contains(expected));
        }
        let cancel = proposed.decide(true).unwrap().request();
        let args = cancel.arguments.unwrap();
        assert_eq!(args.len(), 2);
        assert_eq!(args["enrollment_id"], "entry");
        assert!(
            Proposal::cancellation(Booking {
                status: Status::Cancelled,
                ..booking
            })
            .is_none()
        );
    }
}
