//! The journal record body: the bytes a device signs, read back strictly.
//!
//! ```text
//! body    MARK ‖ kind u8 ‖ order ‖ fields
//! order   len u8 ‖ 1..=64 bytes of [A-Za-z0-9._-]      (the rule `glue::orders` reads op lines by)
//! status  len u8 ‖ an `OrderStatus::as_str` name
//! 0x01 Seen     (nothing)
//! 0x02 Advance  status from ‖ status next          next: one of `OFFLINE_NEXT`
//! 0x03 Paid     minor i64 LE ‖ currency 3 ASCII ‖ method u8 (0x01 cash) ‖ payment key 16
//! 0x10 receipt cancel, 0x11 price change: refused by name, online only
//! ```
//! Every other byte, a short body and a byte past the end are refusals: a body is read whole or not.
use dowiz_core::money::{Currency, Money};
use dowiz_core::order_machine::OrderStatus;

use crate::glue::orders::{plain, NEXT};

pub const MARK: &[u8] = b"dowiz-journal/1";
const SEEN: u8 = 0x01;
const ADVANCE: u8 = 0x02;
const PAID: u8 = 0x03;
const RECEIPT_CANCEL: u8 = 0x10;
const PRICE_CHANGE: u8 = 0x11;
const CASH: u8 = 0x01;
/// The edges a device may take offline: the kitchen's four bumps (`glue::orders::NEXT`) and the
/// courier's delivered tap. Reject and cancel can owe a guest money back: they stay online.
pub const OFFLINE_NEXT: [&str; 5] = [NEXT[0], NEXT[1], NEXT[2], NEXT[3], "DELIVERED"];

/// One record a device wrote.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entry {
    /// The kitchen saw the ticket.
    Seen { order: String },
    /// A status tap: the device saw `from` and moved the order to `next`.
    Advance {
        order: String,
        from: OrderStatus,
        next: OrderStatus,
    },
    /// Cash taken for an order; `key` is minted on the device before the first try.
    Paid {
        order: String,
        amount: Money,
        key: [u8; 16],
    },
}

/// A kind v1 keeps off the journal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OnlineOnly {
    ReceiptCancel,
    PriceChange,
}

/// Why a body was not read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    NotJournal,
    Truncated,
    Trailing,
    UnknownKind(u8),
    OnlineOnly(OnlineOnly),
    OrderId,
    Status,
    NotOffline(OrderStatus),
    Amount,
    Currency,
    Method(u8),
}

impl Refused {
    pub fn as_str(&self) -> &'static str {
        match self {
            Refused::NotJournal => "not a journal record",
            Refused::Truncated => "the body ends inside a field",
            Refused::Trailing => "bytes past the record",
            Refused::UnknownKind(_) => "a kind this codec does not read",
            Refused::OnlineOnly(OnlineOnly::ReceiptCancel) => "online-only: receipt cancel",
            Refused::OnlineOnly(OnlineOnly::PriceChange) => "online-only: price change",
            Refused::OrderId => "not an order id",
            Refused::Status => "not an order status",
            Refused::NotOffline(_) => "a status no device takes offline",
            Refused::Amount => "a payment is a positive amount",
            Refused::Currency => "a currency the product does not render",
            Refused::Method(_) => "a payment method other than cash",
        }
    }
}

fn put_str(b: &mut Vec<u8>, s: &str) {
    b.push(s.len() as u8);
    b.extend_from_slice(s.as_bytes());
}

/// The body of `e`. An order id is at most 64 bytes, so every length fits its byte.
pub fn encode(e: &Entry) -> Vec<u8> {
    let mut b = MARK.to_vec();
    let (kind, order) = match e {
        Entry::Seen { order } => (SEEN, order),
        Entry::Advance { order, .. } => (ADVANCE, order),
        Entry::Paid { order, .. } => (PAID, order),
    };
    b.push(kind);
    put_str(&mut b, order);
    match e {
        Entry::Seen { .. } => {}
        Entry::Advance { from, next, .. } => {
            put_str(&mut b, from.as_str());
            put_str(&mut b, next.as_str());
        }
        Entry::Paid { amount, key, .. } => {
            b.extend_from_slice(&amount.minor.to_le_bytes());
            b.extend_from_slice(amount.currency.code().as_bytes());
            b.push(CASH);
            b.extend_from_slice(key);
        }
    }
    b
}

/// A cursor that refuses to read past the body.
struct Reader<'a> {
    b: &'a [u8],
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], Refused> {
        if self.b.len() < n {
            return Err(Refused::Truncated);
        }
        let (h, t) = self.b.split_at(n);
        self.b = t;
        Ok(h)
    }
    fn byte(&mut self) -> Result<u8, Refused> {
        Ok(self.take(1)?[0])
    }
    fn short(&mut self) -> Result<&'a [u8], Refused> {
        let n = self.byte()? as usize;
        self.take(n)
    }
    fn status(&mut self) -> Result<OrderStatus, Refused> {
        let s = core::str::from_utf8(self.short()?).map_err(|_| Refused::Status)?;
        OrderStatus::from_str(s).ok_or(Refused::Status)
    }
}

/// Read a body whole, or name why not.
pub fn decode(body: &[u8]) -> Result<Entry, Refused> {
    let rest = body.strip_prefix(MARK).ok_or(Refused::NotJournal)?;
    let mut r = Reader { b: rest };
    let kind = r.byte()?;
    match kind {
        RECEIPT_CANCEL => return Err(Refused::OnlineOnly(OnlineOnly::ReceiptCancel)),
        PRICE_CHANGE => return Err(Refused::OnlineOnly(OnlineOnly::PriceChange)),
        SEEN | ADVANCE | PAID => {}
        k => return Err(Refused::UnknownKind(k)),
    }
    let order = core::str::from_utf8(r.short()?).map_err(|_| Refused::OrderId)?;
    if !plain(order, 64) {
        return Err(Refused::OrderId);
    }
    let order = order.to_string();
    let e = match kind {
        SEEN => Entry::Seen { order },
        ADVANCE => {
            let from = r.status()?;
            let next = r.status()?;
            if !OFFLINE_NEXT.contains(&next.as_str()) {
                return Err(Refused::NotOffline(next));
            }
            Entry::Advance { order, from, next }
        }
        _ => paid(&mut r, order)?,
    };
    if !r.b.is_empty() {
        return Err(Refused::Trailing);
    }
    Ok(e)
}

fn paid(r: &mut Reader<'_>, order: String) -> Result<Entry, Refused> {
    let minor = i64::from_le_bytes(r.take(8)?.try_into().expect("eight bytes"));
    let code = core::str::from_utf8(r.take(3)?).map_err(|_| Refused::Currency)?;
    let method = r.byte()?;
    let key: [u8; 16] = r.take(16)?.try_into().expect("sixteen bytes");
    if minor <= 0 {
        return Err(Refused::Amount);
    }
    let currency = Currency::from_code(code).ok_or(Refused::Currency)?;
    if method != CASH {
        return Err(Refused::Method(method));
    }
    Ok(Entry::Paid {
        order,
        amount: Money::new(minor, currency),
        key,
    })
}
