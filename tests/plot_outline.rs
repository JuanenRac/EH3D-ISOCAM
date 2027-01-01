// =============================================================================
// EH3D-ISOCAM - tests/plot_outline.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The cut round the outline that a plot of the isolation carries follows the rules of `route`: bridges hold the board, and a cutout that the tool does not go into is refused.

use std::process::Command;

const LAYER: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,1.0*%\nD10*\nX80000Y80000D03*\nM02*\n";

fn outline(cutout_width: u32) -> String {
    let right = 200_000 + cutout_width;
    format!(
        "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.1*%\nD10*\nX0Y0D02*\nX400000Y0D01*\nX400000Y300000D01*\nX0Y300000D01*\nX0Y0D01*\nX200000Y100000D02*\nX{right}Y100000D01*\nX{right}Y200000D01*\nX200000Y200000D01*\nX200000Y100000D01*\nM02*\n"
    )
}

fn plot(name: &str, cutout_width: u32, tabs: &str) -> (bool, String, String) {
    let dir =
        std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("plot_outline_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (layer, edge, out) = (
        dir.join("layer.gtl"),
        dir.join("edge.gko"),
        dir.join("out.plt"),
    );
    std::fs::write(&layer, LAYER).unwrap();
    std::fs::write(&edge, outline(cutout_width)).unwrap();
    let done = Command::new(env!("CARGO_BIN_EXE_eh3d-isocam"))
        .arg("isolate")
        .arg(&layer)
        .arg(&out)
        .arg("--outline")
        .arg(&edge)
        .args([
            "--plot-outline",
            "yes",
            "--route-tool-mm",
            "2",
            "--tab-count",
            tabs,
        ])
        .env("LANG", "en")
        .output()
        .expect("the program runs");
    (
        done.status.success(),
        std::fs::read_to_string(&out).unwrap_or_default(),
        String::from_utf8_lossy(&done.stderr).into_owned(),
    )
}

#[test]
fn a_cutout_narrower_than_the_tool_stops_the_plot_with_the_outline() {
    // 1.5 mm wide, for a tool of 2 mm
    let (ok, text, err) = plot("narrow", 15_000, "4");
    assert!(!ok && text.is_empty(), "{text}");
    assert!(err.contains("narrower than the routing tool"), "{err}");
}

#[test]
fn the_cut_of_the_plot_is_held_by_bridges() {
    let (ok, held, err) = plot("held", 60_000, "4");
    assert!(ok, "{err}");
    let (ok, loose, err) = plot("loose", 60_000, "0");
    assert!(ok, "{err}");
    let lifts = |t: &str| t.matches("PU").count();
    assert!(lifts(&held) > lifts(&loose), "{held}\n{loose}");
}
