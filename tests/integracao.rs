use ara1079::grafico::chart_svg;
use ara1079::json::parse_scenarios;
use ara1079::nucleo::{
    deflection_limit_mm, deflection_mm, demo_scenarios, simulate, simulate_one, stress_mpa,
    summary_json, verdict, Scenario,
};
use ara1079::web::PAGE;

fn sc(name: &str, load_t: f64, span_m: f64, wind_kmh: f64) -> Scenario {
    Scenario { name: name.into(), load_t, span_m, wind_kmh }
}

#[test]
fn demo_ranking() {
    let s = simulate(&demo_scenarios()).unwrap();
    assert_eq!(s.count, 5);
    assert_eq!(s.worst, "Overload Test");
    assert_eq!(s.ranking[0].verdict, "over_limit");
    assert_eq!(s.over_limit, 1);
    assert!(s.ranking[0].utilization_pct > s.ranking[4].utilization_pct);
    assert_eq!(s.ranking[4].verdict, "comfortable");
}

#[test]
fn model_monotonic_and_known_values() {
    // More load / longer span / stronger wind never helps.
    assert!(deflection_mm(60.0, 40.0, 50.0) > deflection_mm(30.0, 40.0, 50.0));
    assert!(deflection_mm(30.0, 60.0, 50.0) > deflection_mm(30.0, 30.0, 50.0));
    assert!(deflection_mm(30.0, 40.0, 120.0) > deflection_mm(30.0, 40.0, 20.0));
    assert!(stress_mpa(60.0, 40.0, 50.0) > stress_mpa(30.0, 40.0, 50.0));
    // Span-cubed deflection: doubling the span multiplies vertical sag ~8x.
    let ratio = deflection_mm(10.0, 60.0, 0.0) / deflection_mm(10.0, 30.0, 0.0);
    assert!((ratio - 8.0).abs() < 0.05, "ratio {ratio}");
    assert_eq!(deflection_limit_mm(50.0), 200.0);
    assert_eq!(stress_mpa(0.0, 40.0, 0.0), 0.0);
}

#[test]
fn verdict_thresholds() {
    assert_eq!(verdict(10.0), "comfortable");
    assert_eq!(verdict(54.99), "comfortable");
    assert_eq!(verdict(55.0), "watch");
    assert_eq!(verdict(80.0), "near_limit");
    assert_eq!(verdict(100.0), "over_limit");
    let calm = simulate_one(&sc("calm", 10.0, 20.0, 10.0)).unwrap();
    assert_eq!(calm.verdict, "comfortable");
    assert!(calm.actions.contains(&"keep_monitoring"));
    let storm = simulate_one(&sc("storm", 90.0, 50.0, 110.0)).unwrap();
    assert_eq!(storm.verdict, "over_limit");
    assert!(storm.actions.contains(&"reduce_load"));
    assert!(storm.actions.contains(&"wind_alert"));
}

#[test]
fn errors() {
    assert!(simulate(&[]).is_err());
    assert!(simulate_one(&sc("", 10.0, 20.0, 10.0)).is_err());
    assert!(simulate_one(&sc("x", 201.0, 20.0, 10.0)).is_err());
    assert!(simulate_one(&sc("x", 10.0, 4.0, 10.0)).is_err());
    assert!(simulate_one(&sc("x", 10.0, 121.0, 10.0)).is_err());
    assert!(simulate_one(&sc("x", 10.0, 20.0, 201.0)).is_err());
    assert!(simulate_one(&sc("x", f64::NAN, 20.0, 10.0)).is_err());
    assert!(parse_scenarios("{}").is_err());
    assert!(parse_scenarios("{\"scenarios\":[{\"name\":\"x\"}]}").is_err());
}

#[test]
fn parse_example_single_and_json() {
    let raw = std::fs::read_to_string("exemplo/cenarios.json").unwrap();
    let scenarios = parse_scenarios(&raw).unwrap();
    assert_eq!(scenarios.len(), 5);
    let s = simulate(&scenarios).unwrap();
    assert!(summary_json(&s).contains("\"worst\":\"Overload Test\""));
    // Single-object form used by the sliders.
    let one = parse_scenarios("{\"load_t\":45,\"span_m\":38,\"wind_kmh\":65}").unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].load_t, 45.0);
    let r = simulate_one(&one[0]).unwrap();
    assert!(r.deflection_mm > 0.0 && r.stress_mpa > 0.0 && r.utilization_pct > 0.0);
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_scenarios()), chart_svg(&demo_scenarios()));
    assert!(chart_svg(&demo_scenarios()).contains("Overload Test"));
    assert!(chart_svg(&demo_scenarios()).contains("100%"));
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1079-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
        "type=\"range\"", "id=\"load\"", "id=\"span\"", "id=\"wind\"",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Every dictionary key must exist in all three languages.
    for key in [
        "title", "subtitle", "lab", "load", "span", "wind", "hint", "deflection",
        "stress", "utilization", "presets", "model", "modeltext", "limits", "try",
        "simulate", "comfortable", "watch", "near_limit", "over_limit", "reduce_load",
        "wind_alert", "ok", "err",
    ] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif", "10790"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
