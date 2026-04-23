// SPDX-License-Identifier: MIT OR Apache-2.0

//! A Utreexo-based Bitcoin transaction mempool.
//!
//! This crate provides a transaction mempool implementation specifically designed for
//! [Utreexo](https://eprint.iacr.org/2019/611.pdf) nodes. Unlike traditional Bitcoin nodes
//! that maintain a complete UTXO set, Utreexo nodes use a compact cryptographic accumulator
//! to verify transaction validity, significantly reducing storage requirements.
//!
//! # Overview
//!
//! The mempool serves as a holding area for unconfirmed transactions, performing several
//! critical functions:
//!
//! - **Transaction validation**: Verifies Utreexo inclusion proofs for transaction inputs
//! - **Proof management**: Maintains a local accumulator to generate proofs for relay and mining
//! - **Block template construction**: Assembles candidate blocks for miners
//! - **Transaction relay**: Tracks which transactions to broadcast to peers

// cargo docs customization
#![cfg_attr(docsrs, feature(doc_cfg))]
#![doc(html_logo_url = "https://avatars.githubusercontent.com/u/249173822")]
#![doc(
    html_favicon_url = "https://raw.githubusercontent.com/getfloresta/floresta-media/master/logo_png/Icon-Green(main).png"
)]

pub mod mempool;

pub use mempool::Mempool;

use core::error::Error;
use core::fmt;
use core::fmt::Display;
use core::fmt::Formatter;
use floresta_chain::BlockchainError;

/// All errors that can be returned by [`Mempool::accept_to_mempool`].
#[derive(Debug)]
pub enum MempoolError {
    /// The mempool has no space left for this transaction.
    MemoryUsageTooHigh,

    /// Another transaction in the mempool already spends one of the same inputs.
    ConflictingTransaction,

    /// The transaction spends the same input more than once within itself.
    DuplicatedInputs,

    /// The transaction failed context-free consensus validation.
    Consensus(BlockchainError),

    /// The transaction is already present in the mempool.
    ///
    /// Previously `accept_to_mempool` returned `Ok(())` silently for duplicates.
    /// This makes that case explicit so callers can distinguish "accepted"
    /// and "already known".
    AlreadyKnown,

    /// The implied fee rate is below the configured minimum relay fee.
    FeeTooLow,

    /// The transaction weight exceeds the per-transaction ceiling.
    ExceedsMaxWeight,

    /// The transaction contains a non-standard output script.
    NonStandard,

    /// A scriptSig in one of the inputs exceeds the 1 650-byte standardness limit.
    ExceedsScriptSigSize,
}

impl PartialEq for MempoolError {
    fn eq(&self, other: &Self) -> bool {
        core::mem::discriminant(self) == core::mem::discriminant(other)
    }
}

impl Eq for MempoolError {}

impl Display for MempoolError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            MempoolError::MemoryUsageTooHigh => {
                write!(f, "mempool is full, cannot accept transaction")
            }
            MempoolError::ConflictingTransaction => {
                write!(f, "a mempool transaction already spends the same input")
            }
            MempoolError::DuplicatedInputs => {
                write!(f, "transaction spends the same input more than once")
            }
            MempoolError::Consensus(e) => {
                write!(f, "transaction failed consensus validation: {e}")
            }
            MempoolError::AlreadyKnown => {
                write!(f, "transaction is already in the mempool")
            }
            MempoolError::FeeTooLow => {
                write!(f, "fee rate is below the minimum relay threshold")
            }
            MempoolError::ExceedsMaxWeight => {
                write!(f, "transaction weight exceeds the per-transaction limit")
            }
            MempoolError::NonStandard => {
                write!(f, "transaction contains a non-standard output script")
            }
            MempoolError::ExceedsScriptSigSize => {
                write!(f, "a scriptSig exceeds the 1650-byte standardness limit")
            }
        }
    }
}

impl Error for MempoolError {}