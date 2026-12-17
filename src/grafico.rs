use crate::nucleo::{simulate, Scenario};

/// Utilisation bars per demo scenario, deterministic byte-for-byte.
pub fn chart_svg(scenarios: &[Scenario]) -> String {
    let s = simulate(scenarios).expect("demo scenarios are valid");
    let colors = |v: &str| match v {
        "over_limit" => "#ef4444",
        "near_limit" => "#f97316",
        "watch" => "#facc15",
        _ => "#a78bfa",
    };
    let mut out = String::new();
    out.push_str("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 460\" role=\"img\" aria-label=\"Bridge utilisation by scenario\">\n");
    out.push_str("<rect width=\"880\" height=\"460\" fill=\"#160b26\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#f5f0ff\">ARA 1079 — Bridge utilisation by scenario (%)</text>\n");
    // 100% reference line: bars map 0..140% onto 240..760 px.
    let x100 = 240.0 + 100.0 / 140.0 * 520.0;
    out.push_str(&format!(
        "<line x1=\"{:.1}\" y1=\"70\" x2=\"{:.1}\" y2=\"420\" stroke=\"#ef4444\" stroke-width=\"2\" stroke-dasharray=\"6 5\"/><text x=\"{:.1}\" y=\"66\" font-family=\"monospace\" font-size=\"14\" fill=\"#fca5a5\">100%</text>\n",
        x100, x100, x100 - 14.0
    ));
    for (i, r) in s.ranking.iter().enumerate() {
        let y = 86 + i * 64;
        let w = (r.utilization_pct.min(140.0)) / 140.0 * 520.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#ddd6fe\">{}</text>",
            y + 22, r.name
        ));
        out.push_str(&format!(
            "<rect x=\"240\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>",
            y, w, colors(r.verdict)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.2}% {}</text>\n",
            252.0 + w, y + 22, r.utilization_pct, r.verdict
        ));
    }
    out.push_str("</svg>\n");
    out
}
