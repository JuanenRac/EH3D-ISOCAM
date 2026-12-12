// =============================================================================
// EH3D-ISOCAM - tests/hpgl_arcs.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The plot (HP-GL) with arcs: a path that lies on a circle is written with `AA` (centre and angle), a tolerance of 0 writes the plot as before, the angles add up to the circle, the
//! centre is checked against the range of the plot, and a path with no arc stays straight.

use eh3d_isocam::hpgl::{self, PlotOptions};
use eh3d_isocam::isolate::Pass;
use eh3d_isocam::order::Order;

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

fn plot(passes: &[Pass], tol: f64) -> Result<String, String> {
    hpgl::write_opts(
        passes,
        &Order::default(),
        hpgl::PenBy::Pass,
        &PlotOptions {
            arc_tolerance_mm: tol,
            ..PlotOptions::default()
        },
    )
}

/// The `AA` commands of a plot as (centre x, centre y, angle).
fn arcs_of(text: &str) -> Vec<(f64, f64, f64)> {
    text.lines()
        .filter_map(|l| l.strip_prefix("AA"))
        .map(|l| {
            let v: Vec<f64> = l
                .trim_end_matches(';')
                .split(',')
                .map(|t| t.parse().unwrap())
                .collect();
            (v[0], v[1], v[2])
        })
        .collect()
}

#[test]
fn a_circle_is_written_with_arcs_whose_angles_add_up_to_it() {
    for ccw in [true, false] {
        let text = plot(&[pass_of(vec![circle(10.0, 10.0, 5.0, 72, ccw)])], 0.01).unwrap();
        let arcs = arcs_of(&text);
        assert!(!arcs.is_empty(), "no arc in {text}");
        for a in &arcs {
            // the centre of the circle, in units of 1/40 mm, to within a unit
            assert!(
                (a.0 - 400.0).abs() <= 1.0 && (a.1 - 400.0).abs() <= 1.0,
                "{a:?}"
            );
            assert!(a.2.abs() <= 270.0 + 1e-6, "{a:?}");
            assert_eq!(a.2 > 0.0, ccw, "the direction of {a:?}");
        }
        let total: f64 = arcs.iter().map(|a| a.2.abs()).sum();
        assert!(
            total > 300.0 && total <= 361.0,
            "the angles add up to {total}"
        );
    }
}

#[test]
fn a_tolerance_of_zero_writes_the_plot_as_before() {
    let passes = [pass_of(vec![circle(10.0, 10.0, 5.0, 72, true)])];
    let straight = plot(&passes, 0.0).unwrap();
    assert!(!straight.contains("AA"));
    let default = hpgl::write_opts(
        &passes,
        &Order::default(),
        hpgl::PenBy::Pass,
        &PlotOptions::default(),
    )
    .unwrap();
    assert_eq!(straight, default);
}

#[test]
fn a_path_with_no_arc_stays_straight() {
    let square = vec![(1.0, 1.0), (4.0, 1.0), (4.0, 4.0), (1.0, 4.0)];
    let text = plot(&[pass_of(vec![square.clone()])], 0.01).unwrap();
    assert!(!text.contains("AA"), "{text}");
    let straight = plot(&[pass_of(vec![square])], 0.0).unwrap();
    // the same points, whichever way they are grouped
    let numbers = |t: &str| -> Vec<String> {
        t.split(|c: char| !(c.is_ascii_digit() || c == '-'))
            .filter(|n| !n.is_empty())
            .map(str::to_string)
            .collect()
    };
    assert_eq!(numbers(&text), numbers(&straight));
}

#[test]
fn a_tolerance_outside_its_range_is_refused() {
    let passes = [pass_of(vec![circle(10.0, 10.0, 5.0, 72, true)])];
    assert!(plot(&passes, 0.0001).is_err());
    assert!(plot(&passes, 0.9).is_err());
    assert!(plot(&passes, f64::NAN).is_err());
}

#[test]
fn the_centre_of_an_arc_is_checked_against_the_range_of_the_plot() {
    // a circle whose centre is past 819 mm (32767 units at 40 units to the millimetre)
    let passes = [pass_of(vec![circle(900.0, 10.0, 5.0, 72, true)])];
    let e = plot(&passes, 0.01).unwrap_err();
    assert!(e.contains("beyond"), "{e}");
    assert!(hpgl::check_range("AA100,100,90.000;\n").is_ok());
    assert!(hpgl::check_range("AA40000,100,90.000;\n").is_err());
    // the angle is not a coordinate
    assert!(hpgl::check_range("AA100,100,270.000;\n").is_ok());
}
