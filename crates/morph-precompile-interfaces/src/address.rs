//! Precompile contract addresses for Morph Core commands

use alloy_primitives::Address;

/// OrderPrecompile contract address: 0x9900000000000000000000000000000000000100
pub const ORDER_PRECOMPILE_ADDRESS: Address = Address::new([
    0x99, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x01, 0x00,
]);

/// BridgePrecompile contract address: 0x9900000000000000000000000000000000000101
pub const BRIDGE_PRECOMPILE_ADDRESS: Address = Address::new([
    0x99, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x01, 0x01,
]);

/// Check if an address is a Core precompile address
pub fn is_core_precompile(address: Address) -> bool {
    address == ORDER_PRECOMPILE_ADDRESS || address == BRIDGE_PRECOMPILE_ADDRESS
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_precompile_address() {
        let expected = "0x9900000000000000000000000000000000000100";
        assert_eq!(ORDER_PRECOMPILE_ADDRESS.to_string(), expected);
    }

    #[test]
    fn test_bridge_precompile_address() {
        let expected = "0x9900000000000000000000000000000000000101";
        assert_eq!(BRIDGE_PRECOMPILE_ADDRESS.to_string(), expected);
    }

    #[test]
    fn test_is_core_precompile() {
        assert!(is_core_precompile(ORDER_PRECOMPILE_ADDRESS));
        assert!(is_core_precompile(BRIDGE_PRECOMPILE_ADDRESS));
        assert!(!is_core_precompile(Address::ZERO));
        assert!(!is_core_precompile(Address::new([0xff; 20])));
    }
}
