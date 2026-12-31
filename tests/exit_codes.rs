// =============================================================================
// EH3D-ISOCAM - tests/exit_codes.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The exit codes of the convention of the suite on the command line: 0 for a run that went well, 1 for a verification that is not passed or a failure of the work (a file that is not there), 2 for a wrong use.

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

const BIN: &str = env!("CARGO_BIN_EXE_eh3d-isocam");

fn code(args: &[&str]) -> (i32, String) {
    let out = Command::new(BIN)
        .args(args)
        .args(again(args))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("the program runs");
    (
        out.status.code().expect("the program ends by itself"),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn a_run_that_goes_well_ends_with_0() {
    // a value that does not make sense on the command line is a wrong use, whatever the words of its message
    for args in [
        &["info", "examples/sample.gtl", "--fine-tool-mm", "abc"][..],
        &["info", "examples/sample.gtl", "--input-units", "km"],
        &["info", "examples/sample.gtl", "--max-bytes", "x"],
        &["info", "examples/sample.gtl", "--drill-format", "zz"],
        &["server", "bogus"],
    ] {
        let (c, e) = code(args);
        assert_eq!(c, 2, "{args:?}: {e}");
    }
    let (c, e) = code(&["info", "examples/sample.gtl", "--config", "there_is_no.cfg"]);
    assert_eq!(c, 1, "{e}");
    // the help of a command is asked for with --help or -h after it, and that is not a wrong use
    for flag in ["--help", "-h"] {
        let help = std::process::Command::new(env!("CARGO_BIN_EXE_eh3d-isocam"))
            .args(["isolate", flag])
            .output()
            .expect("the program runs");
        assert_eq!(help.status.code(), Some(0), "isolate {flag}");
        assert!(!help.stdout.is_empty(), "isolate {flag}");
    }
    assert_eq!(code(&["help"]).0, 0);
    assert_eq!(code(&["info", "examples/sample.gtl"]).0, 0);
}

#[test]
fn an_unknown_command_or_setting_ends_with_2() {
    let (c, e) = code(&["frobnicate"]);
    assert_eq!((c, e.contains("unknown command")), (2, true), "{e}");
    let (c, e) = code(&["config", "--nonsense", "1"]);
    assert_eq!(c, 2, "{e}");
}

#[test]
fn what_a_command_needs_and_is_missing_ends_with_2() {
    // a word more than a command takes is a wrong use too, and nothing is done
    let out = format!("{}/surplus.nc", env!("CARGO_TARGET_TMPDIR"));
    let _ = std::fs::remove_file(&out);
    let layer = "examples/sample.gtl";
    for args in [
        &["config", "extra"][..],
        &["info", layer, "extra"],
        &["check", layer, "extra"],
        &["drc", layer, "extra"],
        &["report", layer, "extra"],
        &["simulate", "program.nc", "extra"],
        &["isolate", layer, &out, "extra"],
        &["server", "status", "extra"],
        &["gui", layer, "extra"],
        &["gui", "--nonsense"],
    ] {
        let (c, e) = code(args);
        assert_eq!(
            (c, e.contains("unexpected argument")),
            (2, true),
            "{args:?}: {e}"
        );
    }
    assert!(!std::path::Path::new(&out).exists(), "nothing is written");
    let (c, e) = code(&["info", "--feed"]);
    assert_eq!(c, 2, "{e}");
    let (c, e) = code(&["kind"]);
    assert_eq!(c, 2, "{e}");
}

#[test]
fn a_file_that_cannot_be_read_ends_with_1() {
    let (c, e) = code(&["info", "examples/there_is_no_such_file.gtl"]);
    assert_eq!(c, 1, "{e}");
}

/// A file of the test in the folder Cargo gives to the tests.
fn written(name: &str, text: &str) -> String {
    let path = format!("{}/verdict_{name}", env!("CARGO_TARGET_TMPDIR"));
    std::fs::write(&path, text).expect("written");
    path
}

fn said(args: &[&str]) -> (i32, String) {
    let out = Command::new(BIN)
        .args(args)
        .args(again(args))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("LC_ALL", "en_US.UTF-8")
        .output()
        .expect("the program runs");
    (
        out.status.code().expect("the program ends by itself"),
        String::from_utf8_lossy(&out.stdout).into_owned(),
    )
}

/// Two tracks far apart; the second one is drawn with clear polarity, which is not drawn with compose_layers = no.
const CLEAR: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.3*%\nD10*\nX00000Y00000D02*\nX50000Y00000D01*\n%LPC*%\nX00000Y50000D02*\nX50000Y50000D01*\nM02*\n";
/// The same two tracks with no end command: the file may be cut short.
const CUT: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.3*%\nD10*\nX00000Y00000D02*\nX50000Y00000D01*\nX00000Y50000D02*\nX50000Y50000D01*\n";
/// Two tracks 0.05 mm apart.
const CLOSE: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.3*%\nD10*\nX00000Y00000D02*\nX50000Y00000D01*\nX00000Y03500D02*\nX50000Y03500D01*\nM02*\n";

#[test]
fn a_verification_with_a_part_that_could_not_be_checked_is_not_a_pass() {
    let clear = written("clear.gtl", CLEAR);
    let cut = written("cut.gtl", CUT);
    for command in ["check", "drc", "report"] {
        for args in [
            vec![command, clear.as_str(), "--compose-layers", "no"],
            vec![command, cut.as_str()],
        ] {
            let (c, out) = said(&args);
            assert_eq!(c, 1, "{args:?}: {out}");
            assert!(out.contains("Inconclusive"), "{args:?}: {out}");
            assert!(
                !out.contains("meets the rules")
                    && !out.contains("fits between every")
                    && !out.contains("nothing found")
                    && !out.contains("Nothing found"),
                "{args:?}: {out}"
            );
            // the setting gives the old exit code back; the output still says it
            let mut old = args.clone();
            old.extend(["--inconclusive-exit-zero", "yes"]);
            let (c, out) = said(&old);
            assert_eq!(c, 0, "{old:?}: {out}");
            assert!(out.contains("Inconclusive"), "{old:?}: {out}");
        }
    }
}

#[test]
fn a_finding_ends_with_1_whatever_the_setting_says() {
    let close = written("close.gtl", CLOSE);
    for command in ["check", "drc", "report"] {
        let (c, out) = said(&[command, &close, "--inconclusive-exit-zero", "yes"]);
        assert_eq!(c, 1, "{command}: {out}");
    }
}

#[test]
fn slots_that_are_left_out_of_the_holes_make_the_rules_inconclusive() {
    let layer = written("slot.gtl", &format!("{CUT}M02*\n"));
    // the hole and the slot are far from the copper, so no rule is broken: only the slot that is left out stands in the way of a pass
    let drills = written(
        "slot.drl",
        "M48\nMETRIC,TZ\nT01C0.8\n%\nT01\nX20.0Y20.0\nX22.0Y20.0G85X24.0Y20.0\nM30\n",
    );
    let (c, out) = said(&["drc", &layer, "--drills", &drills]);
    assert_eq!(c, 1, "{out}");
    assert!(out.contains("slots"), "{out}");
    let (c, out) = said(&[
        "drc",
        &layer,
        "--drills",
        &drills,
        "--inconclusive-exit-zero",
        "yes",
    ]);
    assert_eq!(c, 0, "{out}");
}

#[test]
fn a_dry_run_of_a_program_with_no_move_is_not_a_pass() {
    let program = written("nomove.nc", "G21\nG90\nM2\n");
    let (c, out) = said(&["simulate", &program]);
    assert_eq!(c, 1, "{out}");
    assert!(out.contains("Inconclusive"), "{out}");
    assert_eq!(
        said(&["simulate", &program, "--inconclusive-exit-zero", "yes"]).0,
        0
    );
}

/// Runs a command with the English texts: the exit code and what it said on the error output.
fn refused(args: &[&str]) -> (i32, String) {
    let out = Command::new(BIN)
        .args(args)
        .args(again(args))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .env("LC_ALL", "en_US.UTF-8")
        .output()
        .expect("the program runs");
    (
        out.status.code().expect("the program ends by itself"),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

#[test]
fn isolate_refuses_a_layer_that_may_be_cut_short_unless_forced() {
    let cut = written("isolate_cut.gtl", CUT);
    let out = format!("{}/isolate_cut.nc", env!("CARGO_TARGET_TMPDIR"));
    let _ = std::fs::remove_file(&out);
    let (c, e) = refused(&["isolate", &cut, &out]);
    assert_eq!(c, 1, "{e}");
    assert!(e.contains("--force") && e.contains("cut short"), "{e}");
    assert!(!std::path::Path::new(&out).exists(), "nothing is written");
    let (c, e) = refused(&["isolate", &cut, &out, "--force"]);
    assert_eq!(c, 0, "{e}");
    assert!(std::path::Path::new(&out).exists());
}

#[test]
fn isolate_writes_a_layer_that_was_read_whole() {
    let whole = written("isolate_whole.gtl", &format!("{CUT}M02*\n"));
    let out = format!("{}/isolate_whole.nc", env!("CARGO_TARGET_TMPDIR"));
    let (c, e) = refused(&["isolate", &whole, &out]);
    assert_eq!(c, 0, "{e}");
}

#[test]
fn isolate_refuses_when_a_drill_file_leaves_something_out_unless_forced() {
    let layer = written("isolate_slot.gtl", &format!("{CUT}M02*\n"));
    let drills = written(
        "isolate_slot.drl",
        "M48\nMETRIC,TZ\nT01C0.8\n%\nT01\nX20.0Y20.0\nX22.0Y20.0G85X24.0Y20.0\nM30\n",
    );
    let out = format!("{}/isolate_slot.nc", env!("CARGO_TARGET_TMPDIR"));
    let (c, e) = refused(&["isolate", &layer, &out, "--drills", &drills]);
    assert_eq!(c, 1, "{e}");
    assert!(e.contains("--force"), "{e}");
    let (c, e) = refused(&["isolate", &layer, &out, "--drills", &drills, "--force"]);
    assert_eq!(c, 0, "{e}");
}

/// The two tracks of a layer that was read whole.
fn whole_layer(name: &str) -> String {
    written(name, &format!("{CUT}M02*\n"))
}

/// A drill file with one hole and one slot; the slot is not a hole and is left out.
const SLOT: &str = "M48\nMETRIC,TZ\nT01C0.8\n%\nT01\nX20.0Y20.0\nX22.0Y20.0G85X24.0Y20.0\nM30\n";

/// Runs a command that writes `out` from a file that was not read whole: refused with nothing written, and written with `--force`.
fn refused_unless_forced(args: &[&str], out: &str) {
    let _ = std::fs::remove_file(out);
    let (c, e) = refused(args);
    assert_eq!(c, 1, "{args:?}: {e}");
    assert!(e.contains("could not be read whole"), "{args:?}: {e}");
    assert!(
        !std::path::Path::new(out).exists(),
        "{args:?}: nothing is written"
    );
    let mut forced = args.to_vec();
    forced.push("--force");
    let (c, e) = refused(&forced);
    assert_eq!(c, 0, "{forced:?}: {e}");
    assert!(std::path::Path::new(out).exists(), "{forced:?}");
}

#[test]
fn drills_refuses_a_drill_file_that_leaves_a_slot_out_unless_forced() {
    let drills = written("drills_slot.drl", SLOT);
    let out = format!("{}/drills_slot.ncd", env!("CARGO_TARGET_TMPDIR"));
    refused_unless_forced(&["drills", &drills, &out], &out);
}

#[test]
fn silk_refuses_a_layer_that_may_be_cut_short_unless_forced() {
    let cut = written("silk_cut.gto", CUT);
    let out = format!("{}/silk_cut.nc", env!("CARGO_TARGET_TMPDIR"));
    refused_unless_forced(&["silk", &cut, &out], &out);
}

#[test]
fn mask_refuses_a_layer_that_may_be_cut_short_unless_forced() {
    // flashed pads and no end command
    let cut = written(
        "mask_cut.gtl",
        "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,1.0*%\nD10*\nX00000Y00000D03*\nX50000Y00000D03*\n",
    );
    let out = format!("{}/mask_cut.gts", env!("CARGO_TARGET_TMPDIR"));
    refused_unless_forced(&["mask", &cut, &out], &out);
}

#[test]
fn rubout_area_refuses_a_layer_that_may_be_cut_short_unless_forced() {
    // one large pad and no end command
    let cut = written(
        "rubout_cut.gtl",
        "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,5.0*%\nD10*\nX50000Y50000D03*\n",
    );
    let out = format!("{}/rubout_cut.nc", env!("CARGO_TARGET_TMPDIR"));
    refused_unless_forced(&["rubout-area", &out, &cut, "--area", "0,0,10,10"], &out);
}

#[test]
fn silk_writes_a_layer_that_was_read_whole() {
    let whole = whole_layer("silk_whole.gto");
    let out = format!("{}/silk_whole.nc", env!("CARGO_TARGET_TMPDIR"));
    let (c, e) = refused(&["silk", &whole, &out]);
    assert_eq!(c, 0, "{e}");
}
