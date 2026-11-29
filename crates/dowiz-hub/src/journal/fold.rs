//! THE FOLD OF A UNION OF JOURNALS (v1 kinds: seen, status taps, cash paid), against the hub's
//! orders as they stand. No arrival order enters it: records are taken by id, each rule is a
//! predicate over a set, and the held list is sorted, so any order of the same records gives the
//! same `Fold`. Every record is merged or held, once: `sent == merged + held`.
//!
//! - seen: a set; again is nothing.
//! - status: the order machine decides each edge (`assert_transition`); a refused edge is held with
//!   its words. Of the edges that land ahead of the hub's status, the furthest stands when every
//!   other one reaches it in the machine's DAG; a tap behind the hub, or a repeat, is nothing; two
//!   ends neither reaches (picked up and in delivery) are both held.
//! - paid: one payment per payment key, however often it arrives; a key seen with two amounts or
//!   two orders holds all its records; a currency other than the order's is held; payments whose
//!   sum passes the order's total are all held for a person, never part-applied.
use std::collections::{BTreeMap, BTreeSet};

use dowiz_core::money::Money;
use dowiz_core::order_machine::{assert_transition, reachable, OrderStatus};

use super::codec::Entry;
use super::conflict::Conflict;

/// A record of a device's journal: its einfile id (a digest) and its decoded body.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rec {
    pub id: [u8; 32],
    pub entry: Entry,
}

/// The hub's order as it stands when the union is folded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub status: OrderStatus,
    pub total: Money,
}

/// What the union says, and what it holds.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Fold {
    pub seen: BTreeSet<String>,
    /// Orders the union moves forward, to the status that stands.
    pub reached: BTreeMap<String, OrderStatus>,
    /// Orders the union pays, the sum of their distinct payments.
    pub paid: BTreeMap<String, Money>,
    pub merged: usize,
    pub held: Vec<Conflict>,
}

impl Fold {
    /// Nothing sent is lost: every record was merged or held.
    pub fn law(&self, sent: usize) -> bool {
        sent == self.merged + self.held.len()
    }
}

type Id = [u8; 32];
type Payment<'a> = (Id, &'a str, Money);

/// Fold `recs` against `orders`.
pub fn fold(recs: &[Rec], orders: &BTreeMap<String, View>) -> Fold {
    let mut f = Fold::default();
    let mut by_id: BTreeMap<Id, &Entry> = BTreeMap::new();
    for r in recs {
        // The same record twice is nothing: ids are digests, so it is the same body.
        match by_id.entry(r.id) {
            std::collections::btree_map::Entry::Occupied(_) => f.merged += 1,
            std::collections::btree_map::Entry::Vacant(v) => {
                v.insert(&r.entry);
            }
        }
    }
    let mut taps: BTreeMap<&str, Vec<(Id, OrderStatus)>> = BTreeMap::new();
    let mut keys: BTreeMap<[u8; 16], Vec<Payment>> = BTreeMap::new();
    for (id, e) in by_id {
        let order = order_of(e);
        let Some(view) = orders.get(order) else {
            let order = order.to_string();
            f.held.push(Conflict::UnknownOrder { record: id, order });
            continue;
        };
        match e {
            Entry::Seen { .. } => {
                f.seen.insert(order.to_string());
                f.merged += 1;
            }
            Entry::Advance { from, next, .. } => match assert_transition(*from, *next) {
                Ok(()) => taps.entry(order).or_default().push((id, *next)),
                Err(t) => f.held.push(Conflict::Edge {
                    record: id,
                    order: order.to_string(),
                    from: *from,
                    next: *next,
                    words: t.message(),
                }),
            },
            Entry::Paid { amount, .. } if amount.currency != view.total.currency => {
                f.held.push(Conflict::Currency {
                    record: id,
                    order: order.to_string(),
                    want: view.total.currency,
                    got: amount.currency,
                });
            }
            Entry::Paid { amount, key, .. } => {
                keys.entry(*key).or_default().push((id, order, *amount))
            }
        }
    }
    for (order, list) in taps {
        status(&mut f, order, orders[order].status, &list);
    }
    payments(&mut f, keys, orders);
    f.held
        .sort_by(|a, b| (a.record(), a.as_str()).cmp(&(b.record(), b.as_str())));
    f
}

fn order_of(e: &Entry) -> &str {
    match e {
        Entry::Seen { order } | Entry::Advance { order, .. } | Entry::Paid { order, .. } => order,
    }
}

/// `b` is reachable from `a` in the machine's DAG (each state's reach includes itself).
fn reaches(a: OrderStatus, b: OrderStatus) -> bool {
    reachable(b) & !reachable(a) == 0
}

fn status(f: &mut Fold, order: &str, now: OrderStatus, list: &[(Id, OrderStatus)]) {
    let ahead: Vec<&(Id, OrderStatus)> = list
        .iter()
        .filter(|(_, n)| *n != now && reaches(now, *n))
        .collect();
    f.merged += list.len() - ahead.len();
    if ahead.is_empty() {
        return;
    }
    let end = ahead
        .iter()
        .map(|(_, n)| *n)
        .find(|c| ahead.iter().all(|(_, o)| reaches(*o, *c)));
    match end {
        Some(c) => {
            f.reached.insert(order.to_string(), c);
            f.merged += ahead.len();
        }
        None => {
            for (id, n) in ahead {
                let (record, order, next) = (*id, order.to_string(), *n);
                f.held.push(Conflict::Fork {
                    record,
                    order,
                    next,
                });
            }
        }
    }
}

fn payments(f: &mut Fold, keys: BTreeMap<[u8; 16], Vec<Payment>>, orders: &BTreeMap<String, View>) {
    let mut per_order: BTreeMap<&str, Vec<(Vec<Id>, Money)>> = BTreeMap::new();
    for (key, list) in keys {
        let (_, o0, m0) = list[0];
        if list.iter().all(|(_, o, m)| *o == o0 && *m == m0) {
            per_order
                .entry(o0)
                .or_default()
                .push((list.iter().map(|p| p.0).collect(), m0));
            continue;
        }
        for (record, order, _) in list {
            let order = order.to_string();
            f.held.push(Conflict::KeyReused { record, order, key });
        }
    }
    for (order, ps) in per_order {
        let total = orders[order].total;
        let zero = Money::new(0, total.currency);
        let sum = ps.iter().try_fold(zero, |s, (_, m)| s.checked_add(*m).ok());
        let records = ps.iter().flat_map(|(ids, _)| ids.iter().copied());
        match sum {
            Some(s) if s.minor <= total.minor => {
                f.merged += records.count();
                f.paid.insert(order.to_string(), s);
            }
            // An overflowing sum is past any total: it is named as the largest amount.
            _ => {
                let sum = sum.unwrap_or(Money::new(i64::MAX, total.currency));
                for record in records {
                    let order = order.to_string();
                    f.held.push(Conflict::OverPaid {
                        record,
                        order,
                        total,
                        sum,
                    });
                }
            }
        }
    }
}
