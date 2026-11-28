//! the value semantics the generator was written in, so the port writes the
//! same bytes: python truthiness and equality over json values, and python's
//! spelling of a float, a `%g` and a `json.dumps`.

use serde_json::{Map, Value};

pub static NULL: Value = Value::Null;

/// `v[key]`, or null where v is not a mapping or has no such key.
pub fn get<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or(&NULL)
}

pub fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// `a or b`: the first truthy value, else the last.
pub fn or<'a>(a: &'a Value, b: &'a Value) -> &'a Value {
    if truthy(a) { a } else { b }
}

pub fn num(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        Value::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
        _ => None,
    }
}

pub fn str_of(v: &Value) -> Option<&str> {
    v.as_str()
}

pub fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or(&[])
}

pub fn map(v: &Value) -> Option<&Map<String, Value>> {
    v.as_object()
}

/// python's `==`: a number equals a number of the other type, a bool is 0 or 1.
pub fn eq(a: &Value, b: &Value) -> bool {
    match (num(a), num(b)) {
        (Some(x), Some(y)) if !(a.is_string() || b.is_string()) => x == y,
        _ => a == b,
    }
}

/// `repr(float)`: the shortest round trip, `.0` on an integral value, and an
/// exponent outside [1e-4, 1e16).
pub fn float(x: f64) -> String {
    if !x.is_finite() {
        return if x.is_nan() {
            "nan".into()
        } else if x > 0.0 {
            "inf".into()
        } else {
            "-inf".into()
        };
    }
    let a = x.abs();
    if a != 0.0 && !(1e-4..1e16).contains(&a) {
        return exponent(&format!("{:e}", x));
    }
    if x == x.trunc() {
        format!("{:.1}", x)
    } else {
        format!("{}", x)
    }
}

/// rust's `1.5e-7` as python's `1.5e-07`.
fn exponent(s: &str) -> String {
    let (mant, exp) = s.split_once('e').unwrap_or((s, "0"));
    let (sign, digits) = exp
        .strip_prefix('-')
        .map(|d| ("-", d))
        .unwrap_or(("+", exp));
    format!("{}e{}{:0>2}", mant, sign, digits)
}

/// `str(v)` for a scalar the way python prints it inside `%s`.
pub fn show(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(b) => {
            if *b {
                "True".into()
            } else {
                "False".into()
            }
        }
        Value::Number(n) if n.is_f64() => float(n.as_f64().unwrap_or(0.0)),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => dumps(other),
    }
}

/// `"%g" % x`: six significant digits, trailing zeros dropped.
pub fn g(x: f64) -> String {
    if x == 0.0 {
        return "0".into();
    }
    let exp = x.abs().log10().floor() as i32;
    let sci = format!("{:.5e}", x);
    let (mant, e) = sci.split_once('e').unwrap_or((&sci, "0"));
    let e: i32 = e.parse().unwrap_or(exp);
    if !(-4..6).contains(&e) {
        let mant = trim_zeros(mant);
        return format!("{}e{}{:02}", mant, if e < 0 { "-" } else { "+" }, e.abs());
    }
    let decimals = (5 - e).max(0) as usize;
    trim_zeros(&format!("{:.*}", decimals, x)).to_string()
}

fn trim_zeros(s: &str) -> &str {
    if s.contains('.') {
        s.trim_end_matches('0').trim_end_matches('.')
    } else {
        s
    }
}

/// `round(x, n)` closely enough for a factor printed through `%g`.
pub fn round(x: f64, n: usize) -> f64 {
    format!("{:.*}", n, x).parse().unwrap_or(x)
}

/// `json.dumps(v)`: ascii only, `", "` and `": "` between items.
pub fn dumps(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) if n.is_f64() => float(n.as_f64().unwrap_or(0.0)),
        Value::Number(n) => n.to_string(),
        Value::String(s) => quote(s),
        Value::Array(a) => format!("[{}]", a.iter().map(dumps).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!("{}: {}", quote(k), dumps(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || (c as u32) > 0x7e => {
                let mut buf = [0u16; 2];
                for unit in c.encode_utf16(&mut buf) {
                    out.push_str(&format!("\\u{:04x}", unit));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn floats_print_the_way_python_prints_them() {
        assert_eq!(float(1.0), "1.0");
        assert_eq!(float(0.95), "0.95");
        assert_eq!(float(1.05), "1.05");
        assert_eq!(float(1.5e-7), "1.5e-07");
        assert_eq!(float(1e16), "1e+16");
        assert_eq!(show(&json!(262144)), "262144");
    }

    #[test]
    fn percent_g_keeps_six_digits() {
        assert_eq!(g(1.0), "1");
        assert_eq!(g(0.5), "0.5");
        assert_eq!(g(2.6667), "2.6667");
        assert_eq!(g(1234567.0), "1.23457e+06");
        assert_eq!(g(0.0001), "0.0001");
    }

    #[test]
    fn dumps_is_ascii_with_spaced_separators() {
        assert_eq!(dumps(&json!(["a", "b"])), "[\"a\", \"b\"]");
        assert_eq!(dumps(&json!("caf\u{e9}")), "\"caf\\u00e9\"");
        assert_eq!(dumps(&json!(false)), "false");
    }

    #[test]
    fn a_number_equals_its_other_type() {
        assert!(eq(&json!(1.0), &json!(1)));
        assert!(!eq(&json!("1"), &json!(1)));
    }
}
