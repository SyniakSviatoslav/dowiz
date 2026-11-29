//! A DEVICE'S SIGNED JOURNAL: what a staff device may write while the network is down, as einfile
//! record bodies (`codec`), and the `(resource, action)` pair each needs from the device's role
//! (`pair_of`), in the numbers `dowiz_core::ports::agent::scope` pins and einfile-sync's GRANT reads.
//!
//! THE DECLARED v1 TABLE (operator Q5). A kind not in it is refused by name at the codec, never
//! read as something else:
//!
//! | kind              | body | pair                                  | red line |
//! |-------------------|------|---------------------------------------|----------|
//! | seen (kitchen)    | 0x01 | (Order 0x06, Append 0x03)             | no       |
//! | status tap        | 0x02 | (Order 0x06, Append 0x03)             | no       |
//! | cash paid         | 0x03 | (Ledger 0x02, SettlementRecorded 0x13) | money   |
//! | receipt cancel    | 0x10 | none: online only                     | -        |
//! | price change      | 0x11 | none: online only                     | -        |
//!
//! Stock movements are not journal kinds: they stay on the unsigned glue rail
//! (`/api/staff/stock/glue`). A status tap reaches only `codec::OFFLINE_NEXT`; reject and cancel
//! stay online because they can owe a guest money back. A cancel verb with its own pinned bytes is
//! a later change, once roles are written by the hub.
pub mod codec;
pub mod conflict;
pub mod fold;
#[cfg(test)]
mod fold_tests;
#[cfg(test)]
mod tests;

use dowiz_core::ports::agent::scope::{Action, Resource};

use codec::Entry;

/// The pair a device's role must hold for `e` to be adopted (the gate is the adopter's).
pub fn pair_of(e: &Entry) -> (u8, u8) {
    let (r, a) = match e {
        Entry::Seen { .. } | Entry::Advance { .. } => (Resource::Order, Action::Append),
        Entry::Paid { .. } => (Resource::Ledger, Action::SettlementRecorded),
    };
    (r.discriminant(), a.discriminant())
}
