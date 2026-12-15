//! A tiny C-style interface, so the browser needs no generated glue code.
//!
//! The page writes one JSON-RPC request (the same messages the MCP server accepts)
//! into memory from `alloc`, calls `handle`, and reads the reply from `result_ptr`.
//! The browser therefore runs exactly the code path an agent does.

use std::cell::RefCell;

thread_local! {
    static CATALOG: knotwork_core::Catalog = knotwork_components::standard_catalog();
    static REPLY: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Reserve `len` bytes for the caller to write into.
#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len.max(1));
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Release memory from `alloc`. `len` must be the value passed to `alloc`.
///
/// # Safety
/// `ptr` must come from `alloc(len)` and must not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    drop(unsafe { Vec::from_raw_parts(ptr, 0, len.max(1)) });
}

/// Handle one JSON-RPC message of `len` bytes at `ptr`. Returns the reply length in
/// bytes (0 for a notification); the reply is at `result_ptr()` until the next call.
///
/// # Safety
/// `ptr` must point to `len` readable bytes, for example memory from `alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handle(ptr: *const u8, len: usize) -> usize {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let reply = match std::str::from_utf8(bytes) {
        Ok(line) => CATALOG.with(|c| knotwork_mcp::handle_line(c, line)),
        Err(_) => Some(
            r#"{"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"input is not UTF-8"}}"#
                .to_string(),
        ),
    };
    REPLY.with(|r| {
        let mut r = r.borrow_mut();
        *r = reply.unwrap_or_default().into_bytes();
        r.len()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn result_ptr() -> *const u8 {
    REPLY.with(|r| r.borrow().as_ptr())
}

/// Same as `handle`, usable from Rust tests and other hosts.
pub fn handle_str(line: &str) -> Option<String> {
    CATALOG.with(|c| knotwork_mcp::handle_line(c, line))
}

/// Build the display mesh for a solid recipe (JSON of `Csg`). The reply is
/// `{"positions": [x,y,z,...], "indices": [...]}` or `{"error": "..."}`.
///
/// # Safety
/// `ptr` must point to `len` readable bytes, for example memory from `alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn solid_mesh(ptr: *const u8, len: usize) -> usize {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let out = (|| -> Result<serde_json::Value, String> {
        let j: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        let csg = knotwork_core::Csg::from_json(&j)?;
        let (positions, indices) =
            knotwork_components::solid_mesh(&csg).map_err(|e| e.to_string())?;
        Ok(serde_json::json!({"positions": positions, "indices": indices}))
    })()
    .unwrap_or_else(|e| serde_json::json!({"error": e}));
    REPLY.with(|r| {
        let mut r = r.borrow_mut();
        *r = out.to_string().into_bytes();
        r.len()
    })
}

/// Build the display mesh for a surface (JSON of `SurfaceData`). The reply is
/// `{"positions": [x,y,z,...], "indices": [...]}` or `{"error": "..."}`.
///
/// # Safety
/// `ptr` must point to `len` readable bytes, for example memory from `alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn surface_mesh(ptr: *const u8, len: usize) -> usize {
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    let out = (|| -> Result<serde_json::Value, String> {
        let j: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        let data = knotwork_core::SurfaceData::from_json(&j)?;
        let (positions, indices) =
            knotwork_components::surface_mesh(&data).map_err(|e| e.to_string())?;
        Ok(serde_json::json!({"positions": positions, "indices": indices}))
    })()
    .unwrap_or_else(|e| serde_json::json!({"error": e}));
    REPLY.with(|r| {
        let mut r = r.borrow_mut();
        *r = out.to_string().into_bytes();
        r.len()
    })
}
