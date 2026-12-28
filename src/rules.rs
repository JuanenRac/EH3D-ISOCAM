// =============================================================================
// EH3D-ISOCAM - src/rules.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The design rules that need more than the copper and the holes: the copper against the edge of the board (the outline) and the solder mask against the pads. Every one is off
//! until its setting is above 0 (`rule_edge_clearance_mm`, `rule_mask_margin_mm`, `rule_mask_web_mm`), so a job with no setting of these is checked as before.
//!
//! The edge rule is made on the board as it is laid out, so its places are those of the other findings. The mask rules compare the two Gerber files of the design, so their places
//! are those of the files. A rule that is asked for and has no file to be made with is said as not checked, never as passed.

use crate::config::Settings;
use crate::isolate::close_pieces;
use eh3d_gerberviewer::scene::{Scene, Shape};

type Pt = (f64, f64);
type Segment = (Pt, Pt);

/// How far, in mm, a point may be outside an opening and still be taken as inside it (the figures of a file are rounded).
const SLACK_MM: f64 = 0.002;
/// Two findings of one rule closer than this, in mm, are told once.
const SAME_PLACE_MM: f64 = 1.0;
/// The most points of the edge of one pad that are looked at.
const MAX_SAMPLES: usize = 2000;
/// The distance between two of those points when the pad is small enough, in mm.
const SAMPLE_STEP_MM: f64 = 0.05;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Copper closer to the edge of the board than the rule.
    Edge,
    /// A pad that the opening of the mask does not uncover by the margin of the rule.
    MaskMargin,
    /// Two openings of the mask with less mask between them than the rule.
    MaskWeb,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Finding {
    pub kind: Kind,
    pub x: f64,
    pub y: f64,
    /// The value of the rule that is not met, in mm.
    pub limit_mm: f64,
}

impl Finding {
    pub fn describe(&self) -> String {
        let (what, place) = match self.kind {
            Kind::Edge => (
                "copper closer to the edge of the board than the rule",
                "near",
            ),
            Kind::MaskMargin => (
                "a pad that the solder mask does not open by the margin of the rule",
                "in the files near",
            ),
            Kind::MaskWeb => (
                "two openings of the solder mask with less mask between them than the rule",
                "in the files near",
            ),
        };
        format!(
            "{what} ({} mm) {place} ({:.3}, {:.3})",
            self.limit_mm, self.x, self.y
        )
    }
}

/// The pads of the copper layer and, when there is one, the solder mask layer, both as their files have them.
#[derive(Debug, Clone, Copy)]
pub struct MaskFiles<'a> {
    pub pads: &'a Scene,
    pub mask: Option<&'a Scene>,
}

/// What the rules found, and what they could not look at.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Found {
    pub findings: Vec<Finding>,
    pub not_checked: Vec<String>,
}

/// Whether any of these rules is asked for.
pub fn asked(s: &Settings) -> bool {
    s.rule_edge_clearance_mm > 0.0 || s.rule_mask_margin_mm > 0.0 || s.rule_mask_web_mm > 0.0
}

/// A shape as a core (points joined by segments, or the edges of an area) and a radius round it.
struct Core {
    segments: Vec<Segment>,
    radius: f64,
    /// The corners, when the core holds an area.
    area: Option<Vec<Pt>>,
}

fn core(shape: &Shape) -> Core {
    let line = |a: Pt, b: Pt, radius: f64| Core {
        segments: vec![(a, b)],
        radius,
        area: None,
    };
    let area = |corners: Vec<Pt>| {
        let n = corners.len();
        Core {
            segments: (0..n).map(|i| (corners[i], corners[(i + 1) % n])).collect(),
            radius: 0.0,
            area: Some(corners),
        }
    };
    match shape {
        Shape::Disc { x, y, r } => line((*x, *y), (*x, *y), *r),
        Shape::Stroke { x0, y0, x1, y1, w } => line((*x0, *y0), (*x1, *y1), w / 2.0),
        Shape::Obround { x, y, w, h } => {
            let half = (w - h) / 2.0;
            if half >= 0.0 {
                line((x - half, *y), (x + half, *y), h / 2.0)
            } else {
                line((*x, y + half), (*x, y - half), w / 2.0)
            }
        }
        Shape::Rect { x, y, w, h } => {
            let (a, b) = (w / 2.0, h / 2.0);
            area(vec![
                (x - a, y - b),
                (x + a, y - b),
                (x + a, y + b),
                (x - a, y + b),
            ])
        }
        Shape::Region { pts } => {
            let mut corners = pts.clone();
            if corners.len() > 1 && corners.first() == corners.last() {
                corners.pop();
            }
            area(corners)
        }
    }
}

/// The closest point of a segment to a point, and the distance.
fn to_segment(p: Pt, (a, b): Segment) -> (f64, Pt) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx * dx + dy * dy;
    let t = if length > 0.0 {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / length).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let q = (a.0 + t * dx, a.1 + t * dy);
    ((p.0 - q.0).hypot(p.1 - q.1), q)
}

/// The distance between two segments (0 when they cross) and the point of the second where it is.
fn between(s: Segment, o: Segment) -> (f64, Pt) {
    let side = |a: Pt, b: Pt, c: Pt| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let (d1, d2) = (side(o.0, o.1, s.0), side(o.0, o.1, s.1));
    let (d3, d4) = (side(s.0, s.1, o.0), side(s.0, s.1, o.1));
    if d1 * d2 < 0.0 && d3 * d4 < 0.0 {
        let t = d1 / (d1 - d2);
        let q = (
            s.0 .0 + t * (s.1 .0 - s.0 .0),
            s.0 .1 + t * (s.1 .1 - s.0 .1),
        );
        return (0.0, q);
    }
    let mut best = to_segment(s.0, o);
    for (distance, q) in [
        to_segment(s.1, o),
        (to_segment(o.0, s).0, o.0),
        (to_segment(o.1, s).0, o.1),
    ] {
        if distance < best.0 {
            best = (distance, q);
        }
    }
    best
}

/// Whether a point is inside the area of these corners (even-odd).
fn inside(p: Pt, corners: &[Pt]) -> bool {
    let n = corners.len();
    let mut odd = false;
    for i in 0..n {
        let (a, b) = (corners[i], corners[(i + 1) % n]);
        if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            odd = !odd;
        }
    }
    odd
}

/// The box of a core, its radius counted: `(min x, min y, max x, max y)`.
fn bounds(c: &Core) -> (f64, f64, f64, f64) {
    let mut b = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for p in c.segments.iter().flat_map(|s| [s.0, s.1]) {
        b = (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1));
    }
    (
        b.0 - c.radius,
        b.1 - c.radius,
        b.2 + c.radius,
        b.3 + c.radius,
    )
}

/// Adds a finding unless one of its rule is told already at about the same place.
fn tell(findings: &mut Vec<Finding>, f: Finding) {
    if !findings
        .iter()
        .any(|o| o.kind == f.kind && (o.x - f.x).hypot(o.y - f.y) < SAME_PLACE_MM)
    {
        findings.push(f);
    }
}

fn edge(copper: &Scene, outline: &[Vec<Pt>], limit: f64, findings: &mut Vec<Finding>) {
    let edges: Vec<Segment> = outline
        .iter()
        .flat_map(|path| {
            let n = path.len();
            (0..n).map(move |i| (path[i], path[(i + 1) % n]))
        })
        .collect();
    for shape in &copper.shapes {
        let c = core(shape);
        let b = bounds(&c);
        let mut worst: Option<(f64, Pt)> = None;
        for &e in &edges {
            // an edge whose box is farther than the rule cannot be too close
            if e.0 .0.min(e.1 .0) > b.2 + limit
                || e.0 .0.max(e.1 .0) < b.0 - limit
                || e.0 .1.min(e.1 .1) > b.3 + limit
                || e.0 .1.max(e.1 .1) < b.1 - limit
            {
                continue;
            }
            let mut here = match &c.area {
                Some(corners) if inside(e.0, corners) => (0.0, e.0),
                _ => (f64::INFINITY, e.0),
            };
            for &s in &c.segments {
                let (distance, at) = between(s, e);
                let distance = distance - c.radius;
                if distance < here.0 {
                    here = (distance, at);
                }
            }
            if worst.is_none_or(|w| here.0 < w.0) {
                worst = Some(here);
            }
        }
        if let Some((distance, at)) = worst {
            if distance < limit - 1e-6 {
                tell(
                    findings,
                    Finding {
                        kind: Kind::Edge,
                        x: at.0,
                        y: at.1,
                        limit_mm: limit,
                    },
                );
            }
        }
    }
}

/// Points of the line that runs `margin` mm outside a shape.
fn around(c: &Core, margin: f64) -> Vec<Pt> {
    let reach = c.radius + margin;
    let length: f64 = c
        .segments
        .iter()
        .map(|(a, b)| (b.0 - a.0).hypot(b.1 - a.1))
        .sum::<f64>();
    let perimeter = 2.0 * length + std::f64::consts::TAU * reach;
    let step = SAMPLE_STEP_MM.max(perimeter / MAX_SAMPLES as f64);
    let mut out = Vec::new();
    let circle = |centre: Pt, out: &mut Vec<Pt>| {
        let n = ((std::f64::consts::TAU * reach / step).ceil() as usize).clamp(8, MAX_SAMPLES);
        for k in 0..n {
            let a = std::f64::consts::TAU * k as f64 / n as f64;
            out.push((centre.0 + reach * a.cos(), centre.1 + reach * a.sin()));
        }
    };
    let sides = c.area.is_some();
    for &(a, b) in &c.segments {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let l = dx.hypot(dy);
        if l > 0.0 {
            let n = ((l / step).ceil() as usize).clamp(1, MAX_SAMPLES);
            let normal = (-dy / l * reach, dx / l * reach);
            for k in 0..=n {
                let t = k as f64 / n as f64;
                let p = (a.0 + t * dx, a.1 + t * dy);
                for q in [
                    (p.0 + normal.0, p.1 + normal.1),
                    (p.0 - normal.0, p.1 - normal.1),
                ] {
                    // of the two sides of an edge of an area only the outer one is outside the pad
                    if !(sides && c.area.as_ref().is_some_and(|area| inside(q, area))) {
                        out.push(q);
                    }
                }
            }
        }
    }
    for &(a, b) in &c.segments {
        for end in [a, b] {
            let before = out.len();
            circle(end, &mut out);
            if let Some(area) = &c.area {
                let mut kept = out.split_off(before);
                kept.retain(|q| !inside(*q, area));
                out.append(&mut kept);
            }
            if a == b {
                break;
            }
        }
    }
    // a round end of a line holds points that are inside the line itself
    if !sides {
        out.retain(|q| {
            c.segments
                .iter()
                .all(|&s| to_segment(*q, s).0 >= reach - 1e-9)
        });
    }
    out
}

fn mask_margin(pads: &Scene, mask: &Scene, limit: f64, findings: &mut Vec<Finding>) {
    let openings: Vec<(Core, (f64, f64, f64, f64))> = mask
        .shapes
        .iter()
        .map(|s| {
            let c = core(s);
            let b = bounds(&c);
            (c, b)
        })
        .collect();
    for shape in &pads.shapes {
        let pad = core(shape);
        let b = bounds(&pad);
        let near: Vec<&Core> = openings
            .iter()
            .filter(|(_, o)| {
                o.0 <= b.2 + limit && o.2 >= b.0 - limit && o.1 <= b.3 + limit && o.3 >= b.1 - limit
            })
            .map(|(c, _)| c)
            .collect();
        let covered = |p: Pt| {
            near.iter().any(|o| {
                if o.area.as_ref().is_some_and(|area| inside(p, area)) {
                    return true;
                }
                o.segments
                    .iter()
                    .any(|&s| to_segment(p, s).0 <= o.radius + SLACK_MM)
            })
        };
        if let Some(p) = around(&pad, limit).into_iter().find(|p| !covered(*p)) {
            tell(
                findings,
                Finding {
                    kind: Kind::MaskMargin,
                    x: p.0,
                    y: p.1,
                    limit_mm: limit,
                },
            );
        }
    }
}

/// The rules on the laid out copper and outline (`outline` empty when there is none) and on the design files of the mask.
pub fn check(
    copper: &Scene,
    outline: &[Vec<Pt>],
    files: Option<MaskFiles>,
    s: &Settings,
) -> Result<Found, String> {
    let mut found = Found::default();
    if s.rule_edge_clearance_mm > 0.0 {
        if outline.is_empty() {
            found.not_checked.push(
                "the copper against the edge of the board (rule_edge_clearance_mm): no outline was given".to_string(),
            );
        } else {
            edge(
                copper,
                outline,
                s.rule_edge_clearance_mm,
                &mut found.findings,
            );
        }
    }
    if s.rule_mask_margin_mm <= 0.0 && s.rule_mask_web_mm <= 0.0 {
        return Ok(found);
    }
    let Some((pads, mask)) = files.and_then(|f| f.mask.map(|m| (f.pads, m))) else {
        found.not_checked.push(
            "the solder mask (rule_mask_margin_mm, rule_mask_web_mm): no mask layer was given"
                .to_string(),
        );
        return Ok(found);
    };
    found
        .not_checked
        .extend(mask.notes.iter().chain(&pads.notes).cloned());
    if s.rule_mask_margin_mm > 0.0 {
        mask_margin(pads, mask, s.rule_mask_margin_mm, &mut found.findings);
    }
    if s.rule_mask_web_mm > 0.0 {
        let res = s.res_mm.min(s.rule_mask_web_mm / 2.0);
        for c in close_pieces(mask, s.rule_mask_web_mm, res)? {
            found.findings.push(Finding {
                kind: Kind::MaskWeb,
                x: c.x,
                y: c.y,
                limit_mm: s.rule_mask_web_mm,
            });
        }
    }
    Ok(found)
}
