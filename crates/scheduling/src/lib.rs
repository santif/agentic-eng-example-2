//! Scheduling decides who can publish a workshop and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    InvalidDraft,
    Forbidden,
    AlreadyPublished,
    Closed,
}
pub fn draft(title: &str, capacity: u32) -> Result<&str, Error> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 160 || capacity == 0 {
        return Err(Error::InvalidDraft);
    }
    Ok(title)
}
pub fn publish(
    actor: &str,
    organizer: &str,
    published: bool,
    starts_at: i64,
    now: i64,
) -> Result<(), Error> {
    if actor != organizer {
        return Err(Error::Forbidden);
    }
    if published {
        return Err(Error::AlreadyPublished);
    }
    if starts_at <= now {
        return Err(Error::Closed);
    }
    Ok(())
}
#[test]
/// Covers SCH-PUBLICATION#limits
fn rules() {
    use Error::*;
    for (t, n) in [("  ", 1), ("Printmaking", 0), (&"★".repeat(161), 1)] {
        assert_eq!(draft(t, n), Err(InvalidDraft))
    }
    assert!(draft(&"★".repeat(160), 1).is_ok());
    assert_eq!(draft(" Printmaking ", 1), Ok("Printmaking"));
    assert_eq!(publish("a", "a", false, 10, 9), Ok(()));
    assert_eq!(publish("a", "a", false, 10, 10), Err(Closed));
    assert_eq!(publish("a", "b", true, 10, 10), Err(Forbidden));
    assert_eq!(publish("a", "a", true, 10, 10), Err(AlreadyPublished));
}
