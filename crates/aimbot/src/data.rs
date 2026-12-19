//! `aimbot data`: download, verify, inspect, and reset cached `data.json` and
//! `runtime.json` payloads so a host can refresh roster facts without
//! rebuilding the binary.

use crate::write_atomic;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const DEFAULT_REPO: &str = "khimaros/aimbot";
const DEFAULT_RELEASE_BASE: &str = "https://github.com";
const DEFAULT_PAGES_URL: &str = "https://khimaros.github.io/aimbot";
const DATA_FILE: &str = "data.json";
const RUNTIME_FILE: &str = "runtime.json";
const META_FILE: &str = "meta.json";
const SUMS_FILE: &str = "SHA256SUMS";
const HTTP_CONNECT_SECS: u64 = 15;
const HTTP_DOWNLOAD_SECS: u64 = 120;
const MAX_REDIRECTS: usize = 5;

const DATA_USAGE: &str = "usage: aimbot data <update|status|reset> [options]

  update [--tag vX.Y.Z | --pages | --url BASE_URL] [--repo OWNER/REPO]
         [--dir DIR] [--no-verify]
           download and validate data.json + runtime.json into the local cache
  status [--dir DIR] [--json]
           show whether embedded or cached data is active
  reset  [--dir DIR]
           remove cached data files and revert to embedded data";

/// resolve the directory where cached data.json / runtime.json live.
pub fn data_dir(override_dir: Option<&Path>) -> PathBuf {
    if let Some(p) = override_dir {
        return p.to_path_buf();
    }
    if let Some(p) = std::env::var_os("AIMBOT_DATA_DIR").filter(|v| !v.is_empty()) {
        return PathBuf::from(p);
    }
    if let Some(xdg) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
        return PathBuf::from(xdg).join("aimbot");
    }
    #[cfg(windows)]
    if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
        return PathBuf::from(local).join("aimbot");
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default()
        .join(".local/share/aimbot")
}

fn cache_disabled() -> bool {
    matches!(
        std::env::var("AIMBOT_NO_CACHED_DATA")
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str(),
        "1" | "true" | "yes"
    )
}

fn parse_semver(s: &str) -> Option<(u64, u64, u64)> {
    let core = s.trim().strip_prefix('v').unwrap_or(s.trim());
    let mut parts = core.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    let patch = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some((major, minor, patch))
}

fn is_stale_tag(cached_tag: Option<&str>, bin_version: &str) -> bool {
    match (cached_tag.and_then(parse_semver), parse_semver(bin_version)) {
        (Some(c), Some(b)) => c < b,
        _ => false,
    }
}

fn read_meta(dir: &Path) -> Option<Value> {
    let text = std::fs::read_to_string(dir.join(META_FILE)).ok()?;
    serde_json::from_str(&text).ok()
}

fn cached_tag(meta: Option<&Value>) -> Option<&str> {
    meta.and_then(|m| m.get("tag")).and_then(Value::as_str)
}

/// load cached `runtime.json` if present, fresh, and schema-compatible.
pub fn load_cached_runtime() -> Option<Value> {
    load_cached_file(RUNTIME_FILE, Some(aimbot_core::RUNTIME_VERSION))
}

/// load cached `data.json` if present, fresh, and valid json.
pub fn load_cached_roster() -> Option<Value> {
    load_cached_file(DATA_FILE, None)
}

fn load_cached_file(filename: &str, expected_runtime_version: Option<u64>) -> Option<Value> {
    if cache_disabled() {
        return None;
    }
    let dir = data_dir(None);
    let path = dir.join(filename);
    if !path.is_file() {
        return None;
    }
    let meta = read_meta(&dir);
    if is_stale_tag(cached_tag(meta.as_ref()), env!("CARGO_PKG_VERSION")) {
        return None;
    }
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!(
                "warning: ignoring cached {}: {} (using embedded)",
                path.display(),
                e
            );
            return None;
        }
    };
    let val: Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => {
            eprintln!(
                "warning: ignoring invalid cached {}: {} (using embedded)",
                path.display(),
                e
            );
            return None;
        }
    };
    if let Some(want) = expected_runtime_version {
        let got = val.get("version").and_then(Value::as_u64);
        if got != Some(want) {
            eprintln!(
                "warning: cached {} is version {:?}, binary reads {} (using embedded)",
                path.display(),
                got,
                want
            );
            return None;
        }
    }
    Some(val)
}

fn parse_http_url(url: &str) -> Result<(String, String, String), String> {
    let after = url
        .strip_prefix("http://")
        .ok_or_else(|| format!("unsupported url scheme: {}", url))?;
    let (host_port, path) = match after.split_once('/') {
        Some((hp, p)) => (hp.to_string(), format!("/{}", p)),
        None => (after.to_string(), "/".to_string()),
    };
    let addr = if host_port.contains(':') {
        host_port.clone()
    } else {
        format!("{}:80", host_port)
    };
    Ok((host_port, addr, path))
}

struct HttpResponse {
    status: u16,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}

fn http_request_once(url: &str) -> Result<HttpResponse, String> {
    let (host_port, addr, path) = parse_http_url(url)?;
    let sock_addr = addr
        .to_socket_addrs()
        .map_err(|e| format!("{}: {}", url, e))?
        .next()
        .ok_or_else(|| format!("{}: no resolved addresses", url))?;
    let mut stream = TcpStream::connect_timeout(&sock_addr, Duration::from_secs(HTTP_CONNECT_SECS))
        .map_err(|e| format!("{}: {}", url, e))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(HTTP_DOWNLOAD_SECS)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(HTTP_CONNECT_SECS)));
    let req = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        path, host_port
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| format!("{}: {}", url, e))?;
    let mut buf = Vec::new();
    stream
        .read_to_end(&mut buf)
        .map_err(|e| format!("{}: {}", url, e))?;
    let sep = buf
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| format!("{}: malformed http response", url))?;
    let head_str = String::from_utf8_lossy(&buf[..sep]);
    let mut lines = head_str.lines();
    let status: u16 = lines
        .next()
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let mut headers = BTreeMap::new();
    for line in lines {
        if let Some((k, v)) = line.split_once(':') {
            headers.insert(k.trim().to_ascii_lowercase(), v.trim().to_string());
        }
    }
    let body = buf[sep + 4..].to_vec();
    Ok(HttpResponse {
        status,
        headers,
        body,
    })
}

fn resolve_redirect_url(current: &str, location: &str) -> String {
    if location.starts_with("http://") || location.starts_with("https://") {
        return location.to_string();
    }
    if let Some(after) = current.strip_prefix("http://") {
        let origin = after.split('/').next().unwrap_or(after);
        return format!("http://{}{}", origin, location);
    }
    location.to_string()
}

fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    if url.starts_with("https://") {
        let out = Command::new("curl")
            .args([
                "-fsSL",
                "--compressed",
                "--connect-timeout",
                &HTTP_CONNECT_SECS.to_string(),
                "--max-time",
                &HTTP_DOWNLOAD_SECS.to_string(),
                url,
            ])
            .output()
            .map_err(|e| format!("curl {}: {}", url, e))?;
        if !out.status.success() {
            return Err(format!(
                "GET {}: {}",
                url,
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        return Ok(out.stdout);
    }
    let mut cur = url.to_string();
    for _ in 0..=MAX_REDIRECTS {
        let resp = http_request_once(&cur)?;
        if matches!(resp.status, 301 | 302 | 303 | 307 | 308)
            && let Some(loc) = resp.headers.get("location")
        {
            cur = resolve_redirect_url(&cur, loc);
            if cur.starts_with("https://") {
                return fetch_bytes(&cur);
            }
            continue;
        }
        if resp.status != 200 {
            return Err(format!("GET {}: http status {}", cur, resp.status));
        }
        return Ok(resp.body);
    }
    Err(format!("GET {}: too many redirects", url))
}

fn resolve_latest_tag(base: &str, repo: &str) -> Result<String, String> {
    let url = format!("{}/{}/releases/latest", base.trim_end_matches('/'), repo);
    let loc = if url.starts_with("https://") {
        let out = Command::new("curl")
            .args([
                "-fsS",
                "-o",
                "/dev/null",
                "-w",
                "%{redirect_url}",
                "--connect-timeout",
                &HTTP_CONNECT_SECS.to_string(),
                &url,
            ])
            .output()
            .map_err(|e| format!("curl {}: {}", url, e))?;
        if !out.status.success() {
            return Err(format!(
                "resolve latest release {}: {}",
                url,
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    } else {
        let resp = http_request_once(&url)?;
        if !matches!(resp.status, 301 | 302 | 303 | 307 | 308) {
            return Err(format!(
                "GET {}: expected redirect, got {}",
                url, resp.status
            ));
        }
        resp.headers
            .get("location")
            .cloned()
            .ok_or_else(|| format!("GET {}: missing redirect location", url))?
    };
    loc.rsplit_once("/tag/")
        .map(|(_, t)| t.trim_end_matches('/').to_string())
        .filter(|t| !t.is_empty())
        .ok_or_else(|| format!("could not resolve release tag from {}", loc))
}

fn parse_sha256sums(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let Some(hex) = parts.next() else { continue };
        let Some(name) = parts.next() else { continue };
        if hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            let clean = name.trim_start_matches('*');
            out.insert(clean.to_string(), hex.to_ascii_lowercase());
        }
    }
    out
}

/// pure-rust FIPS 180-4 SHA-256 returning lowercase hex.
pub fn sha256_hex(input: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (input.len() as u64).wrapping_mul(8);
    let mut msg = input.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[4 * i..4 * i + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, delta) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(delta);
        }
    }
    let mut hex = String::with_capacity(64);
    for word in h {
        hex.push_str(&format!("{:08x}", word));
    }
    hex
}

struct UpdateOpts {
    tag: Option<String>,
    pages: bool,
    url: Option<String>,
    repo: String,
    dir: Option<PathBuf>,
    no_verify: bool,
}

fn parse_update(argv: &[String]) -> Result<UpdateOpts, String> {
    let mut opts = UpdateOpts {
        tag: None,
        pages: false,
        url: None,
        repo: DEFAULT_REPO.to_string(),
        dir: None,
        no_verify: false,
    };
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        let mut next_val = || {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{} takes a value", a))
        };
        match a.as_str() {
            "--tag" => opts.tag = Some(next_val()?),
            "--pages" => opts.pages = true,
            "--url" => opts.url = Some(next_val()?),
            "--repo" => opts.repo = next_val()?,
            "--dir" => opts.dir = Some(PathBuf::from(next_val()?)),
            "--no-verify" => opts.no_verify = true,
            "-h" | "--help" => return Err(DATA_USAGE.into()),
            other => return Err(format!("unknown argument {}\n\n{}", other, DATA_USAGE)),
        }
    }
    Ok(opts)
}

fn verify_digest(
    sums: &BTreeMap<String, String>,
    name: &str,
    bytes: &[u8],
    required: bool,
) -> Result<String, String> {
    let got = sha256_hex(bytes);
    if let Some(want) = sums.get(name) {
        if &got != want {
            return Err(format!(
                "{}: sha256 mismatch (got {}, expected {})",
                name, got, want
            ));
        }
    } else if required {
        return Err(format!("{}: missing entry in {}", name, SUMS_FILE));
    }
    Ok(got)
}

fn update_cmd(argv: &[String]) -> Result<u8, String> {
    let opts = parse_update(argv)?;
    let (base_url, source, tag, require_sums) = if let Some(u) = opts.url {
        (u.trim_end_matches('/').to_string(), "url", None, false)
    } else if opts.pages {
        (DEFAULT_PAGES_URL.to_string(), "pages", None, false)
    } else {
        let release_base = std::env::var("AIMBOT_RELEASE_BASE_URL")
            .ok()
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| DEFAULT_RELEASE_BASE.to_string());
        let resolved = match opts.tag {
            Some(t) => t,
            None => resolve_latest_tag(&release_base, &opts.repo)?,
        };
        let dl = format!(
            "{}/{}/releases/download/{}",
            release_base.trim_end_matches('/'),
            opts.repo,
            resolved
        );
        (dl, "release", Some(resolved), !opts.no_verify)
    };
    let sums = if opts.no_verify {
        BTreeMap::new()
    } else {
        let sums_url = format!("{}/{}", base_url, SUMS_FILE);
        match fetch_bytes(&sums_url) {
            Ok(b) => parse_sha256sums(&String::from_utf8_lossy(&b)),
            Err(e) if require_sums => return Err(format!("failed to fetch {}: {}", SUMS_FILE, e)),
            Err(_) => BTreeMap::new(),
        }
    };
    let rt_bytes = fetch_bytes(&format!("{}/{}", base_url, RUNTIME_FILE))?;
    let data_bytes = fetch_bytes(&format!("{}/{}", base_url, DATA_FILE))?;
    let rt_sha = verify_digest(&sums, RUNTIME_FILE, &rt_bytes, require_sums)?;
    let data_sha = verify_digest(&sums, DATA_FILE, &data_bytes, require_sums)?;

    let rt_val: Value = serde_json::from_slice(&rt_bytes)
        .map_err(|e| format!("invalid {}: {}", RUNTIME_FILE, e))?;
    let rt_ver = rt_val.get("version").and_then(Value::as_u64);
    if rt_ver != Some(aimbot_core::RUNTIME_VERSION) {
        return Err(format!(
            "downloaded {} is version {:?}, this aimbot binary reads version {}; upgrade the binary",
            RUNTIME_FILE,
            rt_ver,
            aimbot_core::RUNTIME_VERSION
        ));
    }
    let data_val: Value =
        serde_json::from_slice(&data_bytes).map_err(|e| format!("invalid {}: {}", DATA_FILE, e))?;
    aimbot_core::roster::Roster::from_value(&data_val)
        .map_err(|e| format!("incompatible {}: {}", DATA_FILE, e))?;

    let dir = data_dir(opts.dir.as_deref());
    write_atomic(&dir.join(RUNTIME_FILE), &rt_bytes)?;
    write_atomic(&dir.join(DATA_FILE), &data_bytes)?;
    let rt_models = rt_val
        .get("models")
        .and_then(Value::as_object)
        .map(|m| m.len())
        .unwrap_or(0);
    let data_models = data_val
        .get("models")
        .and_then(Value::as_array)
        .map(|m| m.len())
        .unwrap_or(0);
    let meta = json!({
        "source": source,
        "tag": tag,
        "base_url": base_url,
        "runtime_version": aimbot_core::RUNTIME_VERSION,
        "binary_version": env!("CARGO_PKG_VERSION"),
        "models": data_models,
        "runtime_models": rt_models,
        "sha256": {
            RUNTIME_FILE: rt_sha,
            DATA_FILE: data_sha,
        }
    });
    let meta_bytes =
        serde_json::to_string_pretty(&meta).map_err(|e| format!("meta json: {}", e))? + "\n";
    write_atomic(&dir.join(META_FILE), meta_bytes.as_bytes())?;
    let label = tag.as_deref().unwrap_or(source);
    println!(
        "updated {} ({}): {} roster models, {} runtime models",
        dir.display(),
        label,
        data_models,
        rt_models
    );
    Ok(0)
}

fn status_cmd(argv: &[String]) -> Result<u8, String> {
    let (mut dir_override, mut as_json) = (None, false);
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--dir" => {
                dir_override = Some(PathBuf::from(
                    it.next().ok_or_else(|| "--dir takes a value".to_string())?,
                ))
            }
            "--json" => as_json = true,
            "-h" | "--help" => return Err(DATA_USAGE.into()),
            other => return Err(format!("unknown argument {}\n\n{}", other, DATA_USAGE)),
        }
    }
    let dir = data_dir(dir_override.as_deref());
    let has_rt = dir.join(RUNTIME_FILE).is_file();
    let has_data = dir.join(DATA_FILE).is_file();
    let meta = read_meta(&dir);
    let tag = cached_tag(meta.as_ref()).map(str::to_string);
    let stale = is_stale_tag(tag.as_deref(), env!("CARGO_PKG_VERSION"));
    let active = if !cache_disabled() && has_rt && has_data && !stale {
        "cached"
    } else {
        "embedded"
    };
    let payload = json!({
        "active": active,
        "binary_version": env!("CARGO_PKG_VERSION"),
        "runtime_version": aimbot_core::RUNTIME_VERSION,
        "data_dir": dir.display().to_string(),
        "cached_files": {
            RUNTIME_FILE: has_rt,
            DATA_FILE: has_data,
        },
        "tag": tag,
        "source": meta.as_ref().and_then(|m| m.get("source")).cloned().unwrap_or(Value::Null),
        "stale": stale,
    });
    if as_json {
        println!(
            "{}",
            serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".into())
        );
    } else {
        println!(
            "active: {} (binary {}, dir {})",
            active,
            env!("CARGO_PKG_VERSION"),
            dir.display()
        );
        if let Some(t) = tag {
            let note = if stale { " [stale, ignored]" } else { "" };
            println!("cached tag: {}{}", t, note);
        }
    }
    Ok(0)
}

fn reset_cmd(argv: &[String]) -> Result<u8, String> {
    let mut dir_override = None;
    let mut it = argv.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--dir" => {
                dir_override = Some(PathBuf::from(
                    it.next().ok_or_else(|| "--dir takes a value".to_string())?,
                ))
            }
            "-h" | "--help" => return Err(DATA_USAGE.into()),
            other => return Err(format!("unknown argument {}\n\n{}", other, DATA_USAGE)),
        }
    }
    let dir = data_dir(dir_override.as_deref());
    let mut removed = 0usize;
    for name in [RUNTIME_FILE, DATA_FILE, META_FILE] {
        let p = dir.join(name);
        if p.exists() {
            std::fs::remove_file(&p).map_err(|e| format!("{}: {}", p.display(), e))?;
            removed += 1;
        }
    }
    println!(
        "removed {} cached file(s) from {} (using embedded data)",
        removed,
        dir.display()
    );
    Ok(0)
}

pub fn run(argv: &[String]) -> Result<u8, String> {
    match argv.first().map(String::as_str) {
        Some("update") => update_cmd(&argv[1..]),
        Some("status") => status_cmd(&argv[1..]),
        Some("reset") => reset_cmd(&argv[1..]),
        None | Some("-h" | "--help") => {
            println!("{}", DATA_USAGE);
            Ok(0)
        }
        Some(other) => Err(format!("unknown data command {}\n\n{}", other, DATA_USAGE)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_nist_vectors() {
        assert_eq!(
            sha256_hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn semver_staleness_compares_numeric_tuples() {
        assert!(is_stale_tag(Some("v0.1.0"), "0.2.0"));
        assert!(is_stale_tag(Some("v0.2.9"), "0.2.10"));
        assert!(!is_stale_tag(Some("v0.2.0"), "0.2.0"));
        assert!(!is_stale_tag(Some("v0.3.0"), "0.2.0"));
        assert!(!is_stale_tag(None, "0.2.0"));
    }
}
