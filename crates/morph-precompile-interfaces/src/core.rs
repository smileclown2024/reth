use alloy_primitives::Bytes;
use alloy_sol_types::{sol, SolCall, SolInterface};

use crate::errors::DecodeError;

sol! {
    /// Core precompile interface
    ///
    /// # Function Selectors and Signatures
    ///
    /// The `sol!` macro generates function selectors (4-byte signature hashes) that can be
    /// accessed via the generated call structs:
    ///
    /// ```rust
    /// use morph_precompile_interfaces::core::ICore;
    /// use alloy_sol_types::SolCall;
    ///
    /// // Access function selectors (4-byte hashes)
    /// let place_order_selector = ICore::placeOrderCall::SELECTOR;    // 0x...
    ///
    /// // Get function signature strings
    /// let signature = ICore::placeOrderCall::SIGNATURE;  // "placeOrder(bytes)"
    /// ```
    interface ICore {
        /// Place an order
        function placeOrder(bytes calldata data) external;

        /// Cancel an order
        function cancelOrder(bytes calldata data) external;

        /// Deposit funds
        function deposit(bytes calldata data) external;

        /// Withdraw funds
        function withdraw(bytes calldata data) external;
    }
}

/// Core commands for the Morph precompile interface
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreCommand {
    /// Place an order
    PlaceOrder(Bytes),
    /// Cancel an order
    CancelOrder(Bytes),
    /// Deposit funds
    Deposit(Bytes),
    /// Withdraw funds
    Withdraw(Bytes),
}

impl CoreCommand {
    /// Encode the command into ABI-encoded calldata with function selector
    pub fn abi_encode(&self) -> Bytes {
        match self {
            CoreCommand::PlaceOrder(data) => {
                ICore::placeOrderCall { data: data.clone() }.abi_encode().into()
            }
            CoreCommand::CancelOrder(data) => {
                ICore::cancelOrderCall { data: data.clone() }.abi_encode().into()
            }
            CoreCommand::Deposit(data) => {
                ICore::depositCall { data: data.clone() }.abi_encode().into()
            }
            CoreCommand::Withdraw(data) => {
                ICore::withdrawCall { data: data.clone() }.abi_encode().into()
            }
        }
    }

    /// Decode ABI-encoded calldata into a CoreCommand
    pub fn abi_decode(data: Bytes) -> Result<Self, DecodeError> {
        Self::try_from(data)
    }
}

impl TryFrom<Bytes> for CoreCommand {
    type Error = DecodeError;

    fn try_from(data: Bytes) -> Result<Self, Self::Error> {
        let call = ICore::ICoreCalls::abi_decode(&data)
            .map_err(|e| DecodeError::AbiDecode(e.to_string()))?;

        match call {
            ICore::ICoreCalls::placeOrder(ICore::placeOrderCall { data }) => {
                Ok(CoreCommand::PlaceOrder(data))
            }
            ICore::ICoreCalls::cancelOrder(ICore::cancelOrderCall { data }) => {
                Ok(CoreCommand::CancelOrder(data))
            }
            ICore::ICoreCalls::deposit(ICore::depositCall { data }) => {
                Ok(CoreCommand::Deposit(data))
            }
            ICore::ICoreCalls::withdraw(ICore::withdrawCall { data }) => {
                Ok(CoreCommand::Withdraw(data))
            }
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
            CoreCommand::PlaceOrder(test_data.clone()),
            CoreCommand::CancelOrder(test_data.clone()),
            CoreCommand::Deposit(test_data.clone()),
            CoreCommand::Withdraw(test_data.clone()),
        ];

        for cmd in commands {
            let encoded = cmd.abi_encode();
            let decoded = CoreCommand::try_from(encoded.clone()).unwrap();
            let decoded2 = CoreCommand::abi_decode(encoded).unwrap();
            assert_eq!(decoded, cmd);
            assert_eq!(decoded2, cmd);
        }
    }

    #[test]
    fn test_encode_decode_empty_data() {
        let empty_data = Bytes::default();
        let cmd = CoreCommand::PlaceOrder(empty_data.clone());

        let encoded = cmd.abi_encode();
        let decoded = CoreCommand::try_from(encoded).unwrap();
        assert_eq!(decoded, cmd);
    }

    #[test]
    fn test_decode_invalid_selector() {
        // Create invalid calldata with wrong selector
        let invalid_data = Bytes::from(vec![0xff, 0xff, 0xff, 0xff]);
        let result = CoreCommand::try_from(invalid_data);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_empty_bytes() {
        let empty = Bytes::default();
        let result = CoreCommand::try_from(empty);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_malformed_data() {
        // Create data with valid selector but invalid ABI encoding
        let malformed = Bytes::from(vec![0x00, 0x11, 0x22, 0x33, 0x44]);
        let result = CoreCommand::try_from(malformed);
        assert!(result.is_err());
    }
}
