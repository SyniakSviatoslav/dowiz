//! Bytes across the C boundary, in `decide_abi.rs`'s shape, for the tablet's and the journal's
//! calls: the host copies inputs in with `bw_alloc`; `out` points at two `usize` cells that take
//! the answer's pointer and length; the host frees it with `bw_free(ptr, len)`.

/// `ptr..ptr+len` as a slice; an empty one may be null.
///
/// # Safety
/// A non-empty `ptr..ptr+len` is readable.
pub(crate) unsafe fn bytes<'a>(ptr: *const u8, len: usize) -> Option<&'a [u8]> {
    if len == 0 {
        return Some(&[]);
    }
    (!ptr.is_null()).then(|| core::slice::from_raw_parts(ptr, len))
}

/// # Safety
/// As `bytes`.
pub(crate) unsafe fn text<'a>(ptr: *const u8, len: usize) -> Option<&'a str> {
    core::str::from_utf8(bytes(ptr, len)?).ok()
}

/// Hand `answer` to the host through `out`, and return `status`; a refusal hands its words.
///
/// # Safety
/// `out` points at two writable `usize` cells.
pub(crate) unsafe fn give(out: *mut usize, r: Result<(Vec<u8>, i32), (i32, String)>) -> i32 {
    let (answer, status) = match r {
        Ok(v) => v,
        Err((code, words)) => (words.into_bytes(), code),
    };
    let len = answer.len();
    let ptr = if len == 0 {
        core::ptr::null_mut()
    } else {
        Box::into_raw(answer.into_boxed_slice()) as *mut u8
    };
    *out = ptr as usize;
    *out.add(1) = len;
    status
}
