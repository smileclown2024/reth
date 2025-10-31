//! Core executor error types

use precompile_interfaces::errors::DecodeError;

/// Core executor errors
#[derive(Debug, thiserror::Error)]
pub enum CoreExecutorError {
    /// Invalid block type
    #[error("Invalid block type: expected Core block (type=1), got {0}")]
    InvalidBlockType(u8),

    /// Decode error
    #[error("Failed to decode command: {0}")]
    DecodeFailed(#[from] DecodeError),

    /// Transaction recipient is not a Core precompile
    #[error("Core block contains transaction to non-precompile")]
    NotCorePrecompile,

    /// Transaction value is not zero
    #[error("Core block contains transaction with non-zero value")]
    NonZeroValue,

    /// Backend execution error
    #[error("Backend execution failed: {0}")]
    BackendError(String),

    /// State write error
    #[error("State write failed: {0}")]
    StateWriteError(String),
}
