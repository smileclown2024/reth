//! Core backend interface and mock implementation

use crate::{
    error::CoreExecutorError,
    types::{BlockExecutionOutput, CommandWithMetadata, CommandsMetadata, Receipt},
};

/// Core backend execution interface
///
/// This trait defines the interface for executing Core commands.
/// The backend is responsible for the actual business logic (order matching,
/// bridge operations, etc.) and returns standard execution output.
pub trait CoreBackend: Send + Sync {
    /// Execute a batch of Core commands
    ///
    /// # Arguments
    /// * `commands_metadata` - Metadata about the block (block number, hash)
    /// * `commands` - The commands with metadata to execute
    ///
    /// # Returns
    /// Standard BlockExecutionOutput containing receipts and EVM state changes
    fn execute_commands(
        &self,
        commands_metadata: CommandsMetadata,
        commands: Vec<CommandWithMetadata>,
    ) -> Result<BlockExecutionOutput<Receipt>, CoreExecutorError>;
}

/// Mock implementation of CoreBackend
///
/// This implementation simulates successful execution of all commands.
/// It's used for testing and initial development.
#[derive(Debug, Default)]
pub struct MockCoreBackend;

impl MockCoreBackend {
    /// Create a new mock backend
    pub const fn new() -> Self {
        Self
    }
}

impl CoreBackend for MockCoreBackend {
    fn execute_commands(
        &self,
        commands_metadata: CommandsMetadata,
        commands: Vec<CommandWithMetadata>,
    ) -> Result<BlockExecutionOutput<Receipt>, CoreExecutorError> {
        use crate::types::BundleState;
        use reth_primitives::TxType;

        let mut receipts = Vec::new();
        let mut cumulative_gas_used = 0u64;

        // All commands succeed in mock backend
        for cmd_meta in commands.iter() {
            // Calculate gas used for this command
            let gas_used = cmd_meta.command.gas_limit();
            cumulative_gas_used += gas_used;

            // Create receipt - all commands succeed
            #[allow(deprecated)]
            let receipt = Receipt {
                tx_type: TxType::Legacy,
                success: true,
                cumulative_gas_used,
                logs: vec![], // No logs for mock
            };

            receipts.push(receipt);
        }

        tracing::debug!(
            target: "core::backend",
            block_number = commands_metadata.block_number,
            command_count = commands.len(),
            "Mock batch execution completed"
        );

        // Create BlockExecutionOutput with empty BundleState
        // Mock backend doesn't produce real EVM state changes
        let gas_used = receipts.last().map(|r| r.cumulative_gas_used).unwrap_or(0);
        let result = alloy_evm::block::BlockExecutionResult {
            receipts,
            requests: Default::default(),
            gas_used,
        };

        Ok(BlockExecutionOutput { result, state: BundleState::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_primitives::{Address, Bytes, B256};
    use precompile_interfaces::command::CoreCommand;

    #[test]
    fn test_mock_backend_all_success() {
        let backend = MockCoreBackend::new();
        let metadata = CommandsMetadata { block_number: 1, block_hash: B256::ZERO };

        let commands = vec![
            CommandWithMetadata {
                command: CoreCommand::PlaceOrder(Bytes::from(vec![1, 2, 3])),
                tx_index: 0,
                sender: Address::ZERO,
                tx_hash: B256::ZERO,
            },
            CommandWithMetadata {
                command: CoreCommand::CancelOrder(Bytes::from(vec![4, 5, 6])),
                tx_index: 1,
                sender: Address::ZERO,
                tx_hash: B256::ZERO,
            },
            CommandWithMetadata {
                command: CoreCommand::Deposit(Bytes::from(vec![7, 8, 9])),
                tx_index: 2,
                sender: Address::ZERO,
                tx_hash: B256::ZERO,
            },
        ];

        let output = backend.execute_commands(metadata, commands).unwrap();

        assert_eq!(output.result.receipts.len(), 3);
        assert!(output.result.receipts.iter().all(|r| r.success));
        assert!(output.state.is_empty()); // Mock backend returns empty state
    }

    #[test]
    fn test_mock_backend_returns_standard_output() {
        let backend = MockCoreBackend::new();
        let metadata = CommandsMetadata { block_number: 1, block_hash: B256::ZERO };

        let commands = vec![CommandWithMetadata {
            command: CoreCommand::PlaceOrder(Bytes::from(vec![1, 2, 3])),
            tx_index: 0,
            sender: Address::ZERO,
            tx_hash: B256::ZERO,
        }];

        let output = backend.execute_commands(metadata, commands).unwrap();

        // Verify standard BlockExecutionOutput structure
        assert_eq!(output.result.receipts.len(), 1);
        assert!(output.result.receipts[0].success);
        assert_eq!(output.result.gas_used, 0x1);
        assert!(output.result.requests.is_empty());
        assert!(output.state.is_empty());
    }

    #[test]
    fn test_mock_backend_empty_commands() {
        let backend = MockCoreBackend::new();
        let metadata = CommandsMetadata { block_number: 1, block_hash: B256::ZERO };

        let commands = vec![];

        let output = backend.execute_commands(metadata, commands).unwrap();

        // Verify empty output
        assert_eq!(output.result.receipts.len(), 0);
        assert_eq!(output.result.gas_used, 0);
        assert!(output.result.requests.is_empty());
        assert!(output.state.is_empty());
    }
}
