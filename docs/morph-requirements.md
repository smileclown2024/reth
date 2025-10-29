# Morph 项目架构设计的简洁描述

> 这个文档的描述风格是尽量简洁

## 1. 项目定位

### 1.1 核心定位

Morph 是基于 Reth (Ethereum 执行层客户端) 扩展的新区块链项目，核心特色是**原生支持订单簿交易系统**，包括现货交易和永续合约交易。

### 1.2 双重业务支持

Morph 在协议层面同时支持两类交易业务：

#### 1.2.1 以太坊原生交易业务
- 完整保留以太坊的交易类型和执行模型
- 支持智能合约调用、EOA 转账等所有以太坊功能
- 完全向后兼容以太坊生态

#### 1.2.2 订单簿原生交易业务（新增）
- 现货交易 (Spot Trading)
- 永续合约交易 (Perpetual Futures)
- 撮合引擎在链上执行

### 1.3 共识机制

- 采用 **PBFT-based 共识机制**
- 存在**共识委员会** (Consensus Committee)
- 共识委员会职责：
  - 对共识消息进行签名
  - 参与系统治理
  - 负责跨链桥操作
  - 提交外部价格数据（喂价预言机）

目前还没实现共识机制，如果有需要用到，请先 mock。

### 1.5 设计原则

**以太坊协议是基础**
- Morph 基于以太坊协议构建
- 所有新增功能都是在以太坊协议之上的增量扩展
- 不破坏以太坊原有的功能和兼容性

---

## 2. 架构设计

### 2.1 双链架构与状态隔离

**双链架构：**
- **EVM chain**：处理以太坊原生交易
- **Core chain**：处理订单簿交易
- 两条链**完全独立**，各自维护独立的区块高度，状态不互相交互

**状态空间完全隔离：**
- **EVM 状态空间**：`PlainAccountState`, `PlainStorageState`
  - 存储以太坊账户、余额、合约存储等传统以太坊数据
- **Core 状态空间**：`CoreAccounts`, `Positions`, `Orders`, ...
  - 存储订单簿相关数据：订单、持仓、代币余额等

**区块结构：**
- **EVM chain**：标准以太坊区块（`Header`）
- **Core chain**：`UnifiedBlock` / `UnifiedHeader`（@crates/morph-primitives）
  - 扩展自标准区块，添加 `block_type` 字段（0=EVM, 1=Core）
  - 不同的 `block_type` 产生不同的区块哈希

### 2.2 预编译合约接口

用户通过预编译合约提交订单簿交易（**不引入新的交易类型**），将操作按 ABI 编码成预编译合约调用。

**OrderPrecompile** ABI： @crates/morph-precompile-interfaces/src/order.rs

**BridgePrecompile** ABI：@crates/morph-precompile-interfaces/src/bridge.rs

用户流程：构造命令 → ABI 编码 → 发送交易 → Core executor 解码 → 传递给后端系统执行

## 3. 执行层

执行层有两种 executor：
- **EVM executor**（`crates/evm`）：处理以太坊原生区块
- **Core executor**（新增）：处理订单簿交易

### 3.1 Core Executor 架构

**核心组件：**
- `PrecompileDecoder`：解码预编译合约调用
- `CommandBatchCollector`：收集并批量化命令
- `CoreBackend`：后端 Core 系统接口（目前需 mock）
- `CoreStateWriter`：Core 状态空间写入器
- `ReceiptGenerator`：生成交易回执

### 3.2 Core Executor 执行流程

**输入：** `UnifiedBlock` (block_type = 1)

**处理步骤：**
1. **解析交易**：识别预编译合约调用，解码得到统一的 `CoreCommand`
2. **批量收集**：收集所有命令 + 上下文（区块高度、哈希、时间戳、交易索引）
3. **后端执行**：调用 `CoreBackend::execute_commands(commands, context)`
4. **状态更新**：根据执行结果更新 Core 状态表（`CoreAccounts`, `Positions`, `Orders` 等）
5. **生成回执**：为每笔交易生成 receipt

**输出：**
- 更新后的 Core 状态
- 交易回执集合

### 3.3 关键设计要点

**统一命令接口：**
- 所有预编译合约调用解码为统一的 `CoreCommand` 枚举（完全扁平结构）
- `CoreCommand` 定义于 @crates/morph-precompile-interfaces/src/command.rs
- 包含所有订单操作和跨链操作的变体：`PlaceOrder`, `CancelOrder`, `Deposit`, `Withdraw` 等

**预编译合约地址：**
- `OrderPrecompile`: `0x9900000000000000000000000000000000000100`
- `BridgePrecompile`: `0x9900000000000000000000000000000000000101`
- 地址定义于 @crates/morph-precompile-interfaces/src/address.rs

**Core 交易约定：**
- `to` 字段：必须是预编译合约地址
- `value` 字段：总是 0（不支持 ETH 转账）
- `gas_limit/gas_used`：按命令类型硬编码（初期所有命令设为 `0x1`）
  - gas 常量定义于 @crates/morph-precompile-interfaces/src/gas.rs
- `from` 字段：需要验证签名，nonce 暂不验证

**CoreBackend 接口：**
```rust
fn execute_commands(
    block_header: &UnifiedHeader,
    batch_commands: Vec<CoreCommand>
) -> MockCoreResult
```

**状态管理：**
- Core 状态表：暂时 mock，预留 `CoreAccounts`, `Positions`, `Orders` 等表结构
- 状态根计算：暂时 mock（使用固定值或空根）
- Receipt 结构：完全复用以太坊 `Receipt` 结构

**状态隔离：**
- Core Executor **只访问** Core 状态表
- 不触碰 EVM 状态空间（`PlainAccountState`, `PlainStorageState`）

**错误处理：**
- 交易级错误：生成失败 receipt，不影响其他交易
- 区块级错误：拒绝整个区块

**Pipeline 集成：**
- 暂时不集成到 Pipeline，先实现独立的 Core Executor
- 未来集成方式：
```rust
match block.block_type() {
    0 => evm_executor.execute(block),
    1 => core_executor.execute(block),
}
```

### 3.4 初期实现策略

**Phase 1 - 基础组件：**
1. 定义 `CoreCommand` 扁平枚举（合并 OrderCommand 和 BridgeCommand）
2. 定义预编译合约地址常量
3. 定义 gas 硬编码常量
4. 实现 `PrecompileDecoder`（识别预编译地址并解码 calldata）

**Phase 2 - Mock 执行：**
5. 实现 Mock 版 `CoreBackend`（简单返回成功）
6. 实现 `CoreStateWriter`（写入虚拟数据）
7. 实现 `ReceiptGenerator`（生成以太坊标准 receipt）

**Phase 3 - 集成测试：**
8. 编写单元测试：命令解码、签名验证
9. 编写集成测试：提交 Core 区块 → 执行 → 验证 receipt
