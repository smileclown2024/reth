//! Core executor types
//!
//! This module contains Core-specific types like command metadata.
//! Execution results use standard types from `reth-execution-types`.

use alloy_primitives::{Address, BlockNumber, B256};
use precompile_interfaces::command::CoreCommand;

// Re-export execution types for convenience
pub use reth_execution_types::BlockExecutionOutput;
pub use reth_primitives::Receipt;
pub use revm::database::BundleState;

/// Type alias for Core execution output
///
/// Core Executor uses the same BlockExecutionOutput type as EVM Executor.
/// The BundleState contains EVM state changes resulting from Core command execution
/// (e.g., balance updates from order matching, bridge operations, etc.)
pub type CoreExecutionOutput = BlockExecutionOutput<Receipt>;

/// Metadata for a batch of commands
#[derive(Debug, Clone)]
pub struct CommandsMetadata {
    /// Block number
    pub block_number: BlockNumber,

    /// Block hash
    pub block_hash: B256,
}

/// Command with execution metadata
#[derive(Debug, Clone)]
pub struct CommandWithMetadata {
    /// The core command
    pub command: CoreCommand,

    /// Transaction index in the block
    pub tx_index: usize,

    /// Transaction sender
    pub sender: Address,

    /// Transaction hash
    pub tx_hash: B256,
}
