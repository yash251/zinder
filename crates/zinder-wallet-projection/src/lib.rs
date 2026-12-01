//! Wallet projection contracts independent of storage engines.
//!
//! This crate owns the exact durable keys and values needed by wallet-facing
//! reads. It does not depend on canonical-store readers or the materialized-view
//! plane.

#[cfg(not(any(target_pointer_width = "32", target_pointer_width = "64")))]
compile_error!("Zinder supports only 32-bit and 64-bit pointer-width targets.");

mod contract_error;
mod control;
mod digest;
mod rows;

pub use contract_error::WalletProjectionContractError;
pub use control::{
    WalletCanonicalSourceIdentity, WalletProjectionBuildAnchor, WalletProjectionBuildLease,
    WalletProjectionBuildLeaseRequest, WalletProjectionBuildOwner, WalletProjectionBuildPlan,
    WalletProjectionBuildState, WalletProjectionBuildTarget, WalletProjectionDigest,
    WalletProjectionEventCursor, WalletProjectionFamilyRowCounts, WalletProjectionReadyEvidence,
    WalletProjectionRetainedEventAnchor, WalletProjectionSourcePosition, WalletStoreControlRecord,
    WalletUtxoSetSummary,
};
pub use digest::{
    WALLET_PROJECTION_ACCUMULATOR_LEN, WALLET_PROJECTION_ACCUMULATOR_VERSION,
    WalletProjectionAccumulator, WalletProjectionDigestBuilder, WalletProjectionRowFamily,
};
pub use rows::{
    StoredWalletSpentOutput, StoredWalletUnspentOutput, WalletAddressBalance,
    WalletAddressTransaction, WalletAddressTransactionHistoryPage, WalletAddressTransactionKey,
    WalletAddressUnspentOutputKey, WalletAddressUnspentOutputsPage, WalletBlockHash,
    WalletOutpointKey, WalletReorgUndo, WalletSpentOutput, WalletStoredTransactionPosition,
    WalletTransactionPosition, WalletUnspentOutput,
};

/// Physical wallet schema version under the clean `wallet` identity.
///
/// Version 3 tags the build state, build target, and lease anchor. Only the
/// BUILDING (1) and READY (2) states and the canonical-source (1) target and
/// anchor are admitted; any other tag, including the retired FENCED state (3)
/// and settled-fence target and anchor (2), fails closed.
pub const WALLET_PROJECTION_SCHEMA_VERSION: u16 = 3;

/// Wallet projection row-value encoding version with source-bound reorg undo and
/// compact height-deduplicated rows.
pub const WALLET_PROJECTION_VALUE_ENCODING_VERSION: u16 = 2;

/// Version of the durable projection-build lease embedded in store control.
///
/// Version 2 tags the pinned anchor; only the canonical-source tag is admitted.
pub const WALLET_PROJECTION_BUILD_LEASE_VERSION: u16 = 2;

/// Canonical store schema admitted by this projection schema.
pub const REQUIRED_CANONICAL_STORE_SCHEMA_VERSION: u16 = 2;

/// Canonical replay format admitted by this projection schema.
pub const REQUIRED_CANONICAL_REPLAY_FORMAT_VERSION: u32 = 1;

/// Canonical block-facts digest admitted by this projection schema.
pub const REQUIRED_CANONICAL_FACTS_DIGEST_VERSION: u16 = 1;

/// Canonical sequence digest admitted by this projection schema.
pub const REQUIRED_CANONICAL_SEQUENCE_DIGEST_VERSION: u16 = 1;

/// Fixed key of the singleton wallet control record.
pub const WALLET_STORE_CONTROL_KEY: &[u8] = b"store_control";

/// Persisted identity admitted as a wallet projection store.
pub const WALLET_PROJECTION_STORE_IDENTITY: &[u8] = b"wallet";
