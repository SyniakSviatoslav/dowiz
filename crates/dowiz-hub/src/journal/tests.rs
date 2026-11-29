//! The journal codec: every v1 kind round-trips, every other body is refused by name.
use super::codec::{decode, encode, Entry, OnlineOnly, Refused, MARK};
use super::pair_of;
use dowiz_core::money::{Currency, Money};
use dowiz_core::order_machine::OrderStatus;
use dowiz_core::ports::agent::scope::{Action, Resource};

fn seen() -> Entry {
    Entry::Seen {
        order: "ord-7".into(),
    }
}
fn advance() -> Entry {
    Entry::Advance {
        order: "ord-7".into(),
        from: OrderStatus::Confirmed,
        next: OrderStatus::Preparing,
    }
}
fn paid() -> Entry {
    Entry::Paid {
        order: "ord-7".into(),
        amount: Money::new(1800, Currency::All),
        key: [7; 16],
    }
}
/// A body with the mark, `kind`, the order id `ord-7`, then `rest`.
fn body(kind: u8, rest: &[u8]) -> Vec<u8> {
    let mut b = MARK.to_vec();
    b.push(kind);
    b.push(5);
    b.extend_from_slice(b"ord-7");
    b.extend_from_slice(rest);
    b
}

#[test]
fn every_v1_kind_round_trips() {
    for e in [seen(), advance(), paid()] {
        assert_eq!(decode(&encode(&e)), Ok(e.clone()), "{e:?}");
    }
}

#[test]
fn the_bytes_are_pinned() {
    assert_eq!(encode(&seen()), body(0x01, b""));
    assert_eq!(
        encode(&advance()),
        body(0x02, b"\x09CONFIRMED\x09PREPARING")
    );
    let mut rest = 1800i64.to_le_bytes().to_vec();
    rest.extend_from_slice(b"ALL\x01");
    rest.extend_from_slice(&[7; 16]);
    assert_eq!(encode(&paid()), body(0x03, &rest));
}

#[test]
fn a_body_without_the_mark_is_not_a_journal_record() {
    assert_eq!(decode(b"ein-grant/1...."), Err(Refused::NotJournal));
    assert_eq!(decode(b""), Err(Refused::NotJournal));
}

#[test]
fn every_cut_of_every_kind_is_truncated_never_read() {
    for e in [seen(), advance(), paid()] {
        let b = encode(&e);
        assert!(b.len() > MARK.len() + 6, "{e:?}: a body to cut");
        for n in MARK.len()..b.len() {
            assert_eq!(decode(&b[..n]), Err(Refused::Truncated), "{e:?} cut at {n}");
        }
    }
}

#[test]
fn a_byte_past_the_record_is_refused() {
    for e in [seen(), advance(), paid()] {
        let mut b = encode(&e);
        b.push(0);
        assert_eq!(decode(&b), Err(Refused::Trailing), "{e:?}");
    }
}

#[test]
fn receipt_cancel_and_price_change_are_online_only_by_name() {
    assert_eq!(
        decode(&body(0x10, b"")),
        Err(Refused::OnlineOnly(OnlineOnly::ReceiptCancel))
    );
    assert_eq!(
        decode(&body(0x11, b"")),
        Err(Refused::OnlineOnly(OnlineOnly::PriceChange))
    );
    assert_eq!(
        Refused::OnlineOnly(OnlineOnly::PriceChange).as_str(),
        "online-only: price change"
    );
}

#[test]
fn an_unknown_kind_is_named_by_its_byte() {
    assert_eq!(decode(&body(0x04, b"")), Err(Refused::UnknownKind(0x04)));
}

#[test]
fn a_status_a_device_may_not_take_offline_is_refused() {
    let b = body(0x02, b"\x09CONFIRMED\x08REJECTED");
    assert_eq!(decode(&b), Err(Refused::NotOffline(OrderStatus::Rejected)));
    let b = body(0x02, b"\x09CONFIRMED\x09CANCELLED");
    assert_eq!(decode(&b), Err(Refused::NotOffline(OrderStatus::Cancelled)));
    let b = body(0x02, b"\x04NOPE\x09PREPARING");
    assert_eq!(decode(&b), Err(Refused::Status));
    let delivered = Entry::Advance {
        order: "o".into(),
        from: OrderStatus::InDelivery,
        next: OrderStatus::Delivered,
    };
    assert_eq!(
        decode(&encode(&delivered)),
        Ok(delivered),
        "the courier's delivered tap"
    );
}

#[test]
fn a_payment_is_positive_minor_units_in_a_known_currency_and_cash() {
    let pay = |minor: i64, cur: &[u8], method: u8| {
        let mut r = minor.to_le_bytes().to_vec();
        r.extend_from_slice(cur);
        r.push(method);
        r.extend_from_slice(&[7; 16]);
        decode(&body(0x03, &r))
    };
    assert_eq!(pay(0, b"ALL", 1), Err(Refused::Amount));
    assert_eq!(pay(-5, b"ALL", 1), Err(Refused::Amount));
    assert_eq!(pay(500, b"GBP", 1), Err(Refused::Currency));
    assert_eq!(pay(500, b"EUR", 2), Err(Refused::Method(2)));
    assert_eq!(
        pay(500, b"EUR", 1),
        Ok(Entry::Paid {
            order: "ord-7".into(),
            amount: Money::new(500, Currency::Eur),
            key: [7; 16]
        })
    );
}

#[test]
fn an_order_id_is_plain_and_bounded() {
    let with = |id: &[u8]| {
        let mut b = MARK.to_vec();
        b.push(0x01);
        b.push(id.len() as u8);
        b.extend_from_slice(id);
        decode(&b)
    };
    assert_eq!(with(b""), Err(Refused::OrderId));
    assert_eq!(with(&[b'a'; 65]), Err(Refused::OrderId));
    assert_eq!(with(b"ord 7"), Err(Refused::OrderId));
    assert_eq!(with("ord-\u{0436}".as_bytes()), Err(Refused::OrderId));
    assert_eq!(
        with(&[b'a'; 64]),
        Ok(Entry::Seen {
            order: "a".repeat(64)
        })
    );
}

#[test]
fn status_taps_append_to_an_order_and_a_payment_is_a_money_red_line() {
    let order = (
        Resource::Order.discriminant(),
        Action::Append.discriminant(),
    );
    let settle = (
        Resource::Ledger.discriminant(),
        Action::SettlementRecorded.discriminant(),
    );
    assert_eq!(pair_of(&seen()), order);
    assert_eq!(pair_of(&advance()), order);
    assert_eq!(pair_of(&paid()), settle);
    assert_eq!(
        (order, settle),
        ((0x06, 0x03), (0x02, 0x13)),
        "the numbers einfile-sync's GRANT reads"
    );
    assert!(Resource::Ledger.is_red_line() && Action::SettlementRecorded.is_red_line());
    assert!(!Resource::Order.is_red_line() && !Action::Append.is_red_line());
}
