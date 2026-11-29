//! The fold of a union of journals: the same answer and the same conflict list in every arrival
//! order, and every record either merged or held (`sent == merged + held`).
use std::collections::BTreeMap;

use dowiz_core::money::{Currency, Money};
use dowiz_core::order_machine::OrderStatus::{self, *};

use super::codec::Entry;
use super::conflict::Conflict;
use super::fold::{fold, Fold, Rec, View};

fn orders() -> BTreeMap<String, View> {
    let v = |status, minor| View {
        status,
        total: Money::new(minor, Currency::All),
    };
    BTreeMap::from([
        ("o1".into(), v(Confirmed, 1000)),
        ("o2".into(), v(Ready, 500)),
    ])
}
fn adv(id: u8, order: &str, from: OrderStatus, next: OrderStatus) -> Rec {
    let entry = Entry::Advance {
        order: order.into(),
        from,
        next,
    };
    Rec {
        id: [id; 32],
        entry,
    }
}
fn pay(id: u8, order: &str, minor: i64, cur: Currency, key: u8) -> Rec {
    let entry = Entry::Paid {
        order: order.into(),
        amount: Money::new(minor, cur),
        key: [key; 16],
    };
    Rec {
        id: [id; 32],
        entry,
    }
}
fn seen(id: u8, order: &str) -> Rec {
    let entry = Entry::Seen {
        order: order.into(),
    };
    Rec {
        id: [id; 32],
        entry,
    }
}
/// One record of every shape the fold tells apart.
fn shapes() -> Vec<Rec> {
    use Currency::{All, Eur};
    vec![
        seen(1, "o1"),
        adv(2, "o1", Confirmed, Preparing),
        adv(3, "o1", Preparing, Ready),
        adv(4, "o1", Pending, Ready),
        pay(5, "o1", 600, All, 0xA),
        pay(6, "o1", 600, All, 0xA),
        pay(7, "o1", 500, All, 0xB),
        pay(8, "o1", 700, All, 0xA),
        seen(9, "zz"),
        pay(10, "o2", 500, Eur, 0xC),
        adv(11, "o2", Ready, PickedUp),
        adv(12, "o2", Ready, InDelivery),
        adv(13, "o2", Confirmed, Preparing),
    ]
}
fn of(ids: &[u8]) -> Vec<Rec> {
    let all = shapes();
    ids.iter().map(|i| all[(*i - 1) as usize].clone()).collect()
}
fn run(recs: &[Rec]) -> Fold {
    let f = fold(recs, &orders());
    assert!(
        f.law(recs.len()),
        "sent {} != merged {} + held {}",
        recs.len(),
        f.merged,
        f.held.len()
    );
    let ids: Vec<[u8; 32]> = f.held.iter().map(|c| c.record()).collect();
    assert!(
        ids.windows(2).all(|w| w[0] <= w[1]),
        "held is in record order: {ids:?}"
    );
    f
}
fn held(f: &Fold) -> Vec<(u8, &'static str)> {
    f.held.iter().map(|c| (c.record()[0], c.as_str())).collect()
}

#[test]
fn every_pair_of_shapes_folds_the_same_in_both_orders() {
    let all = shapes();
    for a in &all {
        for b in &all {
            let ab = run(&[a.clone(), b.clone()]);
            let ba = run(&[b.clone(), a.clone()]);
            assert_eq!(ab, ba, "{:?} then {:?}", a.id[0], b.id[0]);
        }
    }
}

#[test]
fn every_order_of_six_records_folds_the_same() {
    let base = run(&of(&[2, 3, 5, 6, 7, 12]));
    let mut ids = [2u8, 3, 5, 6, 7, 12];
    let mut c = [0usize; 6];
    let mut i = 0;
    let mut seen_orders = 1;
    while i < 6 {
        if c[i] < i {
            ids.swap(if i % 2 == 0 { 0 } else { c[i] }, i);
            assert_eq!(run(&of(&ids)), base, "{ids:?}");
            seen_orders += 1;
            c[i] += 1;
            i = 0;
        } else {
            c[i] = 0;
            i += 1;
        }
    }
    assert_eq!(seen_orders, 720, "every permutation was folded");
}

#[test]
fn the_furthest_status_stands_and_a_repeat_or_a_step_behind_is_nothing() {
    let f = run(&of(&[2, 3, 13]));
    assert_eq!(f.reached.get("o1"), Some(&Ready));
    assert_eq!(
        f.reached.get("o2"),
        None,
        "o2 is READY: CONFIRMED -> PREPARING is behind it"
    );
    assert_eq!((f.merged, f.held.len()), (3, 0));
    let mut twice = of(&[2]);
    twice.push(twice[0].clone());
    let f = run(&twice);
    assert_eq!(f.reached.get("o1"), Some(&Preparing));
    assert_eq!((f.merged, f.held.len()), (2, 0));
}

#[test]
fn an_edge_the_machine_refuses_is_held_with_its_words() {
    let f = run(&of(&[4]));
    assert_eq!(
        f.held,
        vec![Conflict::Edge {
            record: [4; 32],
            order: "o1".into(),
            from: Pending,
            next: Ready,
            words: "Illegal transition: PENDING → READY".into(),
        }]
    );
    assert!(f.reached.is_empty());
}

#[test]
fn two_ends_neither_reaches_are_both_held() {
    let f = run(&of(&[11, 12]));
    assert_eq!(held(&f), vec![(11, "fork"), (12, "fork")]);
    assert_eq!(f.reached.get("o2"), None);
}

#[test]
fn one_payment_key_is_one_payment_however_often_it_arrives() {
    let f = run(&of(&[5, 6]));
    assert_eq!(f.paid.get("o1"), Some(&Money::new(600, Currency::All)));
    assert_eq!((f.merged, f.held.len()), (2, 0));
}

#[test]
fn a_key_reused_with_another_amount_holds_every_record_of_that_key() {
    let f = run(&of(&[5, 6, 8]));
    assert_eq!(
        held(&f),
        vec![(5, "key-reused"), (6, "key-reused"), (8, "key-reused")]
    );
    assert_eq!(f.paid.get("o1"), None);
}

#[test]
fn payments_past_the_total_are_held_for_a_person() {
    let f = run(&of(&[5, 7]));
    assert_eq!(held(&f), vec![(5, "over-paid"), (7, "over-paid")]);
    assert_eq!(f.paid.get("o1"), None);
    let f = run(&of(&[7]));
    assert_eq!(f.paid.get("o1"), Some(&Money::new(500, Currency::All)));
}

#[test]
fn a_payment_in_another_currency_and_an_unknown_order_are_held() {
    let f = run(&of(&[10, 9, 1]));
    assert_eq!(held(&f), vec![(9, "unknown-order"), (10, "currency")]);
    assert!(f.seen.contains("o1") && !f.seen.contains("zz"));
}

#[test]
fn every_shape_at_once_keeps_the_law() {
    let f = run(&shapes());
    assert_eq!(f.merged + f.held.len(), 13);
}
