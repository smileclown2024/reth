use alloy_primitives::Bytes;
use alloy_sol_types::{sol, SolCall, SolInterface};

use crate::errors::DecodeError;

sol! {
    /// Order precompile interface
    ///
    /// # Function Selectors and Signatures
    ///
    /// The `sol!` macro generates function selectors (4-byte signature hashes) that can be
    /// accessed via the generated call structs:
    ///
    /// ```rust
    /// use morph_precompile_interfaces::order::IOrderPrecompile;
    /// use alloy_sol_types::SolCall;
    ///
    /// // Access function selectors (4-byte hashes)
    /// let place_order_selector = IOrderPrecompile::placeOrderCall::SELECTOR;    // 0x...
    ///
    /// // Get function signature strings
    /// let signature = IOrderPrecompile::placeOrderCall::SIGNATURE;  // "placeOrder(bytes)"
    /// ```
    interface IOrderPrecompile {
        /// Place an order
        function placeOrder(bytes calldata data) external;

        /// Cancel an order
        function cancelOrder(bytes calldata data) external;
    }
}

/// Order commands for the Morph precompile interface
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OrderCommand {
    /// Place an order
    PlaceOrder(Bytes),
    /// Cancel an order
    CancelOrder(Bytes),
}

impl OrderCommand {
    /// Encode the command into ABI-encoded calldata with function selector
    pub fn abi_encode(&self) -> Bytes {
        match self {
            OrderCommand::PlaceOrder(data) => {
                IOrderPrecompile::placeOrderCall { data: data.clone() }.abi_encode().into()
            }
            OrderCommand::CancelOrder(data) => {
                IOrderPrecompile::cancelOrderCall { data: data.clone() }.abi_encode().into()
            }
        }
    }

    /// Decode ABI-encoded calldata into an OrderCommand
    pub fn abi_decode(data: Bytes) -> Result<Self, DecodeError> {
        Self::try_from(data)
    }
}

impl TryFrom<Bytes> for OrderCommand {
    type Error = DecodeError;

    fn try_from(data: Bytes) -> Result<Self, Self::Error> {
        let call = IOrderPrecompile::IOrderPrecompileCalls::abi_decode(&data)
            .map_err(|e| DecodeError::AbiDecode(e.to_string()))?;

        match call {
            IOrderPrecompile::IOrderPrecompileCalls::placeOrder(
                IOrderPrecompile::placeOrderCall { data },
            ) => Ok(OrderCommand::PlaceOrder(data)),
            IOrderPrecompile::IOrderPrecompileCalls::cancelOrder(
                IOrderPrecompile::cancelOrderCall { data },
            ) => Ok(OrderCommand::CancelOrder(data)),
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
            OrderCommand::PlaceOrder(test_data.clone()),
            OrderCommand::CancelOrder(test_data.clone()),
        ];

        for cmd in commands {
            let encoded = cmd.abi_encode();
            let decoded = OrderCommand::try_from(encoded.clone()).unwrap();
            let decoded2 = OrderCommand::abi_decode(encoded).unwrap();
            assert_eq!(decoded, cmd);
            assert_eq!(decoded2, cmd);
        }
    }

    #[test]
    fn test_encode_decode_empty_data() {
        let empty_data = Bytes::default();
        let cmd = OrderCommand::PlaceOrder(empty_data.clone());

        let encoded = cmd.abi_encode();
        let decoded = OrderCommand::try_from(encoded).unwrap();
        assert_eq!(decoded, cmd);
    }

    #[test]
    fn test_decode_invalid_selector() {
        // Create invalid calldata with wrong selector
        let invalid_data = Bytes::from(vec![0xff, 0xff, 0xff, 0xff]);
        let result = OrderCommand::try_from(invalid_data);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_empty_bytes() {
        let empty = Bytes::default();
        let result = OrderCommand::try_from(empty);
        assert!(result.is_err());
    }

    #[test]
    fn test_decode_malformed_data() {
        // Create data with valid selector but invalid ABI encoding
        let malformed = Bytes::from(vec![0x00, 0x11, 0x22, 0x33, 0x44]);
        let result = OrderCommand::try_from(malformed);
        assert!(result.is_err());
    }
}
