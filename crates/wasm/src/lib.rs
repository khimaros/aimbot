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

fn with_roster<F>(f: F) -> Result<Value, String>
where
    F: FnOnce(&aimbot_core::roster::Roster) -> Result<Value, String>,
{
    ROSTER.with(|cell| {
        let guard = cell.borrow();
        let r = guard.as_ref().ok_or("roster not loaded")?;
        f(r)
    })
}

fn with_roster_mut<F>(f: F) -> Result<Value, String>
where
    F: FnOnce(&mut aimbot_core::roster::Roster) -> Result<Value, String>,
{
    ROSTER.with(|cell| {
        let mut guard = cell.borrow_mut();
        let r = guard.as_mut().ok_or("roster not loaded")?;
        f(r)
    })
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
        "roster_sync" => {
            let state = req.get("state").ok_or("missing state")?;
            with_roster_mut(|r| {
                r.sync_state(state);
                Ok(json!(true))
            })
        }
        "roster_set_measured" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let curves = req.get("curves").filter(|v| !v.is_null());
            with_roster_mut(|r| {
                r.wasm_set_measured(repo, curves);
                Ok(json!(true))
            })
        }
        "roster_rank" => with_roster_mut(|r| {
            if let Some(state) = req.get("state").filter(|v| !v.is_null()) {
                r.sync_state(state);
            }
            Ok(r.wasm_rank())
        }),
        "roster_filter_counts" => with_roster_mut(|r| {
            if let Some(state) = req.get("state").filter(|v| !v.is_null()) {
                r.sync_state(state);
            }
            let out: Vec<Value> = r
                .filter_counts()
                .into_iter()
                .map(|f| json!({"k": f.k, "t": f.t, "dropped": f.dropped}))
                .collect();
            Ok(json!(out))
        }),
        "roster_best_rung" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            with_roster(|r| Ok(r.wasm_best_rung(repo)))
        }
        "roster_smallest_rung" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            with_roster(|r| Ok(r.wasm_smallest_rung(repo)))
        }
        "roster_rung_pool" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            with_roster(|r| Ok(r.wasm_rung_pool(repo)))
        }
        "roster_fitting_quants" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            with_roster(|r| Ok(r.wasm_fitting_quants(repo)))
        }
        "roster_fits_budget" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            with_roster(|r| Ok(r.wasm_fits_budget(repo)))
        }
        "roster_sort_rungs" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let mode = req
                .get("mode")
                .and_then(Value::as_str)
                .ok_or("missing mode")?;
            let rungs = req.get("rungs").ok_or("missing rungs")?;
            let room = req.get("room").and_then(Value::as_f64);
            with_roster(|r| r.wasm_sort_rungs(repo, mode, rungs, room))
        }
        "roster_can_offload" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let rung = req.get("rung").filter(|v| !v.is_null());
            let kind = req
                .get("kind")
                .and_then(Value::as_str)
                .ok_or("missing kind")?;
            let runtime_only = req
                .get("runtime_only")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            with_roster(|r| Ok(r.wasm_can_offload(repo, rung, kind, runtime_only)))
        }
        "roster_placement" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let rung = req.get("rung").filter(|v| !v.is_null());
            let room = req.get("room").and_then(Value::as_f64);
            let opts = req.get("opts").filter(|v| !v.is_null());
            with_roster(|r| Ok(r.wasm_placement(repo, rung, room, opts)))
        }
        "roster_kv_gib" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let ctx = req.get("ctx").and_then(Value::as_f64).unwrap_or(0.0);
            with_roster(|r| Ok(r.wasm_kv_gib(repo, ctx)))
        }
        "roster_fit_context" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let exp = req.get("exp").filter(|v| !v.is_null());
            with_roster(|r| Ok(r.wasm_fit_context(repo, exp)))
        }
        "roster_perf" => with_roster(|r| Ok(r.wasm_perf(req))),
        "roster_curve" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let rung = req.get("rung").filter(|v| !v.is_null());
            let has_rung = req
                .get("has_rung")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            with_roster(|r| Ok(r.wasm_curve(repo, rung, has_rung)))
        }
        "roster_retention" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let bpw = req
                .get("bpw")
                .and_then(Value::as_f64)
                .ok_or("missing bpw")?;
            let rung = req.get("rung").filter(|v| !v.is_null());
            let has_rung = req
                .get("has_rung")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let use_default_fit = req
                .get("use_default_fit")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            with_roster(|r| Ok(r.wasm_retention(repo, bpw, rung, has_rung, use_default_fit)))
        }
        "roster_retention_bpw" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let rung = req.get("rung").filter(|v| !v.is_null());
            with_roster(|r| Ok(r.wasm_retention_bpw(repo, rung)))
        }
        "roster_retention_param" => {
            let bpw = req
                .get("bpw")
                .and_then(Value::as_f64)
                .ok_or("missing bpw")?;
            let n_eff = req.get("n_eff").and_then(Value::as_f64).unwrap_or(32.0);
            with_roster(|r| Ok(json!(r.retention_param(bpw, n_eff))))
        }
        "roster_rung_keeps" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let exp = req.get("exp").filter(|v| !v.is_null());
            with_roster(|r| Ok(r.wasm_rung_keeps(repo, exp)))
        }
        "roster_facet" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let key = req
                .get("key")
                .and_then(Value::as_str)
                .ok_or("missing key")?;
            let kind = req
                .get("kind")
                .and_then(Value::as_str)
                .ok_or("missing kind")?;
            let exp = req.get("exp").filter(|v| !v.is_null());
            with_roster_mut(|r| Ok(r.wasm_facet(repo, key, kind, exp)))
        }
        "roster_score" => {
            let repo = req
                .get("repo")
                .and_then(Value::as_str)
                .ok_or("missing repo")?;
            let exp = req.get("exp").filter(|v| !v.is_null());
            with_roster_mut(|r| Ok(r.wasm_score(repo, exp)))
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
