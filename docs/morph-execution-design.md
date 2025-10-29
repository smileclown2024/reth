# Morph 执行层详细设计

> 本文档描述 Morph Core Executor 的详细技术设计，包括架构、数据结构、接口、执行流程和实现策略。

---

## 1. 文档概述

### 1.1 设计目标

本设计实现 Morph 双链架构中的 **Core Executor**，用于处理订单簿交易（Order Book transactions）。Core Executor 与 EVM Executor 完全独立，工作在独立的 Core 状态空间，不参与 EVM 状态的读写。

### 1.2 设计原则

1. **状态隔离**：Core 状态与 EVM 状态完全隔离
2. **接口统一**：所有命令通过统一的 `CoreCommand` 枚举表示
3. **可测试性**：通过 Mock 实现保证流程可测试
4. **可扩展性**：为未来真实撮合引擎预留扩展点

### 1.3 实现范围

**包含：**
- Core 区块的解析和验证
- 预编译合约调用的解码
- Mock 版本的命令执行
- Receipt 生成
- 基础错误处理

**不包含（后续迭代）：**
- 真实撮合引擎实现
- Core 状态的完整 Merkle Patricia Trie
- Pipeline 集成
- 共识验证

---

## 2. 系统架构

### 2.1 整体架构

```
┌─────────────────────────────────────────────────────────────────┐
│                         Core Executor                            │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  ┌──────────────┐     ┌──────────────────┐     ┌────────────┐ │
│  │   Block      │────▶│ Precompile       │────▶│  Command   │ │
│  │   Parser     │     │ Decoder          │     │  Batch     │ │
│  └──────────────┘     └──────────────────┘     │ Collector  │ │
│                                                 └─────┬──────┘ │
│                                                       │        │
│                                                       ▼        │
│                                              ┌─────────────┐   │
│                                              │   Core      │   │
│                                              │   Backend   │   │
│                                              │   (Mock)    │   │
│                                              └─────┬───────┘   │
│                                                    │           │
│  ┌──────────────┐     ┌──────────────────┐       │           │
│  │   Receipt    │◀────│   Core State     │◀──────┘           │
│  │   Generator  │     │   Writer (Mock)  │                   │
│  └──────────────┘     └──────────────────┘                   │
│                                                                │
└─────────────────────────────────────────────────────────────────┘
```

### 2.2 核心组件

#### 2.2.1 BlockParser
- **职责**：解析和验证 UnifiedBlock
- **输入**：`RecoveredUnifiedBlock`
- **输出**：验证后的区块和交易列表
- **验证项**：
  - `block_type == 1`
  - 父区块引用
  - 交易签名验证

#### 2.2.2 PrecompileDecoder
- **职责**：识别并解码预编译合约调用
- **输入**：`TransactionSigned`
- **输出**：`Option<CoreCommand>`
- **功能**：
  - 检查 `to` 字段是否为预编译地址
  - 检查 `value` 是否为 0
  - 解码 `calldata` 为 `CoreCommand`

#### 2.2.3 CommandBatchCollector
- **职责**：收集命令并附加执行上下文
- **输入**：`Vec<CoreCommand>`, `UnifiedHeader`
- **输出**：`CommandBatch`
- **附加信息**：
  - 区块高度
  - 区块哈希
  - 时间戳
  - 交易索引

#### 2.2.4 CoreBackend (Mock)
- **职责**：执行命令批次（初期为 Mock 实现）
- **输入**：`&UnifiedHeader`, `Vec<CoreCommand>`
- **输出**：`MockCoreResult`
- **Mock 行为**：所有命令返回成功

#### 2.2.5 CoreStateWriter (Mock)
- **职责**：将执行结果写入 Core 状态表
- **输入**：`MockCoreResult`
- **输出**：状态变更摘要
- **Mock 行为**：写入虚拟数据

#### 2.2.6 ReceiptGenerator
- **职责**：生成交易回执
- **输入**：执行结果、累计 gas
- **输出**：`Vec<Receipt>`
- **生成规则**：
  - `status`: 成功 = 1, 失败 = 0
  - `gas_used`: 使用硬编码值（初期为 `0x1`）
  - `logs`: 空数组（暂无日志）

### 2.3 模块结构

```
crates/
├── morph-precompile-interfaces/    # 预编译接口定义
│   ├── src/
│   │   ├── address.rs              # 预编译地址常量
│   │   ├── gas.rs                  # gas 硬编码常量
│   │   ├── command.rs              # CoreCommand 统一枚举
│   │   ├── order.rs                # OrderPrecompile ABI (现有)
│   │   ├── bridge.rs               # BridgePrecompile ABI (现有)
│   │   └── errors.rs               # 错误类型
│   └── Cargo.toml
│
├── morph-core-executor/            # Core Executor 实现
│   ├── src/
│   │   ├── lib.rs                  # 公共接口
│   │   ├── executor.rs             # CoreExecutor 主逻辑
│   │   ├── decoder.rs              # PrecompileDecoder
│   │   ├── backend.rs              # CoreBackend trait + Mock
│   │   ├── state.rs                # CoreStateWriter (Mock)
│   │   ├── receipt.rs              # ReceiptGenerator
│   │   └── error.rs                # 错误类型
│   └── Cargo.toml
│
└── morph-primitives/               # 原始类型定义 (现有)
    └── src/lib.rs                  # UnifiedBlock, UnifiedHeader
```

---

## 3. 核心数据结构

### 3.1 CoreCommand (统一命令枚举)

```rust
/// 统一的 Core 命令枚举
/// 位置：crates/morph-precompile-interfaces/src/command.rs
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreCommand {
    /// 下单 (来自 OrderPrecompile)
    PlaceOrder(Bytes),

    /// 撤单 (来自 OrderPrecompile)
    CancelOrder(Bytes),

    /// 存款 (来自 BridgePrecompile)
    Deposit(Bytes),

    /// 取款 (来自 BridgePrecompile)
    Withdraw(Bytes),
}

impl CoreCommand {
    /// 从交易中解码命令
    pub fn decode_from_tx(tx: &TransactionSigned) -> Result<Self, DecodeError> {
        // 1. 检查 to 地址
        let to = tx.to().ok_or(DecodeError::MissingRecipient)?;

        // 2. 检查 value == 0
        if tx.value() != U256::ZERO {
            return Err(DecodeError::NonZeroValue);
        }

        // 3. 根据地址解码
        match to {
            ORDER_PRECOMPILE_ADDRESS => {
                let order_cmd = OrderCommand::abi_decode(tx.input().clone())?;
                Ok(Self::from_order_command(order_cmd))
            }
            BRIDGE_PRECOMPILE_ADDRESS => {
                let bridge_cmd = BridgeCommand::abi_decode(tx.input().clone())?;
                Ok(Self::from_bridge_command(bridge_cmd))
            }
            _ => Err(DecodeError::InvalidPrecompileAddress),
        }
    }

    /// 从 OrderCommand 转换
    fn from_order_command(cmd: OrderCommand) -> Self {
        match cmd {
            OrderCommand::PlaceOrder(data) => CoreCommand::PlaceOrder(data),
            OrderCommand::CancelOrder(data) => CoreCommand::CancelOrder(data),
        }
    }

    /// 从 BridgeCommand 转换
    fn from_bridge_command(cmd: BridgeCommand) -> Self {
        match cmd {
            BridgeCommand::Deposit(data) => CoreCommand::Deposit(data),
            BridgeCommand::Withdraw(data) => CoreCommand::Withdraw(data),
        }
    }

    /// 获取命令的 gas 限制
    pub fn gas_limit(&self) -> u64 {
        match self {
            CoreCommand::PlaceOrder(_) => PLACE_ORDER_GAS,
            CoreCommand::CancelOrder(_) => CANCEL_ORDER_GAS,
            CoreCommand::Deposit(_) => DEPOSIT_GAS,
            CoreCommand::Withdraw(_) => WITHDRAW_GAS,
        }
    }
}
```

### 3.2 预编译地址常量

```rust
/// 预编译合约地址常量
/// 位置：crates/morph-precompile-interfaces/src/address.rs

use alloy_primitives::Address;

/// OrderPrecompile 地址
pub const ORDER_PRECOMPILE_ADDRESS: Address =
    Address::new([
        0x99, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x00,
    ]);

/// BridgePrecompile 地址
pub const BRIDGE_PRECOMPILE_ADDRESS: Address =
    Address::new([
        0x99, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x01, 0x01,
    ]);

/// 检查地址是否为 Core 预编译地址
pub fn is_core_precompile(address: Address) -> bool {
    address == ORDER_PRECOMPILE_ADDRESS || address == BRIDGE_PRECOMPILE_ADDRESS
}
```

### 3.3 Gas 常量

```rust
/// Gas 硬编码常量
/// 位置：crates/morph-precompile-interfaces/src/gas.rs

/// 所有命令的初始 gas 限制（初期统一设为 0x1）
pub const PLACE_ORDER_GAS: u64 = 0x1;
pub const CANCEL_ORDER_GAS: u64 = 0x1;
pub const DEPOSIT_GAS: u64 = 0x1;
pub const WITHDRAW_GAS: u64 = 0x1;
```

### 3.4 CommandBatch

```rust
/// 命令批次（带执行上下文）
/// 位置：crates/morph-core-executor/src/lib.rs

#[derive(Debug, Clone)]
pub struct CommandBatch {
    /// 区块头
    pub block_header: UnifiedHeader,

    /// 命令列表（包含原始交易索引）
    pub commands: Vec<CommandWithContext>,
}

#[derive(Debug, Clone)]
pub struct CommandWithContext {
    /// 核心命令
    pub command: CoreCommand,

    /// 交易在区块中的索引
    pub tx_index: usize,

    /// 交易发送者
    pub sender: Address,

    /// 交易哈希
    pub tx_hash: B256,
}
```

### 3.5 MockCoreResult

```rust
/// Mock 版本的执行结果
/// 位置：crates/morph-core-executor/src/backend.rs

#[derive(Debug, Clone)]
pub struct MockCoreResult {
    /// 每个命令的执行结果
    pub results: Vec<CommandResult>,
}

#[derive(Debug, Clone)]
pub struct CommandResult {
    /// 是否成功
    pub success: bool,

    /// 错误信息（如果失败）
    pub error: Option<String>,

    /// 状态变更（Mock 数据）
    pub state_changes: Vec<StateChange>,
}

#[derive(Debug, Clone)]
pub struct StateChange {
    /// 变更类型描述
    pub change_type: String,

    /// 变更数据（Mock）
    pub data: Vec<u8>,
}
```

### 3.6 错误类型

```rust
/// Core Executor 错误类型
/// 位置：crates/morph-core-executor/src/error.rs

#[derive(Debug, thiserror::Error)]
pub enum CoreExecutorError {
    /// 区块类型错误
    #[error("Invalid block type: expected Core block (type=1), got {0}")]
    InvalidBlockType(u8),

    /// 解码错误
    #[error("Failed to decode command: {0}")]
    DecodeFailed(#[from] DecodeError),

    /// 签名验证失败
    #[error("Signature verification failed for tx {0}")]
    InvalidSignature(B256),

    /// 非预编译地址
    #[error("Transaction recipient is not a Core precompile: {0}")]
    NotCorePrecompile(Address),

    /// Value 不为 0
    #[error("Core transactions must have value=0, got {0}")]
    NonZeroValue(U256),

    /// 后端执行错误
    #[error("Backend execution failed: {0}")]
    BackendError(String),
}
```

---

## 4. 核心接口定义

### 4.1 CoreBackend Trait

```rust
/// Core 后端执行接口
/// 位置：crates/morph-core-executor/src/backend.rs

pub trait CoreBackend: Send + Sync {
    /// 执行命令批次
    fn execute_commands(
        &self,
        block_header: &UnifiedHeader,
        batch_commands: Vec<CoreCommand>,
    ) -> Result<MockCoreResult, CoreExecutorError>;
}
```

### 4.2 MockCoreBackend 实现

```rust
/// Mock 版本的 CoreBackend
/// 位置：crates/morph-core-executor/src/backend.rs

#[derive(Debug, Default)]
pub struct MockCoreBackend;

impl CoreBackend for MockCoreBackend {
    fn execute_commands(
        &self,
        _block_header: &UnifiedHeader,
        batch_commands: Vec<CoreCommand>,
    ) -> Result<MockCoreResult, CoreExecutorError> {
        // 所有命令返回成功
        let results = batch_commands
            .iter()
            .map(|cmd| CommandResult {
                success: true,
                error: None,
                state_changes: vec![StateChange {
                    change_type: format!("{:?}", cmd),
                    data: vec![0xde, 0xad, 0xbe, 0xef], // Mock 数据
                }],
            })
            .collect();

        Ok(MockCoreResult { results })
    }
}
```

### 4.3 CoreExecutor 结构

```rust
/// Core Executor 主实现
/// 位置：crates/morph-core-executor/src/executor.rs

pub struct CoreExecutor<B: CoreBackend> {
    /// Backend for executing commands
    backend: B,
}

impl<B: CoreBackend> CoreExecutor<B> {
    /// 创建新的 Core executor
    pub fn new(backend: B) -> Self {
        Self { backend }
    }

    /// 执行单个区块
    pub fn execute_block(
        &mut self,
        block: &RecoveredUnifiedBlock,
    ) -> Result<CoreExecutionOutput, CoreExecutorError> {
        // ... 实现细节
    }
}

/// 执行输出
#[derive(Debug, Clone)]
pub struct CoreExecutionOutput {
    /// 区块号
    pub block_number: BlockNumber,

    /// 区块哈希
    pub block_hash: B256,

    /// 交易回执
    pub receipts: Vec<Receipt>,

    /// 累计 gas 使用
    pub cumulative_gas_used: u64,
}
```

---

## 5. 执行流程详细步骤

### 5.1 主执行流程

```rust
impl<B: CoreBackend> CoreExecutor<B> {
    pub fn execute_block(
        &mut self,
        block: &RecoveredUnifiedBlock,
    ) -> Result<CoreExecutionOutput, CoreExecutorError> {
        // Step 1: 验证区块类型
        let header = block.header();
        if !header.is_core_block() {
            return Err(CoreExecutorError::InvalidBlockType(header.block_type));
        }

        // Step 2: 解析交易并解码命令
        let commands = self.decode_transactions(block)?;

        // Step 3: 执行命令批次
        let result = self.backend.execute_commands(header, commands.clone())?;

        // Step 4: 写入状态（Mock）
        self.state_writer.write_state(&result)?;

        // Step 5: 生成回执
        let receipts = self.receipt_generator.generate_receipts(&commands, &result)?;

        // Step 6: 计算累计 gas
        let cumulative_gas_used = receipts.iter().map(|r| r.gas_used).sum();

        Ok(CoreExecutionOutput {
            block_number: header.number(),
            block_hash: block.hash(),
            receipts,
            cumulative_gas_used,
        })
    }
}
```

### 5.2 交易解码流程

```rust
impl<B: CoreBackend> CoreExecutor<B> {
    fn decode_transactions(
        &self,
        block: &RecoveredUnifiedBlock,
    ) -> Result<Vec<CommandWithContext>, CoreExecutorError> {
        let mut commands = Vec::new();

        for (tx_index, tx) in block.transactions().enumerate() {
            // 检查是否为 Core 预编译调用
            let to = match tx.to() {
                Some(addr) if is_core_precompile(addr) => addr,
                Some(addr) => {
                    return Err(CoreExecutorError::NotCorePrecompile(addr));
                }
                None => continue, // 跳过合约创建交易
            };

            // 验证 value == 0
            if tx.value() != U256::ZERO {
                return Err(CoreExecutorError::NonZeroValue(tx.value()));
            }

            // 解码命令
            let command = CoreCommand::decode_from_tx(tx)?;

            commands.push(CommandWithContext {
                command,
                tx_index,
                sender: tx.signer(),
                tx_hash: tx.hash(),
            });
        }

        Ok(commands)
    }
}
```

### 5.3 Receipt 生成流程

```rust
impl ReceiptGenerator {
    pub fn generate_receipts(
        &self,
        commands: &[CommandWithContext],
        result: &MockCoreResult,
    ) -> Result<Vec<Receipt>, CoreExecutorError> {
        let mut receipts = Vec::new();
        let mut cumulative_gas_used = 0u64;

        for (cmd_ctx, cmd_result) in commands.iter().zip(result.results.iter()) {
            // 计算当前交易 gas
            let gas_used = cmd_ctx.command.gas_limit();
            cumulative_gas_used += gas_used;

            // 创建 receipt
            let receipt = Receipt {
                tx_type: tx_ctx.tx_type(), // 复用原始交易类型
                success: cmd_result.success,
                cumulative_gas_used,
                logs: vec![], // 暂无日志
                deposit_nonce: None,
                deposit_receipt_version: None,
            };

            receipts.push(receipt);
        }

        Ok(receipts)
    }
}
```

### 5.4 状态写入流程 (Mock)

```rust
impl CoreStateWriter {
    pub fn write_state(
        &mut self,
        result: &MockCoreResult,
    ) -> Result<(), CoreExecutorError> {
        // Mock 实现：打印日志，不实际写入数据库
        for (index, cmd_result) in result.results.iter().enumerate() {
            tracing::debug!(
                target: "morph::core::executor",
                index,
                success = cmd_result.success,
                changes = cmd_result.state_changes.len(),
                "Mock state write"
            );
        }

        Ok(())
    }
}
```

---

## 6. 错误处理策略

### 6.1 错误分类

**区块级错误（拒绝整个区块）：**
- `InvalidBlockType`: 区块类型不是 Core (type != 1)
- `InvalidSignature`: 交易签名验证失败
- `NotCorePrecompile`: 交易目标不是预编译地址

**交易级错误（生成失败 receipt）：**
- `DecodeFailed`: 命令解码失败
- `NonZeroValue`: value 字段不为 0
- `BackendError`: 后端执行失败

### 6.2 错误处理流程

```rust
impl<B: CoreBackend> CoreExecutor<B> {
    fn execute_block_with_error_handling(
        &mut self,
        block: &RecoveredUnifiedBlock,
    ) -> Result<CoreExecutionOutput, CoreExecutorError> {
        // 区块级验证
        if let Err(e) = self.validate_block(block) {
            tracing::error!(
                target: "morph::core::executor",
                error = %e,
                block_number = block.number(),
                "Block validation failed"
            );
            return Err(e);
        }

        // 交易级处理：单个交易失败不影响其他交易
        let mut commands = Vec::new();
        let mut failed_txs = Vec::new();

        for (tx_index, tx) in block.transactions().enumerate() {
            match self.decode_transaction(tx, tx_index) {
                Ok(cmd) => commands.push(cmd),
                Err(e) => {
                    tracing::warn!(
                        target: "morph::core::executor",
                        tx_hash = %tx.hash(),
                        error = %e,
                        "Transaction decode failed"
                    );
                    failed_txs.push((tx_index, e));
                }
            }
        }

        // 继续执行有效命令...
        self.execute_commands(block, commands, failed_txs)
    }
}
```

---

## 7. Mock 实现策略

### 7.1 Mock 范围

**需要 Mock 的组件：**
1. `CoreBackend` - 命令执行逻辑
2. `CoreStateWriter` - 状态持久化
3. 状态表结构 - 数据库 schema
4. 状态根计算 - Merkle Patricia Trie

**不需要 Mock 的组件：**
1. `PrecompileDecoder` - 真实实现
2. `ReceiptGenerator` - 真实实现
3. 区块解析和验证 - 真实实现
4. 签名验证 - 真实实现

### 7.2 MockCoreBackend 详细实现

```rust
/// Mock 版本支持可配置的行为
#[derive(Debug)]
pub struct MockCoreBackend {
    /// 控制成功率（0.0-1.0）
    pub success_rate: f64,

    /// 模拟延迟（毫秒）
    pub latency_ms: u64,
}

impl Default for MockCoreBackend {
    fn default() -> Self {
        Self {
            success_rate: 1.0, // 默认全部成功
            latency_ms: 0,
        }
    }
}

impl CoreBackend for MockCoreBackend {
    fn execute_commands(
        &self,
        block_header: &UnifiedHeader,
        batch_commands: Vec<CoreCommand>,
    ) -> Result<MockCoreResult, CoreExecutorError> {
        // 模拟延迟
        if self.latency_ms > 0 {
            std::thread::sleep(std::time::Duration::from_millis(self.latency_ms));
        }

        let results = batch_commands
            .iter()
            .enumerate()
            .map(|(index, cmd)| {
                // 根据成功率随机决定成功或失败
                let success = rand::random::<f64>() < self.success_rate;

                CommandResult {
                    success,
                    error: if success {
                        None
                    } else {
                        Some(format!("Mock failure for command {}", index))
                    },
                    state_changes: if success {
                        vec![StateChange {
                            change_type: format!("{:?}", cmd),
                            data: vec![0xde, 0xad, 0xbe, 0xef],
                        }]
                    } else {
                        vec![]
                    },
                }
            })
            .collect();

        tracing::debug!(
            target: "morph::core::backend",
            block_number = block_header.number(),
            command_count = batch_commands.len(),
            "Mock batch execution completed"
        );

        Ok(MockCoreResult { results })
    }
}
```

### 7.3 状态表 Mock 策略

```rust
// 暂时不创建真实的数据库表，使用内存 HashMap 模拟

use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct MockCoreState {
    /// 模拟 CoreAccounts 表
    accounts: HashMap<Address, MockAccount>,

    /// 模拟 Orders 表
    orders: HashMap<B256, MockOrder>,

    /// 模拟 Positions 表
    positions: HashMap<(Address, B256), MockPosition>,
}

#[derive(Debug, Clone)]
pub struct MockAccount {
    pub address: Address,
    pub balance: U256,
}

#[derive(Debug, Clone)]
pub struct MockOrder {
    pub order_id: B256,
    pub user: Address,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct MockPosition {
    pub user: Address,
    pub market: B256,
    pub size: i128,
}

impl CoreStateWriter {
    pub fn write_state(
        &mut self,
        result: &MockCoreResult,
    ) -> Result<(), CoreExecutorError> {
        for cmd_result in &result.results {
            if cmd_result.success {
                // Mock: 生成随机数据写入内存
                let account = MockAccount {
                    address: Address::random(),
                    balance: U256::from(1000),
                };
                self.mock_state.accounts.insert(account.address, account);
            }
        }

        Ok(())
    }
}
```

---

## 8. 测试策略

### 8.1 单元测试

**测试 CoreCommand 解码：**
```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_place_order_command() {
        // 构造 placeOrder 交易
        let order_data = Bytes::from(vec![1, 2, 3, 4]);
        let cmd = OrderCommand::PlaceOrder(order_data.clone());
        let calldata = cmd.abi_encode();

        let tx = TransactionSigned {
            to: Some(ORDER_PRECOMPILE_ADDRESS),
            value: U256::ZERO,
            input: calldata,
            // ... 其他字段
        };

        // 解码
        let decoded = CoreCommand::decode_from_tx(&tx).unwrap();

        // 验证
        assert!(matches!(decoded, CoreCommand::PlaceOrder(_)));
    }

    #[test]
    fn test_reject_non_zero_value() {
        let tx = TransactionSigned {
            to: Some(ORDER_PRECOMPILE_ADDRESS),
            value: U256::from(100), // 非零 value
            input: Bytes::default(),
            // ...
        };

        let result = CoreCommand::decode_from_tx(&tx);
        assert!(matches!(result, Err(DecodeError::NonZeroValue)));
    }

    #[test]
    fn test_gas_limits() {
        let cmd = CoreCommand::PlaceOrder(Bytes::default());
        assert_eq!(cmd.gas_limit(), PLACE_ORDER_GAS);

        let cmd = CoreCommand::Deposit(Bytes::default());
        assert_eq!(cmd.gas_limit(), DEPOSIT_GAS);
    }
}
```

### 8.2 集成测试

**测试完整执行流程：**
```rust
#[cfg(test)]
mod integration_tests {
    use super::*;

    #[test]
    fn test_execute_core_block() {
        // 1. 构造 Core 区块
        let block = create_test_core_block(vec![
            create_place_order_tx(),
            create_cancel_order_tx(),
        ]);

        // 2. 创建 executor
        let backend = MockCoreBackend::default();
        let mut executor = CoreExecutor::new(backend);

        // 3. 执行区块
        let output = executor.execute_block(&block).unwrap();

        // 4. 验证结果
        assert_eq!(output.receipts.len(), 2);
        assert!(output.receipts[0].success);
        assert!(output.receipts[1].success);
        assert_eq!(output.cumulative_gas_used, 0x2); // 两个交易各 0x1
    }

    #[test]
    fn test_reject_evm_block() {
        // 创建 EVM 区块 (block_type = 0)
        let block = create_test_evm_block();

        let backend = MockCoreBackend::default();
        let mut executor = CoreExecutor::new(backend);

        // 应该拒绝
        let result = executor.execute_block(&block);
        assert!(matches!(result, Err(CoreExecutorError::InvalidBlockType(0))));
    }

    #[test]
    fn test_mixed_precompile_calls() {
        let block = create_test_core_block(vec![
            create_place_order_tx(),
            create_deposit_tx(),
            create_cancel_order_tx(),
            create_withdraw_tx(),
        ]);

        let backend = MockCoreBackend::default();
        let mut executor = CoreExecutor::new(backend);

        let output = executor.execute_block(&block).unwrap();
        assert_eq!(output.receipts.len(), 4);
    }
}
```

### 8.3 性能测试

```rust
#[cfg(test)]
mod bench {
    use super::*;
    use criterion::{black_box, criterion_group, criterion_main, Criterion};

    fn bench_decode_command(c: &mut Criterion) {
        let tx = create_place_order_tx();

        c.bench_function("decode_core_command", |b| {
            b.iter(|| {
                black_box(CoreCommand::decode_from_tx(&tx).unwrap());
            });
        });
    }

    fn bench_execute_block(c: &mut Criterion) {
        let block = create_test_core_block_with_n_txs(1000);

        c.bench_function("execute_1000_tx_block", |b| {
            b.iter(|| {
                let backend = MockCoreBackend::default();
                let mut executor = CoreExecutor::new(backend);
                black_box(executor.execute_block(&block).unwrap());
            });
        });
    }

    criterion_group!(benches, bench_decode_command, bench_execute_block);
    criterion_main!(benches);
}
```

---

## 9. 未来扩展点

### 9.1 真实 CoreBackend 集成

当真实撮合引擎实现后，替换 `MockCoreBackend`：

```rust
pub struct RealCoreBackend {
    /// 连接到撮合引擎
    matching_engine: Arc<MatchingEngine>,

    /// 状态访问
    state_provider: Arc<dyn StateProvider>,
}

impl CoreBackend for RealCoreBackend {
    fn execute_commands(
        &self,
        block_header: &UnifiedHeader,
        batch_commands: Vec<CoreCommand>,
    ) -> Result<MockCoreResult, CoreExecutorError> {
        // 调用真实撮合引擎
        let results = self.matching_engine.execute_commands(
            block_header.number(),
            block_header.timestamp(),
            batch_commands,
        )?;

        // 转换为统一结果格式
        Ok(results)
    }
}
```

### 9.2 完整状态表实现

定义真实的数据库表：

```rust
// 在 crates/storage/db-api 中定义

use reth_db_api::table::{Table, Key, Value};

/// Core 账户表
pub struct CoreAccountsTable;

impl Table for CoreAccountsTable {
    const NAME: &'static str = "CoreAccounts";
    const DUPSORT: bool = false;

    type Key = Address;
    type Value = CoreAccount;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoreAccount {
    pub balance: U256,
    pub nonce: u64,
    // ... 其他字段
}
```

### 9.3 状态根计算

实现 Core 状态的 Merkle Patricia Trie：

```rust
impl CoreStateWriter {
    pub fn compute_state_root(&self) -> B256 {
        // 基于 Core 状态表计算 MPT 根
        let mut trie = MerklePatriciaTrie::new();

        for (address, account) in &self.state.accounts {
            trie.insert(address.as_slice(), rlp::encode(&account));
        }

        trie.root()
    }
}
```

### 9.4 Pipeline 集成

在 Reth 的 execution stage 中集成：

```rust
// 在 crates/stages/src/stages/execution.rs 中

impl<Provider> Stage<Provider> for ExecutionStage {
    fn execute(&mut self, provider: &Provider, input: StageInput) -> StageResult {
        for block_number in input.block_range() {
            let block = provider.block_by_number(block_number)?;

            // 根据区块类型路由
            match block.header().block_type() {
                BlockType::Evm => {
                    self.evm_executor.execute_block(&block)?;
                }
                BlockType::Core => {
                    self.core_executor.execute_block(&block)?;
                }
            }
        }

        Ok(())
    }
}
```

### 9.5 日志和事件

为 Core 命令添加事件日志：

```rust
/// Core 命令执行事件
#[derive(Debug, Clone)]
pub enum CoreEvent {
    OrderPlaced {
        order_id: B256,
        user: Address,
        market: B256,
        side: OrderSide,
        price: U256,
        amount: U256,
    },
    OrderCancelled {
        order_id: B256,
        user: Address,
    },
    // ... 其他事件
}

impl ReceiptGenerator {
    pub fn generate_receipts_with_logs(
        &self,
        commands: &[CommandWithContext],
        result: &CoreResult,
    ) -> Result<Vec<Receipt>, CoreExecutorError> {
        // 将 CoreEvent 转换为以太坊 Log
        let logs = result.events.iter().map(|event| {
            Log {
                address: ORDER_PRECOMPILE_ADDRESS,
                topics: vec![event.topic()],
                data: event.encode(),
            }
        }).collect();

        // 生成 receipt 时包含 logs
        // ...
    }
}
```

---

## 10. 实施检查清单

### Phase 1 - 基础组件
- [ ] 创建 `crates/morph-precompile-interfaces/src/address.rs`
- [ ] 创建 `crates/morph-precompile-interfaces/src/gas.rs`
- [ ] 创建 `crates/morph-precompile-interfaces/src/command.rs`
- [ ] 实现 `CoreCommand` 枚举和解码逻辑
- [ ] 编写 `CoreCommand` 单元测试
- [ ] 创建 `crates/morph-core-executor/` 新 crate
- [ ] 定义错误类型 `CoreExecutorError`

### Phase 2 - Mock 执行
- [ ] 实现 `CoreBackend` trait
- [ ] 实现 `MockCoreBackend`
- [ ] 实现 `PrecompileDecoder`
- [ ] 实现 `CommandBatchCollector`
- [ ] 实现 `CoreStateWriter` (Mock)
- [ ] 实现 `ReceiptGenerator`
- [ ] 实现 `CoreExecutor`

### Phase 3 - 集成测试
- [ ] 编写交易解码测试
- [ ] 编写区块执行集成测试
- [ ] 编写错误处理测试
- [ ] 编写性能基准测试
- [ ] 文档和示例代码

### Phase 4 - 优化和扩展
- [ ] 添加日志和 metrics
- [ ] 优化内存使用
- [ ] 支持并行执行（如果后端支持）
- [ ] 预留真实 CoreBackend 集成点

---

## 11. 参考资料

### 11.1 相关代码文件

- `crates/morph-primitives/src/lib.rs` - UnifiedBlock 定义
- `crates/morph-precompile-interfaces/src/order.rs` - OrderPrecompile ABI
- `crates/morph-precompile-interfaces/src/bridge.rs` - BridgePrecompile ABI
- `crates/evm/evm/src/execute.rs` - EVM Executor 参考实现
- `crates/storage/db-api/src/table.rs` - 数据库表定义参考

### 11.2 Reth 架构文档

- [Reth Execution Architecture](https://github.com/paradigmxyz/reth/blob/main/docs/design/execution.md)
- [Reth Database Design](https://github.com/paradigmxyz/reth/blob/main/docs/design/database.md)

---

**文档版本**: v1.0
**最后更新**: 2025-10-29
**作者**: Claude Code
**状态**: Draft - 待审阅
