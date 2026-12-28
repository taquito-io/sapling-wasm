use crate::common::errors::{CausedBy, SaplingError};
use crate::key::bip32::errors::Bip32PathError;
use crate::key::bip32::index::create_index;
use crate::key::bip32::index::Bip32Index;

#[derive(Debug, PartialEq)]
pub struct Bip32Path {
    pub indices: Vec<Bip32Index>,
}

impl Bip32Path {
    fn empty() -> Bip32Path {
        Bip32Path { indices: vec![] }
    }
}

pub fn split_path(path: &str) -> Result<Bip32Path, SaplingError> {
    match path {
        "" => return Err(SaplingError::caused_by(Bip32PathError::Empty)),
        "m" | "m/" => return Ok(Bip32Path::empty()),
        _ => {}
    }

    let children = path
        .strip_prefix("m/")
        .ok_or_else(|| SaplingError::caused_by(Bip32PathError::MissingPrefix))?;
    let indices = children
        .split('/')
        .map(create_index)
        .collect::<Result<_, _>>()?;
    Ok(Bip32Path { indices })
}

#[cfg(test)]
mod tests {
    use crate::key::bip32::Bip32IndexError;

    use super::*;

    #[test]
    fn splits_valid_bip32_path() {
        let test_data = vec![
            ("m/", Bip32Path::empty()),
            (
                "m/44'/123'/0'/0/0",
                Bip32Path {
                    indices: vec![
                        Bip32Index::Hardened(44),
                        Bip32Index::Hardened(123),
                        Bip32Index::Hardened(0),
                        Bip32Index::NonHardened(0),
                        Bip32Index::NonHardened(0),
                    ],
                },
            ),
            (
                "m/44h/123h/0h/0/0",
                Bip32Path {
                    indices: vec![
                        Bip32Index::Hardened(44),
                        Bip32Index::Hardened(123),
                        Bip32Index::Hardened(0),
                        Bip32Index::NonHardened(0),
                        Bip32Index::NonHardened(0),
                    ],
                },
            ),
        ];

        let actual_expected = test_data.iter().map(|(path, v)| {
            let actual = split_path(path).unwrap();

            (actual, v)
        });

        for (actual, expected) in actual_expected {
            assert_eq!(actual, *expected);
        }
    }

    #[test]
    fn rejects_non_ascii_root_without_panicking() {
        for path in ["é/1", "mé/1", "€/1"] {
            assert_eq!(
                split_path(path).unwrap_err(),
                SaplingError::caused_by(Bip32PathError::MissingPrefix)
            );
        }
    }

    #[test]
    fn fails_to_split_invalid_path_with_error() {
        let test_data = vec![
            ("", SaplingError::caused_by(Bip32PathError::Empty)),
            (
                "44'/123'/0'/0/0",
                SaplingError::caused_by(Bip32PathError::MissingPrefix),
            ),
            (
                "m/44'//0'/0/0",
                SaplingError::caused_by(Bip32IndexError::Empty),
            ),
            (
                "m/44'/123a/0'/0/0",
                SaplingError::caused_by(Bip32IndexError::InvalidCharacter(vec!["a".to_owned()])),
            ),
        ];

        let actual_expected = test_data.iter().map(|(path, v)| {
            let actual = split_path(path).unwrap_err();

            (actual, v)
        });

        for (actual, expected) in actual_expected {
            assert_eq!(actual, *expected);
        }
    }
}
