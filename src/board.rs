// =============================================================================
// EH3D-ISOCAM - src/board.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The steps that the command line and the window share, so that both do the same thing: reading a drill file or an outline with the checks of the kind of file, laying the board out,
//! the plots, the drill files, the cut round the board and the openings of the solder mask as text, and the guard that keeps an output from being written over an input.

use crate::config::Settings;
use crate::contour::Loop;
use crate::corners::{drop_small_cutouts, round_outline};
use crate::drill::{
    add_tabs_clear_of_corners, drill_travel_mm, order_holes, read_outline, route_outline,
    write_drills_in_format, write_route_excellon_in_format, DrillOrder, DrillStyle, Hole, Outline,
    TabReport, Tabs,
};
use crate::fiducial::{apply_to_holes, apply_to_passes, Fit};
use crate::filetype;
use crate::gcode::{write_fitted, Surface};
use crate::heightmap::HeightMap;
use crate::hpgl::{
    isocam_style, set_pen_speed, write_holes_scaled, write_opts, PenBy, PlotOptions,
};
use crate::isolate::Pass;
use crate::machine::{check_holes, check_passes, check_program};
use crate::mask;
use crate::order::{arrange, Cut};
use crate::transform::{alignment_pattern, lay_out, Axis, Board};
use crate::units::Unit;
use eh3d_gerberviewer::scene::{Bounds, Scene, Shape};
use eh3d_parser_gerber::{parse_bytes_with, read_file_limited, InputLimits};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// The name of a file without its folder.
pub fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string())
}

/// The largest file that is read, in bytes, from the settings.
pub fn input_limit(s: &Settings) -> usize {
    (s.max_input_mb * 1_048_576.0) as usize
}

/// The text of a file, read with the size limit: UTF-8 (with or without a byte order mark) as it is, anything else as Latin-1.
pub fn read_text(path: &Path, s: &Settings) -> Result<String, String> {
    let name = file_name(path);
    let limits = InputLimits {
        max_bytes: input_limit(s),
    };
    let bytes = read_file_limited(path, &limits).map_err(|e| format!("{name}: {e}"))?;
    let text = match String::from_utf8(bytes) {
        Ok(t) => t,
        Err(e) => e.into_bytes().iter().map(|&b| char::from(b)).collect(),
    };
    Ok(text.strip_prefix('\u{feff}').unwrap_or(&text).to_string())
}

/// Whether two paths are the same file (compared by their canonical names when both exist).
pub fn same_file(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}

/// Whether the output is one of the files the work reads: writing there would destroy the input.
pub fn is_input(out: &Path, inputs: &[&Path]) -> bool {
    inputs.iter().any(|p| same_file(p, out))
}

/// The lower-case extension of a name, without the dot.
pub fn extension(path: &Path) -> String {
    path.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default()
}

/// A drill file that was read.
#[derive(Debug, Clone)]
pub struct DrillFile {
    pub path: PathBuf,
    pub name: String,
    pub holes: Vec<Hole>,
    /// What the reader did not understand or did not use, each with the reason.
    pub notes: Vec<String>,
}

impl DrillFile {
    /// How many different drill tools the holes use.
    pub fn tools(&self) -> usize {
        let mut t: Vec<u8> = self.holes.iter().map(|h| h.tool).collect();
        t.sort_unstable();
        t.dedup();
        t.len()
    }
}

/// Reads a drill file the way the command line does: with the size limit, refusing what is not a drill file by its text, and with the units of the person when they are given.
pub fn read_drill_file(
    path: &Path,
    s: &Settings,
    units: Option<eh3d_parser_excellon::Units>,
) -> Result<DrillFile, String> {
    read_drill_file_in(path, s, units, crate::lang::Lang::from_env())
}

/// [`read_drill_file`] with the language of the errors of the list of drill tools.
pub fn read_drill_file_in(
    path: &Path,
    s: &Settings,
    units: Option<eh3d_parser_excellon::Units>,
    lang: crate::lang::Lang,
) -> Result<DrillFile, String> {
    let name = file_name(path);
    let text = read_text(path, s)?;
    filetype::expect_drills(&name, filetype::detect(&text))?;
    let d = crate::drill_tools::read_drills(&text, units, s, lang)
        .map_err(|e| format!("{name}: {e}"))?;
    Ok(DrillFile {
        path: path.to_path_buf(),
        name,
        holes: d.holes,
        notes: d.notes,
    })
}

/// A board outline that was read.
#[derive(Debug, Clone)]
pub struct OutlineFile {
    pub path: PathBuf,
    pub name: String,
    pub closed: Vec<Loop>,
    /// The runs that do not close; they are left out.
    pub open_runs: usize,
    /// The shapes a Gerber outline stamps (flashes); they are not lines of the cut.
    pub flashes: usize,
    /// What the reader lost or doubted of a Gerber outline: a cut worked out from it cannot be trusted.
    pub unread: Option<String>,
}

/// What the reader of Gerber files says it lost or doubted of an outline layer. A DXF drawing and a plot file are not Gerber and give None.
pub fn outline_unread(name: &str, text: &str) -> Option<String> {
    let lower = name.to_ascii_lowercase();
    if [".dxf", ".plt", ".hpgl", ".hp", ".hgl"]
        .iter()
        .any(|x| lower.ends_with(x))
    {
        return None;
    }
    let limits = InputLimits {
        max_bytes: text.len(),
    };
    match parse_bytes_with(text.as_bytes(), &limits) {
        Ok(file) => crate::report::unread_layer(&file.diagnostics),
        Err(e) => Some(e.to_string()),
    }
}

/// Reads the outline of a board from a Gerber outline layer, a DXF drawing or a plot file (by the extension of the name).
pub fn read_outline_file(path: &Path, s: &Settings) -> Result<OutlineFile, String> {
    let name = file_name(path);
    let text = read_text(path, s)?;
    let o = read_outline(&name, &text).map_err(|e| format!("{name}: {e}"))?;
    let unread =
        outline_unread(&name, &text).or_else(|| (!o.open.is_empty()).then(|| loose_ends(&o.open)));
    Ok(OutlineFile {
        path: path.to_path_buf(),
        name,
        closed: o.closed,
        open_runs: o.open.len(),
        flashes: crate::layers::outline_flashes(&text),
        unread,
    })
}

/// The one box of a board, which places every output of it (turning, turning over, panel, scale, alignment holes and the origin of the plots): the box of the outline when there is one;
/// otherwise the union of everything that is loaded, that is the copper, the holes (with their size) and the boxes of the other layers.
pub fn common_box(board: &Board, others: &[Bounds]) -> Bounds {
    let mut b = Bounds::empty();
    for p in board.outline.iter().flatten() {
        b.include(p.0, p.1);
    }
    if !b.is_empty() {
        return b;
    }
    let holes = board.holes.iter().flat_map(|h| {
        let r = h.diameter_mm.max(0.0) / 2.0;
        [(h.x_mm - r, h.y_mm - r), (h.x_mm + r, h.y_mm + r)]
    });
    for other in std::iter::once(&board.scene.bounds()).chain(others) {
        if !other.is_empty() {
            b.include(other.min_x, other.min_y);
            b.include(other.max_x, other.max_y);
        }
    }
    for (x, y) in holes {
        b.include(x, y);
    }
    b
}

/// Lays a board out as the settings say (turned, turned over, repeated on a panel) about its [`common_box`]. Returns the board and the box of the whole panel.
pub fn lay_board(
    mut board: Board,
    others: &[Bounds],
    s: &Settings,
) -> Result<(Board, Bounds), String> {
    // with no outline, the box stands in for it while the board is laid out, and is taken away again
    let stands_in = board.outline.iter().all(Vec::is_empty);
    if stands_in {
        let b = common_box(&board, others);
        board.outline = if b.is_empty() {
            Vec::new()
        } else {
            vec![vec![
                (b.min_x, b.min_y),
                (b.max_x, b.min_y),
                (b.max_x, b.max_y),
                (b.min_x, b.max_y),
            ]]
        };
    }
    let (mut laid, whole) = lay_out(&board, &s.layout())?;
    if stands_in {
        laid.outline.clear();
    }
    Ok((laid, whole))
}

/// [`lay_board`] of the copper, the holes and the outline, with the boxes of the other layers that are loaded.
pub fn lay(
    scene: &Scene,
    holes: &[Hole],
    outline: &[Loop],
    others: &[Bounds],
    s: &Settings,
) -> Result<(Board, Bounds), String> {
    let board = Board {
        scene: scene.clone(),
        holes: holes.to_vec(),
        outline: outline.to_vec(),
    };
    lay_board(board, others, s)
}

/// The centre of the box of the whole board (or panel); the origin when it is empty.
pub fn centre_of(b: &Bounds) -> (f64, f64) {
    if b.is_empty() {
        (0.0, 0.0)
    } else {
        ((b.min_x + b.max_x) / 2.0, (b.min_y + b.max_y) / 2.0)
    }
}

/// The rows of a table of reference points: a row that starts with a number (a header row, an empty line and a line that starts with `#` are left out).
pub fn mark_rows(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| {
            let first = line
                .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
                .find(|t| !t.is_empty());
            let numeric = first.is_some_and(|t| {
                t.trim_start_matches(['+', '-', '.'])
                    .starts_with(|c: char| c.is_ascii_digit())
            });
            !line.is_empty() && !line.starts_with('#') && numeric
        })
        .collect()
}

/// The passes with the scale and the correction from the reference points applied (the fit is returned when there are reference points).
pub fn move_passes(
    passes: &[Pass],
    s: &Settings,
    whole: &Bounds,
) -> Result<(Vec<Pass>, Option<Fit>), String> {
    let (t, fit) = s.transform(centre_of(whole))?;
    let mut moved = passes.to_vec();
    if !t.is_identity() {
        apply_to_passes(&mut moved, &t)?;
    }
    Ok((moved, fit))
}

/// The smallest X and Y of a job for the plots: the box of the board where the work goes (scale, reference points and offset applied) less the margin, the same for the
/// isolation and for the holes of one board. The box of the board as it was read would move a plot whose coordinates the offset has already made positive.
pub fn plot_origin(s: &Settings, whole: &Bounds) -> Option<(f64, f64)> {
    let finite = [whole.min_x, whole.min_y, whole.max_x, whole.max_y]
        .iter()
        .all(|v| v.is_finite());
    if !finite {
        return None;
    }
    // a transformation that cannot be made is refused where the work itself is moved
    let (t, _) = s.transform(centre_of(whole)).ok()?;
    let corners = [
        (whole.min_x, whole.min_y),
        (whole.max_x, whole.min_y),
        (whole.min_x, whole.max_y),
        (whole.max_x, whole.max_y),
    ]
    .map(|p| t.apply(p));
    let min_x = corners.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    let min_y = corners.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    // the cut round the board runs half its tool outside the board
    let m = s.hpgl_margin_mm.max(s.route_tool_mm / 2.0);
    // a board that is moved anyway makes room as well for the holes that hold it when it is turned over, which are outside it
    let side = |edge: f64| {
        if edge - m < 0.0 {
            edge - m.max(s.alignment_margin_mm)
        } else {
            edge - m
        }
    };
    Some((side(min_x), side(min_y)))
}

/// How far the plots of a job are moved so that no coordinate is negative, in mm; `None` when they stay where the drill file has them.
pub fn plot_shift(s: &Settings, whole: &Bounds) -> Option<(f64, f64)> {
    if !s.hpgl_shift_negative {
        return None;
    }
    let (x, y) = plot_origin(s, whole)?;
    let (dx, dy) = ((-x).max(0.0), (-y).max(0.0));
    (dx > 0.0 || dy > 0.0).then_some((dx, dy))
}

/// The passes where a plot puts them.
fn shifted(passes: &[Pass], (dx, dy): (f64, f64)) -> Vec<Pass> {
    let mut moved = passes.to_vec();
    for p in &mut moved {
        for q in p.paths.iter_mut().chain(p.open.iter_mut()).flatten() {
            *q = (q.0 + dx, q.1 + dy);
        }
    }
    moved
}

/// How a plot is written, from the settings.
pub fn plot_options(s: &Settings, whole: &Bounds) -> PlotOptions {
    PlotOptions {
        keep_negative: !s.hpgl_shift_negative,
        pen_of_pass: Vec::new(),
        origin: plot_origin(s, whole),
        units_per_mm: s.hpgl_units_per_mm,
        arc_tolerance_mm: s.hpgl_arc_fit_tolerance_mm,
    }
}

/// A plot file with the pen speed and the style of the settings.
pub fn finish_plot(s: &Settings, text: Result<String, String>) -> Result<String, String> {
    let text = set_pen_speed(&text?, s.hpgl_pen_speed_cm_s)?;
    Ok(if s.hpgl_isocam_style {
        isocam_style(&text)
    } else {
        text
    })
}

/// The height map the settings name (`heightmap_file`), read with the size limit of every other file; `None` when there is none.
pub fn load_heightmap(s: &Settings) -> Result<Option<HeightMap>, String> {
    if s.heightmap_file.is_empty() {
        return Ok(None);
    }
    let path = Path::new(&s.heightmap_file);
    let text = read_text(path, s)?;
    HeightMap::parse(&text)
        .map(Some)
        .map_err(|e| format!("{}: {e}", s.heightmap_file))
}

/// The first place the height map has no measurement for: the place of Z zero, or a point of a path. A path is straight between its points and the area is a rectangle, so the points
/// are enough.
fn outside_map(passes: &[Pass], map: &HeightMap, s: &Settings) -> Option<String> {
    let area = format!(
        "the measured area of the height map (X {} to {}, Y {} to {})",
        map.x0, map.x1, map.y0, map.y1
    );
    let (rx, ry) = (s.heightmap_ref_x_mm, s.heightmap_ref_y_mm);
    if !map.covers(rx, ry) {
        return Some(format!(
            "the place of Z zero ({rx}, {ry}) is outside {area}"
        ));
    }
    passes
        .iter()
        .flat_map(|p| p.paths.iter().chain(p.open.iter()))
        .flatten()
        .find(|&&(x, y)| !map.covers(x, y))
        .map(|&(x, y)| format!("a path goes to X{x:.3} Y{y:.3}, outside {area}"))
}

/// What the safe height has to keep above the highest point of a height map, in mm.
const HEIGHTMAP_CLEARANCE_MM: f64 = 0.1;

/// The G-code of the passes as the settings say, walked against the limits of the machine (its table, the margin kept from the edges, the deepest cut and the fastest spindle). A
/// program that breaks a limit is refused with the line, unless `force` is given: then it is written and the notice comes back with it, to be shown.
pub fn gcode_program(
    passes: &[Pass],
    s: &Settings,
    force: bool,
) -> Result<(String, Vec<String>), String> {
    let map = load_heightmap(s)?;
    let mut notes = Vec::new();
    if let Some(map) = &map {
        // a rapid move goes at the safe height: the table may not reach it anywhere
        let top = map.z.iter().copied().fold(0.0, f64::max);
        let safe = s.job().safe_z_mm;
        if top + HEIGHTMAP_CLEARANCE_MM >= safe {
            return Err(format!(
                "the height map goes up to {top:.3} mm and safe_z_mm is {safe:.3} mm: the rapid moves would cross the board; raise safe_z_mm above {:.3}",
                top + HEIGHTMAP_CLEARANCE_MM
            ));
        }
        if let Some(why) = outside_map(passes, map, s) {
            if !s.heightmap_extrapolate_edge {
                return Err(format!(
                    "{why}: the table was not measured there; measure a larger area, or set heightmap_extrapolate_edge = yes to take the height of the nearest edge"
                ));
            }
            notes.push(format!(
                "{why}: the height of the nearest edge is taken there"
            ));
        }
    }
    let g = match &map {
        None => write_fitted(
            passes,
            &s.job(),
            &s.order(),
            s.output_units,
            None,
            s.arc_fit_tolerance_mm,
        )?,
        Some(map) => {
            if s.output_units != Unit::Mm {
                return Err(
                    "a height map is in mm: write the G-code in mm (output_units = mm)".into(),
                );
            }
            let (rx, ry) = (s.heightmap_ref_x_mm, s.heightmap_ref_y_mm);
            let range = map.deviation_from(rx, ry);
            if range > s.heightmap_max_range_mm {
                return Err(format!(
                    "the table of the height map is {range:.3} mm above or below its height at the zero ({rx}, {ry}), more than heightmap_max_range_mm ({}): check the map and where Z zero was set",
                    s.heightmap_max_range_mm
                ));
            }
            let zero = map.height_at(rx, ry);
            let height = |x: f64, y: f64| map.height_at(x, y) - zero;
            let surface = Surface {
                height_mm: &height,
                max_segment_mm: s.heightmap_max_segment_mm,
            };
            let text = write_fitted(
                passes,
                &s.job(),
                &s.order(),
                s.output_units,
                Some(&surface),
                s.arc_fit_tolerance_mm,
            )?;
            // a comment line, with nothing in the name of the file that could end it
            let name: String = file_name(Path::new(&s.heightmap_file))
                .chars()
                .map(|c| {
                    // and nothing GRBL takes out of the stream and obeys, even inside a comment
                    if matches!(c, '(' | ')' | ';' | '!' | '~' | '?')
                        || !(c == ' ' || c.is_ascii_graphic())
                    {
                        '_'
                    } else {
                        c
                    }
                })
                .collect();
            format!("(Z follows the height map {name})\n{text}")
        }
    };
    let limits = s.machine_limits();
    if !limits.is_off() {
        if let Err(why) = check_program(&g, &limits) {
            if !force {
                return Err(format!("{why}; --force writes it anyway"));
            }
            notes.push(why);
        }
    }
    Ok((g, notes))
}

/// The program with arcs against the program with every piece straight, for the same passes: the moves each makes, how many arcs there are and how far apart the two cuts are in
/// length. None when `arc_fit_tolerance_mm` is 0. The longest cut of the two programs is walked by the interpreter, so the comparison is of what a machine would do.
pub fn arc_comparison(passes: &[Pass], s: &Settings) -> Result<Option<ArcComparison>, String> {
    if s.arc_fit_tolerance_mm <= 0.0 {
        return Ok(None);
    }
    let mut straight = s.clone();
    straight.arc_fit_tolerance_mm = 0.0;
    let (with_arcs, _) = gcode_program(passes, s, true)?;
    let (polygon, _) = gcode_program(passes, &straight, true)?;
    let a = crate::simulate::run(&with_arcs, 0.0);
    let p = crate::simulate::run(&polygon, 0.0);
    Ok(Some(ArcComparison {
        polygon_moves: p.moves,
        fitted_moves: a.moves,
        arcs: with_arcs
            .lines()
            .filter(|l| l.starts_with("G2 ") || l.starts_with("G3 "))
            .count(),
        polygon_cut_mm: p.cut_mm,
        fitted_cut_mm: a.cut_mm,
    }))
}

/// The result of [`arc_comparison`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArcComparison {
    pub polygon_moves: usize,
    pub fitted_moves: usize,
    pub arcs: usize,
    pub polygon_cut_mm: f64,
    pub fitted_cut_mm: f64,
}

impl ArcComparison {
    /// The sentence for the notes of the window and the command line, in a language.
    pub fn note(&self, lang: crate::lang::Lang, tol_mm: f64) -> String {
        crate::lang::fill(
            crate::lang::Msg::NoteArcsFitted.tr(lang),
            &[
                &self.fitted_moves.to_string(),
                &self.polygon_moves.to_string(),
                &tol_mm.to_string(),
            ],
        )
    }
}

/// The cut round the outline that a plot of the isolation carries with `plot_outline`, as `route` cuts it: with the bridges of the settings, the cutouts first and the outside
/// of the board last, laid out as the passes are. A cutout that the routing tool does not go into is refused, as it would be missing from the board.
fn plot_cut(s: &Settings, whole: &Bounds, outline: &[Loop]) -> Result<Vec<Pass>, String> {
    let o = Outline {
        closed: shape_outline(outline, s).0,
        open: Vec::new(),
    };
    let mut cut = route_outline(&o, s.route_tool_mm, s.res_mm.min(s.route_tool_mm / 2.0))?;
    let missed = missed_cutouts(&o.closed, &cut);
    if let Some(&(x, y)) = missed.first() {
        return Err(format!(
            "plot_outline: {} cutout(s) of the outline are narrower than the routing tool of {} mm and would not be cut, the first near ({x:.3}, {y:.3}); use a narrower route_tool_mm or plot_outline = no",
            missed.len(),
            s.route_tool_mm
        ));
    }
    if s.tab_count > 0 {
        add_tabs_clear_of_corners(
            &mut cut,
            s.route_tool_mm,
            &Tabs {
                count: s.tab_count,
                width_mm: s.tab_width_mm,
                min_length_mm: s.tab_min_length_mm,
            },
            s.tab_corner_clearance_mm,
        )?;
    }
    let mut cuts = inner_first(&cut, &o.closed);
    let (t, _) = s.transform(centre_of(whole))?;
    if !t.is_identity() {
        apply_to_passes(&mut cuts, &t)?;
    }
    Ok(cuts)
}

/// The first place where a plot of the isolation leaves the table of the machine, the cut round the outline of `plot_outline` included; None when it fits or no table is set.
pub fn plot_outside_table(
    passes: &[Pass],
    s: &Settings,
    whole: &Bounds,
    outline: &[Loop],
) -> Result<Option<String>, String> {
    let limits = s.machine_limits();
    if limits.table_mm.is_none() {
        return Ok(None);
    }
    let mut all = passes.to_vec();
    if s.plot_outline && !outline.is_empty() {
        all.extend(plot_cut(s, whole, outline)?);
    }
    if let Some(by) = plot_shift(s, whole) {
        all = shifted(&all, by);
    }
    Ok(check_passes(&all, &limits).err())
}

/// The isolation passes (already moved by the scale and the reference points) as a plot file. With `plot_outline` the cut round the outline goes last, on its own pen.
pub fn isolation_plot(
    passes: &[Pass],
    s: &Settings,
    whole: &Bounds,
    outline: &[Loop],
) -> Result<String, String> {
    let pl = s.plan()?;
    let order = s.order();
    let pens = if pl.tools.len() > 1 || pl.rubout.is_some() {
        PenBy::Tool
    } else {
        PenBy::Pass
    };
    let mut all = passes.to_vec();
    let mut opts = plot_options(s, whole);
    if s.plot_outline {
        if outline.is_empty() {
            return Err("plot_outline needs the outline of the board: give --outline FILE".into());
        }
        let cuts = plot_cut(s, whole, outline)?;
        // the pens of the passes as they would be, then the cut after them
        let usual = |k: usize, p: &Pass| match pens {
            PenBy::Pass => k + 1,
            PenBy::Tool => p.tool + 1,
        };
        let mut pen_of: Vec<usize> = all
            .iter()
            .enumerate()
            .map(|(k, p)| match s.hpgl_isolation_pen {
                0 => usual(k, p),
                n => usize::from(n),
            })
            .collect();
        let outline_pen = match s.hpgl_outline_pen {
            0 => pen_of.iter().copied().max().unwrap_or(0) + 1,
            n => usize::from(n),
        };
        pen_of.resize(pen_of.len() + cuts.len(), outline_pen);
        all.extend(cuts);
        opts.pen_of_pass = pen_of;
    }
    finish_plot(s, write_opts(&all, &order, pens, &opts))
}

/// Adds the holes that hold the board when it is turned over. When the tool number of the settings is already used for another diameter, the next free number is taken.
pub fn add_alignment(holes: &mut Vec<Hole>, whole: &Bounds, s: &Settings) -> Result<(), String> {
    let clash = holes
        .iter()
        .any(|h| h.tool == s.alignment_tool && (h.diameter_mm - s.alignment_hole_mm).abs() > 0.005);
    let tool = if clash {
        holes
            .iter()
            .map(|h| h.tool)
            .max()
            .and_then(|m| m.checked_add(1))
            .ok_or("no free tool number for the alignment holes")?
    } else {
        s.alignment_tool
    };
    holes.extend(alignment_pattern(
        whole,
        s.alignment_hole_mm,
        s.alignment_margin_mm,
        s.alignment_holes,
        s.mirror.unwrap_or(Axis::Vertical),
        tool,
        s.alignment_pattern,
        (s.alignment_special_a_mm, s.alignment_special_b_mm),
    )?);
    Ok(())
}

/// A drill file or a plot of holes, and how many holes it has.
#[derive(Debug, Clone)]
pub struct DrillJob {
    pub text: String,
    pub holes: usize,
    /// The distance the drill travels over the holes in the order of the file and in the order written (the same when `drill_order` is `file`), from the starting point, in mm.
    pub travel_file_mm: f64,
    pub travel_mm: f64,
    /// The first hole that leaves the table of the machine, when the settings describe a table; `None` when they all fit or no table is set.
    pub outside_table: Option<String>,
}

/// The holes (already laid out) as a drill file, or as a plot with a pen for each drill. With `align` the holes that hold the board are added first; the scale and the correction
/// from the reference points are applied.
pub fn drills_job(
    mut holes: Vec<Hole>,
    whole: &Bounds,
    s: &Settings,
    align: bool,
    plot: bool,
) -> Result<DrillJob, String> {
    if align {
        add_alignment(&mut holes, whole, s)?;
    }
    let (t, _) = s.transform(centre_of(whole))?;
    if !t.is_identity() {
        apply_to_holes(&mut holes, &t)?;
    }
    let start = (s.start_x_mm, s.start_y_mm);
    let travel_file_mm = drill_travel_mm(&holes, start);
    if s.drill_order != DrillOrder::File {
        holes = order_holes(&holes, start, s.drill_order);
    }
    let travel_mm = drill_travel_mm(&holes, start);
    // the table is checked where the file puts the holes: a plot is moved
    let mut placed = holes.clone();
    if let Some((dx, dy)) = plot.then(|| plot_shift(s, whole)).flatten() {
        for h in &mut placed {
            h.x_mm += dx;
            h.y_mm += dy;
        }
    }
    let outside_table = check_holes(&placed, &s.machine_limits()).err();
    let text = if plot {
        finish_plot(
            s,
            write_holes_scaled(
                &holes,
                &s.hpgl_pen_map,
                !s.hpgl_shift_negative,
                plot_origin(s, whole),
                s.hpgl_units_per_mm,
            ),
        )?
    } else {
        write_drills_in_format(
            &holes,
            &DrillStyle {
                plain: s.ncd_isocam_style,
                digits: s.ncd_digits,
            },
            s.excellon_format,
        )?
    };
    Ok(DrillJob {
        text,
        holes: holes.len(),
        travel_file_mm,
        travel_mm,
        outside_table,
    })
}

/// The closed paths of the outline as the tool will go round them: the small cutouts left out (`outline_min_cutout_mm`) and the corners rounded (`outline_corner_radius_mm`).
/// Returns them with how many cutouts were left out, how many corners were rounded and how many of those got a smaller radius than asked for. With both settings at 0 the
/// paths come back as they were.
pub fn shape_outline(closed: &[Loop], s: &Settings) -> (Vec<Loop>, usize, usize, usize) {
    let (kept, dropped) = drop_small_cutouts(closed, s.outline_min_cutout_mm);
    if s.outline_corner_radius_mm > 0.0 {
        let r = round_outline(
            &kept,
            s.outline_corner_radius_mm,
            (s.res_mm / 2.0).max(0.001),
        );
        (r.paths, dropped, r.rounded, r.limited)
    } else {
        (kept, dropped, 0, 0)
    }
}

/// The cut round the board as a file, with how long it is and what the bridges did.
#[derive(Debug, Clone)]
pub struct RouteJob {
    pub text: String,
    pub paths: usize,
    pub cut_mm: f64,
    pub tabs: TabReport,
    /// The cutouts left out of the cut because they are smaller than `outline_min_cutout_mm`.
    pub cutouts_dropped: usize,
    /// A point of each cutout the tool does not go into, because it is narrower than the tool.
    pub cutouts_missed: Vec<(f64, f64)>,
    /// The corners rounded with `outline_corner_radius_mm`, and how many of them got a smaller radius because their sides are short.
    pub corners_rounded: usize,
    pub corners_limited: usize,
    /// What is wrong with the cut against the table of the machine (the first path that leaves it), when the settings describe a table; `None` when it fits or no table is set.
    pub outside_table: Option<String>,
}

/// The path of the tool round the closed paths of the outline (already laid out), with bridges when the settings ask for them, as a plot file or a routing Excellon file.
pub fn route_job(
    closed: &[Loop],
    whole: &Bounds,
    s: &Settings,
    plot: bool,
) -> Result<RouteJob, String> {
    let (shaped, cutouts_dropped, corners_rounded, corners_limited) = shape_outline(closed, s);
    let outline = Outline {
        closed: shaped,
        open: Vec::new(),
    };
    let mut pass = route_outline(
        &outline,
        s.route_tool_mm,
        s.res_mm.min(s.route_tool_mm / 2.0),
    )?;
    let cutouts_missed = missed_cutouts(&outline.closed, &pass);
    let tabs = if s.tab_count > 0 {
        add_tabs_clear_of_corners(
            &mut pass,
            s.route_tool_mm,
            &Tabs {
                count: s.tab_count,
                width_mm: s.tab_width_mm,
                min_length_mm: s.tab_min_length_mm,
            },
            s.tab_corner_clearance_mm,
        )?
    } else {
        TabReport::default()
    };
    // the cutouts first and the outside of the board last: once the outside is cut the board is loose
    let mut passes = inner_first(&pass, &outline.closed);
    let (t, _) = s.transform(centre_of(whole))?;
    if !t.is_identity() {
        apply_to_passes(&mut passes, &t)?;
    }
    let outside_table = match plot.then(|| plot_shift(s, whole)).flatten() {
        Some(by) => check_passes(&shifted(&passes, by), &s.machine_limits()),
        None => check_passes(&passes, &s.machine_limits()),
    }
    .err();
    let order = s.order();
    let text = if plot {
        let mut opts = plot_options(s, whole);
        opts.pen_of_pass = vec![1; passes.len()];
        finish_plot(s, write_opts(&passes, &order, PenBy::Pass, &opts))?
    } else {
        let mut at = order.start;
        let mut arranged = Vec::new();
        for p in &passes {
            let (cuts, end) = arrange(&p.cuts(), &order, at);
            arranged.extend(cuts);
            at = end;
        }
        write_route_excellon_in_format(&arranged, s.route_tool_mm, 1, s.excellon_format)?
    };
    let cuts: Vec<Cut> = passes.iter().flat_map(Pass::cuts).collect();
    Ok(RouteJob {
        text,
        paths: cuts.len(),
        cut_mm: cuts.iter().map(Cut::length_mm).sum(),
        tabs,
        cutouts_dropped,
        cutouts_missed,
        corners_rounded,
        corners_limited,
        outside_table,
    })
}

/// Whether a point is inside a closed path (even-odd).
fn inside(p: (f64, f64), path: &[(f64, f64)]) -> bool {
    let mut odd = false;
    let mut last = match path.last() {
        Some(&l) => l,
        None => return false,
    };
    for &q in path {
        if (q.1 > p.1) != (last.1 > p.1)
            && p.0 < (last.0 - q.0) * (p.1 - q.1) / (last.1 - q.1) + q.0
        {
            odd = !odd;
        }
        last = q;
    }
    odd
}

/// How many closed paths of the outline a point is inside.
fn depth_of(p: (f64, f64), outline: &[Loop]) -> usize {
    outline.iter().filter(|l| inside(p, l)).count()
}

/// The first point of every cutout (a path of the outline inside an odd number of others) with no path of the tool inside it.
fn missed_cutouts(outline: &[Loop], cut: &Pass) -> Vec<(f64, f64)> {
    outline
        .iter()
        .enumerate()
        .filter_map(|(i, hole)| {
            let &first = hole.first()?;
            let around = outline
                .iter()
                .enumerate()
                .filter(|(j, l)| *j != i && inside(first, l))
                .count();
            let reached = cut
                .paths
                .iter()
                .any(|path| path.first().is_some_and(|&p| inside(p, hole)));
            (around % 2 == 1 && !reached).then_some(first)
        })
        .collect()
}

/// The paths of the cut in groups, the deepest inside the board first and the outside of the board last.
fn inner_first(cut: &Pass, outline: &[Loop]) -> Vec<Pass> {
    let mut groups = std::collections::BTreeMap::new();
    for (closed, path) in cut
        .paths
        .iter()
        .map(|p| (true, p))
        .chain(cut.open.iter().map(|p| (false, p)))
    {
        let depth = path.first().map_or(0, |&p| depth_of(p, outline));
        let group = groups
            .entry(std::cmp::Reverse(depth))
            .or_insert_with(|| Pass {
                paths: Vec::new(),
                open: Vec::new(),
                ..cut.clone()
            });
        if closed {
            group.paths.push(path.clone());
        } else {
            group.open.push(path.clone());
        }
    }
    groups.into_values().collect()
}

/// The loose ends of the runs of an outline that do not close, for a message.
pub fn loose_ends(open: &[Loop]) -> String {
    open.iter()
        .take(4)
        .filter_map(|run| Some((run.first()?, run.last()?)))
        .map(|(a, b)| {
            format!(
                "the outline does not close from ({:.3}, {:.3}) to ({:.3}, {:.3})",
                a.0, a.1, b.0, b.1
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

/// The openings of the solder mask as a Gerber file.
#[derive(Debug, Clone)]
pub struct MaskJob {
    pub text: String,
    pub openings: usize,
    pub notes: Vec<String>,
}

/// A region with a hole is one outline with a slit of no width to the hole, walked there and back. The margin round a region is a round pen along its edges, and along a slit it would
/// open the mask across the hole: those strokes are taken out.
fn drop_slit_margins(open: &mut Scene, layer: &Scene, margin_mm: f64) {
    let key =
        |a: (f64, f64), b: (f64, f64)| [a.0.to_bits(), a.1.to_bits(), b.0.to_bits(), b.1.to_bits()];
    let mut slits = HashSet::new();
    for shape in &layer.shapes {
        if let Shape::Region { pts } = shape {
            let edges: Vec<_> = (0..pts.len())
                .map(|i| (pts[i], pts[(i + 1) % pts.len()]))
                .collect();
            let walked: HashSet<_> = edges.iter().map(|e| key(e.0, e.1)).collect();
            slits.extend(
                edges
                    .iter()
                    .filter(|e| walked.contains(&key(e.1, e.0)))
                    .map(|e| key(e.0, e.1)),
            );
        }
    }
    open.shapes.retain(|s| match s {
        Shape::Stroke { x0, y0, x1, y1, w } => {
            *w != 2.0 * margin_mm || !slits.contains(&key((*x0, *y0), (*x1, *y1)))
        }
        _ => true,
    });
}

/// The openings of the solder mask, from the mask layer when there is one or from the pads of the copper, `margin_mm` beyond each pad.
pub fn mask_job(
    copper: &Scene,
    mask_layer: Option<&Scene>,
    margin_mm: f64,
) -> Result<MaskJob, String> {
    let mut open = mask::openings(copper, mask_layer, margin_mm)?;
    if let Some(layer) = mask_layer.filter(|_| margin_mm > 0.0) {
        drop_slit_margins(&mut open, layer, margin_mm);
    }
    Ok(MaskJob {
        text: mask::write_gerber(&open)?,
        openings: open.shapes.len(),
        notes: open.notes.clone(),
    })
}

/// The openings of the mask: from the mask layer when there is one, else from the pads of the copper (see [`crate::layers::pads_scene`]), every shape of each.
pub fn openings_job(
    pads: &Scene,
    mask_layer: Option<&Scene>,
    margin_mm: f64,
) -> Result<MaskJob, String> {
    if mask_layer.is_none() && pads.shapes.is_empty() {
        return Err("the copper has no pads to open".into());
    }
    mask_job(
        &Scene::default(),
        Some(mask_layer.unwrap_or(pads)),
        margin_mm,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const GKO: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.1*%\nD10*\nG01*\nX0Y0D02*\nX500000Y0D01*\nX500000Y300000D01*\nX0Y300000D01*\nX0Y0D01*\nM02*\n";
    const DRILLS: &str =
        "M48\nMETRIC,TZ\nT01C0.8\nT02C3.2\n%\nT01\nX1.0Y2.0\nX3.0Y2.0\nT02\nX5.0Y5.0\nM30\n";

    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("eh3d-isocam-board-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn hole(tool: u8, x: f64, y: f64, d: f64) -> Hole {
        Hole {
            tool,
            x_mm: x,
            y_mm: y,
            diameter_mm: d,
        }
    }

    fn box_outline() -> Vec<Loop> {
        vec![vec![(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (0.0, 10.0)]]
    }

    #[test]
    fn a_drill_file_is_read_with_its_holes_and_tools() {
        let dir = scratch("drills");
        let f = dir.join("board.drl");
        fs::write(&f, DRILLS).unwrap();
        let d = read_drill_file(&f, &Settings::default(), None).unwrap();
        assert_eq!(d.name, "board.drl");
        assert_eq!(d.holes.len(), 3);
        assert_eq!(d.tools(), 2);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_gerber_layer_is_refused_as_a_drill_file_and_a_missing_file_is_an_error() {
        let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/sample.gtl");
        let e = read_drill_file(&sample, &Settings::default(), None).unwrap_err();
        assert!(e.contains("not a drill file"), "{e}");
        assert!(
            read_drill_file(Path::new("/no/such/file.drl"), &Settings::default(), None).is_err()
        );
    }

    #[test]
    fn an_outline_is_read_with_its_closed_paths() {
        let dir = scratch("outline");
        let f = dir.join("board.gko");
        fs::write(&f, GKO).unwrap();
        let o = read_outline_file(&f, &Settings::default()).unwrap();
        assert_eq!((o.closed.len(), o.open_runs), (1, 0));
        let junk = dir.join("junk.gko");
        fs::write(&junk, "nothing here\n").unwrap();
        assert!(read_outline_file(&junk, &Settings::default()).is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_lines_of_a_table_of_marks_skip_the_header_and_the_comments() {
        let text = "dx,dy,mx,my\n# a comment\n\n1,2,1.1,2.1\n 3;4;3.1;4.1 \n-5 6 -5.1 6.1\n";
        assert_eq!(
            mark_rows(text),
            ["1,2,1.1,2.1", "3;4;3.1;4.1", "-5 6 -5.1 6.1"]
        );
        assert!(mark_rows("").is_empty());
    }

    #[test]
    fn the_board_is_turned_over_about_the_middle_of_the_outline() {
        let mut s = Settings::default();
        s.set("mirror", "vertical").unwrap();
        let (b, whole) = lay(
            &Scene::default(),
            &[hole(1, 2.0, 5.0, 0.8)],
            &box_outline(),
            &[],
            &s,
        )
        .unwrap();
        assert!((b.holes[0].x_mm - 18.0).abs() < 1e-9);
        assert!((whole.max_x - 20.0).abs() < 1e-9);
    }

    #[test]
    fn a_panel_repeats_the_holes_and_widens_the_box() {
        let mut s = Settings::default();
        s.set("panel_cols", "2").unwrap();
        let (b, whole) = lay(
            &Scene::default(),
            &[hole(1, 2.0, 5.0, 0.8)],
            &box_outline(),
            &[],
            &s,
        )
        .unwrap();
        assert_eq!(b.holes.len(), 2);
        assert_eq!(b.outline.len(), 2);
        assert!((whole.max_x - 42.0).abs() < 1e-9);
        assert!(lay(&Scene::default(), &[], &[], &[], &s).is_err());
    }

    #[test]
    fn the_common_box_is_the_outline_or_else_everything_that_is_loaded() {
        let copper = Scene {
            shapes: vec![Shape::Disc {
                x: 5.0,
                y: 5.0,
                r: 1.0,
            }],
            ..Scene::default()
        };
        let holes = [hole(1, 30.0, 2.0, 2.0)];
        let other = Bounds {
            min_x: -3.0,
            min_y: 0.0,
            max_x: 1.0,
            max_y: 12.0,
        };
        let s = Settings::default();
        let (b, whole) = lay(&copper, &holes, &[], &[other], &s).unwrap();
        assert!(b.outline.is_empty());
        assert_eq!(
            (whole.min_x, whole.min_y, whole.max_x, whole.max_y),
            (-3.0, 0.0, 31.0, 12.0)
        );
        let (b, whole) = lay(&copper, &holes, &box_outline(), &[other], &s).unwrap();
        assert_eq!(b.outline.len(), 1);
        assert_eq!(
            (whole.min_x, whole.min_y, whole.max_x, whole.max_y),
            (0.0, 0.0, 20.0, 10.0)
        );
    }

    #[test]
    fn the_box_that_stands_in_for_an_outline_is_not_repeated_on_a_panel() {
        let mut s = Settings::default();
        s.set("panel_cols", "2").unwrap();
        s.set("mirror", "vertical").unwrap();
        s.set("rotate_quarters", "1").unwrap();
        let (b, _) = lay(&Scene::default(), &[hole(1, 2.0, 5.0, 0.8)], &[], &[], &s).unwrap();
        assert!(b.outline.is_empty());
        assert_eq!(b.holes.len(), 2);
    }

    #[test]
    fn the_centre_of_a_box_and_of_nothing() {
        let b = Bounds {
            min_x: 0.0,
            min_y: 2.0,
            max_x: 10.0,
            max_y: 4.0,
        };
        assert_eq!(centre_of(&b), (5.0, 3.0));
        assert_eq!(centre_of(&Bounds::empty()), (0.0, 0.0));
    }

    #[test]
    fn the_alignment_holes_take_a_free_tool_when_the_number_is_used() {
        let s = Settings::default();
        let whole = Bounds {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 20.0,
            max_y: 10.0,
        };
        let mut holes = vec![hole(s.alignment_tool, 1.0, 1.0, 1.0)];
        add_alignment(&mut holes, &whole, &s).unwrap();
        assert_eq!(holes.len(), 1 + s.alignment_holes);
        assert!(holes[1..].iter().all(|h| h.tool == s.alignment_tool + 1));
        let mut free = vec![hole(1, 1.0, 1.0, 0.8)];
        add_alignment(&mut free, &whole, &s).unwrap();
        assert!(free[1..].iter().all(|h| h.tool == s.alignment_tool));
    }

    #[test]
    fn the_drills_are_written_as_a_file_or_a_plot_with_the_alignment_holes() {
        let s = Settings::default();
        let whole = Bounds {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 20.0,
            max_y: 10.0,
        };
        let holes = vec![hole(1, 2.0, 5.0, 0.8), hole(2, 4.0, 5.0, 1.0)];
        let file = drills_job(holes.clone(), &whole, &s, false, false).unwrap();
        assert_eq!(file.holes, 2);
        assert!(file.text.starts_with("M48"));
        let plot = drills_job(holes, &whole, &s, true, true).unwrap();
        assert_eq!(plot.holes, 2 + s.alignment_holes);
        assert!(plot.text.contains("PD"));
        assert!(drills_job(Vec::new(), &whole, &s, false, false).is_err());
    }

    #[test]
    fn the_cut_round_the_board_is_a_routing_file_or_a_plot() {
        // one path: no bridge splits it
        let mut s = Settings::default();
        s.set("tab_count", "0").unwrap();
        let whole = Bounds {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 20.0,
            max_y: 10.0,
        };
        let r = route_job(&box_outline(), &whole, &s, false).unwrap();
        assert_eq!(r.paths, 1);
        assert!(r.cut_mm > 60.0);
        assert!(r.text.contains("M15"));
        assert!(route_job(&box_outline(), &whole, &s, true)
            .unwrap()
            .text
            .contains("PD"));
        assert!(route_job(&[], &whole, &s, false).is_err());
    }

    #[test]
    fn bridges_open_the_cut_and_a_short_path_is_counted() {
        let mut s = Settings::default();
        s.set("tab_count", "2").unwrap();
        let whole = Bounds {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 20.0,
            max_y: 10.0,
        };
        let r = route_job(&box_outline(), &whole, &s, false).unwrap();
        assert_eq!(r.tabs.bridges, 2);
        assert_eq!(r.tabs.paths_left_closed, 0);
    }

    #[test]
    fn the_mask_openings_come_from_the_pads_of_the_copper() {
        let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/sample.gtl");
        let s = Settings::default();
        let layer = crate::window::read_layer(&sample, &s).unwrap();
        let m = mask_job(&layer.scene, None, s.mask_margin_mm).unwrap();
        assert!(m.openings > 0);
        assert!(m.text.contains("D03"));
    }

    #[test]
    fn an_output_may_not_be_one_of_the_inputs() {
        let dir = scratch("same");
        let a = dir.join("a.gtl");
        let b = dir.join("b.nc");
        fs::write(&a, "x").unwrap();
        assert!(same_file(&a, &dir.join(".").join("a.gtl")));
        assert!(is_input(&a, &[b.as_path(), a.as_path()]));
        assert!(!is_input(&b, &[a.as_path()]));
        assert_eq!(extension(Path::new("OUT.PLT")), "plt");
        assert_eq!(extension(Path::new("noext")), "");
        let _ = fs::remove_dir_all(&dir);
    }
}
