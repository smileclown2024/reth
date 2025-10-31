//! Core executor implementation

use crate::{
    backend::CoreBackend,
    error::CoreExecutorError,
    types::{CommandWithMetadata, CommandsMetadata, CoreExecutionOutput},
};
use alloy_consensus::{transaction::Transaction, BlockHeader};
use precompile_interfaces::{address::is_core_precompile, command::CoreCommand};
use base_primitives::RecoveredUnifiedBlock;

/// Core executor
///
/// Executes Core blocks by decoding transactions, executing commands through
/// the backend, and generating receipts.
pub struct CoreExecutor<B: CoreBackend> {
    /// Backend for executing commands
    backend: B,
}

impl<B: CoreBackend> CoreExecutor<B> {
    /// Create a new Core executor with the given backend
    pub fn new(backend: B) -> Self {
        Self { backend }
    }

    /// Decode transactions in the block into Core commands
    fn decode_transactions(
        &self,
        block: &RecoveredUnifiedBlock,
    ) -> Result<Vec<CommandWithMetadata>, CoreExecutorError> {
        let mut commands = Vec::new();

        for (tx_index, (sender, tx)) in block.transactions_with_sender().enumerate() {
            let tx_hash = *tx.tx_hash();

            // Check if transaction calls a Core precompile
            let to = match tx.to() {
                Some(addr) if is_core_precompile(addr) => addr,
                Some(addr) => {
                    tracing::error!(
                        target: "core::executor",
                        tx_hash = %tx_hash,
                        to = %addr,
                        "Core block contains transaction to non-precompile address"
                    );
                    return Err(CoreExecutorError::NotCorePrecompile);
                }
                None => {
                    tracing::error!(
                        target: "core::executor",
                        tx_hash = %tx_hash,
                        to = "None",
                        "Core block contains contract creation transaction"
                    );
                    return Err(CoreExecutorError::NotCorePrecompile);
                }
            };

            // Verify value is zero
            if !tx.value().is_zero() {
                tracing::error!(
                    target: "core::executor",
                    tx_hash = %tx_hash,
                    value = %tx.value(),
                    "Core block contains transaction with non-zero value"
                );
                return Err(CoreExecutorError::NonZeroValue);
            }

            // Decode command from calldata
            let command = CoreCommand::abi_decode(to, tx.input().clone())?;

            tracing::debug!(
                target: "core::executor",
                tx_index,
                tx_hash = %tx_hash,
                sender = %sender,
                "Decoded Core command"
            );

            commands.push(CommandWithMetadata { command, tx_index, sender: *sender, tx_hash });
        }

        Ok(commands)
    }

    /// Execute a single Core block
    ///
    /// # Arguments
    /// * `block` - The recovered unified block to execute
    ///
    /// # Returns
    /// The execution output including receipts and EVM state changes
    pub fn execute_block(
        &mut self,
        block: &RecoveredUnifiedBlock,
    ) -> Result<CoreExecutionOutput, CoreExecutorError> {
        let header = block.header();

        // Step 1: Verify block type
        if !header.is_core_block() {
            tracing::error!(
                target: "core::executor",
                block_number = header.number(),
                block_type = header.block_type,
                "Invalid block type, expected Core block"
            );
            return Err(CoreExecutorError::InvalidBlockType(header.block_type));
        }

        let tx_count = block.body().transactions().count();

        tracing::info!(
            target: "core::executor",
            block_number = header.number(),
            block_hash = %block.hash(),
            tx_count,
            "Executing Core block"
        );

        // Step 2: Decode transactions into commands
        let commands = self.decode_transactions(block)?;

        tracing::debug!(
            target: "core::executor",
            block_number = header.number(),
            command_count = commands.len(),
            "Decoded commands from transactions"
        );

        // Step 3: Execute commands through backend
        // Backend returns standard BlockExecutionOutput with receipts and state changes
        let block_metadata =
            CommandsMetadata { block_number: header.number(), block_hash: block.hash() };
        let output = self.backend.execute_commands(block_metadata, commands)?;

        tracing::info!(
            target: "core::executor",
            block_number = header.number(),
            receipts = output.result.receipts.len(),
            gas_used = output.result.gas_used,
            "Core block execution completed"
        );

        Ok(output)
    }
}
