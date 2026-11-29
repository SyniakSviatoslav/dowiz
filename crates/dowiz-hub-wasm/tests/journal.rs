//! The device's journal through the module's C ABI: dowiz's record bodies (`bw_jr_*`, refused at
//! the tap by the codec the hub reads with) appended and sealed by einfile-web's journal, the
//! image read back record by record, every call by the module's own `bw_j_*` name.
//! Only `the_taps_*` touches einfile-web's one journal slot.
#![cfg(feature = "journal")]

use dowiz_core::money::{Currency, Money};
use dowiz_core::order_machine::OrderStatus;
use dowiz_hub::journal::codec::{decode, encode, Entry};
use dowiz_hub_wasm::abi::{NULL_ARG, OK};
use dowiz_hub_wasm::journal::{bw_jr_advance, bw_jr_check, bw_jr_paid, bw_jr_seen, JOURNAL};
// The module's own names for einfile-web's calls: what a page of this module calls.
use dowiz_hub_wasm::journal_abi::{
    bw_j_append as ew_j_append, bw_j_bytes as ew_j_bytes, bw_j_create as ew_j_create,
    bw_j_seal as ew_j_seal, bw_j_verify as ew_j_verify,
};
use einstore::evlog::doc::Doc;
use einstore::evlog::EvLog;
use einstore::Store;

/// The answer a `bw_jr_*` call handed over: (status, bytes), the module's buffer taken back.
fn answer(status: i32, out: [usize; 2]) -> (i32, Vec<u8>) {
    let v = if out[1] == 0 {
        Vec::new()
    } else {
        // SAFETY: the call handed over a boxed slice of exactly out[1] bytes at out[0].
        unsafe {
            Box::from_raw(core::ptr::slice_from_raw_parts_mut(
                out[0] as *mut u8,
                out[1],
            ))
            .into_vec()
        }
    };
    (status, v)
}
fn advance(order: &str, from: &str, next: &str) -> (i32, Vec<u8>) {
    let mut out = [0usize; 2];
    let (o, f, n) = (order.as_bytes(), from.as_bytes(), next.as_bytes());
    let s = unsafe {
        bw_jr_advance(
            o.as_ptr(),
            o.len(),
            f.as_ptr(),
            f.len(),
            n.as_ptr(),
            n.len(),
            out.as_mut_ptr(),
        )
    };
    answer(s, out)
}
fn paid(order: &str, minor: i64, cur: &str, key: &[u8; 16]) -> (i32, Vec<u8>) {
    let mut out = [0usize; 2];
    let (o, c) = (order.as_bytes(), cur.as_bytes());
    let s = unsafe {
        bw_jr_paid(
            o.as_ptr(),
            o.len(),
            minor,
            c.as_ptr(),
            c.len(),
            key.as_ptr(),
            out.as_mut_ptr(),
        )
    };
    answer(s, out)
}
fn seen(order: &str) -> (i32, Vec<u8>) {
    let mut out = [0usize; 2];
    let s = unsafe { bw_jr_seen(order.as_ptr(), order.len(), out.as_mut_ptr()) };
    answer(s, out)
}
fn check(body: &[u8]) -> (i32, Vec<u8>) {
    let mut out = [0usize; 2];
    let s = unsafe { bw_jr_check(body.as_ptr(), body.len(), out.as_mut_ptr()) };
    answer(s, out)
}

#[test]
fn the_taps_become_signed_records_the_hub_reads_back() {
    let seed = [9u8; 32];
    assert_eq!(unsafe { ew_j_create(1 << 20, seed.as_ptr()) }, 0);
    let bodies = [
        seen("ord-1"),
        advance("ord-1", "CONFIRMED", "PREPARING"),
        paid("ord-1", 1800, "ALL", &[5; 16]),
    ];
    let mut id = [0u8; 32];
    for (i, (s, b)) in bodies.iter().enumerate() {
        assert_eq!(*s, OK, "{}", String::from_utf8_lossy(b));
        let nonce = [i as u8; 16];
        assert_eq!(
            unsafe { ew_j_append(nonce.as_ptr(), b.as_ptr(), b.len(), id.as_mut_ptr(), 32) },
            32
        );
    }
    assert_eq!(ew_j_seal(1_790_000_000_000), 3, "three taps under one seal");
    assert_eq!(ew_j_verify(), 1, "the journal holds");
    let n = unsafe { ew_j_bytes(core::ptr::null_mut(), 0) } as usize;
    let mut img = vec![0u8; n];
    assert_eq!(unsafe { ew_j_bytes(img.as_mut_ptr(), n) } as usize, n);
    let st = Store::from_bytes(&img);
    let log = Doc::open(&st).expect("a DOC").log;
    // The walk goes from the tip back: oldest first is its reverse.
    let read: Vec<Entry> = EvLog::walk_until_at(&st, log, |_| false)
        .iter()
        .rev()
        .filter_map(|r| r.payload.get(16..).and_then(|b| decode(b).ok()))
        .collect();
    let want = vec![
        Entry::Seen {
            order: "ord-1".into(),
        },
        Entry::Advance {
            order: "ord-1".into(),
            from: OrderStatus::Confirmed,
            next: OrderStatus::Preparing,
        },
        Entry::Paid {
            order: "ord-1".into(),
            amount: Money::new(1800, Currency::All),
            key: [5; 16],
        },
    ];
    assert_eq!(read, want, "every tap, in the codec the hub reads with");
    assert_eq!(
        bodies[1].1,
        encode(&want[1]),
        "the module's bytes are the codec's"
    );
}

#[test]
fn a_body_the_hub_would_refuse_is_refused_at_the_tap_with_its_words() {
    let words = |r: (i32, Vec<u8>)| (r.0, String::from_utf8(r.1).unwrap());
    assert_eq!(
        words(advance("o", "READY", "REJECTED")),
        (JOURNAL, "a status no device takes offline".into())
    );
    assert_eq!(
        words(advance("o", "SOON", "READY")),
        (JOURNAL, "not an order status".into())
    );
    assert_eq!(
        words(paid("o", 0, "ALL", &[1; 16])),
        (JOURNAL, "a payment is a positive amount".into())
    );
    assert_eq!(
        words(paid("o", 5, "GBP", &[1; 16])),
        (JOURNAL, "a currency the product does not render".into())
    );
    assert_eq!(words(seen("o 1")), (JOURNAL, "not an order id".into()));
}

#[test]
fn check_names_an_online_only_kind_and_passes_a_v1_body() {
    let mut cancel = b"dowiz-journal/1".to_vec();
    cancel.extend_from_slice(b"\x10\x01o");
    assert_eq!(
        check(&cancel),
        (JOURNAL, b"online-only: receipt cancel".to_vec())
    );
    let (s, body) = seen("ord-2");
    assert_eq!((s, check(&body)), (OK, (OK, Vec::new())));
}

#[test]
fn a_missing_argument_is_null_arg_and_hands_nothing_over() {
    let mut out = [7usize, 7];
    let s = unsafe { bw_jr_seen(core::ptr::null(), 3, out.as_mut_ptr()) };
    assert_eq!((s, out), (NULL_ARG, [7, 7]));
    let s = unsafe { bw_jr_seen(b"o".as_ptr(), 1, core::ptr::null_mut()) };
    assert_eq!(s, NULL_ARG);
}
