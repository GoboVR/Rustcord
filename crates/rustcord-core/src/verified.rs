//! The call verification codes a person compared and marked (`Settings::verified_codes`): a mark
//! holds while the code is the same, so a new key on either side asks again. The DAVE session
//! and the dialog stay in the app (`src/voice/dave.rs`).

use crate::model::Id;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Verified {
    pub id: Id,
    pub code: String,
}

/// Bound of `Settings::verified_codes`.
pub const MAX_VERIFIED: usize = 500;

pub fn is_verified(list: &[Verified], user: Id, code: &str) -> bool {
    list.iter().any(|v| v.id == user && v.code == code)
}

/// The mark of `user` is the one the person just compared (`code`), or gone (None); false when the
/// list is full.
pub fn set_verified(list: &mut Vec<Verified>, user: Id, code: Option<&str>) -> bool {
    list.retain(|v| v.id != user);
    match code {
        Some(_) if list.len() >= MAX_VERIFIED => return false,
        Some(code) => list.push(Verified { id: user, code: code.to_owned() }),
        None => {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_holds_for_its_code_only_and_the_newest_wins() {
        let mut list = Vec::new();
        assert!(set_verified(&mut list, Id(2), Some("111 222")));
        assert!(is_verified(&list, Id(2), "111 222") && !is_verified(&list, Id(2), "333 444"));
        assert!(set_verified(&mut list, Id(2), Some("333 444")));
        assert_eq!(list.len(), 1, "one mark per person");
        assert!(!is_verified(&list, Id(2), "111 222") && is_verified(&list, Id(2), "333 444"));
        assert!(set_verified(&mut list, Id(2), None) && list.is_empty());
    }

    #[test]
    fn a_full_list_keeps_everyone_else() {
        let mut list: Vec<Verified> = (1..=MAX_VERIFIED as u64).map(|i| Verified { id: Id(i), code: "x".into() }).collect();
        assert!(!set_verified(&mut list, Id(9999), Some("y")));
        assert_eq!(list.len(), MAX_VERIFIED);
        assert!(set_verified(&mut list, Id(1), Some("y")), "an existing person still changes");
    }
}
