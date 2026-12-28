use std::io::Write;

use zcash_primitives::primitives::PaymentAddress;
use zcash_primitives::zip32::DiversifierIndex;

use crate::address::errors::IndexedAddressError;
use crate::common::errors::{CausedBy, SaplingError};
use crate::common::traits::Serializable;
use crate::common::utils::assert_utils::assert_value_or_error;

pub(super) const INDEXED_ADDRESS_LENGTH: usize = 11 + 43;

#[derive(Debug, PartialEq)]
pub struct IndexedAddress(pub [u8; 11], pub PaymentAddress);

impl IndexedAddress {
    pub fn new(
        diversifier_index: DiversifierIndex,
        payment_address: PaymentAddress,
    ) -> IndexedAddress {
        IndexedAddress(diversifier_index.0, payment_address)
    }
}

impl Serializable<Vec<u8>, SaplingError> for IndexedAddress {
    fn deserialize(serialized: Vec<u8>) -> Result<Self, SaplingError> {
        assert_byte_length(&serialized).map_err(SaplingError::caused_by)?;

        let mut diversifier_index = [0; 11];
        diversifier_index.copy_from_slice(&serialized[..11]);
        let address = PaymentAddress::deserialize(serialized[11..].to_vec())?;

        Ok(IndexedAddress(diversifier_index, address))
    }

    fn serialize(&self) -> Result<Vec<u8>, SaplingError> {
        let mut bytes: Vec<u8> = vec![];

        let address = &self.1.serialize()?;

        bytes
            .write_all(&self.0)
            .and_then(|_| bytes.write_all(address))
            .map_err(IndexedAddressError::SerializationFailed)
            .map_err(SaplingError::caused_by)?;

        Ok(bytes)
    }
}

fn assert_byte_length(bytes: &[u8]) -> Result<(), IndexedAddressError> {
    let len = bytes.len();
    assert_value_or_error(
        len == INDEXED_ADDRESS_LENGTH,
        IndexedAddressError::InvalidAddressLength(len),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_an_indexed_payment_address() {
        // ZIP32 m/1/2h, diversifier index 1.
        let bytes = hex::decode(concat!(
            "0100000000000000000000",
            "020a7a6b0bf84d3e899f68376c89212336c7a6e7fa7552326126805d98310a9cbbb3cd030ccf4412de3b89"
        ))
        .unwrap();
        let address = IndexedAddress::deserialize(bytes.clone()).unwrap();
        assert_eq!(address.0, [1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert_eq!(address.1.to_bytes(), bytes[11..]);
        assert_eq!(address.serialize().unwrap(), bytes);
    }

    #[test]
    fn rejects_incorrect_indexed_address_lengths() {
        for len in [0, 43, 53, 55] {
            let error = IndexedAddress::deserialize(vec![0; len]).unwrap_err();
            assert_eq!(
                error,
                SaplingError::caused_by(IndexedAddressError::InvalidAddressLength(len))
            );
            assert!(error.to_string().contains("expected 54"), "{error}");
        }
    }
}
