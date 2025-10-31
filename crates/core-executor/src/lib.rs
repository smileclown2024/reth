//! Core Executor
//!
//! ## Architecture
//!
//! The Core Executor consists of several key components:
//!
//! - **CoreExecutor**: Main execution interface that processes Core blocks
//! - **CoreBackend**: Backend interface for executing Core commands (orders, bridges)

pub mod backend;
pub mod error;
pub mod executor;
pub mod types;

// Re-exports
pub use backend::{CoreBackend, MockCoreBackend};
pub use error::CoreExecutorError;
pub use executor::CoreExecutor;
pub use types::{
    BlockExecutionOutput, BundleState, CommandWithMetadata, CommandsMetadata, CoreExecutionOutput,
    Receipt,
};
