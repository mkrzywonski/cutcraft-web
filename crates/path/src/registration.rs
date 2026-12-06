//! Registration marks for cutting a printed sheet (print and cut; `docs/print-and-cut.md`).
//!
//! A Cameo's optical sensor looks for Silhouette's "Cameo/Portrait" mark set: a filled square at
//! the top-left and right-angle "L" marks at the top-right and bottom-left, their corners pointing
//! outward. The cutter is told the distances between the marks and roughly where the square is,
//! then finds them itself. CutCraft-Web makes a blank page with the marks; the end user places the
//! artwork on it in their design program and prints it there.

use serde::{Deserialize, Serialize};

/// From the page's left and top edges to the marks' outer corners.
pub const INSET_MM: f64 = 10.0;
/// The top-left mark: a filled square.
pub const SQUARE_MM: f64 = 5.0;
/// Each arm of an "L" mark.
pub const ARM_MM: f64 = 20.0;
/// Stroke of an "L" mark. Thinner marks read less reliably.
pub const LINE_MM: f64 = 0.5;
/// Space kept clear inside the frame next to each mark: ink there can be read as a mark.
pub const KEEP_CLEAR_MM: f64 = ARM_MM + 5.0;
/// The smallest page that fits the marks with room for artwork between them.
pub const MIN_PAGE_MM: f64 = 2.0 * INSET_MM + 2.0 * KEEP_CLEAR_MM + 10.0;
/// Across: what the cutter's mat holds. Along: the longest mat.
pub const MAX_PAGE_MM: [f64; 2] = [304.8, 609.6];

/// Where the marks sit on a page, as the cutter needs to be told.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Marks {
    /// The page, width (across the cutter) × height (the edge that goes in first is the top).
    pub page_mm: [f64; 2],
    /// The top-left mark's outer corner, from the page's top-left.
    pub origin_mm: [f64; 2],
    /// From the top-left mark's outer corner to the other marks' outer corners.
    pub span_mm: [f64; 2],
}

impl Marks {
    /// The marks for a page, or why that page can't carry them.
    pub fn for_page(page_mm: [f64; 2]) -> Result<Self, String> {
        for (axis, (name, value)) in [("width", page_mm[0]), ("height", page_mm[1])]
            .into_iter()
            .enumerate()
        {
            if !value.is_finite() || value < MIN_PAGE_MM {
                return Err(format!(
                    "The page {name} must be at least {MIN_PAGE_MM} mm to fit the registration marks."
                ));
            }
            if value > MAX_PAGE_MM[axis] {
                return Err(format!(
                    "The page {name} can be at most {} mm, the most the cutter's mat holds.",
                    MAX_PAGE_MM[axis]
                ));
            }
        }
        Ok(Self {
            page_mm,
            origin_mm: [INSET_MM, INSET_MM],
            span_mm: [page_mm[0] - 2.0 * INSET_MM, page_mm[1] - 2.0 * INSET_MM],
        })
    }

    /// The area for artwork: inside the marks, less the space kept clear beside them. It is the
    /// frame between the marks with its top-left, top-right and bottom-left corners cut away.
    pub fn artwork_area_mm(&self) -> [f64; 4] {
        let [x, y] = self.origin_mm;
        [x, y, x + self.span_mm[0], y + self.span_mm[1]]
    }

    /// The three corners kept clear, `[x0, y0, x1, y1]` each.
    pub fn keep_clear_mm(&self) -> [[f64; 4]; 3] {
        let [x0, y0, x1, y1] = self.artwork_area_mm();
        let k = KEEP_CLEAR_MM;
        [
            [x0, y0, x0 + k, y0 + k],
            [x1 - k, y0, x1, y0 + k],
            [x0, y1 - k, x0 + k, y1],
        ]
    }

    /// A blank template page: the marks to print, empty layers for the artwork and its cut lines,
    /// and a hidden guide showing where artwork must not go.
    pub fn template_svg(&self) -> String {
        let [w, h] = self.page_mm;
        let [x0, y0, x1, y1] = self.artwork_area_mm();
        let half = LINE_MM / 2.0;
        let mut guide = String::new();
        for [a, b, c, d] in self.keep_clear_mm() {
            guide.push_str(&format!(
                r##"    <rect x="{}" y="{}" width="{}" height="{}" fill="url(#keep-clear-hatch)" stroke="#d33" stroke-width="0.3"/>
"##,
                n(a),
                n(b),
                n(c - a),
                n(d - b)
            ));
        }
        let note = format!(
            "Registration marks for a Silhouette Cameo. Page {} × {} mm; marks {} mm from the left and top; {} × {} mm between marks. Print at 100 % (Actual size). Keep artwork inside the dashed frame and out of the hatched corners. Draw cut lines on the Cut lines layer as hairlines, 0.1 mm (0.25 pt) or thinner, and hide that layer before printing.",
            n(w),
            n(h),
            n(INSET_MM),
            n(self.span_mm[0]),
            n(self.span_mm[1])
        );
        format!(
            r##"<?xml version="1.0" encoding="UTF-8"?>
<!-- {note} -->
<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape"
     width="{wn}mm" height="{hn}mm" viewBox="0 0 {wn} {hn}"
     data-cutcraft-registration="cameo" data-marks-origin-mm="{ox} {oy}" data-marks-span-mm="{sx} {sy}">
  <title>Print-and-cut template, {wn} × {hn} mm</title>
  <defs>
    <pattern id="keep-clear-hatch" width="3" height="3" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
      <line x1="0" y1="0" x2="0" y2="3" stroke="#d33" stroke-width="0.4"/>
    </pattern>
  </defs>
  <g id="keep-clear" inkscape:groupmode="layer" inkscape:label="Keep clear (guide; hidden, don't print)" display="none">
{guide}    <rect x="{x0}" y="{y0}" width="{fw}" height="{fh}" fill="none" stroke="#d33" stroke-width="0.3" stroke-dasharray="2 1"/>
    <text x="{x0}" y="{ty}" font-family="sans-serif" font-size="3" fill="#d33">Keep artwork inside the dashed frame and out of the hatched corners.</text>
  </g>
  <g id="artwork" inkscape:groupmode="layer" inkscape:label="Artwork (print)"/>
  <g id="cut-lines" inkscape:groupmode="layer" inkscape:label="Cut lines (hide before printing)"/>
  <g id="registration-marks" inkscape:groupmode="layer" inkscape:label="Registration marks (print; don't move)">
    <rect id="mark-top-left" x="{ox}" y="{oy}" width="{sq}" height="{sq}" fill="#000"/>
    <path id="mark-top-right" d="M {trx} {try_} L {trcx} {trcy} L {trcx} {trey}" fill="none" stroke="#000" stroke-width="{lw}" stroke-linecap="square"/>
    <path id="mark-bottom-left" d="M {blx} {bly} L {blcx} {blcy} L {blex} {blcy}" fill="none" stroke="#000" stroke-width="{lw}" stroke-linecap="square"/>
  </g>
</svg>
"##,
            wn = n(w),
            hn = n(h),
            ox = n(self.origin_mm[0]),
            oy = n(self.origin_mm[1]),
            sx = n(self.span_mm[0]),
            sy = n(self.span_mm[1]),
            x0 = n(x0),
            y0 = n(y0),
            fw = n(x1 - x0),
            fh = n(y1 - y0),
            ty = n((y0 - 3.0).max(3.0)),
            sq = n(SQUARE_MM),
            lw = n(LINE_MM),
            // Strokes are centred on their path: inset the path by half a stroke so the mark's
            // outer edge lands exactly on the corner the cutter is told about.
            trx = n(x1 - ARM_MM),
            try_ = n(y0 + half),
            trcx = n(x1 - half),
            trcy = n(y0 + half),
            trey = n(y0 + ARM_MM),
            blx = n(x0 + half),
            bly = n(y1 - ARM_MM),
            blcx = n(x0 + half),
            blcy = n(y1 - half),
            blex = n(x0 + ARM_MM),
        )
    }
}

/// How far a found mark's size may differ from the template's, in mm. Prints and design
/// programs round, and a stroke's caps add a little.
const SIZE_TOLERANCE_MM: f64 = 1.0;
/// How far the "L" marks may be out of line with the square, in mm.
const LINE_UP_TOLERANCE_MM: f64 = 1.5;

/// Registration marks found in a design, and the pieces that are the marks.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Found {
    pub marks: Marks,
    /// The prepared pieces that are the marks: printed, never cut.
    pub pieces: Vec<String>,
}

/// Look for the Cameo mark set among a design's shapes, at the design's own size: a filled
/// square, an "L" whose top lines up with it to the right, and one whose left lines up with it
/// below. Where the page is unknown, the marks' own span stands in for it.
pub fn find_marks(design: &cutcraft_job::PreparedDesign) -> Option<Found> {
    struct Shape {
        id: String,
        bounds: [f64; 4],
        area: f64,
    }
    let shapes: Vec<Shape> = design
        .pieces
        .iter()
        .filter(|p| p.holes.is_empty())
        .filter_map(|p| {
            let points = crate::flatten(&p.outer, 1.0);
            let first = points.first()?;
            let mut b = [first.x, first.y, first.x, first.y];
            for q in &points {
                b = [b[0].min(q.x), b[1].min(q.y), b[2].max(q.x), b[3].max(q.y)];
            }
            let area = points
                .windows(2)
                .map(|w| w[0].x * w[1].y - w[1].x * w[0].y)
                .sum::<f64>()
                .abs()
                / 2.0;
            Some(Shape {
                id: p.id.clone(),
                bounds: b,
                area,
            })
        })
        .collect();
    let near = |a: f64, b: f64, tolerance: f64| (a - b).abs() <= tolerance;
    let size = |s: &Shape| [s.bounds[2] - s.bounds[0], s.bounds[3] - s.bounds[1]];
    let is_square = |s: &Shape| {
        let [w, h] = size(s);
        near(w, SQUARE_MM, SIZE_TOLERANCE_MM)
            && near(h, SQUARE_MM, SIZE_TOLERANCE_MM)
            && s.area > 0.8 * w * h
    };
    // An L is two thin arms: about the arms' area, far less than its box.
    let is_l = |s: &Shape| {
        let [w, h] = size(s);
        near(w, ARM_MM, SIZE_TOLERANCE_MM)
            && near(h, ARM_MM, SIZE_TOLERANCE_MM)
            && s.area < 0.25 * w * h
            && s.area > 0.1 * ARM_MM
    };
    for square in shapes.iter().filter(|s| is_square(s)) {
        let [x0, y0, ..] = square.bounds;
        let right = shapes
            .iter()
            .filter(|s| is_l(s))
            .filter(|s| {
                near(s.bounds[1], y0, LINE_UP_TOLERANCE_MM)
                    && s.bounds[2] > x0 + 2.0 * KEEP_CLEAR_MM
            })
            .max_by(|a, b| a.bounds[2].total_cmp(&b.bounds[2]));
        let below = shapes
            .iter()
            .filter(|s| is_l(s))
            .filter(|s| {
                near(s.bounds[0], x0, LINE_UP_TOLERANCE_MM)
                    && s.bounds[3] > y0 + 2.0 * KEEP_CLEAR_MM
            })
            .max_by(|a, b| a.bounds[3].total_cmp(&b.bounds[3]));
        if let (Some(right), Some(below)) = (right, below) {
            let span = [right.bounds[2] - x0, below.bounds[3] - y0];
            let page = design
                .page
                .as_ref()
                .map(|p| [p.width_mm, p.height_mm])
                .unwrap_or([x0 + span[0] + INSET_MM, y0 + span[1] + INSET_MM]);
            return Some(Found {
                marks: Marks {
                    page_mm: page,
                    origin_mm: [x0, y0],
                    span_mm: span,
                },
                pieces: vec![square.id.clone(), right.id.clone(), below.id.clone()],
            });
        }
    }
    None
}

/// Millimetres for SVG: three decimals at most, no trailing zeros.
fn n(v: f64) -> String {
    let s = format!("{:.3}", (v * 1000.0).round() / 1000.0);
    s.trim_end_matches('0').trim_end_matches('.').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letter_marks_sit_ten_millimetres_in_and_span_the_rest() {
        let m = Marks::for_page([215.9, 279.4]).unwrap();
        assert_eq!(m.origin_mm, [10.0, 10.0]);
        assert!((m.span_mm[0] - 195.9).abs() < 1e-9 && (m.span_mm[1] - 259.4).abs() < 1e-9);
        assert_eq!(m.keep_clear_mm()[1][2], 205.9);
    }

    #[test]
    fn pages_too_small_or_too_big_for_the_cutter_are_refused() {
        assert!(
            Marks::for_page([60.0, 279.4])
                .unwrap_err()
                .contains("at least")
        );
        assert!(
            Marks::for_page([320.0, 279.4])
                .unwrap_err()
                .contains("width can be at most")
        );
        assert!(
            Marks::for_page([215.9, 700.0])
                .unwrap_err()
                .contains("height can be at most")
        );
        assert!(Marks::for_page([f64::NAN, 279.4]).is_err());
        for size in [
            [215.9, 279.4],
            [210.0, 297.0],
            [148.0, 210.0],
            [304.8, 304.8],
        ] {
            Marks::for_page(size).unwrap();
        }
    }

    #[test]
    fn the_template_has_the_three_marks_with_their_outer_edges_on_the_corners() {
        let svg = Marks::for_page([210.0, 297.0]).unwrap().template_svg();
        assert!(svg.contains(r#"width="210mm" height="297mm" viewBox="0 0 210 297""#));
        assert!(svg.contains(
            r##"<rect id="mark-top-left" x="10" y="10" width="5" height="5" fill="#000"/>"##
        ));
        // Top-right L: outer corner at (200, 10); bottom-left L: outer corner at (10, 287).
        assert!(
            svg.contains(r#"d="M 180 10.25 L 199.75 10.25 L 199.75 30""#),
            "{svg}"
        );
        assert!(
            svg.contains(r#"d="M 10.25 267 L 10.25 286.75 L 30 286.75""#),
            "{svg}"
        );
        assert!(svg.contains(r#"data-marks-span-mm="190 277""#));
        assert!(!svg.contains("mark-bottom-right"));
        // The guide is hidden so it never prints.
        assert!(svg.contains(
            r#"inkscape:label="Keep clear (guide; hidden, don't print)" display="none""#
        ));
    }
}
