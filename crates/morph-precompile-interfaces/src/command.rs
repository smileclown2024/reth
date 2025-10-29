//! Unified Core command enum
//!
//! This module defines the unified `CoreCommand` enum that encompasses all
//! Core operations (order book and bridge operations).

use crate::{
    address::{BRIDGE_PRECOMPILE_ADDRESS, ORDER_PRECOMPILE_ADDRESS},
    bridge::IBridgePrecompile,
    errors::DecodeError,
    gas::{CANCEL_ORDER_GAS, DEPOSIT_GAS, PLACE_ORDER_GAS, WITHDRAW_GAS},
    order::IOrderPrecompile,
};
use alloy_primitives::{Address, Bytes};
use alloy_sol_types::{SolCall, SolInterface};

/// Unified Core command enum (flat structure)
///
/// All Core operations are represented as variants of this enum, regardless
/// of which precompile they originated from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreCommand {
    /// Place an order (from OrderPrecompile)
    PlaceOrder(Bytes),

    /// Cancel an order (from OrderPrecompile)
    CancelOrder(Bytes),

    /// Deposit funds (from BridgePrecompile)
    Deposit(Bytes),

    /// Withdraw funds (from BridgePrecompile)
    Withdraw(Bytes),
}

impl CoreCommand {
    /// Decode from precompile address and calldata
    ///
    /// # Arguments
    /// * `address` - The precompile address (ORDER_PRECOMPILE_ADDRESS or BRIDGE_PRECOMPILE_ADDRESS)
    /// * `calldata` - The ABI-encoded calldata
    ///
    /// # Errors
    /// Returns an error if:
    /// - Address is not a Core precompile address
    /// - Calldata decoding fails
    pub fn abi_decode(address: Address, calldata: Bytes) -> Result<Self, DecodeError> {
        match address {
            ORDER_PRECOMPILE_ADDRESS => {
                let call = IOrderPrecompile::IOrderPrecompileCalls::abi_decode(&calldata)
                    .map_err(|e| DecodeError::AbiDecode(e.to_string()))?;

                match call {
                    IOrderPrecompile::IOrderPrecompileCalls::placeOrder(
                        IOrderPrecompile::placeOrderCall { data },
                    ) => Ok(CoreCommand::PlaceOrder(data)),
                    IOrderPrecompile::IOrderPrecompileCalls::cancelOrder(
                        IOrderPrecompile::cancelOrderCall { data },
                    ) => Ok(CoreCommand::CancelOrder(data)),
                }
            }
            BRIDGE_PRECOMPILE_ADDRESS => {
                let call = IBridgePrecompile::IBridgePrecompileCalls::abi_decode(&calldata)
                    .map_err(|e| DecodeError::AbiDecode(e.to_string()))?;

                match call {
                    IBridgePrecompile::IBridgePrecompileCalls::deposit(
                        IBridgePrecompile::depositCall { data },
                    ) => Ok(CoreCommand::Deposit(data)),
                    IBridgePrecompile::IBridgePrecompileCalls::withdraw(
                        IBridgePrecompile::withdrawCall { data },
                    ) => Ok(CoreCommand::Withdraw(data)),
                }
            }
            _ => Err(DecodeError::InvalidPrecompileAddress(address)),
        }
    }

    /// Encode the command into ABI-encoded calldata with function selector
    pub fn abi_encode(&self) -> Bytes {
        match self {
            CoreCommand::PlaceOrder(data) => {
                IOrderPrecompile::placeOrderCall { data: data.clone() }.abi_encode().into()
            }
            CoreCommand::CancelOrder(data) => {
                IOrderPrecompile::cancelOrderCall { data: data.clone() }.abi_encode().into()
            }
            CoreCommand::Deposit(data) => {
                IBridgePrecompile::depositCall { data: data.clone() }.abi_encode().into()
            }
            CoreCommand::Withdraw(data) => {
                IBridgePrecompile::withdrawCall { data: data.clone() }.abi_encode().into()
            }
        }
    }

    /// Get the gas limit for this command
    pub const fn gas_limit(&self) -> u64 {
        match self {
            CoreCommand::PlaceOrder(_) => PLACE_ORDER_GAS,
            CoreCommand::CancelOrder(_) => CANCEL_ORDER_GAS,
            CoreCommand::Deposit(_) => DEPOSIT_GAS,
            CoreCommand::Withdraw(_) => WITHDRAW_GAS,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_place_order() {
        let order_data = Bytes::from(vec![1, 2, 3, 4]);
        let core_cmd = CoreCommand::PlaceOrder(order_data.clone());
        let calldata = core_cmd.abi_encode();

        let decoded = CoreCommand::abi_decode(ORDER_PRECOMPILE_ADDRESS, calldata).unwrap();

        assert_eq!(decoded, CoreCommand::PlaceOrder(order_data));
        assert_eq!(decoded.gas_limit(), PLACE_ORDER_GAS);
    }

    #[test]
    fn test_decode_cancel_order() {
        let order_data = Bytes::from(vec![5, 6, 7, 8]);
        let core_cmd = CoreCommand::CancelOrder(order_data.clone());
        let calldata = core_cmd.abi_encode();

        let decoded = CoreCommand::abi_decode(ORDER_PRECOMPILE_ADDRESS, calldata).unwrap();

        assert_eq!(decoded, CoreCommand::CancelOrder(order_data));
        assert_eq!(decoded.gas_limit(), CANCEL_ORDER_GAS);
    }

    #[test]
    fn test_decode_deposit() {
        let bridge_data = Bytes::from(vec![9, 10, 11, 12]);
        let core_cmd = CoreCommand::Deposit(bridge_data.clone());
        let calldata = core_cmd.abi_encode();

        let decoded = CoreCommand::abi_decode(BRIDGE_PRECOMPILE_ADDRESS, calldata).unwrap();

        assert_eq!(decoded, CoreCommand::Deposit(bridge_data));
        assert_eq!(decoded.gas_limit(), DEPOSIT_GAS);
    }

    #[test]
    fn test_decode_withdraw() {
        let bridge_data = Bytes::from(vec![13, 14, 15, 16]);
        let core_cmd = CoreCommand::Withdraw(bridge_data.clone());
        let calldata = core_cmd.abi_encode();

        let decoded = CoreCommand::abi_decode(BRIDGE_PRECOMPILE_ADDRESS, calldata).unwrap();

        assert_eq!(decoded, CoreCommand::Withdraw(bridge_data));
        assert_eq!(decoded.gas_limit(), WITHDRAW_GAS);
    }

    #[test]
    fn test_reject_non_precompile_address() {
        let order_data = Bytes::from(vec![1, 2, 3, 4]);
        let core_cmd = CoreCommand::PlaceOrder(order_data);
        let calldata = core_cmd.abi_encode();

        // Use a non-precompile address
        let non_precompile_address = Address::new([0x12; 20]);
        let result = CoreCommand::abi_decode(non_precompile_address, calldata);

        assert!(matches!(result, Err(DecodeError::InvalidPrecompileAddress(_))));
    }

    #[test]
    fn test_reject_invalid_calldata() {
        // Invalid calldata that can't be decoded
        let invalid_calldata = Bytes::from(vec![0xff, 0xff, 0xff, 0xff]);

        let result = CoreCommand::abi_decode(ORDER_PRECOMPILE_ADDRESS, invalid_calldata);
        assert!(result.is_err());
    }
}
