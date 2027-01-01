// =============================================================================
// EH3D-ISOCAM - src/hpgl.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The passes as an HP-GL plot file, the format the routing programs of the Bungard machines read: 40 units to the millimetre, one pen for each pass (or for each tool: the pen
//! is the tool of the machine), the tool up while it travels and down along a path.

use crate::drill::Hole;
use crate::isolate::Pass;
use crate::order::{arrange, Order};

/// Units of HP-GL to the millimetre.
pub const UNITS_PER_MM: f64 = 40.0;
/// The most pens a plot file may use.
pub const MAX_PENS: usize = 8;

/// What a pen stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PenBy {
    /// A new pen for each pass.
    Pass,
    /// A pen for each tool: the passes of one tool share it.
    Tool,
}

/// The largest coordinate a plotter that reads 16-bit numbers takes: 32767 units, 819 mm at 40 units to the millimetre.
pub const MAX_UNITS: i64 = 32767;

/// Fails when a coordinate of the plot is beyond [`MAX_UNITS`]: the plotter or the routing program would wrap it round or stop, and cut the board in another place.
/// The message counts the millimetres at the usual 40 units to the millimetre; see [`check_range_at`].
pub fn check_range(plot: &str) -> Result<(), String> {
    check_range_at(plot, UNITS_PER_MM)
}

/// The same for a plot written with `units_per_mm` units to the millimetre (`hpgl_units_per_mm`).
pub fn check_range_at(plot: &str, units_per_mm: f64) -> Result<(), String> {
    for (n, line) in plot.lines().enumerate() {
        // the centre of an arc (`AA`) is a coordinate too; its angle is not
        let arc = line.strip_prefix("AA");
        let Some(rest) = line
            .strip_prefix("PU")
            .or_else(|| line.strip_prefix("PD"))
            .or(arc)
        else {
            continue;
        };
        let rest = match arc {
            Some(_) => rest.split(',').take(2).collect::<Vec<_>>().join(","),
            None => rest.to_string(),
        };
        for number in rest
            .split(|c: char| !(c.is_ascii_digit() || c == '-'))
            .filter(|t| !t.is_empty())
        {
            if number.parse::<i64>().map_or(true, |v| v.abs() > MAX_UNITS) {
                return Err(format!(
                    "line {} of the plot has the coordinate {number}, beyond {MAX_UNITS} units ({:.0} mm at {units_per_mm} units to the millimetre): the board is too large for this format",
                    n + 1,
                    MAX_UNITS as f64 / units_per_mm
                ));
            }
        }
    }
    Ok(())
}

fn units(v: f64, per_mm: f64) -> i64 {
    (v * per_mm).round() as i64
}

/// Refuses a plot that would still have a negative coordinate after being moved with the job.
fn not_negative((x, y): (f64, f64), per_mm: f64) -> Result<(), String> {
    if (x.is_finite() && units(x, per_mm) < 0) || (y.is_finite() && units(y, per_mm) < 0) {
        return Err(format!(
            "the plot would still have a negative coordinate ({x:.3}, {y:.3}) after the move that the whole board shares: raise hpgl_margin_mm for every output of this board, or set hpgl_shift_negative = no"
        ));
    }
    Ok(())
}

/// The passes as HP-GL, one pen for each pass, in the default order (the path whose first point is nearest next). Coordinates may not be negative in a plot file, so the paths
/// are moved when they are.
pub fn write(passes: &[Pass]) -> Result<String, String> {
    let order = Order {
        loop_start: crate::order::LoopStart::Original,
        ..Order::default()
    };
    write_with(passes, &order, PenBy::Pass)
}

/// The passes as HP-GL with the paths in the order, direction and starting points that `order` says.
pub fn write_with(passes: &[Pass], order: &Order, pens: PenBy) -> Result<String, String> {
    write_opts(passes, order, pens, &PlotOptions::default())
}

/// How a plot differs from the usual one.
#[derive(Debug, Clone, PartialEq)]
pub struct PlotOptions {
    /// Keep the coordinates as they are, negative ones included, instead of moving the plot so that none is negative.
    pub keep_negative: bool,
    /// The pen of each pass, by position; 0 (or no entry) takes the usual pen.
    pub pen_of_pass: Vec<usize>,
    /// The smallest X and Y the whole job reaches, the same for every plot of the job (the isolation and the holes), so that the shift of one plot is the shift of the others;
    /// `None` takes the smallest coordinate of this plot.
    pub origin: Option<(f64, f64)>,
    /// Units of the plot to the millimetre (`hpgl_units_per_mm`, 40 by default).
    pub units_per_mm: f64,
    /// How far, in mm, an arc written as `AA` may be from the straight pieces it replaces (`hpgl_arc_fit_tolerance_mm`); 0 (the default) writes every piece straight.
    pub arc_tolerance_mm: f64,
}

impl Default for PlotOptions {
    fn default() -> Self {
        PlotOptions {
            keep_negative: false,
            pen_of_pass: Vec::new(),
            origin: None,
            units_per_mm: UNITS_PER_MM,
            arc_tolerance_mm: 0.0,
        }
    }
}

/// The angle in degrees that an `AA` arc turns from `from` to `to` round `centre`, positive counter-clockwise, in (-360, 360).
fn sweep_deg(centre: (f64, f64), from: (f64, f64), to: (f64, f64), ccw: bool) -> f64 {
    let a = (from.1 - centre.1).atan2(from.0 - centre.0).to_degrees();
    let b = (to.1 - centre.1).atan2(to.0 - centre.0).to_degrees();
    if ccw {
        (b - a).rem_euclid(360.0)
    } else {
        -((a - b).rem_euclid(360.0))
    }
}

/// The text of one cut with arcs: `PU` to the start, then `PD` with the straight runs and `AA` (centre and angle) for every arc. The coordinates are moved by `(dx, dy)`.
fn cut_with_arcs(
    cut: &crate::order::Cut,
    (dx, dy): (f64, f64),
    per_mm: f64,
    tol_mm: f64,
) -> String {
    let mut pts = cut.pts.clone();
    if cut.closed {
        pts.push(pts[0]);
    }
    let segs = crate::arcs::fit(&pts, tol_mm);
    let mut s = format!(
        "PU{},{};\n",
        units(pts[0].0 + dx, per_mm),
        units(pts[0].1 + dy, per_mm)
    );
    let mut at = pts[0];
    let mut run: Vec<String> = Vec::new();
    let mut down = false;
    for seg in &segs {
        match *seg {
            crate::arcs::Seg::Line(to) => {
                run.push(format!(
                    "{},{}",
                    units(to.0 + dx, per_mm),
                    units(to.1 + dy, per_mm)
                ));
            }
            crate::arcs::Seg::Arc { to, centre, ccw } => {
                if !run.is_empty() {
                    s.push_str(&format!("PD{};\n", run.join(",")));
                    run.clear();
                    down = true;
                }
                if !down {
                    s.push_str("PD;\n");
                    down = true;
                }
                s.push_str(&format!(
                    "AA{},{},{:.3};\n",
                    units(centre.0 + dx, per_mm),
                    units(centre.1 + dy, per_mm),
                    sweep_deg(centre, at, to, ccw)
                ));
            }
        }
        at = seg.end();
    }
    if !run.is_empty() {
        s.push_str(&format!("PD{};\n", run.join(",")));
    }
    s
}

/// The passes as HP-GL with the paths in the order of `order`, the pens of `pens` and the changes of `opts`.
pub fn write_opts(
    passes: &[Pass],
    order: &Order,
    pens: PenBy,
    opts: &PlotOptions,
) -> Result<String, String> {
    let pen_of = |k: usize, p: &Pass| match opts.pen_of_pass.get(k).copied().unwrap_or(0) {
        0 => match pens {
            PenBy::Pass => k + 1,
            PenBy::Tool => p.tool + 1,
        },
        n => n,
    };
    let most = passes
        .iter()
        .enumerate()
        .map(|(k, p)| pen_of(k, p))
        .max()
        .unwrap_or(0);
    if most > MAX_PENS {
        return Err(format!(
            "{most} pens needed: a plot file has at most {MAX_PENS}"
        ));
    }
    if !(order.start.0.is_finite() && order.start.1.is_finite()) {
        return Err("the starting point of the tool is not a number".into());
    }
    let (mut min_x, mut min_y) = (f64::INFINITY, f64::INFINITY);
    for c in passes.iter().flat_map(|p| p.cuts()) {
        for q in &c.pts {
            min_x = min_x.min(q.0);
            min_y = min_y.min(q.1);
        }
    }
    let per_mm = opts.units_per_mm;
    if !(per_mm.is_finite() && per_mm > 0.0) {
        return Err("the units of the plot to the millimetre must be above 0".into());
    }
    if !crate::arcs::tolerance_ok(opts.arc_tolerance_mm) {
        return Err(format!(
            "hpgl_arc_fit_tolerance_mm is {}: it must be 0 or from {} to {}",
            opts.arc_tolerance_mm,
            crate::arcs::MIN_TOLERANCE_MM,
            crate::arcs::MAX_TOLERANCE_MM
        ));
    }
    let lowest = (min_x, min_y);
    let (min_x, min_y) = opts.origin.unwrap_or((min_x, min_y));
    let (dx, dy) = if opts.keep_negative {
        (0.0, 0.0)
    } else {
        (
            if min_x < 0.0 { -min_x } else { 0.0 },
            if min_y < 0.0 { -min_y } else { 0.0 },
        )
    };
    if !opts.keep_negative && opts.origin.is_some() {
        not_negative((lowest.0 + dx, lowest.1 + dy), per_mm)?;
    }
    let mut s = String::from("IN;\n");
    let mut at = order.start;
    let mut pen = 0;
    for (k, pass) in passes.iter().enumerate() {
        let (cuts, end) = arrange(&pass.cuts(), order, at);
        if cuts.is_empty() {
            continue;
        }
        if pen_of(k, pass) != pen {
            pen = pen_of(k, pass);
            s.push_str(&format!("SP{pen};\n"));
        }
        for cut in &cuts {
            if opts.arc_tolerance_mm > 0.0 {
                s.push_str(&cut_with_arcs(cut, (dx, dy), per_mm, opts.arc_tolerance_mm));
                continue;
            }
            s.push_str(&format!(
                "PU{},{};\nPD",
                units(cut.pts[0].0 + dx, per_mm),
                units(cut.pts[0].1 + dy, per_mm)
            ));
            let mut pts: Vec<String> = cut
                .pts
                .iter()
                .skip(1)
                .map(|q| format!("{},{}", units(q.0 + dx, per_mm), units(q.1 + dy, per_mm)))
                .collect();
            if cut.closed {
                pts.push(format!(
                    "{},{}",
                    units(cut.pts[0].0 + dx, per_mm),
                    units(cut.pts[0].1 + dy, per_mm)
                ));
            }
            s.push_str(&pts.join(","));
            s.push_str(";\n");
        }
        at = end;
    }
    s.push_str("PU0,0;SP0;\n");
    check_range_at(&s, per_mm)?;
    Ok(s)
}

/// The pen speed of a plot file in centimetres a second: `0` leaves the plot as it is (the machine's own speed), otherwise `VS` is put after the initialisation. It is a setting
/// (`hpgl_pen_speed_cm_s`) because the right value belongs to the machine.
pub fn set_pen_speed(plot: &str, cm_s: f64) -> Result<String, String> {
    if cm_s == 0.0 {
        return Ok(plot.to_string());
    }
    if !(cm_s.is_finite() && (0.1..=100.0).contains(&cm_s)) {
        return Err(format!(
            "the pen speed is {cm_s} cm/s: it must be 0 (off) or from 0.1 to 100"
        ));
    }
    let v = format!("{cm_s:.2}");
    let v = v.trim_end_matches('0').trim_end_matches('.');
    Ok(plot.replacen("IN;\n", &format!("IN;\nVS{v};\n"), 1))
}

/// Column after which a line of a plot file is ended at the next command (the plots the original program wrote run 72 to 84 columns).
const WRAP_AT: usize = 75;

/// A plot file written the way the original program wrote it: every point of a path as its own `PA`, the lines ended with CR LF after about 75 columns, the set-up
/// commands (`IN`, `VS`, `SP`) on lines of their own, and the pen put away with `PU;` and `PA0,0;SP;` at the end. The plot read the same by any program.
pub fn isocam_style(plot: &str) -> String {
    let flat = plot.replace("\r\n", "").replace('\n', "");
    let (body, closed) = match flat.strip_suffix("PU0,0;SP0;") {
        Some(b) => (b, true),
        None => (flat.as_str(), false),
    };
    let mut out = String::new();
    let mut line = String::new();
    let end_line = |out: &mut String, line: &mut String| {
        if !line.is_empty() {
            out.push_str(line);
            out.push_str("\r\n");
            line.clear();
        }
    };
    for t in body.split(';').filter(|t| !t.is_empty()) {
        let push = |out: &mut String, line: &mut String, c: String| {
            line.push_str(&c);
            line.push(';');
            if line.len() >= WRAP_AT {
                end_line(out, line);
            }
        };
        if t == "IN" || t.starts_with("VS") || t.starts_with("SP") {
            end_line(&mut out, &mut line);
            line.push_str(t);
            line.push(';');
            end_line(&mut out, &mut line);
        } else if let Some(args) = t.strip_prefix("PD").filter(|a| !a.is_empty()) {
            push(&mut out, &mut line, "PD".to_string());
            let n: Vec<&str> = args.split(',').collect();
            for pair in n.as_chunks::<2>().0 {
                push(&mut out, &mut line, format!("PA{},{}", pair[0], pair[1]));
            }
        } else {
            push(&mut out, &mut line, t.to_string());
        }
    }
    if closed {
        line.push_str("PU;");
        end_line(&mut out, &mut line);
        out.push_str("PA0,0;SP;\r\n");
    } else {
        end_line(&mut out, &mut line);
    }
    out
}

/// Reads a map of drill tools to pens: `tool:pen` pairs separated by commas (`1:2, 3:1`). Empty is no map.
pub fn parse_pen_map(v: &str) -> Result<Vec<(u8, u8)>, String> {
    let mut out: Vec<(u8, u8)> = Vec::new();
    for part in v.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (t, p) = part
            .split_once(':')
            .ok_or_else(|| format!("'{part}' is not tool:pen"))?;
        let tool: u8 = t
            .trim()
            .parse()
            .map_err(|_| format!("'{t}' is not a tool number from 1 to 255"))?;
        let pen: u8 = p
            .trim()
            .parse()
            .map_err(|_| format!("'{p}' is not a pen number"))?;
        if tool == 0 || pen == 0 || usize::from(pen) > MAX_PENS {
            return Err(format!(
                "'{part}': the tool is from 1 to 255 and the pen from 1 to {MAX_PENS}"
            ));
        }
        if out.iter().any(|(t0, _)| *t0 == tool) {
            return Err(format!("tool {tool} is mapped twice"));
        }
        out.push((tool, pen));
    }
    Ok(out)
}

/// The text of a map of tools to pens, as `parse_pen_map` reads it.
pub fn pen_map_text(map: &[(u8, u8)]) -> String {
    map.iter()
        .map(|(t, p)| format!("{t}:{p}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The pen of each tool of a list of holes: the tools in the map get their pen, the others the lowest pens that are free, in the order of their tool numbers.
pub fn pens_for(tools: &[u8], map: &[(u8, u8)]) -> Result<Vec<(u8, u8)>, String> {
    let mut sorted: Vec<u8> = tools.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut out: Vec<(u8, u8)> = Vec::new();
    for t in &sorted {
        if let Some((_, p)) = map.iter().find(|(m, _)| m == t) {
            out.push((*t, *p));
        }
    }
    let mut next = 1u8;
    for t in &sorted {
        if out.iter().any(|(o, _)| o == t) {
            continue;
        }
        while out.iter().any(|(_, p)| *p == next) || map.iter().any(|(_, p)| *p == next) {
            next += 1;
        }
        if usize::from(next) > MAX_PENS {
            return Err(format!(
                "more than {MAX_PENS} pens are needed for the drill tools: map them in hpgl_pen_map"
            ));
        }
        out.push((*t, next));
    }
    Ok(out)
}

/// The holes as a plot file: one pen for each drill tool (`map` gives the pen of a tool, the others take the lowest free pens), and at each hole the pen is put down and lifted.
pub fn write_holes(holes: &[Hole], map: &[(u8, u8)]) -> Result<String, String> {
    write_holes_opts(holes, map, false)
}

/// The holes as a plot file; with `keep_negative` the coordinates stay as they are, negative ones included.
pub fn write_holes_opts(
    holes: &[Hole],
    map: &[(u8, u8)],
    keep_negative: bool,
) -> Result<String, String> {
    write_holes_at(holes, map, keep_negative, None)
}

/// The same, moved by the common `origin` of the job (see `PlotOptions::origin`) instead of by the smallest coordinate of the holes.
pub fn write_holes_at(
    holes: &[Hole],
    map: &[(u8, u8)],
    keep_negative: bool,
    origin: Option<(f64, f64)>,
) -> Result<String, String> {
    write_holes_scaled(holes, map, keep_negative, origin, UNITS_PER_MM)
}

/// The same with `per_mm` units of the plot to the millimetre (`hpgl_units_per_mm`).
pub fn write_holes_scaled(
    holes: &[Hole],
    map: &[(u8, u8)],
    keep_negative: bool,
    origin: Option<(f64, f64)>,
    per_mm: f64,
) -> Result<String, String> {
    if !(per_mm.is_finite() && per_mm > 0.0) {
        return Err("the units of the plot to the millimetre must be above 0".into());
    }
    if holes.is_empty() {
        return Err("there are no holes to write".into());
    }
    if holes
        .iter()
        .any(|h| !(h.x_mm.is_finite() && h.y_mm.is_finite()))
    {
        return Err("a hole has a coordinate that is not a number".into());
    }
    let tools: Vec<u8> = holes.iter().map(|h| h.tool).collect();
    let pens = pens_for(&tools, map)?;
    let min_x = holes.iter().map(|h| h.x_mm).fold(f64::INFINITY, f64::min);
    let min_y = holes.iter().map(|h| h.y_mm).fold(f64::INFINITY, f64::min);
    let (lowest_x, lowest_y) = (min_x, min_y);
    let (min_x, min_y) = origin.unwrap_or((min_x, min_y));
    let (dx, dy) = if keep_negative {
        (0.0, 0.0)
    } else {
        (
            if min_x < 0.0 { -min_x } else { 0.0 },
            if min_y < 0.0 { -min_y } else { 0.0 },
        )
    };
    if !keep_negative {
        not_negative((lowest_x + dx, lowest_y + dy), per_mm)?;
    }
    // the pen is the drill the machine takes: two widths on one pen would be drilled with one of them
    let mut width_of: std::collections::BTreeMap<u8, (u8, f64)> = Default::default();
    for h in holes {
        let Some(&(_, pen)) = pens.iter().find(|(t, _)| *t == h.tool) else {
            continue;
        };
        let (first, width) = *width_of.entry(pen).or_insert((h.tool, h.diameter_mm));
        if (width - h.diameter_mm).abs() > 0.005 {
            return Err(format!(
                "drill tools {first} ({width} mm) and {} ({} mm) share pen {pen}: give each diameter a pen of its own in hpgl_pen_map",
                h.tool, h.diameter_mm
            ));
        }
    }
    let mut order: Vec<(u8, u8)> = pens.clone();
    order.sort_by_key(|(_, p)| *p);
    let mut s = String::from("IN;\n");
    for (tool, pen) in order {
        s.push_str(&format!("SP{pen};\n"));
        for h in holes.iter().filter(|h| h.tool == tool) {
            s.push_str(&format!(
                "PU{},{};PD;PU;\n",
                units(h.x_mm + dx, per_mm),
                units(h.y_mm + dy, per_mm)
            ));
        }
    }
    s.push_str("PU0,0;SP0;\n");
    check_range_at(&s, per_mm)?;
    Ok(s)
}
