//! deterministic local symlink paths pointing into the huggingface hub cache.
//!
//! `aimbot generate` writes stable `${models_dir}/owner/repo/<name>` paths so
//! servers launch directly with no runtime wrapper and configs never churn when
//! a repo updates to a new snapshot commit hash. `aimbot prefetch` and
//! `aimbot link` keep those symlinks pointed at the cached snapshot files.

use crate::py::{get, show};
use serde_json::Value;

pub const MODELS_DIR_MACRO: &str = "models_dir";
pub const DEFAULT_MODELS_REL: &str = ".cache/aimbot/models";
const HF_SCHEME: &str = "hf://";
const WEIGHT_EXTS: [&str; 3] = [".gguf", ".safetensors", ".bin"];

fn has_weight_ext(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    WEIGHT_EXTS.iter().any(|ext| lower.ends_with(ext))
}

fn is_scale(s: &str) -> bool {
    !s.is_empty() && s.parse::<f64>().is_ok_and(f64::is_finite)
}

/// whether a bare stem is a quantization tag (e.g. `Q8_0`, `UD-Q6_K_XL`, `BF16`)
/// rather than a model filename (e.g. `titanet-large`).
pub fn is_quant_tag(stem: &str) -> bool {
    if stem.is_empty() || stem.contains('/') {
        return false;
    }
    let upper = stem.to_ascii_uppercase();
    let core = upper
        .strip_prefix("UD-")
        .or_else(|| upper.strip_prefix("AD-"))
        .unwrap_or(&upper);
    if matches!(
        core,
        "F16" | "BF16" | "F32" | "FP8" | "MXFP4" | "MXFP4_MOE" | "NVFP4"
    ) {
        return true;
    }
    let rest = core
        .strip_prefix("IQ")
        .or_else(|| core.strip_prefix('Q'))
        .unwrap_or("");
    let mut chars = rest.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    first.is_ascii_digit() && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// split `<prefix>-00001-of-00006.gguf` into `(prefix, part, total, ext)`.
pub fn parse_shard_fragment(frag: &str) -> Option<(&str, usize, usize, &str)> {
    let dot = frag.rfind('.')?;
    let body = &frag[..dot];
    if body.len() < 15 {
        return None;
    }
    let suffix = &body[body.len() - 15..];
    let b = suffix.as_bytes();
    if b[0] != b'-' || &b[6..10] != b"-of-" {
        return None;
    }
    let part: usize = std::str::from_utf8(&b[1..6]).ok()?.parse().ok()?;
    let total: usize = std::str::from_utf8(&b[10..15]).ok()?.parse().ok()?;
    if total <= 1 || part == 0 || part > total {
        return None;
    }
    Some((&body[..body.len() - 15], part, total, &frag[dot..]))
}

/// glob matching every shard of a split GGUF reference (`...-*-of-00006.gguf`).
pub fn shard_glob(frag: &str) -> Option<String> {
    let (prefix, _, total, ext) = parse_shard_fragment(frag)?;
    Some(format!("{}-*-of-{:05}{}", prefix, total, ext))
}

/// every sibling shard path for a split GGUF reference, or `[frag]` for a single file.
pub fn shard_siblings(frag: &str) -> Vec<String> {
    match parse_shard_fragment(frag) {
        Some((prefix, _, total, ext)) => (1..=total)
            .map(|i| format!("{}-{:05}-of-{:05}{}", prefix, i, total, ext))
            .collect(),
        None => vec![frag.to_string()],
    }
}

/// relative path under `models_dir` for one `(repo, fragment)` reference.
pub fn link_rel(repo: &str, fragment: &str) -> String {
    if fragment.is_empty() {
        return repo.to_string();
    }
    if has_weight_ext(fragment) {
        format!("{}/{}", repo, fragment)
    } else {
        format!("{}/{}.gguf", repo, fragment)
    }
}

/// llama-swap macro path `${models_dir}/<owner>/<repo>/<link_name>`.
pub fn swap_path(repo: &str, fragment: &str) -> String {
    format!("${{{}}}/{}", MODELS_DIR_MACRO, link_rel(repo, fragment))
}

/// rewrite every `hf://owner/repo[:fragment[:scale]]` token in `text` to its
/// stable `${models_dir}/...` path, preserving any trailing `:scale`.
pub fn rewrite_hf_uris(text: &str) -> String {
    if !text.contains(HF_SCHEME) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find(HF_SCHEME) {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + HF_SCHEME.len()..];
        let end = after
            .find(|c: char| c.is_whitespace() || c == ',')
            .unwrap_or(after.len());
        let item = &after[..end];
        let (ref_part, scale) = match item.rsplit_once(':') {
            Some((head, tail)) if head.matches(':').count() == 1 && is_scale(tail) => {
                (head, Some(tail))
            }
            _ => (item, None),
        };
        let (repo, frag) = ref_part.split_once(':').unwrap_or((ref_part, ""));
        if repo.contains('/') {
            out.push_str(&swap_path(repo, frag));
            if let Some(s) = scale {
                out.push(':');
                out.push_str(s);
            }
        } else {
            out.push_str(HF_SCHEME);
            out.push_str(item);
        }
        rest = &after[end..];
    }
    out.push_str(rest);
    out
}

/// inverse of `swap_path`: recover `(repo, fragment)` from an expanded or
/// unexpanded `${models_dir}/owner/repo/<name>[:scale]` token.
pub fn parse_link_path(item: &str, models_dir: Option<&str>) -> Option<(String, String)> {
    let raw = match item.rsplit_once(':') {
        Some((head, tail)) if is_scale(tail) => head,
        _ => item,
    };
    let macro_prefix = format!("${{{}}}/", MODELS_DIR_MACRO);
    let rel = raw.strip_prefix(&macro_prefix).or_else(|| {
        let dir = models_dir?.trim_end_matches('/');
        if dir.is_empty() {
            return None;
        }
        raw.strip_prefix(dir)?.strip_prefix('/')
    })?;
    let mut parts = rel.splitn(3, '/');
    let owner = parts.next().filter(|s| !s.is_empty())?;
    let name = parts.next().filter(|s| !s.is_empty())?;
    if owner == "audiocpp" {
        return None;
    }
    let repo = format!("{}/{}", owner, name);
    let frag = match parts.next() {
        None | Some("") => String::new(),
        Some(rest) => {
            if !rest.contains('/')
                && let Some(stem) = rest
                    .strip_suffix(".gguf")
                    .or_else(|| rest.strip_suffix(".GGUF"))
                && is_quant_tag(stem)
            {
                stem.to_string()
            } else {
                rest.to_string()
            }
        }
    };
    Some((repo, frag))
}

/// the `models_dir` macro value emitted for a host config.
pub fn host_models_dir(cfg: &Value) -> String {
    let vars = get(cfg, "vars");
    if let Some(explicit) = vars.get(MODELS_DIR_MACRO).and_then(Value::as_str)
        && !explicit.is_empty()
    {
        let mut out = explicit.to_string();
        for (k, v) in vars.as_object().into_iter().flatten() {
            out = out.replace(&format!("${{{}}}", k), &show(v));
        }
        return out;
    }
    if let Some(home) = vars.get("home").and_then(Value::as_str)
        && !home.is_empty()
    {
        return format!("{}/{}", home.trim_end_matches('/'), DEFAULT_MODELS_REL);
    }
    if let Ok(p) = std::env::var("AIMBOT_MODELS_DIR")
        && !p.is_empty()
    {
        return p;
    }
    if let Ok(xdg) = std::env::var("XDG_CACHE_HOME")
        && !xdg.is_empty()
    {
        return format!("{}/aimbot/models", xdg.trim_end_matches('/'));
    }
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        return format!("{}/{}", home.trim_end_matches('/'), DEFAULT_MODELS_REL);
    }
    DEFAULT_MODELS_REL.to_string()
}

/// filename-safe stem for static per-model files under `models_dir/audiocpp/`.
pub fn safe_filename(served: &str) -> String {
    served
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_quant_tags_exact_files_subdirs_and_scales() {
        let dir = "/home/user/.cache/aimbot/models";
        let cases = [
            ("unsloth/Z-Image-Turbo-GGUF", "Q8_0"),
            (
                "khimaros/unsloth-Qwen3.8-Flash-Next-hierophant-LoRA-GGUF",
                "UD-Q6_K_XL",
            ),
            (
                "Comfy-Org/MiniMax-H3-Image",
                "vae/minimax_h3_image_vae_fp16.safetensors",
            ),
            ("cstr/titanet-large-GGUF", "titanet-large.gguf"),
            ("ggml-org/whisper-vad", "ggml-silero-v6.2.0.bin"),
            (
                "leejet/MiniMax-H3-GGUF",
                "qwen3vl_32b_minimax_h3-Q4_K_M.gguf",
            ),
        ];
        for (repo, frag) in cases {
            let p = swap_path(repo, frag).replace("${models_dir}", dir);
            assert_eq!(
                parse_link_path(&p, Some(dir)),
                Some((repo.to_string(), frag.to_string())),
                "failed round-trip for {} : {} via {}",
                repo,
                frag,
                p
            );
            let scaled = format!("{}:0.75", p);
            assert_eq!(
                parse_link_path(&scaled, Some(dir)),
                Some((repo.to_string(), frag.to_string()))
            );
        }
    }

    #[test]
    fn rewrites_hf_uris_including_comma_scaled_lists() {
        let got = rewrite_hf_uris("--lora-scaled hf://a/L:lora/x.gguf:1.25,hf://a/L:Q8_0:0.5");
        assert_eq!(
            got,
            "--lora-scaled ${models_dir}/a/L/lora/x.gguf:1.25,${models_dir}/a/L/Q8_0.gguf:0.5"
        );
    }
}
