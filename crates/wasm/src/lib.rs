//! thin json-over-linear-memory wasm abi for `aimbot-core`.
//!
//! keeps external dependencies at zero: js copies utf-8 json into memory
//! allocated via `alloc`, calls `call(ptr, len)`, reads `(out_ptr << 32) | out_len`,
//! and releases both buffers with `dealloc`.

use serde_json::{Value, json};
use std::alloc::{Layout, alloc as std_alloc, dealloc as std_dealloc};
use std::cell::RefCell;

thread_local! {
    static ROSTER: RefCell<Option<aimbot_core::roster::Roster>> = const { RefCell::new(None) };
}

fn layout(len: usize) -> Layout {
    Layout::from_size_align(len.max(1), 1).expect("valid byte layout")
}

/// allocate `len` bytes in wasm linear memory.
#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    unsafe { std_alloc(layout(len)) }
}

/// release a buffer previously allocated by `alloc` or returned by `call`.
///
/// # Safety
/// `ptr` must be null or returned by `alloc(len)` / `call` and not yet freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    if !ptr.is_null() {
        unsafe { std_dealloc(ptr, layout(len)) };
    }
}

fn dispatch(req: &Value) -> Result<Value, String> {
    let op = req
        .get("op")
        .and_then(Value::as_str)
        .ok_or("missing op field")?;
    match op {
        "command" => {
            let m = req.get("model").ok_or("missing model")?;
            let rt = req.get("rt").ok_or("missing rt")?;
            let pick = req.get("pick").filter(|v| !v.is_null());
            let profile = req.get("profile").and_then(Value::as_str).unwrap_or("");
            let empty = json!({});
            let role_flags = req.get("role_flags").unwrap_or(&empty);
            Ok(aimbot_core::command::build(
                m, rt, pick, profile, role_flags,
            ))
        }
        "kv_gib" => {
            let facts = req.get("facts").ok_or("missing facts")?;
            let ctx = req.get("ctx").and_then(Value::as_f64);
            Ok(json!(aimbot_core::hostmem::kv_gib(facts, ctx)))
        }
        "recommend" => {
            let m = req.get("model").ok_or("missing model")?;
            let q = req.get("rung").filter(|v| !v.is_null());
            Ok(json!(aimbot_core::engine::recommend(m, q)))
        }
        "roster_load" => {
            let payload = req.get("payload").ok_or("missing payload")?;
            let roster = aimbot_core::roster::Roster::from_value(payload)?;
            let n = roster.models.len();
            ROSTER.with(|cell| *cell.borrow_mut() = Some(roster));
            Ok(json!({"models": n}))
        }
        "roster_rank" => {
            let state = req.get("state").ok_or("missing state")?;
            ROSTER.with(|cell| {
                let mut guard = cell.borrow_mut();
                let r = guard.as_mut().ok_or("roster not loaded")?;
                r.sync_state(state);
                Ok(r.wasm_rank())
            })
        }
        "roster_filter_counts" => {
            let state = req.get("state").ok_or("missing state")?;
            ROSTER.with(|cell| {
                let mut guard = cell.borrow_mut();
                let r = guard.as_mut().ok_or("roster not loaded")?;
                r.sync_state(state);
                let out: Vec<Value> = r
                    .filter_counts()
                    .into_iter()
                    .map(|f| json!({"k": f.k, "t": f.t, "dropped": f.dropped}))
                    .collect();
                Ok(json!(out))
            })
        }
        other => Err(format!("unknown op {}", other)),
    }
}

/// handle one utf-8 json request and return `(out_ptr << 32) | out_len`.
///
/// # Safety
/// `ptr` must point to `len` readable bytes allocated in wasm linear memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn call(ptr: *const u8, len: usize) -> u64 {
    let input = unsafe { std::slice::from_raw_parts(ptr, len) };
    let reply = match serde_json::from_slice::<Value>(input) {
        Ok(req) => match dispatch(&req) {
            Ok(val) => json!({"ok": val}),
            Err(e) => json!({"err": e}),
        },
        Err(e) => json!({"err": format!("invalid json: {}", e)}),
    };
    let bytes = serde_json::to_vec(&reply).unwrap_or_else(|_| b"{\"err\":\"encode\"}".to_vec());
    let out_len = bytes.len();
    let out_ptr = alloc(out_len);
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), out_ptr, out_len) };
    ((out_ptr as u64) << 32) | (out_len as u64)
}
