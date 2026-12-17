//! Minimal JSON helpers (no external crates): parse scenario objects, escape strings.
use crate::nucleo::Scenario;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(rest[..end].to_string())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E') {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

fn scenario_from(obj: &str, default_name: &str) -> Result<Scenario, String> {
    Ok(Scenario {
        name: field_str(obj, "name").unwrap_or_else(|| default_name.to_string()),
        load_t: field_num(obj, "load_t").ok_or("missing load_t")?,
        span_m: field_num(obj, "span_m").ok_or("missing span_m")?,
        wind_kmh: field_num(obj, "wind_kmh").ok_or("missing wind_kmh")?,
    })
}

/// Parse {"scenarios":[{...}, ...]}, a bare array, or a single
/// {"name":...,"load_t":...,"span_m":...,"wind_kmh":...} object (sliders).
pub fn parse_scenarios(input: &str) -> Result<Vec<Scenario>, String> {
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if obj.contains("\"load_t\"") {
                            out.push(scenario_from(obj, "Scenario")?);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        // Single top-level object.
        if input.contains("\"load_t\"") {
            out.push(scenario_from(input, "Custom scenario")?);
        }
    }
    if out.is_empty() {
        return Err("no scenarios found".into());
    }
    Ok(out)
}
