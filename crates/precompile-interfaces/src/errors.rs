use alloy_primitives::Address;

/// Errors that can occur when decoding precompile calldata
#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    /// Failed to decode ABI calldata
    #[error("Failed to decode calldata: {0}")]
    AbiDecode(String),

    /// Transaction recipient is not a Core precompile address
    #[error("Transaction recipient is not a Core precompile address: {0}")]
    InvalidPrecompileAddress(Address),
}
