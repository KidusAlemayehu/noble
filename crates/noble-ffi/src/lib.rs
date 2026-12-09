//! `noble-ffi` — C-compatible JSON FFI bridge over `noble-core`.
//!
//! All unsafe FFI boundary conversions are isolated inside this root module and
//! keep `noble-core` and `noble-cli` strictly `#![forbid(unsafe_code)]`.

#![deny(unsafe_op_in_unsafe_fn)]

mod engine;
mod schema;
mod timezone;

use std::{
    ffi::{CStr, CString, c_char},
    panic::{AssertUnwindSafe, catch_unwind},
    ptr,
};

use schema::{FfiErrorEnvelope, JSON_SCHEMA_VERSION};

const VERSION_CSTR: &[u8] = concat!("noble-ffi ", env!("CARGO_PKG_VERSION"), "\0").as_bytes();

/// Returns the JSON schema version expected and emitted by `noble_execute_json`.
#[unsafe(no_mangle)]
pub extern "C" fn noble_ffi_schema_version() -> u32 {
    JSON_SCHEMA_VERSION
}

/// Returns a static NUL-terminated crate version string.
///
/// The returned pointer borrows static storage and MUST NOT be freed via `noble_free_string`.
#[unsafe(no_mangle)]
pub extern "C" fn noble_ffi_version() -> *const c_char {
    VERSION_CSTR.as_ptr().cast::<c_char>()
}

/// Executes a versioned JSON request and returns a newly allocated NUL-terminated UTF-8 string.
///
/// # Safety
/// - `request_json` may be NULL (handled cleanly with a JSON error), or MUST point to a valid
///   NUL-terminated C string readable for the duration of this call.
/// - Every non-NULL pointer returned MUST be released once via `noble_free_string`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn noble_execute_json(request_json: *const c_char) -> *mut c_char {
    if request_json.is_null() {
        return into_owned_c_string(
            FfiErrorEnvelope::new("null_pointer", "request_json pointer must not be null")
                .to_json_string(),
        );
    }

    // SAFETY: Non-NULL check above; C caller guarantees `request_json` points to a valid
    // NUL-terminated string for the duration of this call.
    let c_str = unsafe { CStr::from_ptr(request_json) };
    let Ok(input) = c_str.to_str() else {
        return into_owned_c_string(
            FfiErrorEnvelope::new("invalid_utf8", "request_json is not valid UTF-8")
                .to_json_string(),
        );
    };

    let response = execute_with_panic_barrier(|| engine::dispatch_json_str(input));
    into_owned_c_string(response)
}

/// Frees a heap-allocated string previously returned by `noble_execute_json`.
///
/// # Safety
/// - `ptr` may be NULL (safe no-op), or MUST be an unfreed pointer previously returned by
///   `noble_execute_json`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn noble_free_string(ptr: *mut c_char) {
    if ptr.is_null() {
        return;
    }
    // SAFETY: Caller guarantees `ptr` came from `CString::into_raw` returned by `noble_execute_json`
    // and has not already been freed.
    unsafe {
        drop(CString::from_raw(ptr));
    }
}

/// Runs `op` behind `catch_unwind` so panics never unwind across an `extern "C"` boundary.
pub fn execute_with_panic_barrier<F>(op: F) -> String
where
    F: FnOnce() -> String,
{
    match catch_unwind(AssertUnwindSafe(op)) {
        Ok(output) => output,
        Err(_) => FfiErrorEnvelope::new(
            "internal_panic",
            "unexpected internal panic inside noble-ffi",
        )
        .to_json_string(),
    }
}

fn into_owned_c_string(text: String) -> *mut c_char {
    if let Ok(c_str) = CString::new(text) {
        return c_str.into_raw();
    }
    let fallback = FfiErrorEnvelope::new(
        "interior_nul",
        "serialized response unexpectedly contained an interior NUL byte",
    )
    .to_json_string();
    CString::new(fallback)
        .map(CString::into_raw)
        .unwrap_or(ptr::null_mut())
}
