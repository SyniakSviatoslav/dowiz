//! One tenant's hub: the order log, over an einfile, as PURE logic.
//!
//! Bytes in, bytes out. No filesystem, no network, no clock, no randomness — the
//! caller supplies the store image, the time and the ids, and gets a new image
//! back. That is what makes this testable natively today while the Worker shell
//! around it (a Durable Object for single-writer serialisation, object storage
//! for the image) is still unbuilt: the part that holds the data is proven
//! before the part that moves it exists.
//!
//! WHY AN EVENT LOG AND NOT A TABLE. An order's state is a FOLD over what
//! happened to it, not a mutable row — the kernel's own decide/fold law. The
//! einfile event log appends ONE object per event and relinks the root, which is
//! O(1); the KV layout would rewrite the world on every put. The log is the
//! truth and any projection is rebuilt from it.
//!
//! HONEST COST. Reading one order walks the chain, which is O(n) in the log.
//! At one restaurant's volume — a few hundred orders a day — that is nothing,
//! and the walk happens in memory over an image already loaded. It is stated
//! here rather than discovered later: at platform volume this wants an index,
//! and the index would be a projection rebuilt from the log, never a second
//! source of truth.

#![forbid(unsafe_code)]

pub mod block;
pub mod caps;
pub mod catalog;
pub mod consent;
pub mod crypto;
pub mod hours;
pub mod import;
pub mod media;
pub mod minijson;
pub mod modifiers;
pub mod palette;
pub mod activation;
pub mod allergens;
pub mod brand;
pub mod features;
pub mod graph;
pub mod post;
pub mod promo;
pub mod redact;
pub mod roster;
pub mod room;
pub mod settings;
pub mod stock;
pub mod prep;
/// The kitchen's forecast: median, TSB, MASE (W-PREP, P6).
pub mod forecast;
pub mod voice;
pub mod zone;
pub mod logimage;
/// Is last night's off-site copy a venue? (W-PITR restore drill)
pub mod drill;
/// Images at rest in a backup bundle, compressed (W-SPACE): the envelope and its LZ4 codec.
pub mod pack;
pub mod table;
pub mod tables;
pub mod tz;
pub mod token;
pub mod forget;
pub mod lang;
/// W-SENSE 2026-10-04: a dish's taste, texture and aroma -- the vocabulary and its ranges.
pub mod sense;
/// W-TASTE 2026-10-05: the integer ranking arithmetic the phone and the hub share.
pub mod rank;
/// W-SNN 2026-10-06: a sheaf neural network ranker, integer inference, shipped in shadow.
pub mod snn;
/// W-S0 2026-10-08: sheaf S0 -- the gluing check for hub ∩ kitchen over the stock log.
pub mod glue;
/// A device's signed journal: the record bodies it may write offline and the role each needs.
pub mod journal;
/// W-MG-M1B 2026-10-30: the DOC seal in the hub -- the three seams of `einstore::evlog::doc`
/// filled with this crate's ids and ML-DSA-65, a sealed hub image, and the level-1 anchors.
pub mod doc_seal;
// DG10: crypto-shredding for new logs; off by default (see Cargo.toml `shred`).
#[cfg(feature = "shred")]
pub mod shred;
#[cfg(test)] mod store_tests; // W-AUDIT S1/S2: named corrupted cells in the store beneath the hub

// The order log itself, split by what each part is about. Private modules:
// every public name is re-exported below at the path it always had.
mod chain;
mod error;
mod event;
mod log;
mod read;
mod rotate;
mod usage;
#[cfg(test)]
mod tests;

pub use chain::{ChainCheck, IdScheme};
pub use error::HubError;
pub use event::{Event, EventKind, Quarantined};
pub use usage::Usage;
/// What a log load proved, for the next load of the same bytes (W-HUBCRC, `Hub::load_since`).
pub use einstore::verify::ChainMark as LogMark;
pub(crate) use chain::{body_of, chain_id, chain_is_whole, hex32};
pub(crate) use error::e_is_full;
pub(crate) use event::{decode, decode_or_reason};
pub(crate) use usage::{ceiling_cells, usage_of, usage_of_kind};
/// The pre-W-ES-P3 load path (`Kv::load_checked` + the error mapping), kept with its tests as the
/// oracle `KvImage::load`'s mapping must agree with; no production caller since W-ES-P3.
#[cfg(test)]
mod kvload;
/// W-ES-P3: a KV image held through the einfile library API (`Db` + a pending `Batch`).
mod kvimage;
mod quarantine;
pub(crate) use quarantine::{chain_is_whole_seen, Seen};

use einstore::Store;

/// Default image size for a fresh hub. 4 MiB holds a few thousand orders at the
/// measured 47 cells per append, and the image is only as large as it is written.
pub const DEFAULT_IMAGE_BYTES: usize = 4 * 1024 * 1024;

/// THE REFUSAL POINT of every compacted image and table: 10 MiB (operator,
/// 2026-09-25). A CEILING, not an allocation: those images start at 16 KiB,
/// double only when an entry does not fit, and persist only what is live, so a
/// high ceiling costs nothing until it is used. The append logs (`Hub`,
/// `StockLog`, `LogImage`) have no ceiling at all -- they grow by doubling --
/// and their `DEFAULT_*_BYTES` are birth sizes, deliberately NOT tied to this.
pub const CEILING_BYTES: usize = 10 * 1024 * 1024;

/// One hub's store image, in memory.
pub struct Hub {
    store: Store,
    /// The load-time crc scan, carried (`quarantine::Seen`); `None` after a rebuild.
    seen: Option<Seen>,
    /// The nonce source (`Hub::set_entropy`, M0); derived nonces, flagged, without one.
    entropy: chain::Entropy,
}
