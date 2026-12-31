// =============================================================================
// EH3D-ISOCAM - tests/gerber_paths.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The outputs that are not made from the copper as it is composed: the outline of the board, the openings of the solder mask and the silkscreen. A step and repeat, a block
//! aperture or a macro is either in the output or the output is refused. All the layers are synthetic.

use eh3d_isocam::board::read_outline_file;
use eh3d_isocam::config::Settings;
use eh3d_isocam::drill::{explain, read_outline};
use eh3d_isocam::lang::Lang;
use eh3d_isocam::layers::{placed_outline, OUTLINE_CLEAR};
use eh3d_isocam::window::{Status, Window};
use std::path::PathBuf;
use std::process::Command;

/// The flag that lets a command write over what an earlier run of the tests left.
fn again<S: AsRef<str>>(args: &[S]) -> Option<&'static str> {
    args.first()
        .map(AsRef::as_ref)
        .filter(|c| {
            [
                "isolate",
                "drills",
                "route",
                "mask",
                "silk",
                "rubout-area",
                "preview",
            ]
            .contains(c)
        })
        .map(|_| "--replace")
}

const HEAD: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.1*%\nD10*\nG01*\n";
/// A box of 10 x 5 mm from the origin.
const BOX: &str = "X0Y0D02*\nX100000Y0D01*\nX100000Y50000D01*\nX0Y50000D01*\nX0Y0D01*\n";

fn tmp(name: &str) -> String {
    format!("{}/paths_{name}", env!("CARGO_TARGET_TMPDIR"))
}

fn file(name: &str, text: &str) -> String {
    let path = tmp(name);
    std::fs::write(&path, text).unwrap();
    path
}

fn gerber(body: &str) -> String {
    format!("{HEAD}{body}M02*\n")
}

fn run(args: &[&str]) -> (bool, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_eh3d-isocam"))
        .args(args)
        .args(again(args))
        .env("LC_ALL", "en")
        .output()
        .expect("the program starts");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

/// The closed paths of an outline and the box round them.
fn closed(text: &str) -> (usize, [f64; 4]) {
    let o = read_outline("board.gko", text).unwrap();
    assert!(o.open.is_empty(), "{:?}", o.open);
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in o.closed.iter().flatten() {
        b = [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)];
    }
    (o.closed.len(), b)
}

fn near(a: [f64; 4], b: [f64; 4]) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() < 0.05)
}

fn panel() -> String {
    gerber(&format!("%SRX2Y1I20J0*%\n{BOX}%SR*%\n"))
}

#[test]
fn every_board_of_a_step_and_repeat_is_in_the_outline() {
    let (paths, b) = closed(&panel());
    assert_eq!(paths, 2);
    assert!(near(b, [0.0, 0.0, 30.0, 5.0]), "{b:?}");
    let outline = file("panel.gko", &panel());
    let out = tmp("panel.ncd");
    let (ok, said, err) = run(&["route", &outline, &out, "--tab-count", "0"]);
    assert!(ok && said.contains("2 paths"), "{said} {err}");
}

#[test]
fn the_circles_of_a_step_and_repeat_stay_whole() {
    let text = gerber("G75*\n%SRX3Y1I10J0*%\nX30000Y0D02*\nG03*\nX30000Y0I-30000J0D01*\n%SR*%\n");
    let (paths, b) = closed(&text);
    assert_eq!(paths, 3);
    assert!(near(b, [-3.0, -3.0, 23.0, 3.0]), "{b:?}");
}

#[test]
fn a_block_aperture_is_put_where_it_is_flashed_in_the_outline() {
    let text = gerber(&format!(
        "%ABD20*%\nD10*\n{BOX}%AB*%\nD20*\nX0Y0D03*\nX200000Y0D03*\n"
    ));
    let (paths, b) = closed(&text);
    assert_eq!(paths, 2);
    assert!(near(b, [0.0, 0.0, 30.0, 5.0]), "{b:?}");
}

#[test]
fn the_offset_of_the_image_and_the_old_code_of_millimetres_reach_the_outline() {
    let (_, b) = closed(&gerber(&format!("%OFA5B2*%\n{BOX}")));
    assert!(near(b, [5.0, 2.0, 15.0, 7.0]), "{b:?}");
    let old = format!("%FSLAX24Y24*%\nG71*\n%ADD10C,0.1*%\nD10*\nG01*\n{BOX}M02*\n");
    let (_, b) = closed(&old);
    assert!(near(b, [0.0, 0.0, 10.0, 5.0]), "{b:?}");
}

#[test]
fn a_plain_outline_is_read_as_it_is_written() {
    assert_eq!(placed_outline(&gerber(BOX)), Ok(None));
    // a repeat of one by one repeats nothing
    let once = gerber(&format!("%SRX1Y1I0J0*%\n{BOX}"));
    assert_eq!(placed_outline(&once), Ok(None));
}

#[test]
fn lines_of_clear_polarity_in_an_outline_are_refused_in_the_language_of_the_person() {
    let text = gerber(&format!("{BOX}%LPC*%\nX0Y0D02*\nX100000Y0D01*\n"));
    let why = read_outline("board.gko", &text).unwrap_err();
    assert!(why.contains(OUTLINE_CLEAR), "{why}");
    assert!(explain(&why, "es").contains("polaridad clear"), "{why}");
    for lang in Lang::ALL.into_iter().filter(|l| *l != Lang::En) {
        assert_ne!(explain(&why, lang.code()), why, "{}", lang.code());
    }
    let outline = file("clear.gko", &text);
    let out = tmp("clear.ncd");
    let _ = std::fs::remove_file(&out);
    let (ok, _, err) = run(&["route", &outline, &out, "--force"]);
    assert!(!ok && err.contains(OUTLINE_CLEAR), "{err}");
    assert!(!PathBuf::from(out).exists());
}

#[test]
fn the_shapes_an_outline_stamps_are_counted_and_said() {
    let text = gerber(&format!(
        "%AMSQ*4,1,4,-1,-1,1,-1,1,1,-1,1,-1,-1,0*%\n%ADD12SQ*%\n{BOX}D12*\nX20000Y20000D03*\n"
    ));
    let path = file("stamped.gko", &text);
    let o = read_outline_file(&PathBuf::from(&path), &Settings::default()).unwrap();
    assert_eq!((o.closed.len(), o.flashes), (1, 1));
    let out = tmp("stamped.ncd");
    let (ok, _, err) = run(&["route", &path, &out]);
    assert!(ok && err.contains("not part of the cut"), "{err}");
    let mut w = Window::new(Lang::Es);
    assert!(w.open_outline(&PathBuf::from(&path)));
    assert!(
        w.notes.iter().any(|n| n.contains("contorno")),
        "{:?}",
        w.notes
    );
}

/// The openings that `mask` says it wrote, and the file.
fn mask(name: &str, text: &str, extra: &[&str]) -> (bool, String, String) {
    let layer = file(&format!("{name}.gtl"), text);
    let out = tmp(&format!("{name}.gts"));
    let _ = std::fs::remove_file(&out);
    let args = [&["mask", layer.as_str(), out.as_str()][..], extra].concat();
    let (ok, said, err) = run(&args);
    let written = std::fs::read_to_string(&out).unwrap_or_default();
    (ok, format!("{said}{err}"), written)
}

#[test]
fn a_pad_drawn_by_a_macro_is_opened_whole() {
    let text =
        gerber("%AMSQ*4,1,4,-1,-1,1,-1,1,1,-1,1,-1,-1,0*%\n%ADD12SQ*%\nD12*\nX50000Y50000D03*\n");
    let (ok, said, written) = mask("macro", &text, &[]);
    assert!(ok, "{said}");
    assert!(written.contains("G36*"), "{written}");
}

#[test]
fn the_pads_of_a_block_aperture_and_of_a_repeat_are_all_opened() {
    let block = gerber(
        "%ADD11C,1.0*%\n%ABD20*%\nD11*\nX0Y0D03*\nX20000Y0D03*\n%AB*%\nD20*\nX0Y0D03*\nX100000Y0D03*\n",
    );
    let (ok, said, written) = mask("block", &block, &[]);
    assert!(ok && said.contains("4 openings"), "{said}");
    assert_eq!(written.matches("D03*").count(), 4, "{written}");
    let repeat = gerber("%ADD11C,1.0*%\n%SRX3Y1I5J0*%\nD11*\nX0Y0D03*\n%SR*%\n");
    let (ok, said, _) = mask("repeat", &repeat, &[]);
    assert!(ok && said.contains("3 openings"), "{said}");
}

#[test]
fn a_flash_of_clear_polarity_is_not_a_pad_and_the_tracks_are_said_to_stay_covered() {
    let text =
        gerber("X0Y0D02*\nX50000Y0D01*\n%ADD11C,1.0*%\nD11*\nX0Y0D03*\n%LPC*%\nX90000Y90000D03*\n");
    let (ok, said, _) = mask("clear", &text, &[]);
    assert!(ok && said.contains("1 openings"), "{said}");
    assert!(said.contains("1 tracks and regions"), "{said}");
}

#[test]
fn openings_that_would_be_missing_are_refused_unless_forced() {
    let block = gerber(
        "%ADD11C,1.0*%\n%ABD20*%\nD11*\nX0Y0D03*\n%AB*%\nD11*\nX90000Y0D03*\nD20*\nX0Y0D03*\n",
    );
    let (ok, said, written) = mask("refused", &block, &["--compose-layers", "no"]);
    assert!(!ok && said.contains("missing or wrong"), "{said}");
    assert!(written.is_empty());
    let (ok, said, _) = mask("forced", &block, &["--compose-layers", "no", "--force"]);
    assert!(ok && said.contains("1 openings"), "{said}");
}

#[test]
fn the_window_does_not_write_openings_that_would_be_missing() {
    let layer = file(
        "window.gtl",
        &gerber("%ADD11C,1.0*%\nD11*\nX20000Y20000D03*\n"),
    );
    // a flash before any aperture is selected cannot be drawn
    let bad = file(
        "window.gts",
        "%FSLAX24Y24*%\n%MOMM*%\n%ADD11C,1.0*%\nX0Y0D03*\nD11*\nX20000Y20000D03*\nM02*\n",
    );
    let out = PathBuf::from(tmp("window_out.gts"));
    let _ = std::fs::remove_file(&out);
    let mut w = Window::new(Lang::En);
    assert!(w.open(&PathBuf::from(layer)));
    assert!(w.open_mask(&PathBuf::from(bad)));
    assert!(!w.export_mask(&out));
    assert!(
        matches!(w.status, Status::MaskNotDrawn(_)),
        "{:?}",
        w.status
    );
    assert!(!out.exists());
    w.set_force(true);
    assert!(w.export_mask(&out));
    assert!(!w.notes.is_empty());
}

#[test]
fn a_silkscreen_or_a_layer_that_is_not_drawn_as_the_file_says_is_refused() {
    // an offset of the whole image is not applied when the layers are not composed
    let layer = file("silk.gto", &gerber(&format!("%OFA5B2*%\n{BOX}")));
    let out = tmp("silk.nc");
    let _ = std::fs::remove_file(&out);
    let (ok, _, err) = run(&["silk", &layer, &out, "--compose-layers", "no"]);
    assert!(!ok && err.contains("would be incomplete"), "{err}");
    let (ok, _, err) = run(&["isolate", &layer, &out, "--compose-layers", "no"]);
    assert!(!ok && err.contains("image parameters"), "{err}");
    assert!(!PathBuf::from(&out).exists());
    let (ok, _, err) = run(&["silk", &layer, &out]);
    assert!(ok, "{err}");
}
