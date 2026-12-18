use crate::nucleo::{chart_rows, ResultData};

/// Deterministic SVG bar chart from the demo result rows.
pub fn grafico_svg(res: &ResultData) -> String {
    let rows = chart_rows(res);
    let max = rows.iter().map(|r| r.1).fold(1.0f64, f64::max);
    let h = 90 + rows.len() * 54;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {}\" font-family=\"sans-serif\"><rect width=\"760\" height=\"{}\" fill=\"#0b1220\"/><text x=\"32\" y=\"44\" fill=\"#eef4fb\" font-size=\"24\" font-weight=\"bold\">ARA 1923 · ceremony score per tea (0-100)</text>",
        h, h);
    for (i, (label, value, color, text)) in rows.iter().enumerate() {
        let y = 72 + i * 54;
        let w = value / max * 360.0;
        out += &format!(
            "<text x=\"32\" y=\"{}\" fill=\"#c8d6e4\" font-size=\"16\">{}</text><rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"26\" rx=\"13\" fill=\"{}\"/><text x=\"{:.1}\" y=\"{}\" fill=\"#eef4fb\" font-size=\"16\" font-weight=\"bold\">{}</text>",
            y + 20, label, y, w, color, 312.0 + w, y + 20, text);
    }
    out += "</svg>\n";
    out
}
