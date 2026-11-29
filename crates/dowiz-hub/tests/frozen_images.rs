//! The hub's three images frozen on 2026-09-24, never re-blessed, still pass the event log's crc
//! check at the einfile pin: a check that refused one would be a venue outage on deploy.
use einstore::{evlog::EvLog, Store};

const DIR: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../dowiz-hub-wasm/fixtures/frozen"
);

#[test]
fn the_frozen_hub_images_pass_the_crc_check() {
    for name in ["amend-log", "amend-stock", "pay-log"] {
        let b = std::fs::read(format!("{DIR}/hub-2026-09-24-{name}.img")).expect("frozen image");
        let st = Store::from_bytes(&b);
        let len = EvLog::len(&st);
        assert!(len > 0, "{name}: a log with records");
        assert_eq!(EvLog::chain_crc(&st), Ok(Some(len)), "{name}");
    }
}
