use zcash_primitives::zip32::ChildIndex;

use crate::common::errors::{CausedBy, SaplingError};
use crate::key::bip32::errors::Bip32IndexError;

const MASK_HARD_DERIVATION: u32 = 0x8000_0000;

pub type Bip32Index = ChildIndex;

pub fn create_index(index: &str) -> Result<Bip32Index, SaplingError> {
    parse_index(index).map_err(SaplingError::caused_by)
}

fn parse_index(index: &str) -> Result<Bip32Index, Bip32IndexError> {
    if index.is_empty() {
        return Err(Bip32IndexError::Empty);
    }

    let invalid: Vec<String> = index
        .chars()
        .filter(|c| !c.is_ascii_digit() && *c != 'h' && *c != '\'')
        .map(|c| c.to_string())
        .collect();
    if !invalid.is_empty() {
        return Err(Bip32IndexError::InvalidCharacter(invalid));
    }

    let (digits, mask) = match index.strip_suffix(['h', '\'']) {
        Some(digits) => (digits, MASK_HARD_DERIVATION),
        None => (index, 0),
    };
    let value = digits
        .parse::<u32>()
        .map_err(|_| Bip32IndexError::ParseError)?;
    if value >= MASK_HARD_DERIVATION {
        return Err(Bip32IndexError::OutOfRange);
    }
    Ok(Bip32Index::from_index(value | mask))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_bip32_index_from_valid_string() {
        let test_data = vec![
            ("44'", Bip32Index::Hardened(44)),
            ("0h", Bip32Index::Hardened(0)),
            ("0", Bip32Index::NonHardened(0)),
        ];

        let actual_expected = test_data.iter().map(|(i, expected)| {
            let actual = create_index(i).unwrap();

            (actual, expected)
        });

        for (actual, expected) in actual_expected {
            assert_eq!(actual, *expected);
        }
    }

    #[test]
    fn fails_with_empty_index_error_if_empty_string() {
        let empty = create_index("").unwrap_err();

        assert_eq!(empty, SaplingError::caused_by(Bip32IndexError::Empty));
    }

    #[test]
    fn fails_with_invalid_character_error_if_string_contains_illegal_characters() {
        let test_data = vec![
            (
                "-44",
                SaplingError::caused_by(Bip32IndexError::InvalidCharacter(vec!["-".to_string()])),
            ),
            (
                "abc",
                SaplingError::caused_by(Bip32IndexError::InvalidCharacter(vec![
                    "a".to_string(),
                    "b".to_string(),
                    "c".to_string(),
                ])),
            ),
            (
                "1hg",
                SaplingError::caused_by(Bip32IndexError::InvalidCharacter(vec!["g".to_string()])),
            ),
        ];

        let actual_expected = test_data.iter().map(|(i, err)| {
            let actual = create_index(i).unwrap_err();

            (actual, err)
        });

        for (actual, expected) in actual_expected {
            assert_eq!(actual, *expected);
        }
    }

    #[test]
    fn rejects_misplaced_or_repeated_hardening_markers() {
        for index in ["h", "1h2", "1''", "1'h", "1h'"] {
            assert_eq!(
                create_index(index).unwrap_err(),
                SaplingError::caused_by(Bip32IndexError::ParseError)
            );
        }
    }

    #[test]
    fn fails_with_parsing_error_if_index_is_too_big() {
        let too_big = create_index(&u64::MAX.to_string()).unwrap_err();

        assert_eq!(
            too_big,
            SaplingError::caused_by(Bip32IndexError::ParseError)
        );
    }
}
