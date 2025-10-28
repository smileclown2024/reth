use alloy_primitives::Bytes;
use alloy_sol_types::{sol, SolCall, SolInterface};

use crate::errors::DecodeError;

sol! {
    /// Bridge precompile interface
    ///
    /// # Function Selectors and Signatures
    ///
    /// The `sol!` macro generates function selectors (4-byte signature hashes) that can be
    /// accessed via the generated call structs:
    ///
    /// ```rust
    /// use morph_precompile_interfaces::bridge::IBridgePrecompile;
    /// use alloy_sol_types::SolCall;
    ///
    /// // Access function selectors (4-byte hashes)
    /// let deposit_selector = IBridgePrecompile::depositCall::SELECTOR;    // 0x...
    ///
    /// // Get function signature strings
    /// let signature = IBridgePrecompile::depositCall::SIGNATURE;  // "deposit(bytes)"
    /// ```
    interface IBridgePrecompile {
        /// Deposit funds
        function deposit(bytes calldata data) external;

        /// Withdraw funds
        function withdraw(bytes calldata data) external;
    }
}

/// Bridge commands for the Morph precompile interface
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BridgeCommand {
    /// Deposit funds
    Deposit(Bytes),
    /// Withdraw funds
    Withdraw(Bytes),
}

impl BridgeCommand {
    /// Encode the command into ABI-encoded calldata with function selector
    pub fn abi_encode(&self) -> Bytes {
        match self {
            BridgeCommand::Deposit(data) => {
                IBridgePrecompile::depositCall { data: data.clone() }.abi_encode().into()
            }
            BridgeCommand::Withdraw(data) => {
                IBridgePrecompile::withdrawCall { data: data.clone() }.abi_encode().into()
            }
        }
    }

    /// Decode ABI-encoded calldata into a BridgeCommand
    pub fn abi_decode(data: Bytes) -> Result<Self, DecodeError> {
        Self::try_from(data)
    }
}

impl TryFrom<Bytes> for BridgeCommand {
    type Error = DecodeError;

    fn try_from(data: Bytes) -> Result<Self, Self::Error> {
        let call = IBridgePrecompile::IBridgePrecompileCalls::abi_decode(&data)
            .map_err(|e| DecodeError::AbiDecode(e.to_string()))?;

        match call {
            IBridgePrecompile::IBridgePrecompileCalls::deposit(
                IBridgePrecompile::depositCall { data },
            ) => Ok(BridgeCommand::Deposit(data)),
            IBridgePrecompile::IBridgePrecompileCalls::withdraw(
                IBridgePrecompile::withdrawCall { data },
            ) => Ok(BridgeCommand::Withdraw(data)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_variants_round_trip() {
        let test_data = Bytes::from(vec![0xde, 0xad, 0xbe, 0xef]);

        let commands = vec![
            BridgeCommand::Deposit(test_data.clone()),
            BridgeCommand::Withdraw(test_data.clone()),
        ];

        for cmd in commands {
            let encoded = cmd.abi_encode();
            let decoded = BridgeCommand::try_from(encoded.clone()).unwrap();
            let decoded2 = BridgeCommand::abi_decode(encoded).unwrap();
            assert_eq!(decoded, cmd);
            assert_eq!(decoded2, cmd);
        }
    }

    #[test]
    fn test_encode_decode_empty_data() {
        let empty_data = Bytes::default();
        let cmd = BridgeCommand::Deposit(empty_data.clone());

        let encoded = cmd.abi_encode();
        let decoded = BridgeCommand::try_from(encoded).unwrap();
        assert_eq!(decoded, cmd);
    }

    #[test]
    fn test_decode_invalid_selector() {
        // Create invalid calldata with wrong selector
        let invalid_data = Bytes::from(vec![0xff, 0xff, 0xff, 0xff]);
        let result = BridgeCommand::try_from(invalid_data);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_empty_bytes() {
        let empty = Bytes::default();
        let result = BridgeCommand::try_from(empty);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_malformed_data() {
        // Create data with valid selector but invalid ABI encoding
        let malformed = Bytes::from(vec![0x00, 0x11, 0x22, 0x33, 0x44]);
        let result = BridgeCommand::try_from(malformed);
        assert!(result.is_err());
    }
}
