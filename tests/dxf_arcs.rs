// =============================================================================
// EH3D-ISOCAM - tests/dxf_arcs.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The DXF drawing with arcs: a path that lies on a circle is written as `ARC` entities, a path with no arc is written as before, a tolerance of 0 writes exactly the old drawing, and
//! the arcs read back from the text (centre, radius and angles) lie on the circle the path was cut from.

use eh3d_isocam::dxf;
use eh3d_isocam::isolate::Pass;

fn circle(cx: f64, cy: f64, r: f64, n: usize, ccw: bool) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| {
            let a = std::f64::consts::TAU * k as f64 / n as f64;
            let a = if ccw { a } else { -a };
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

fn pass_of(paths: Vec<Vec<(f64, f64)>>) -> Pass {
    Pass {
        offset_mm: 0.1,
        paths,
        diameter_mm: 0.2,
        ..Pass::default()
    }
}

/// The pairs (group code, value) of the text.
fn pairs(text: &str) -> Vec<(i32, String)> {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .chunks(2)
        .filter(|c| c.len() == 2)
        .map(|c| {
            (
                c[0].trim().parse::<i32>().unwrap_or(-1),
                c[1].trim().to_string(),
            )
        })
        .collect()
}

/// The arcs of the text as (centre x, centre y, radius, start angle, end angle).
fn arcs_of(text: &str) -> Vec<(f64, f64, f64, f64, f64)> {
    let p = pairs(text);
    let mut out = Vec::new();
    let mut i = 0;
    while i < p.len() {
        if p[i] == (0, "ARC".to_string()) {
            let mut v = [f64::NAN; 5];
            let mut j = i + 1;
            while j < p.len() && p[j].0 != 0 {
                let slot = match p[j].0 {
                    10 => Some(0),
                    20 => Some(1),
                    40 => Some(2),
                    50 => Some(3),
                    51 => Some(4),
                    _ => None,
                };
                if let Some(s) = slot {
                    v[s] = p[j].1.parse().unwrap();
                }
                j += 1;
            }
            out.push((v[0], v[1], v[2], v[3], v[4]));
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

#[test]
fn a_circle_is_written_as_arcs_that_lie_on_it() {
    let ring = circle(10.0, 5.0, 3.0, 96, true);
    let text = dxf::write_with_arcs(&[pass_of(vec![ring])], 0.01).unwrap();
    let arcs = arcs_of(&text);
    assert!(!arcs.is_empty(), "{text}");
    assert!(!text.contains("POLYLINE"));
    for (cx, cy, r, a0, a1) in &arcs {
        assert!(
            (cx - 10.0).abs() < 0.02 && (cy - 5.0).abs() < 0.02,
            "{cx} {cy}"
        );
        assert!((r - 3.0).abs() < 0.02, "{r}");
        assert!(
            (0.0..360.0).contains(a0) && (0.0..360.0).contains(a1),
            "{a0} {a1}"
        );
    }
    // the arcs together turn once round the circle
    let turned: f64 = arcs
        .iter()
        .map(|(_, _, _, a0, a1)| (a1 - a0).rem_euclid(360.0))
        .sum();
    assert!((turned - 360.0).abs() < 1.0, "{turned}");
}

#[test]
fn a_clockwise_circle_is_written_the_way_dxf_wants_it_counter_clockwise() {
    let cw = circle(0.0, 0.0, 2.0, 64, false);
    let text = dxf::write_with_arcs(&[pass_of(vec![cw])], 0.01).unwrap();
    let arcs = arcs_of(&text);
    assert!(!arcs.is_empty());
    let turned: f64 = arcs
        .iter()
        .map(|(_, _, _, a0, a1)| (a1 - a0).rem_euclid(360.0))
        .sum();
    // counter-clockwise from start to end, so that the sum of the sweeps is a whole turn and not zero
    assert!((turned - 360.0).abs() < 1.0, "{turned}");
}

#[test]
fn a_path_with_no_arc_is_written_as_the_polyline_it_always_was() {
    let square = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
    let passes = [pass_of(vec![square])];
    let with = dxf::write_with_arcs(&passes, 0.01).unwrap();
    assert_eq!(with, dxf::write(&passes).unwrap());
}

#[test]
fn a_tolerance_of_zero_writes_exactly_the_old_drawing() {
    let passes = [pass_of(vec![circle(0.0, 0.0, 3.0, 80, true)])];
    assert_eq!(
        dxf::write_with_arcs(&passes, 0.0).unwrap(),
        dxf::write(&passes).unwrap()
    );
}

#[test]
fn a_bad_tolerance_nothing_to_write_and_a_bad_number_are_refused() {
    let passes = [pass_of(vec![circle(0.0, 0.0, 3.0, 80, true)])];
    for bad in [-1.0, 0.0001, 0.6, f64::NAN, f64::INFINITY] {
        assert!(dxf::write_with_arcs(&passes, bad).is_err(), "{bad}");
    }
    assert!(dxf::write_with_arcs(&[], 0.01)
        .unwrap_err()
        .contains("no path"));
    let mut ring = circle(0.0, 0.0, 3.0, 80, true);
    ring[7].0 = f64::NAN;
    assert!(dxf::write_with_arcs(&[pass_of(vec![ring])], 0.01)
        .unwrap_err()
        .contains("not a number"));
}

#[test]
fn an_open_run_that_bends_along_a_circle_keeps_its_ends() {
    // a quarter of a circle of radius 5 as an open run
    let run: Vec<(f64, f64)> = (0..=48)
        .map(|k| {
            let a = std::f64::consts::FRAC_PI_2 * k as f64 / 48.0;
            (5.0 * a.cos(), 5.0 * a.sin())
        })
        .collect();
    let pass = Pass {
        open: vec![run],
        ..Pass::default()
    };
    let text = dxf::write_with_arcs(&[pass], 0.01).unwrap();
    let arcs = arcs_of(&text);
    assert_eq!(arcs.len(), 1, "{text}");
    let (_, _, r, a0, a1) = arcs[0];
    assert!((r - 5.0).abs() < 0.02);
    assert!(a0.abs() < 0.5 && (a1 - 90.0).abs() < 0.5, "{a0} {a1}");
}

#[test]
fn seeded_random_paths_never_panic_and_always_give_a_well_formed_drawing() {
    // a small generator with a fixed seed: a ring with noise, a random walk and a short run
    let mut state: u64 = 0x2026_1212;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state % 10_000) as f64 / 10_000.0
    };
    for _ in 0..200 {
        let n = 3 + (next() * 60.0) as usize;
        let pts: Vec<(f64, f64)> = (0..n)
            .map(|_| (next() * 50.0 - 25.0, next() * 50.0 - 25.0))
            .collect();
        let pass = pass_of(vec![pts.clone()]);
        let text = dxf::write_with_arcs(&[pass], 0.05).unwrap();
        assert!(text.starts_with("0\nSECTION\n2\nENTITIES\n"));
        assert!(text.ends_with("0\nENDSEC\n0\nEOF\n"));
        for (cx, cy, r, _, _) in arcs_of(&text) {
            assert!(cx.is_finite() && cy.is_finite() && r.is_finite() && r > 0.0);
        }
    }
}
