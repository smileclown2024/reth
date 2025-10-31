//! Gas cost constants for Core commands

/// Gas limit for PlaceOrder command
pub const PLACE_ORDER_GAS: u64 = 0x1;

/// Gas limit for CancelOrder command
pub const CANCEL_ORDER_GAS: u64 = 0x1;

/// Gas limit for Deposit command
pub const DEPOSIT_GAS: u64 = 0x1;

/// Gas limit for Withdraw command
pub const WITHDRAW_GAS: u64 = 0x1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gas_constants() {
        assert_eq!(PLACE_ORDER_GAS, 0x1);
        assert_eq!(CANCEL_ORDER_GAS, 0x1);
        assert_eq!(DEPOSIT_GAS, 0x1);
        assert_eq!(WITHDRAW_GAS, 0x1);
    }
}
