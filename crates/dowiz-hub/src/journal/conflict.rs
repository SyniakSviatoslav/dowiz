//! What the fold holds for a person instead of adopting: each conflict names the record it holds,
//! so `sent == merged + held` counts records, and the list is sorted by record id, then name, so
//! every arrival order gives the same list.
use dowiz_core::money::{Currency, Money};
use dowiz_core::order_machine::OrderStatus;

/// One held record and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conflict {
    /// The order is not this venue's, or not open on the hub.
    UnknownOrder { record: [u8; 32], order: String },
    /// The order machine refuses `from -> next`; `words` are its own (`TransitionError::message`).
    Edge {
        record: [u8; 32],
        order: String,
        from: OrderStatus,
        next: OrderStatus,
        words: String,
    },
    /// Two devices moved one order to ends neither of which reaches the other.
    Fork {
        record: [u8; 32],
        order: String,
        next: OrderStatus,
    },
    /// One payment key with two amounts or two orders: none of its records is a payment.
    KeyReused {
        record: [u8; 32],
        order: String,
        key: [u8; 16],
    },
    /// A payment in a currency other than the order's.
    Currency {
        record: [u8; 32],
        order: String,
        want: Currency,
        got: Currency,
    },
    /// The order's distinct payments pass its total: every one of them waits for a person.
    OverPaid {
        record: [u8; 32],
        order: String,
        total: Money,
        sum: Money,
    },
}

impl Conflict {
    /// The record this conflict holds.
    pub fn record(&self) -> [u8; 32] {
        match self {
            Conflict::UnknownOrder { record, .. }
            | Conflict::Edge { record, .. }
            | Conflict::Fork { record, .. }
            | Conflict::KeyReused { record, .. }
            | Conflict::Currency { record, .. }
            | Conflict::OverPaid { record, .. } => *record,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Conflict::UnknownOrder { .. } => "unknown-order",
            Conflict::Edge { .. } => "edge",
            Conflict::Fork { .. } => "fork",
            Conflict::KeyReused { .. } => "key-reused",
            Conflict::Currency { .. } => "currency",
            Conflict::OverPaid { .. } => "over-paid",
        }
    }
}
