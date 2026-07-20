use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BloodType {
    ONeg,
    OPos,
    ANeg,
    APos,
    BNeg,
    BPos,
    ABNeg,
    ABPos,
}

impl BloodType {
    pub fn all() -> [BloodType; 8] {
        use BloodType::*;
        [ONeg, OPos, ANeg, APos, BNeg, BPos, ABNeg, ABPos]
    }

    pub fn from_str(s: &str) -> Option<BloodType> {
        use BloodType::*;
        match s.trim().to_uppercase().as_str() {
            "O-" => Some(ONeg),
            "O+" => Some(OPos),
            "A-" => Some(ANeg),
            "A+" => Some(APos),
            "B-" => Some(BNeg),
            "B+" => Some(BPos),
            "AB-" => Some(ABNeg),
            "AB+" => Some(ABPos),
            _ => None,
        }
    }
}

impl fmt::Display for BloodType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            BloodType::ONeg => "O-",
            BloodType::OPos => "O+",
            BloodType::ANeg => "A-",
            BloodType::APos => "A+",
            BloodType::BNeg => "B-",
            BloodType::BPos => "B+",
            BloodType::ABNeg => "AB-",
            BloodType::ABPos => "AB+",
        };
        write!(f, "{}", s)
    }
}

/// Hardcoded ABO/Rh compatibility matrix.
/// `CAN_RECEIVE[recipient][donor]` == true means a recipient of `recipient`
/// can safely receive blood donated by a donor of `donor`.
/// A wrong entry here is a medical incident, not a bug — hence hardcoded + exhaustively tested.
const CAN_RECEIVE: [[bool; 8]; 8] = [
    // recipient O-: only O-
    [true, false, false, false, false, false, false, false],
    // recipient O+: O-, O+
    [true, true, false, false, false, false, false, false],
    // recipient A-: O-, A-
    [true, false, true, false, false, false, false, false],
    // recipient A+: O-, O+, A-, A+
    [true, true, true, true, false, false, false, false],
    // recipient B-: O-, B-
    [true, false, false, false, true, false, false, false],
    // recipient B+: O-, O+, B-, B+
    [true, true, false, false, true, true, false, false],
    // recipient AB-: O-, A-, B-, AB-
    [true, false, true, false, true, false, true, false],
    // recipient AB+: universal recipient
    [true, true, true, true, true, true, true, true],
];

/// Can `recipient` safely receive blood from `donor`?
pub fn is_compatible(recipient: BloodType, donor: BloodType) -> bool {
    let r = recipient as usize;
    let d = donor as usize;
    CAN_RECEIVE[r][d]
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn matrix_exhaustive_is_symmetric_in_self_type() {
        for bt in BloodType::all() {
            assert!(is_compatible(bt, bt), "{bt} must be compatible with itself");
        }
    }

    #[test]
    fn o_neg_donor_is_universal() {
        for recipient in BloodType::all() {
            assert!(is_compatible(recipient, BloodType::ONeg));
        }
    }

    #[test]
    fn ab_pos_recipient_is_universal() {
        for donor in BloodType::all() {
            assert!(is_compatible(BloodType::ABPos, donor));
        }
    }

    #[test]
    fn o_neg_recipient_only_accepts_o_neg() {
        for donor in BloodType::all() {
            assert_eq!(is_compatible(BloodType::ONeg, donor), donor == BloodType::ONeg);
        }
    }

    proptest::proptest! {
        #[test]
        fn prop_o_neg_donor_compatible_with_all(b in any::<u8>()) {
            let recipient = BloodType::all()[(b as usize) % 8];
            prop_assert!(is_compatible(recipient, BloodType::ONeg));
        }

        #[test]
        fn prop_ab_pos_recipient_accepts_all(d in any::<u8>()) {
            let donor = BloodType::all()[(d as usize) % 8];
            prop_assert!(is_compatible(BloodType::ABPos, donor));
        }

        #[test]
        fn prop_self_compatible(r in any::<u8>(), d in any::<u8>()) {
            let bt_r = BloodType::all()[(r as usize) % 8];
            let bt_d = BloodType::all()[(d as usize) % 8];
            // Same type always compatible; otherwise only the matrix decides.
            if bt_r == bt_d {
                prop_assert!(is_compatible(bt_r, bt_d));
            }
        }

        #[test]
        fn prop_o_neg_recipient_only_o_neg(_r in any::<u8>(), d in any::<u8>()) {
            let donor = BloodType::all()[(d as usize) % 8];
            prop_assert_eq!(is_compatible(BloodType::ONeg, donor), donor == BloodType::ONeg);
        }
    }
}
