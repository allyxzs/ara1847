//! Deterministic SVG bar chart of the demo scores.
use crate::nucleo::{demo_report, CHART_TITLE};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

pub fn chart_svg() -> String {
    let r = demo_report().expect("demo is valid");
    let h = 90 + r.items.len() * 44;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {h}\" width=\"760\" height=\"{h}\">\n<rect width=\"760\" height=\"{h}\" fill=\"#0b1220\"/>\n<text x=\"36\" y=\"44\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\" fill=\"#e8eef8\">{}</text>\n",
        esc(CHART_TITLE)
    );
    for (i, it) in r.items.iter().enumerate() {
        let y = 70 + i * 44;
        out.push_str(&format!(
            "<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#c7d3e6\">{}</text>\n<rect x=\"270\" y=\"{y}\" width=\"420\" height=\"20\" rx=\"10\" fill=\"#1e293b\"/>\n<rect x=\"270\" y=\"{y}\" width=\"{}\" height=\"20\" rx=\"10\" fill=\"#fbbf24\"/>\n<text x=\"700\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#fbbf24\">{:.1}</text>\n",
            y + 17, esc(&it.name), (it.score * 4.2) as i64, y + 17, it.score
        ));
    }
    out.push_str("</svg>\n");
    out
}
