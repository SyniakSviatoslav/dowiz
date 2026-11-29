//! THE DEVICE'S SIGNED JOURNAL in the staff module (`--features journal`).
//!
//! The image, the device key and the seals are einfile-web's: its journal calls (open, create,
//! append, seal, counts, bytes, verify, and the session messages) are this module's `bw_j_*`
//! (`journal_abi.rs`). What this file adds is the record body a dowiz device may write, made by
//! `dowiz_hub::journal::codec`, the codec the hub reads with, so a body the hub would refuse is
//! refused at the tap with the codec's words and never appended:
//!
//!   bw_jr_seen(order, out)                         -> 0 ; answer = body
//!   bw_jr_advance(order, from, next, out)          -> 0 ; answer = body (statuses by name)
//!   bw_jr_paid(order, minor, currency, key16, out) -> 0 ; answer = body (cash, integer minor units)
//!   bw_jr_check(body, out)                         -> 0, nothing handed over
//!   any of them -> 90 `JOURNAL` ; answer = the refusal's words | 5 `NULL_ARG`, nothing handed over
//!
//! The host passes the body to `bw_j_append` with a 16-byte nonce it drew, and seals by batch.
//! `out` points at two `usize` cells, as in `tablet.rs`; the host frees the answer with `bw_free`.
use dowiz_core::money::{Currency, Money};
use dowiz_core::order_machine::OrderStatus;
use dowiz_hub::journal::codec::{decode, encode, Entry, Refused};

use crate::abi::{NULL_ARG, OK};
use crate::host::{bytes, give, text};

/// A body the codec refuses (docs/STATUS-CODES.md).
pub const JOURNAL: i32 = 90;

/// `e` as its body, read back through the codec: what the hub would refuse is refused here.
fn body(e: Result<Entry, Refused>) -> Result<(Vec<u8>, i32), (i32, String)> {
    let b = encode(&e.map_err(refused)?);
    decode(&b).map_err(refused)?;
    Ok((b, OK))
}

fn refused(r: Refused) -> (i32, String) {
    (JOURNAL, r.as_str().to_string())
}

fn status(name: &str) -> Result<OrderStatus, Refused> {
    OrderStatus::from_str(name).ok_or(Refused::Status)
}

/// # Safety
/// `order..order+order_len` is readable; `out` points at two writable `usize` cells.
#[no_mangle]
pub unsafe extern "C" fn bw_jr_seen(order: *const u8, order_len: usize, out: *mut usize) -> i32 {
    let Some(o) = text(order, order_len) else {
        return NULL_ARG;
    };
    if out.is_null() {
        return NULL_ARG;
    }
    give(out, body(Ok(Entry::Seen { order: o.into() })))
}

/// # Safety
/// Each non-empty `ptr..ptr+len` is readable; `out` points at two writable `usize` cells.
#[no_mangle]
pub unsafe extern "C" fn bw_jr_advance(
    order: *const u8,
    order_len: usize,
    from: *const u8,
    from_len: usize,
    next: *const u8,
    next_len: usize,
    out: *mut usize,
) -> i32 {
    let (Some(o), Some(f), Some(n)) = (
        text(order, order_len),
        text(from, from_len),
        text(next, next_len),
    ) else {
        return NULL_ARG;
    };
    if out.is_null() {
        return NULL_ARG;
    }
    let e = status(f).and_then(|from| {
        Ok(Entry::Advance {
            order: o.into(),
            from,
            next: status(n)?,
        })
    });
    give(out, body(e))
}

/// # Safety
/// `order..order+order_len` and `currency..currency+currency_len` are readable, `key..key+16` is
/// readable; `out` points at two writable `usize` cells.
#[no_mangle]
pub unsafe extern "C" fn bw_jr_paid(
    order: *const u8,
    order_len: usize,
    minor: i64,
    currency: *const u8,
    currency_len: usize,
    key: *const u8,
    out: *mut usize,
) -> i32 {
    let (Some(o), Some(c), Some(k)) = (
        text(order, order_len),
        text(currency, currency_len),
        bytes(key, 16),
    ) else {
        return NULL_ARG;
    };
    if out.is_null() {
        return NULL_ARG;
    }
    let key: [u8; 16] = k.try_into().expect("sixteen bytes");
    let e = Currency::from_code(c)
        .ok_or(Refused::Currency)
        .map(|cur| Entry::Paid {
            order: o.into(),
            amount: Money::new(minor, cur),
            key,
        });
    give(out, body(e))
}

/// # Safety
/// `ptr..ptr+len` is readable; `out` points at two writable `usize` cells.
#[no_mangle]
pub unsafe extern "C" fn bw_jr_check(ptr: *const u8, len: usize, out: *mut usize) -> i32 {
    let Some(b) = bytes(ptr, len) else {
        return NULL_ARG;
    };
    if out.is_null() {
        return NULL_ARG;
    }
    give(out, decode(b).map(|_| (Vec::new(), OK)).map_err(refused))
}
