//! Morph primitive types and traits.

use alloy_consensus::{BlockBody, Header};
use alloy_primitives::{Address, BlockNumber, Bloom, Bytes, Sealable, B256, U256};
use alloy_rlp::{Decodable, Encodable};
use reth_primitives::TransactionSigned;
use reth_primitives_traits::{block::SealedBlock, InMemorySize};
use serde::{Deserialize, Serialize};

/// Block type discriminator for Morph unified blocks
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum BlockType {
    /// Standard EVM block (executes EVM transactions)
    Evm = 0,
    /// Core block (executes order book operations)
    Core = 1,
}

impl From<u8> for BlockType {
    fn from(value: u8) -> Self {
        match value {
            1 => BlockType::Core,
            _ => BlockType::Evm,
        }
    }
}

impl From<BlockType> for u8 {
    fn from(value: BlockType) -> Self {
        value as u8
    }
}

/// Unified header that wraps standard Ethereum header with additional block type field.
///
/// This allows Morph to distinguish between EVM blocks (standard Ethereum transactions)
/// and Core blocks (order book operations) at the header level.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UnifiedHeader {
    /// The underlying Ethereum header
    pub inner: Header,
    /// Block type discriminator (0 = EVM, 1 = Core)
    pub block_type: u8,
}

impl UnifiedHeader {
    /// Creates a new unified header with the given inner header and block type.
    pub fn new(inner: Header, block_type: u8) -> Self {
        Self { inner, block_type }
    }

    /// Creates a new EVM block header.
    pub fn new_evm(inner: Header) -> Self {
        Self::new(inner, BlockType::Evm.into())
    }

    /// Creates a new Core block header.
    pub fn new_core(inner: Header) -> Self {
        Self::new(inner, BlockType::Core.into())
    }

    /// Returns the block type.
    pub fn block_type(&self) -> BlockType {
        self.block_type.into()
    }

    /// Returns true if this is an EVM block.
    pub fn is_evm_block(&self) -> bool {
        matches!(self.block_type(), BlockType::Evm)
    }

    /// Returns true if this is a Core block.
    pub fn is_core_block(&self) -> bool {
        matches!(self.block_type(), BlockType::Core)
    }
}

impl Default for UnifiedHeader {
    fn default() -> Self {
        Self::new_evm(Header::default())
    }
}

// Implement AsRef<Self> for UnifiedHeader
impl AsRef<UnifiedHeader> for UnifiedHeader {
    fn as_ref(&self) -> &UnifiedHeader {
        self
    }
}

// Implement alloy_consensus::BlockHeader trait by delegating to inner
impl alloy_consensus::BlockHeader for UnifiedHeader {
    fn parent_hash(&self) -> B256 {
        self.inner.parent_hash()
    }

    fn ommers_hash(&self) -> B256 {
        self.inner.ommers_hash()
    }

    fn beneficiary(&self) -> Address {
        self.inner.beneficiary()
    }

    fn state_root(&self) -> B256 {
        self.inner.state_root()
    }

    fn transactions_root(&self) -> B256 {
        self.inner.transactions_root()
    }

    fn receipts_root(&self) -> B256 {
        self.inner.receipts_root()
    }

    fn withdrawals_root(&self) -> Option<B256> {
        self.inner.withdrawals_root()
    }

    fn logs_bloom(&self) -> Bloom {
        self.inner.logs_bloom()
    }

    fn difficulty(&self) -> U256 {
        self.inner.difficulty()
    }

    fn number(&self) -> BlockNumber {
        self.inner.number()
    }

    fn gas_limit(&self) -> u64 {
        self.inner.gas_limit()
    }

    fn gas_used(&self) -> u64 {
        self.inner.gas_used()
    }

    fn timestamp(&self) -> u64 {
        self.inner.timestamp()
    }

    fn mix_hash(&self) -> Option<B256> {
        self.inner.mix_hash()
    }

    fn nonce(&self) -> Option<alloy_primitives::FixedBytes<8>> {
        self.inner.nonce()
    }

    fn base_fee_per_gas(&self) -> Option<u64> {
        self.inner.base_fee_per_gas()
    }

    fn blob_gas_used(&self) -> Option<u64> {
        self.inner.blob_gas_used()
    }

    fn excess_blob_gas(&self) -> Option<u64> {
        self.inner.excess_blob_gas()
    }

    fn parent_beacon_block_root(&self) -> Option<B256> {
        self.inner.parent_beacon_block_root()
    }

    fn requests_hash(&self) -> Option<B256> {
        self.inner.requests_hash()
    }

    fn extra_data(&self) -> &Bytes {
        self.inner.extra_data()
    }
}

// Implement Sealable for UnifiedHeader
impl Sealable for UnifiedHeader {
    fn hash_slow(&self) -> B256 {
        // Hash includes both the inner header and block_type
        use alloy_rlp::Encodable;
        let mut buf = Vec::new();
        self.encode(&mut buf);
        alloy_primitives::keccak256(&buf)
    }
}

// Implement RLP encoding/decoding
impl Encodable for UnifiedHeader {
    fn encode(&self, out: &mut dyn alloy_rlp::BufMut) {
        // Encode as RLP list: [inner_header, block_type]
        alloy_rlp::Header { list: true, payload_length: self.length_inner() }.encode(out);
        self.inner.encode(out);
        self.block_type.encode(out);
    }

    fn length(&self) -> usize {
        let payload_length = self.length_inner();
        payload_length + alloy_rlp::length_of_length(payload_length)
    }
}

impl UnifiedHeader {
    fn length_inner(&self) -> usize {
        self.inner.length() + self.block_type.length()
    }
}

impl Decodable for UnifiedHeader {
    fn decode(buf: &mut &[u8]) -> alloy_rlp::Result<Self> {
        let header = alloy_rlp::Header::decode(buf)?;
        if !header.list {
            return Err(alloy_rlp::Error::UnexpectedString);
        }

        let inner = Header::decode(buf)?;
        let block_type = u8::decode(buf)?;

        Ok(Self { inner, block_type })
    }
}

// Implement InMemorySize
impl InMemorySize for UnifiedHeader {
    fn size(&self) -> usize {
        self.inner.size() + core::mem::size_of::<u8>()
    }
}

// Implement reth BlockHeader trait
impl reth_primitives_traits::BlockHeader for UnifiedHeader {}

/// Type alias for unified block with transaction type parameter
pub type UnifiedBlock<T = TransactionSigned> = alloy_consensus::Block<T, UnifiedHeader>;

/// Type alias for unified block body
pub type UnifiedBlockBody<T = TransactionSigned> = BlockBody<T, UnifiedHeader>;

/// Type alias for sealed unified block
pub type SealedUnifiedBlock = SealedBlock<UnifiedBlock>;

/// Type alias for recovered unified block (with recovered senders)
pub type RecoveredUnifiedBlock = reth_primitives_traits::block::RecoveredBlock<UnifiedBlock>;

/// Morph node primitives
///
/// This struct defines the primitive types used throughout the Morph execution layer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct MorphPrimitives;

impl reth_primitives_traits::NodePrimitives for MorphPrimitives {
    type Block = UnifiedBlock;
    type BlockHeader = UnifiedHeader;
    type BlockBody = UnifiedBlockBody;
    type SignedTx = TransactionSigned;
    type Receipt = reth_primitives::Receipt;
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloy_consensus::BlockHeader;

    #[test]
    fn test_block_type_conversion() {
        assert_eq!(BlockType::from(0), BlockType::Evm);
        assert_eq!(BlockType::from(1), BlockType::Core);
        assert_eq!(u8::from(BlockType::Evm), 0);
        assert_eq!(u8::from(BlockType::Core), 1);
    }

    #[test]
    fn test_unified_header_creation() {
        let inner = Header::default();
        let header = UnifiedHeader::new_evm(inner.clone());
        assert_eq!(header.block_type, 0);
        assert!(header.is_evm_block());
        assert!(!header.is_core_block());

        let header = UnifiedHeader::new_core(inner);
        assert_eq!(header.block_type, 1);
        assert!(!header.is_evm_block());
        assert!(header.is_core_block());
    }

    #[test]
    fn test_unified_header_delegation() {
        let mut inner = Header::default();
        inner.number = 12345;
        inner.timestamp = 1234567890;
        inner.gas_limit = 30_000_000;

        let header = UnifiedHeader::new_evm(inner);
        assert_eq!(header.number(), 12345);
        assert_eq!(header.timestamp(), 1234567890);
        assert_eq!(header.gas_limit(), 30_000_000);
    }

    #[test]
    fn test_unified_header_rlp_roundtrip() {
        let mut inner = Header::default();
        inner.number = 42;
        inner.gas_limit = 10_000_000;
        let header = UnifiedHeader::new_core(inner);

        let mut encoded = Vec::new();
        header.encode(&mut encoded);

        let decoded = UnifiedHeader::decode(&mut encoded.as_slice()).unwrap();
        assert_eq!(header, decoded);
        assert_eq!(decoded.number(), 42);
        assert_eq!(decoded.block_type, 1);
    }

    #[test]
    fn test_unified_header_hashing() {
        let inner = Header::default();
        let header1 = UnifiedHeader::new_evm(inner.clone());
        let header2 = UnifiedHeader::new_core(inner);

        // Different block types should produce different hashes
        assert_ne!(header1.hash_slow(), header2.hash_slow());
    }
}
