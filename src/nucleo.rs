//! Core of ARA 1079 Bridge Lab: a deterministic, educational bridge model.
//!
//! Simplified model (NOT structural design):
//! - vertical deflection grows with load and with the cube of the span
//!   (the classic beam behaviour), plus a lateral wind component that
//!   grows with the square of wind speed;
//! - estimated stress grows with load x span plus a wind term;
//! - utilisation is the worst of stress / 355 MPa (a common steel yield
//!   reference) and deflection / (span / 250, a common serviceability
//!   reference). Real bridges need professional structural calculation.

#[derive(Debug, Clone, PartialEq)]
pub struct Scenario {
    pub name: String,
    pub load_t: f64,
    pub span_m: f64,
    pub wind_kmh: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Result1079 {
    pub name: String,
    pub load_t: f64,
    pub span_m: f64,
    pub wind_kmh: f64,
    pub deflection_mm: f64,
    pub deflection_limit_mm: f64,
    pub stress_mpa: f64,
    pub utilization_pct: f64,
    pub verdict: &'static str, // comfortable|watch|near_limit|over_limit
    pub dominant: &'static str, // stress|deflection
    pub actions: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_utilization: f64,
    pub over_limit: usize,
    pub worst: String,
    pub ranking: Vec<Result1079>,
}

pub const STRESS_LIMIT_MPA: f64 = 355.0;

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Vertical + wind deflection magnitude, in millimetres.
pub fn deflection_mm(load_t: f64, span_m: f64, wind_kmh: f64) -> f64 {
    let vertical = 0.000022 * load_t * span_m.powi(3);
    let lateral = 0.000025 * wind_kmh.powi(2) * span_m;
    round2((vertical * vertical + lateral * lateral).sqrt())
}

/// Estimated peak stress, in MPa.
pub fn stress_mpa(load_t: f64, span_m: f64, wind_kmh: f64) -> f64 {
    round2(0.10 * load_t * span_m + 0.002 * wind_kmh.powi(2))
}

/// Serviceability reference: span / 250, in millimetres.
pub fn deflection_limit_mm(span_m: f64) -> f64 {
    round2(span_m * 1000.0 / 250.0)
}

pub fn verdict(utilization_pct: f64) -> &'static str {
    if utilization_pct >= 100.0 {
        "over_limit"
    } else if utilization_pct >= 80.0 {
        "near_limit"
    } else if utilization_pct >= 55.0 {
        "watch"
    } else {
        "comfortable"
    }
}

pub fn actions_for(verdict: &str, dominant: &str, wind_kmh: f64) -> Vec<&'static str> {
    let mut out = Vec::new();
    match verdict {
        "over_limit" => {
            out.push("reduce_load");
            out.push("close_experiment");
        }
        "near_limit" => {
            out.push("reduce_load");
            out.push("inspect_deck");
        }
        "watch" => out.push("inspect_deck"),
        _ => out.push("keep_monitoring"),
    }
    if dominant == "deflection" && verdict != "comfortable" {
        out.push("stiffen_deck");
    }
    if dominant == "stress" && verdict != "comfortable" {
        out.push("reinforce_girder");
    }
    if wind_kmh >= 90.0 {
        out.push("wind_alert");
    }
    out
}

pub fn simulate_one(s: &Scenario) -> Result<Result1079, String> {
    if s.name.trim().is_empty() {
        return Err("scenario without name".into());
    }
    for v in [s.load_t, s.span_m, s.wind_kmh] {
        if !v.is_finite() {
            return Err(format!("non-finite value in {}", s.name));
        }
    }
    if !(0.0..=200.0).contains(&s.load_t) {
        return Err(format!("load_t out of 0..200 in {}", s.name));
    }
    if !(5.0..=120.0).contains(&s.span_m) {
        return Err(format!("span_m out of 5..120 in {}", s.name));
    }
    if !(0.0..=200.0).contains(&s.wind_kmh) {
        return Err(format!("wind_kmh out of 0..200 in {}", s.name));
    }
    let defl = deflection_mm(s.load_t, s.span_m, s.wind_kmh);
    let limit = deflection_limit_mm(s.span_m);
    let stress = stress_mpa(s.load_t, s.span_m, s.wind_kmh);
    let stress_util = stress / STRESS_LIMIT_MPA * 100.0;
    let defl_util = defl / limit * 100.0;
    let utilization = round2(stress_util.max(defl_util));
    let dominant = if stress_util >= defl_util { "stress" } else { "deflection" };
    let v = verdict(utilization);
    Ok(Result1079 {
        name: s.name.clone(),
        load_t: s.load_t,
        span_m: s.span_m,
        wind_kmh: s.wind_kmh,
        deflection_mm: defl,
        deflection_limit_mm: limit,
        stress_mpa: stress,
        utilization_pct: utilization,
        verdict: v,
        dominant,
        actions: actions_for(v, dominant, s.wind_kmh),
    })
}

pub fn simulate(scenarios: &[Scenario]) -> Result<Summary, String> {
    if scenarios.is_empty() {
        return Err("no scenarios".into());
    }
    let mut ranking = Vec::new();
    for s in scenarios {
        ranking.push(simulate_one(s)?);
    }
    ranking.sort_by(|a, b| b.utilization_pct.partial_cmp(&a.utilization_pct).unwrap());
    let mean = round2(
        ranking.iter().map(|r| r.utilization_pct).sum::<f64>() / ranking.len() as f64,
    );
    Ok(Summary {
        count: ranking.len(),
        mean_utilization: mean,
        over_limit: ranking.iter().filter(|r| r.verdict == "over_limit").count(),
        worst: ranking[0].name.clone(),
        ranking,
    })
}

pub fn demo_scenarios() -> Vec<Scenario> {
    vec![
        Scenario { name: "Aurora Footbridge".into(), load_t: 20.0, span_m: 30.0, wind_kmh: 45.0 },
        Scenario { name: "Vale Verde Crossing".into(), load_t: 45.0, span_m: 38.0, wind_kmh: 65.0 },
        Scenario { name: "Serra Azul Viaduct".into(), load_t: 70.0, span_m: 48.0, wind_kmh: 90.0 },
        Scenario { name: "Porto Vento Span".into(), load_t: 55.0, span_m: 55.0, wind_kmh: 120.0 },
        Scenario { name: "Overload Test".into(), load_t: 90.0, span_m: 50.0, wind_kmh: 110.0 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|r| {
            let acts: Vec<String> = r.actions.iter().map(|x| format!("\"{}\"", x)).collect();
            format!(
                "{{\"name\":\"{}\",\"load_t\":{},\"span_m\":{},\"wind_kmh\":{},\"deflection_mm\":{},\"deflection_limit_mm\":{},\"stress_mpa\":{},\"stress_limit_mpa\":{},\"utilization_pct\":{},\"verdict\":\"{}\",\"dominant\":\"{}\",\"actions\":[{}]}}",
                crate::json::escape(&r.name), r.load_t, r.span_m, r.wind_kmh,
                r.deflection_mm, r.deflection_limit_mm, r.stress_mpa, STRESS_LIMIT_MPA,
                r.utilization_pct, r.verdict, r.dominant, acts.join(",")
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1079\",\"date\":\"2026-12-17\",\"count\":{},\"mean_utilization_pct\":{},\"over_limit\":{},\"worst\":\"{}\",\"ranking\":[{}]}}",
        s.count, s.mean_utilization, s.over_limit, crate::json::escape(&s.worst), items.join(",")
    )
}
