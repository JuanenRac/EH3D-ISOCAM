// =============================================================================
// EH3D-ISOCAM - tests/private_corpus.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The readers of this program against the private collection of sample files named by `EH3D_CORPUS` (the private run of the suite sets it,
//! with `EH3D_CORPUS_REQUIRED=1`). Without the variable each test says `SKIPPED` and passes; with it, a test prints how many samples it read
//! (`CORPUS-COUNT`), fails when there are none or one cannot be read, and fails when a reader panics on a sample. A sample is named by its number
//! and a short hash only: the content and the name of a private file never reach the log. A file the reader refuses (not a file of its kind) is
//! counted, not a failure.

use eh3d_corpus_private::{files_in, require_samples, short_hash, skip_unless_corpus};
use std::path::PathBuf;

fn samples(root: &std::path::Path, exts: &[&str]) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = exts.iter().flat_map(|e| files_in(root, "", e)).collect();
    files.sort();
    files.dedup();
    files
}

/// Reads every sample with `read` (true: read, false: refused) and gives the samples that made it panic, by number and hash.
fn run(test: &str, files: &[PathBuf], read: impl Fn(&[u8]) -> bool + std::panic::RefUnwindSafe) {
    let (mut done, mut unreadable, mut refused) = (0usize, 0usize, 0usize);
    let mut panics = Vec::new();
    for (n, f) in files.iter().enumerate() {
        let Ok(bytes) = std::fs::read(f) else {
            unreadable += 1;
            continue;
        };
        done += 1;
        match std::panic::catch_unwind(|| read(&bytes)) {
            Ok(true) => {}
            Ok(false) => refused += 1,
            Err(_) => panics.push(format!("sample {n} ({})", short_hash(&bytes))),
        }
    }
    require_samples(test, done, unreadable);
    assert!(
        panics.is_empty(),
        "{} of {done} samples made the reader panic ({refused} refused): {}",
        panics.len(),
        panics.join(", ")
    );
}

#[test]
fn every_gerber_sample_of_the_private_collection_is_read_without_a_panic() {
    let root = skip_unless_corpus!();
    let files = samples(
        &root,
        &[
            "gbr", "ger", "gtl", "gbl", "gts", "gbs", "gto", "gbo", "gtp", "gbp", "gko", "gm1",
            "art", "pho",
        ],
    );
    run(
        "every_gerber_sample_of_the_private_collection_is_read_without_a_panic",
        &files,
        |bytes| eh3d_parser_gerber::parse_bytes(bytes).is_ok(),
    );
}

#[test]
fn every_drill_sample_of_the_private_collection_is_read_without_a_panic() {
    let root = skip_unless_corpus!();
    let files = samples(&root, &["drl", "xln", "exc", "drd"]);
    run(
        "every_drill_sample_of_the_private_collection_is_read_without_a_panic",
        &files,
        |bytes| eh3d_isocam::drill::read_drills(&String::from_utf8_lossy(bytes)).is_ok(),
    );
}
