//! Enrollment IDs are stable. Entries keep their arrival order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidCapacity,
    Closed,
    AlreadyEnrolled,
    WorkshopFull,
    NotFound,
    AlreadyCancelled,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnrollmentStatus {
    Confirmed,
    Waiting,
    Cancelled,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Enrollment {
    pub id: String,
    pub actor: String,
    pub status: EnrollmentStatus,
}
pub struct WorkshopRecord {
    starts_at: i64,
    capacity: u32,
    entries: Vec<Enrollment>,
}
impl WorkshopRecord {
    pub fn new(starts_at: i64, capacity: u32, entries: Vec<Enrollment>) -> Result<Self, Error> {
        if capacity == 0
            || entries
                .iter()
                .filter(|a| a.status == EnrollmentStatus::Confirmed)
                .count()
                > capacity as usize
        {
            return Err(Error::InvalidCapacity);
        }
        Ok(Self {
            starts_at,
            capacity,
            entries,
        })
    }
    pub fn entries(&self) -> &[Enrollment] {
        &self.entries
    }
    pub fn available(&self) -> u32 {
        self.capacity
            - self
                .entries
                .iter()
                .filter(|a| a.status == EnrollmentStatus::Confirmed)
                .count() as u32
    }
    pub fn enroll(
        &mut self,
        now: i64,
        actor: &str,
        id: &str,
        allow_waitlist: bool,
    ) -> Result<EnrollmentStatus, Error> {
        if now >= self.starts_at {
            return Err(Error::Closed);
        }
        if self
            .entries
            .iter()
            .any(|a| a.id == id || (a.actor == actor && a.status != EnrollmentStatus::Cancelled))
        {
            return Err(Error::AlreadyEnrolled);
        }
        let status = if self.available() > 0 {
            EnrollmentStatus::Confirmed
        } else if allow_waitlist {
            EnrollmentStatus::Waiting
        } else {
            return Err(Error::WorkshopFull);
        };
        self.entries.push(Enrollment {
            id: id.into(),
            actor: actor.into(),
            status,
        });
        Ok(status)
    }
    pub fn cancel(&mut self, now: i64, actor: &str, id: &str) -> Result<Option<String>, Error> {
        let a = self
            .entries
            .iter_mut()
            .find(|a| a.id == id && a.actor == actor)
            .ok_or(Error::NotFound)?;
        if now >= self.starts_at {
            return Err(Error::Closed);
        }
        let released_seat = match a.status {
            EnrollmentStatus::Cancelled => return Err(Error::AlreadyCancelled),
            EnrollmentStatus::Confirmed => true,
            EnrollmentStatus::Waiting => false,
        };
        a.status = EnrollmentStatus::Cancelled;
        if released_seat
            && let Some(next) = self
                .entries
                .iter_mut()
                .find(|a| a.status == EnrollmentStatus::Waiting)
        {
            next.status = EnrollmentStatus::Confirmed;
            return Ok(Some(next.actor.clone()));
        }
        Ok(None)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    include!("../../../tests/capacity.rs");
    macro_rules! assert_rejected {
        ($f:ident,$action:expr,$e:ident) => {{
            let before = $f.entries.clone();
            assert_eq!($action, Err(Error::$e));
            assert_eq!($f.entries, before);
        }};
    }
    #[test]
    /// Covers ENR-CAPACITY#seats
    fn enrollment_capacity() {
        assert!(matches!(
            WorkshopRecord::new(10, 0, vec![]),
            Err(Error::InvalidCapacity)
        ));
        for (available, allow_waitlist, expected, delta) in examples() {
            let mut f = WorkshopRecord::new(10, available.max(1), vec![]).unwrap();
            if available == 0 {
                f.enroll(9, "a", "1", false).unwrap();
            }
            let before = f.entries.clone();
            let r = match f.enroll(9, "b", "2", allow_waitlist) {
                Ok(EnrollmentStatus::Confirmed) => "confirmed",
                Ok(EnrollmentStatus::Waiting) => "waiting",
                Err(Error::WorkshopFull) => {
                    assert_eq!(f.entries, before);
                    "workshop_full"
                }
                _ => panic!(),
            };
            assert_eq!(r, expected);
            assert_eq!(available - f.available(), delta);
        }
    }
    #[test]
    /// Covers ENR-QUEUE#promotion
    fn fifo() {
        let mut f = WorkshopRecord::new(10, 1, vec![]).unwrap();
        for a in ["a", "b", "c", "d"] {
            f.enroll(9, a, a, true).unwrap();
        }
        assert_rejected!(f, f.enroll(9, "a", "x", true), AlreadyEnrolled);
        assert_rejected!(f, f.enroll(9, "b", "x", false), AlreadyEnrolled);
        assert_rejected!(f, f.cancel(9, "d", "a"), NotFound);
        assert_eq!(f.cancel(9, "b", "b"), Ok(None));
        assert_eq!(f.entries[2].status, EnrollmentStatus::Waiting);
        assert_eq!(f.cancel(9, "a", "a"), Ok(Some("c".into())));
        assert_eq!(f.entries[2].status, EnrollmentStatus::Confirmed);
        assert_rejected!(f, f.cancel(9, "a", "a"), AlreadyCancelled);
        assert_eq!(f.entries[3].status, EnrollmentStatus::Waiting);
        assert_eq!(f.enroll(9, "a", "new", true), Ok(EnrollmentStatus::Waiting));
    }
    #[test]
    /// Covers ENR-CUTOFF#boundary
    fn cutoff() {
        let mut f = WorkshopRecord::new(10, 1, vec![]).unwrap();
        f.enroll(9, "a", "1", false).unwrap();
        for t in [10, 11] {
            assert_rejected!(f, f.cancel(t, "a", "1"), Closed);
            assert_rejected!(f, f.enroll(t, "b", "2", true), Closed);
        }
    }
}
