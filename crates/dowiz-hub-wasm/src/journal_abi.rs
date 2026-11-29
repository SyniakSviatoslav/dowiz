//! einfile-web's journal calls under this module's names (`bw_j_*` = `ew_j_*`, the same arguments
//! and answers, documented in einfile's `crates/einfile-web/src/abi.rs` and `abi_sync.rs` at the
//! pin). rustc exports a cdylib's own `#[no_mangle]` functions, not its dependencies' (measured:
//! a journal build carried `bw_jr_*` and no `ew_*`, and `--export=ew_j_open` at link found no such
//! symbol), so each call is re-exported by a wrapper here; the compiler holds every signature to
//! einfile-web's. Buffers come from `bw_alloc` (the same allocator einfile-web's `ew_alloc` uses).
#![allow(clippy::missing_safety_doc)] // each wrapper's contract is its einfile-web call's
use einfile_web::abi as ew;
use einfile_web::abi_sync as sy;

#[no_mangle]
pub unsafe extern "C" fn bw_j_open(ptr: *const u8, len: usize, seed: *const u8) -> i32 {
    ew::ew_j_open(ptr, len, seed)
}
#[no_mangle]
pub unsafe extern "C" fn bw_j_create(cap: usize, seed: *const u8) -> i32 {
    ew::ew_j_create(cap, seed)
}
#[no_mangle]
pub extern "C" fn bw_j_close() {
    ew::ew_j_close()
}
#[no_mangle]
pub unsafe extern "C" fn bw_j_append(
    nonce: *const u8,
    body: *const u8,
    len: usize,
    out: *mut u8,
    cap: usize,
) -> i64 {
    ew::ew_j_append(nonce, body, len, out, cap)
}
#[no_mangle]
pub extern "C" fn bw_j_seal(now_ms: i64) -> i64 {
    ew::ew_j_seal(now_ms)
}
#[no_mangle]
pub unsafe extern "C" fn bw_j_counts(out: *mut i64, cap: usize) -> i64 {
    ew::ew_j_counts(out, cap)
}
#[no_mangle]
pub unsafe extern "C" fn bw_j_bytes(out: *mut u8, cap: usize) -> i64 {
    ew::ew_j_bytes(out, cap)
}
#[no_mangle]
pub extern "C" fn bw_j_verify() -> i32 {
    ew::ew_j_verify()
}
#[no_mangle]
pub unsafe extern "C" fn bw_j_hello(now_ms: i64, out: *mut u8, cap: usize) -> i64 {
    sy::ew_j_hello(now_ms, out, cap)
}
#[no_mangle]
pub unsafe extern "C" fn bw_j_on(
    msg: *const u8,
    len: usize,
    now_ms: i64,
    nonce: *const u8,
    step: *mut i64,
    cap: usize,
) -> i64 {
    sy::ew_j_on(msg, len, now_ms, nonce, step, cap)
}
#[no_mangle]
pub unsafe extern "C" fn bw_j_write_tail(seen: *const u8, len: usize, now: i64, exp: i64) -> i64 {
    sy::ew_j_write_tail(seen, len, now, exp)
}
#[no_mangle]
pub unsafe extern "C" fn bw_j_read_tail(
    bytes: *const u8,
    len: usize,
    now_ms: i64,
    ttl_ms: i64,
    nonce: *const u8,
    step: *mut i64,
    cap: usize,
) -> i64 {
    sy::ew_j_read_tail(bytes, len, now_ms, ttl_ms, nonce, step, cap)
}
#[no_mangle]
pub unsafe extern "C" fn bw_j_reply(out: *mut u8, cap: usize) -> i64 {
    sy::ew_j_reply(out, cap)
}
