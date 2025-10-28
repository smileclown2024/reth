/// Errors that can occur when decoding precompile calldata
#[derive(Debug, thiserror::Error)]
pub enum DecodeError {
    /// Failed to decode ABI calldata
    #[error("Failed to decode calldata: {0}")]
    AbiDecode(String),
}
