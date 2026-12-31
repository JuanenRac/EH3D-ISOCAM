// =============================================================================
// EH3D-ISOCAM - src/voronoi.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The Voronoi strategy of the isolation: instead of a path round each piece of copper at the radius of the tool, one path along the line that lies halfway between two separate
//! pieces of copper (every point of it is as far from the one as from the other). The paths are as many as the borders between pieces, never longer than the gaps they cut, and
//! they never go round a piece that has no neighbour. It is a second way to trace the paths, off unless the setting `voronoi` is on. Plain code: nothing here writes a file.
//!
//! How it is made: the copper is drawn on the grid of the isolation, the nearest copper cell of every cell is found (a sweep of vectors that carries the nearest cell of the copper from
//! cell to cell; it is not exact for every cell, only for nearly all), the pieces are numbered, and a cell is on a border when its nearest piece is not the nearest piece of
//! the cell on its right or above it. The border cells are chained into open runs. A run is kept where the gap, twice the distance to the copper, is no wider than
//! `max_gap_mm`; where the gap is narrower than the tool the run is cut and the place is listed (the tool would touch the copper there).

use crate::bitmap::from_scene;
use crate::contour::simplify_open;
use crate::edt::distance_mm;
use crate::isolate::{label, Pass, Plan};
use eh3d_gerberviewer::scene::Scene;

/// The narrowest and the widest `max_gap_mm` that is accepted, in mm.
pub const MAX_GAP_RANGE_MM: (f64, f64) = (0.05, 20.0);

/// A place where two pieces of copper are closer than the tool is wide: nothing is laid there.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Narrow {
    pub x: f64,
    pub y: f64,
    /// The gap between the pieces of copper, in mm.
    pub gap_mm: f64,
}

/// The paths of the Voronoi strategy and what could not be laid.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Voronoi {
    /// One pass of open runs, made with the finest tool of the plan.
    pub passes: Vec<Pass>,
    /// The places where the gap is narrower than the tool (one for each stretch).
    pub narrow: Vec<Narrow>,
    /// The length of all the runs, in mm.
    pub length_mm: f64,
    /// How many pieces of copper are still joined to another by the copper that is left after these paths.
    pub joined: usize,
}

/// How many pieces of copper share a part of what is left once the paths are cut with a tool of radius `radius_mm`.
fn pieces_left_joined(
    bm: &crate::bitmap::Bitmap,
    piece: &[u32],
    paths: &[Vec<(f64, f64)>],
    radius_mm: f64,
    res: f64,
) -> usize {
    let (w, h) = (bm.w, bm.h);
    let origin = bm.centre(0.0, 0.0);
    let step = (
        bm.centre(1.0, 0.0).0 - origin.0,
        bm.centre(0.0, 1.0).1 - origin.1,
    );
    let mut on_path = vec![false; w * h];
    for run in paths {
        for s in run.windows(2) {
            let (dx, dy) = (s[1].0 - s[0].0, s[1].1 - s[0].1);
            let n = (dx.hypot(dy) / (res / 2.0)).ceil().max(1.0) as usize;
            for i in 0..=n {
                let u = i as f64 / n as f64;
                let x = ((s[0].0 + dx * u - origin.0) / step.0).round();
                let y = ((s[0].1 + dy * u - origin.1) / step.1).round();
                if x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h {
                    on_path[y as usize * w + x as usize] = true;
                }
            }
        }
    }
    let near = if on_path.iter().any(|&p| p) {
        Some(distance_mm(&on_path, w, h, res))
    } else {
        None
    };
    let left: Vec<bool> = (0..w * h)
        .map(|i| bm.on[i] || near.as_ref().is_none_or(|d| f64::from(d[i]) > radius_mm))
        .collect();
    let (part, parts) = label(&left, w, h);
    let mut inside: Vec<std::collections::BTreeSet<u32>> =
        vec![std::collections::BTreeSet::new(); parts as usize + 1];
    for i in 0..w * h {
        if piece[i] > 0 && part[i] > 0 {
            inside[part[i] as usize].insert(piece[i]);
        }
    }
    inside.iter().map(|s| s.len()).filter(|&n| n > 1).sum()
}

const FAR: i32 = 1 << 20;

fn d2(v: (i32, i32)) -> i64 {
    i64::from(v.0) * i64::from(v.0) + i64::from(v.1) * i64::from(v.1)
}

/// For every cell, the nearest cell of the copper as an offset from it (`None` when there is no copper at all).
fn nearest(on: &[bool], w: usize, h: usize) -> Vec<(i32, i32)> {
    let mut g: Vec<(i32, i32)> = on
        .iter()
        .map(|&c| if c { (0, 0) } else { (FAR, FAR) })
        .collect();
    let look = |g: &mut [(i32, i32)], x: usize, y: usize, ox: isize, oy: isize| {
        let (nx, ny) = (x as isize + ox, y as isize + oy);
        if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
            return;
        }
        let o = g[ny as usize * w + nx as usize];
        if o.0 >= FAR {
            return;
        }
        let cand = (o.0 + ox as i32, o.1 + oy as i32);
        let cur = &mut g[y * w + x];
        if d2(cand) < d2(*cur) {
            *cur = cand;
        }
    };
    for y in 0..h {
        for x in 0..w {
            for (ox, oy) in [(-1, 0), (0, -1), (-1, -1), (1, -1)] {
                look(&mut g, x, y, ox, oy);
            }
        }
        for x in (0..w).rev() {
            look(&mut g, x, y, 1, 0);
        }
    }
    for y in (0..h).rev() {
        for x in (0..w).rev() {
            for (ox, oy) in [(1, 0), (0, 1), (-1, 1), (1, 1)] {
                look(&mut g, x, y, ox, oy);
            }
        }
        for x in 0..w {
            look(&mut g, x, y, -1, 0);
        }
    }
    g
}

const AROUND: [(isize, isize); 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
    (1, -1),
];

/// The marked cells next to a cell that have not been taken yet, the ones that share an edge first.
fn free_next(m: &[bool], seen: &[bool], w: usize, h: usize, i: usize) -> Option<usize> {
    let (x, y) = ((i % w) as isize, (i / w) as isize);
    AROUND.iter().find_map(|&(ox, oy)| {
        let (nx, ny) = (x + ox, y + oy);
        if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
            return None;
        }
        let j = ny as usize * w + nx as usize;
        (m[j] && !seen[j]).then_some(j)
    })
}

/// The marked cell next to `i` that was taken before and is not `not`: where a run ends against another it takes that cell too, so that no gap is left.
fn taken_next(
    m: &[bool],
    seen: &[bool],
    w: usize,
    h: usize,
    i: usize,
    not: usize,
) -> Option<usize> {
    let (x, y) = ((i % w) as isize, (i / w) as isize);
    AROUND.iter().find_map(|&(ox, oy)| {
        let (nx, ny) = (x + ox, y + oy);
        if nx < 0 || ny < 0 || nx >= w as isize || ny >= h as isize {
            return None;
        }
        let j = ny as usize * w + nx as usize;
        (m[j] && seen[j] && j != not).then_some(j)
    })
}

/// The runs of marked cells, as lists of cell indices.
fn chains(m: &[bool], w: usize, h: usize) -> Vec<Vec<usize>> {
    let mut seen = vec![false; m.len()];
    let mut out = Vec::new();
    for s in 0..m.len() {
        if !m[s] || seen[s] {
            continue;
        }
        seen[s] = true;
        let mut fwd = vec![s];
        let mut at = s;
        while let Some(j) = free_next(m, &seen, w, h, at) {
            seen[j] = true;
            fwd.push(j);
            at = j;
        }
        let mut back = Vec::new();
        at = s;
        while let Some(j) = free_next(m, &seen, w, h, at) {
            seen[j] = true;
            back.push(j);
            at = j;
        }
        let mut run: Vec<usize> = back.into_iter().rev().collect();
        run.extend(fwd);
        if let (Some(&first), Some(&second)) = (run.first(), run.get(1)) {
            if let Some(j) = taken_next(m, &seen, w, h, first, second) {
                run.insert(0, j);
            }
        }
        let n = run.len();
        if n >= 2 {
            if let Some(j) = taken_next(m, &seen, w, h, run[n - 1], run[n - 2]) {
                run.push(j);
            }
        }
        out.push(run);
    }
    out
}

/// The Voronoi paths of the copper of `scene` for the finest tool of `plan`, along the gaps no wider than `max_gap_mm`.
pub fn passes(scene: &Scene, plan: &Plan, max_gap_mm: f64) -> Result<Voronoi, String> {
    plan.validate()?;
    if !(max_gap_mm.is_finite() && (MAX_GAP_RANGE_MM.0..=MAX_GAP_RANGE_MM.1).contains(&max_gap_mm))
    {
        return Err(format!(
            "voronoi_max_gap_mm is {max_gap_mm}: it must be from {} to {}",
            MAX_GAP_RANGE_MM.0, MAX_GAP_RANGE_MM.1
        ));
    }
    let res = plan.res_mm;
    let bm = from_scene(scene, max_gap_mm / 2.0 + 4.0 * res, res)?;
    let (w, h) = (bm.w, bm.h);
    if bm.count() == 0 {
        return Err("the layer has no copper".into());
    }
    let (ti, tool) = plan
        .tools
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.diameter_mm.total_cmp(&b.1.diameter_mm))
        .ok_or("the plan has no tool")?;
    let dist = distance_mm(&bm.on, w, h, res);
    let (piece, _) = label(&bm.on, w, h);
    let near = nearest(&bm.on, w, h);
    let piece_of = |i: usize| -> u32 {
        let o = near[i];
        if o.0 >= FAR {
            return 0;
        }
        let (x, y) = (
            (i % w) as i64 + i64::from(o.0),
            (i / w) as i64 + i64::from(o.1),
        );
        if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 {
            return 0;
        }
        piece[y as usize * w + x as usize]
    };
    // the distance from a cell to the edge of the copper: it is measured between centres of cells
    let edge = |i: usize| (f64::from(dist[i]) - res / 2.0).max(0.0);
    let tool_r = tool.diameter_mm / 2.0;
    let mut border = vec![false; w * h];
    let mut narrow_cells = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if bm.on[i] {
                continue;
            }
            let p = piece_of(i);
            let differs = (x + 1 < w && !bm.on[i + 1] && piece_of(i + 1) != p)
                || (y + 1 < h && !bm.on[i + w] && piece_of(i + w) != p);
            if !differs {
                continue;
            }
            let gap = 2.0 * edge(i);
            if gap > max_gap_mm {
                continue;
            }
            // the grid places the edge of the copper to within half a cell, so the tool is said not to fit only when it is wider than the gap by more than that
            if edge(i) + res / 2.0 < tool_r {
                narrow_cells[i] = true;
            } else {
                border[i] = true;
            }
        }
    }
    let mut out = Voronoi::default();
    let (sites, count) = label(&narrow_cells, w, h);
    let mut worst: Vec<Option<(usize, f64)>> = vec![None; count as usize];
    for (i, &site) in sites.iter().enumerate() {
        let s = site as usize;
        if s > 0 {
            let g = 2.0 * edge(i);
            if worst[s - 1].is_none_or(|(_, wg)| g < wg) {
                worst[s - 1] = Some((i, g));
            }
        }
    }
    for (i, g) in worst.into_iter().flatten() {
        let (x, y) = bm.centre((i % w) as f64, (i / w) as f64);
        out.narrow.push(Narrow { x, y, gap_mm: g });
    }
    let mut pass = Pass {
        offset_mm: tool_r,
        tool: ti,
        diameter_mm: tool.diameter_mm,
        ..Pass::default()
    };
    for run in chains(&border, w, h) {
        let pts: Vec<(f64, f64)> = run
            .iter()
            .map(|&i| bm.centre((i % w) as f64, (i / w) as f64))
            .collect();
        let pts = simplify_open(&pts, res / 2.0);
        if pts.len() < 2 {
            continue;
        }
        let len: f64 = pts
            .windows(2)
            .map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1))
            .sum();
        if len < 2.0 * res {
            continue;
        }
        out.length_mm += len;
        pass.open.push(pts);
    }
    out.joined = pieces_left_joined(&bm, &piece, &pass.open, tool_r, res);
    if !pass.open.is_empty() {
        out.passes.push(pass);
    }
    Ok(out)
}

/// The sentence that lists the places where the tool does not fit between the copper, in English; the caller prints it with the coordinates in its own units.
pub fn narrow_note(n: &Narrow, tool_mm: f64) -> String {
    format!(
        "the gap near ({:.3}, {:.3}) is {:.3} mm and the tool {tool_mm} mm: no Voronoi path is laid there",
        n.x, n.y, n.gap_mm
    )
}
