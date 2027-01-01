# Changelog

All notable changes to this project are documented here.

## [Unreleased]

### Fixed

- **Build:** the program builds again with the current layer composition of the gerber viewer library; the limit of edges of one cut, which has no setting here, keeps the value of the library.
- **Settings in the window:** a configuration file (`.cfg`) dropped on the window, or given to it to open, sets its parameters and the settings that have no box, as `--config` does. Before, the window always worked from the factory settings.
- **The cut round the outline in a plot (`plot_outline`)** now follows the rules of `route`: it leaves the bridges of the settings (`tab_count`), cuts the cutouts before the outside of the board, and nothing is written when a cutout is narrower than the routing tool. Before, it cut the board right round and left such a cutout out without a word. Not tried on a machine.

## [0.3.4] - One origin for all that is cut and safer outputs

### Before updating

- The command line writes over a file that is there only with `--replace`, and refuses an output name of a kind it does not write. Not tried on a machine.

### Fixed

- **One origin holds all that is cut:** the move that keeps plot coordinates positive now leaves room for half of the routing tool and, on a board that is moved, for the alignment holes. A plot that would still have a negative coordinate is refused.
- **The table of the machine is checked where a plot puts the work**, after that move.
- **The window asks before it writes over a file**, and says by how much a plot is moved, as the drill file is not.
- **`--replace`** is needed on the command line to write over a file.
- **Output names** with an extension that is not written are refused; `.hpgl`, `.hp` and `.hgl` give a plot like `.plt`.
- **After a tool change the tool is lifted before the spindle starts**, and the first tool is named in the program.
- **Two drill diameters on one pen** of a plot of holes are refused.
- **`rubout-area` with rings** counts the rings it wrote.
- **"Write anyway" in the window** also writes drills and the cut round the board that leave the table.
- **The size limit of the command line** is `max_input_mb` (64 MiB) unless `--max-bytes` is given.
- **The README** no longer promises macOS packages or says there is no silkscreen, and gives the maturity of the manifest.

## [0.3.3] - Outputs that would short or break the board are refused

### Before updating

- Paths that would leave two tracks joined, a cut-out narrower than the tool or an outline that does not close are now refused, and the board is held by bridges unless they are turned off. Not tried on a machine.

### Fixed

- **Voronoi paths that leave pieces joined are not written:** where the paths stop, the copper left on the board still touched both pieces, so two nets could be short-circuited with no word. `isolate` and the window now check that every piece ends up apart and refuse otherwise (`--force` or the box writes anyway).
- **Large holes of a drill file in inches:** a diameter of 0.2 in or more was read back as millimetres (6 mm became 0.24 mm). A header that says `INCH` is now believed.
- **Cutouts narrower than the routing tool** are no longer left out in silence: `route` and the window refuse and say where (`--force` or the box writes anyway).
- **An outline that does not close** is not routed: a cutout could be taken for the board. The loose ends are told and `--force` writes anyway.
- **The cutouts are cut first and the outside of the board last**, in `route` and in the plot with `plot_outline`, so the board is not loose while it is being cut.
- **`rubout-area` with a job that is moved** (offset, scale, reference points, turning, mirroring or panel) is refused: its lines are not moved and would clear the wrong place.
- **A height map that reaches the safe height** stops the G-code: the rapid moves would have crossed the board.
- **A program that changes its work origin** (`G55` to `G59`, `G92.1`, `G92.2`) is no longer judged to fit the machine.
- **`build.bat` ends with an error** when Rust is missing or the build fails.

### Changed

- **Bridges are on from the start:** `tab_count` is 4 unless you set it. With 0, `route` warns that nothing holds the board.
- **The shared libraries:** the workflows build against EH3D-CORE-LIBS v0.2.6.
- **Pictures of the README:** taken again with the current window of the program.

## [0.3.2] - ISOCAM: Gerber study options and new shared base

### Changed

- **The shared libraries are pinned again:** the workflows build against EH3D-CORE-LIBS v0.2.4 and against EH3D-COMMON v0.5.6, and the check of the third-party notices uses the tool of that same version.

### Added

- **A notice of a new version in the window, off until you turn it on:** once a day at most it asks GitHub for the latest release and checks its signed record, and shows the version and the address of the releases; it downloads and installs nothing and sends nothing about you or your files. Not looked at on a screen.

- **Rules against the board edge and the solder mask, off by default:** `rule_edge_clearance_mm` (copper too close to the outline), `rule_mask_margin_mm` (a pad the mask layer does not open by that much all round) and `rule_mask_web_mm` (too little mask between two openings), in `drc`, `report` and the window. A rule whose file is missing is said as not checked. 0 checks nothing, so a job with none of them is checked as before. Tried on made-up shapes only.

- **The tool crib is also read from its JSON file:** `--crib` takes the CSV table or the file the crib program keeps.

- **Buttons for the checks and the report in the window,** which show what `drc`, `check` and `report` say, in the eight languages. The window has not been looked at on a screen.

## [0.3.1] - Built against the current shared libraries

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

### Changed

- **The tests of the notices of the reader use a layer with no end command (`end-missing`)** instead of one with no unit: the shared Gerber reader now rejects a layer that declares no unit.

## [0.3.0] - Built against the current shared libraries

**No macOS binaries in this release:** GitHub does not assign macOS machines at present. They come back when it does.

- The workflows build against the newest released versions of the sibling libraries of the suite.

### Fixed

- **A word more than a command takes is a wrong use (fix, changes behaviour):** `isolate`, `check`, `info`, `preview`, `drc`, `report`, `simulate`, `silk`, `mask`, `drills`, `route`, `rubout-area`, `config`, `server` and `gui` ignored a surplus argument (or, for `gui`, ended with 1). They now say which one it is, do nothing and end with 2.
- **The help names `--units` and `--fiducials-csv`,** which the program already took.
- **A value or a setting that does not make sense on the command line ends with 2 (fix, changes exit codes).** `--fine-tool-mm abc`, `--input-units km`, `--max-bytes x`, `--drill-format zz` or `server bogus` ended with 1, the code of a failure of the work; a file that cannot be read still ends with 1.
- **`--help` and `-h` after a command show the help and end with 0 (fix).** They were refused as a wrong use (exit code 2), although the convention of the suite says that `--help` ends with 0.

### Changed

- **One word for one thing in the translations:** Spanish says "archivo" (it said "fichero" in places); Japanese says "スピンドル" for the spindle and "機械" for the machine; Chinese says "机器" for the machine; Italian says "livello" for a layer of a Gerber or drawing file. The term the suite already used most was taken; no native speaker reviewed it.
- **The tests also run as the 32-bit Windows release is built** (CI job `release-32bit`): the release profile with the overflow checks on, for `i686-pc-windows-msvc`, so that an integer that overflows or a size that does not fit in 32 bits fails the build.

## [0.2.9] - One box for every output of a board, a preview of the drill list and the fixed file readers (not tried on a machine)

- The workflows build against the EH3D-CORE-LIBS whose file readers limit what a small hostile file can make them do.

- **One box places every output of a board:** `isolate`, `drills` and `route`, in the window and on the command line, now turn, turn over, repeat, scale and set the origin of the plots from the same box: the one of the outline when there is one, else the union of everything loaded (the copper, the holes with their size, the mask layer and, for a project, the other copper layers of the job). Before, a board with no outline could be placed by its copper in one output and by its holes in another, and they did not match on the machine. With no outline, give the other files of the board to each command: `--drills`, and the new `--with-layer FILE` (once for each). Programs of a job with no outline that was turned over, turned, scaled or repeated may now come out in another place than before. Checked on made-up files; nothing has been tried on a machine.

- **A plot that the offset has made positive is no longer moved:** the shift of `hpgl_shift_negative` was worked out from the board as it was read, so a board placed with `offset_x_mm` and `offset_y_mm` (or a scale or reference points) was moved a second time and no longer matched its drill file; it is now worked out from the place the work goes. A plot that is still moved (a board nearer to zero than `hpgl_margin_mm`) is said on the error output, with how far.

### Added

- **A list of the drills (`--drill-tools FILE`, `drill_tools`):** the diameters that a drill file does not say are taken by tool number from a text list, whose units, lines and columns are settings (`drill_tools_units`, `drill_tools_skip_lines`, `drill_tools_max_lines`, `drill_tools_tool_column`, `drill_tools_diameter_column`). A tool that drills and is not listed, a diameter of 0 or one that differs from the one of the file is an error, said in the eight languages: no diameter is supposed. A drill body with no header and no definitions is now recognised as a drill file. Tried on made-up files; nothing has been drilled.

- **The list of the drills is chosen in the window:** the drill group has a file picker and a Clear button for the list, in the eight languages. The list that is picked is shown first and used only when it is loaded: its first lines, the units (mm, mil or inch), the columns of the tool number and of the diameter, which are chosen there, and the diameters that come out, or why it cannot be read that way; then the drill file that is open, or the one that was refused, is read again with it; a list that cannot be read is refused and the one before it stays. The columns and units start at the ones of the settings (tool in column 1, diameter in column 2, millimetres) and the ones chosen are kept for as long as the window is open. Tried without a screen; no person has looked at the window.

- **The lock file lists the shared libraries the workflows build against:** `Cargo.lock` now has the versions of EH3D-CORE-LIBS v0.2.0 and EH3D-GERBERVIEWER v0.1.7, so that `cargo build --locked` (`build-test.sh`, `build-test.bat`) works with them.

## [0.2.8] - Current reader limits and checksum list

- This release is built against EH3D-COMMON v0.5.0 and EH3D-CORE-LIBS v0.2.0.
- Releases carry a `SHA256SUMS` file with the SHA-256 of every file; the README files say so.

## [0.2.7] - Threat model and tidier CI

### Added

- **A threat model** (`docs/THREAT_MODEL.md`, linked from the README files in the eight languages and listed in the Repository Structure): what the program protects, what it does not trust, the entry points (the layer, drill, outline, plot and table readers with their limits, the check against the limits of the machine, the writing of the output, the project and the link to the server), the controls that stand and what stays open, among it that no board has been milled with these paths and that the limits of the machine are off until they are set.

### Changed

- **The workflows are checked by zizmor, as advice:** `.github/workflows/zizmor.yml` calls the shared reusable workflow, pinned by its full commit; only a finding of high severity fails the run, and everything from low severity up is listed in the summary of the run.

- **A clone of a sibling repository is tried again, three times, when the network fails:** the steps of the workflows that clone or fetch a sibling (or the tool of the third-party notices) wait a few seconds and try again before they fail, so that a runner that is slow to reach GitHub does not turn the run red.

- **The Rust job says when the tests leave folders in the temporary folder:** a last step on Linux counts the folders named `eh3d*` or `p3dp_cli_*` that remain and writes a warning; it never fails the job.

- **A `release-checked` profile:** the release build with the checks of overflow on (`cargo test --profile release-checked`), so that an integer that overflows is a panic and not a wrap; the profile of the shipped release is unchanged.

- **`build-test.sh` and `build-test.bat`:** a build that is checked and not kept (`cargo build --release --locked` and `cargo test --no-run --locked`); they never change the version, the manifest or the CHANGELOG.

- **The shared checkers carry the e-mail of the author in their header** (`tools/status_lights.py` and `tools/universal_readme_check.py`), as the other tools do; the body of both is unchanged.

- The README files start with the name and e-mail of the author, as the other repositories do.

- The README files say that `simulate` ends with 1, not 2, when it finds something, and that nothing goes over the network unless the server mode is asked for.

- The Interfaces section of the README files lists every command of the command line (it left out `silk`, `report`, `simulate`, `project` and `server`) and no longer holds a second copy of the file tree.

- The Repository Structure (text tree and picture) lists the server module, the third-party notices and every test file, and the README files link the third-party notices.

- The status page names the tags of the sibling repositories that the workflows take.

- The architecture picture is generated again from `docs/architecture.json`, as the check of the repository asks.

## [0.2.6] - The outline of a board given as a plot file is read by the reader shared by the suite, and a plot with a number that is not finite is refused

- **The README of the eight languages counts the 648 tests that `cargo test` runs** (it said 672).

- **The exit codes follow the one convention of the suite (changes exit codes):** a verification that is not passed (`check`, `drc`, `report`, `simulate`, a project whose programs are out of date, and a part that could not be checked) now ends with 1, it was 2; a wrong use (an unknown command, option or setting, or something a command needs that is missing) now ends with 2, it was 64; a failure of the work stays 1 and the picture mode (`--shot`) stays 0, 1 and 2. A script that tests for 2 or 64 must be changed. The help, the README files in the eight languages, the requirements and the tests say and check the new codes. Checked with the tests of the command line only; no machine was driven.

- The outline of a board given as a plot file is read by the reader shared by the suite (`eh3d-parser-hpgl` of EH3D-CORE-LIBS, `v0.1.9` in the workflows), and the checks of the file of the Bungard formats stay: a test compares the outline with the one the older reader gave. A field that is not a finite number (`inf`, `nan`, `1e999`) was read as the end of the table and moved the outline with no check telling it; now the plot is refused (`EH3D-FORMATS-006`), as is a reading that stopped at its limit of points (`EH3D-FORMATS-011`).

- **A Voronoi strategy for the paths, off by default:** `voronoi = yes` lays one path along the middle of the gap between two pieces of copper (every point as far from the one as from the other) instead of a path round each piece (`src/voronoi.rs`, requirement `ISOC-040`). A path is laid only where the gap is no wider than `voronoi_max_gap_mm` (1 by default, 0.05 to 20) and where the tool fits; the places where it does not fit are listed with their coordinates, nothing is laid there and they count as gaps left uncut. It is one pass of open runs made with the finest tool, it is refused together with `forced_isolation`, and both settings are parameters of the window, in the eight languages. With 9 tests in `tests/voronoi.rs` on synthetic tracks (the middle of a gap, a gap narrower than the tool, a piece with no neighbour, copper beyond the widest gap, three pieces, settings out of range, no copper, the defaults and the settings read back, and the two settings that cannot be on together). Checked with `cargo clippy --all-targets -D warnings` and the tests of that file; the path has not been compared with the paths round the copper on a milled board.

- **The plot (HP-GL) has arcs where a path lies on a circle, off by default:** `hpgl_arc_fit_tolerance_mm` (0 by default, 0.001 to 0.5) writes the runs of a path of the isolation that lie on a circle as `AA` (centre and angle, positive counter-clockwise) between the `PD` runs, with the same fit as the G-code and the DXF drawing; with 0 the plot is the one of before, and the centre of an arc is checked against the range of the plot like every other coordinate. A parameter of the window, in the eight languages. Requirement `ISOC-061`, with 5 tests in `tests/hpgl_arcs.rs` (a circle each way with the angles adding up to it, a tolerance of 0, a path with no arc, a tolerance out of range and the range of the centre). No program that reads the plots of a Bungard machine has been tried with `AA`.

- **The lints are the same block in every Rust repository of the suite:** `[workspace.lints.rust]` refuses unsafe code and `[workspace.lints.clippy]` denies the default groups plus `dbg_macro`, `todo` and `unimplemented`; every package takes the block with `[lints] workspace = true`.

- **The zoom and pan, the list of files and the command line of the window come from the shared kit:** `browse`, `shot` and `viewport` are `eh3d-gui-kit` of EH3D-COMMON and the languages of the window are `eh3d_i18n::Lang`; the copies are removed and their 25 tests run in the kit. Nothing changes for the person who uses the program; the workflows build against EH3D-COMMON v0.4.8, the first release that has the kits.

## [0.2.5] - The outline of a board given as a plot file is read by the reader shared by the suite, and a plot with a number that is not finite is refused

- The workflows build against the current EH3D-COMMON and EH3D-CORE-LIBS; the older pinned versions no longer had every crate the code needs.
- The third-party notices list the crates the build now uses.

- **No workflow runs on a timer any more:** the scheduled triggers (and the notice sent to the central dashboard, where there was one) are removed, so GitHub Actions only works on the software of this repository when it changes or when a person starts it.

## [0.2.4] - The DXF drawing has arcs where a path lies on a circle

- **The DXF drawing has arcs where a path lies on a circle:** `dxf::write_with_arcs` writes the runs of a path that the fit of arcs of the G-code finds as `ARC` entities (a clockwise arc is written from its end to its start, because a DXF arc is always counter-clockwise) and the rest as `LINE` entities, with the same `arc_fit_tolerance_mm` as the G-code; a path in which no arc is found is written as the polyline it always was, and a tolerance of 0 (the default) writes exactly the old drawing. The command line and the window use it for the DXF output. The plot (HP-GL) stays in straight pieces. Requirement `ISOC-060`. With 7 tests in `tests/dxf_arcs.rs` (a circle, a clockwise circle, a path with no arc, a tolerance of 0, bad tolerances and numbers, an open run, and seeded random paths). Checked with `cargo clippy --all-targets -D warnings`, the tests of that file, of the formats, of the arcs of the G-code and of the register and the README; the whole suite was not run (the count of the README, 7 more tests, is not a recount) and no program that reads DXF has been tried with the arcs.

- **Every code file carries the header of authorship with the mail of the author:** the name of the repository and the path of the file, the author with his mail and the licence; `tools/headers.py` writes it (`--write`) and `tools/ci_validate.py` fails on a code file without it.
- **The validation of the repository refuses the address of a real machine of the workshop:** `tools/ci_validate.py` (the shared copy) fails when a tracked file holds it and asks for an address of the documentation range (192.0.2.0/24).
- **The readers are tried against the private collection of samples:** `tests/private_corpus.rs` reads every sample of its kind under `EH3D_CORPUS` with the reader of the program, prints its `CORPUS-COUNT` line and fails when there is no sample, when one cannot be read or when the reader panics on one (a sample is named by its number and a short hash, never by its name or content). Without the variable the test says `SKIPPED`; the private run of the suite offers this repository now.

## [0.2.3] - Unread or doubtful input no longer reaches the machine: layers, outlines, height maps and travel are checked

- **EH3D-GERBERVIEWER v0.1.4** is the version the workflows build with.
- **A height map is not extended beyond what was measured (safety, changes what is written):** a path, or the place of Z zero, outside the area of the grid took the height of the nearest edge without a word. It is refused now; `heightmap_extrapolate_edge = yes` (new, `no` by default) takes the edge height and says so.
- **The DXF drawing of `isolate` and `silk` is checked against the table (safety):** only the G-code and the plot were. `--force` writes it anyway and says why; the window does the same.
- **An outline that was not read whole stops `route` (safety, changes what is written):** errors, a file that may be cut short or other units in a Gerber outline were not looked at. `route`, `isolate` and `drills` with `--outline` and `rubout-area` with `--contour` now stop unless `--force` is given, in the window too.
- **4 more tests** of the Rust code, for the above, on synthetic files.
- **Every output is refused when a file it is made from was not read whole (safety, changes what is written):** only `isolate` did it. `drills`, `silk`, `mask` and `rubout-area` with a layer now stop too when a layer has errors, may be cut short or may be in other units, or a drill file leaves holes or slots out, unless `--force` is given. In the window the drill file and the mask openings are written only with the box to write anyway ticked.
- **EH3D-COMMON 0.4.4** is the version the workflows build with.
- **A part that could not be checked is not a pass (fix, changes exit codes):** `check`, `drc` and `report` printed that something of the files was not drawn or was left out and still ended with 0 and said that nothing was found. They now say that the result is inconclusive and end with 2: copper that is not drawn, a layer whose reader found errors or that may be cut short or in other units, and a drill file with lines or slots left out. `simulate` does the same with a program that has no move. The window says it too. New setting `inconclusive_exit_zero` (no) gives the exit code 0 back.
- **A finding of `check`, `drc` and `simulate` ends with 2, as the one of `report` did (changes exit codes):** they ended with 1, which is the code of a failure of the work.
- **`isolate` refuses a layer that was not read whole (safety, changes what is written):** it refused copper that is not drawn but ignored the errors and doubts of the reader (a file that may be cut short or in other units) and the holes or slots that a drill file leaves out. It now stops with the reason, in the eight languages, unless `--force` is given; the window refuses the same way and writes only when the box to write anyway is ticked.
- **11 more tests** of the Rust code, for the above, on synthetic files.

## [0.2.2] - Repeated panels, clear polarity and block apertures reach the outline and the mask (not tried on a machine)

- **Every board of a panel is in the cut round the board (fix, changes what is cut):** the outline of a Gerber file with a step and repeat was read as one board, and block apertures, image transforms and old-style millimetre or incremental coordinates were read in the wrong place or left out, without a word. They are put in place now; an outline drawn with clear polarity, or with a part that cannot be placed, is refused (`ISOCAM-OUTLINE-001` and `-002`, explained in the eight languages). The shapes an outline stamps (flashes, macros included) are counted and said.
- **The openings of a mask made from the copper are every shape of its flashes (fix, changes what is written):** a pad drawn by a macro or by a block aperture was left covered or opened only in part. Flashes of clear polarity open nothing. `mask` and the window refuse a layer with something that is not drawn (`--force`, or the box of the window, writes anyway); the window also showed none of the notes of the layer.
- **`silk` refuses a layer that is not drawn as its file says (safety):** it wrote the engraving with a warning; `--force` writes it as before.
- **With `compose_layers = no` the image parameters of a file are said as not applied**, so that the commands that write refuse the layer instead of using it in the wrong place.
- **13 more tests** of the Rust code, for the above, on synthetic layers.

- **The copper is the layer as it is composed (fix, changes what is cut):** EH3D-GERBERVIEWER is taken at v0.1.3. Every copy of a step and repeat is now isolated (only the first board of a panel was drawn), clear polarity takes copper away, block apertures are placed at each flash and apertures keep their holes and corners, so a layer that was refused for these is isolated when everything in it is drawn.
- New settings `compose_layers` (yes), `step_repeat_max_commands` (1000000), `compose_max_items` (1000000) and `compose_max_cuts` (100000). Past a limit, or with an outline of more than 20000 corners to cut, what is left is said as not drawn exactly and `isolate` refuses the layer as before.
- **`rubout-area` with a layer refuses copper that is not drawn (safety):** the notes of the layer were dropped without a word; as in `isolate`, nothing is written without `--force`.
- **`silk` and the margin of `mask` follow the real edges:** a region with a hole is cut round both and not along the slit that joins them, and a mask layer with such a region does not open along the slit. A track of a silkscreen that a clear shape cuts becomes a region, cut round its edge.
- **The openings of a mask made from the copper are those of the pads as they are flashed**, so a pad with a hole or with corners keeps its opening; the copies of a step and repeat are opened too. The notes of the layer the openings come from are printed.
- **8 more tests** of the Rust code, for the above, on synthetic layers.

## [0.2.1] - Drill files declare their number format and ask for it when missing, and third-party notices in the packages

- **The workflows take EH3D-COMMON at its tag v0.4.0** instead of a commit; no code changes.

- **Third-party notices in every package (`docs/THIRD_PARTY_NOTICES`):** the packages of the releases now carry the copyright notices and licence texts of the Rust crates and of the data the program is built with, and the CI fails when a new dependency or licence is not in the file.

- **The picture of the window in the README was taken again**, with the list of the number format of a drill file.

- **A refused drill file asks for its format in the window:** when a drill file does not declare how its numbers are written, the window shows the formats with their explanation in the eight languages; none is marked, and cancelling leaves the file refused. A box in the drill section shows and changes the choice, and holes read with another choice do not stay. The window keeps the choice only while it is open (`drill_format` of a configuration file keeps it for the command line). 2 new tests; not tried on a machine.

- **A drill file that does not declare its number format is refused until one is chosen (safety, changes what is accepted):** a file with no header, `INCH` alone (read as whole mils until now, while other programs read 2.4 inches, ten times less) or digits and zeros left to be supposed. The message says in the eight languages how to choose: `--drill-format` or `drill_format` of the configuration (`mils` gives the old reading, `inch-2.4-tz`, `inch-2.4-lz`, `metric-3.3-tz`, `metric-3.3-lz`); `--excellon-format 2.4` still counts as a choice. What a file declares always wins. The drill and routing files in whole mils that the program writes, the plain style included, now declare it with `;FILE_FORMAT=3:3` and `INCH,TZ`; the original program has not been tried with the two new lines.

## [0.2.0] - The machine check refuses what it does not understand and says what a drill file would drop

- **Nothing of a drill file or of a plot is dropped without a word:** a drill file in mils with slots or routed moves says how many lines were left out and the first of them, and a plotter file used as the outline with a number that cannot be read, or a coordinate with no pair, is refused with its line instead of moving what follows. 2 new tests.
- **A program made at the command line or in the window is not kept over what another program saved:** the write is made with the mark of the moment the project was read, taken before its layers, so a save by another program while the programs were being made, or between the last look and the write, is refused (`EH3D-PKG-025`) and nothing is written. 1 new test.
- **Built against the tag v0.3.8 of EH3D-COMMON** (it was v0.3.7).
- **The check against the machine stops what it cannot judge:** a program with an unreadable part, a `$` command, a code that moves the origin (`G92`, `G28`, `G53`, `G10`) or blocks after its end kept the limits without being looked at; a spindle started too fast with no move at that speed is found; the dry run says when the program stops (`M0`, `M1`) with the spindle on; the name of a height map written in a comment holds no character that the controller obeys at once. Host-tested only.

## [0.1.9] - A project saved by another program is not written over, and a copy can be saved under another name

- **A project saved by another program is not written over:** the window keeps the mark of the project from the moment it opens or saves it, looks at it again after a question and just before the write, and refuses to keep the program when another program wrote the file meanwhile. It says so in the eight languages and offers to read the project again, to save a copy under another name or to close. 2 new tests.
- **Built against the tag v0.3.7 of EH3D-COMMON** (it was v0.3.3): every write of a project is checked once more just before the file is replaced.

- **A program is written in one step:** every output of the command line and of the window goes to a new file beside the real one and is renamed over it, so that a cut or a full disk leaves the old program whole and never half of a new one for the machine. A read-only file is not replaced, and a device or a pipe is written to directly.
- **The window asks before it removes a signature:** saving into a project that is signed, or whose branch `isocam/` is, shows what would be removed and writes nothing until it is agreed.
- 3 new tests.

## [0.1.8] - Safer project results, machine limits of drills and plots, and many more tests

- **The program of one side no longer takes the place of the other:** two copper layers with the same name but for the extension (`board.gtl` and `board.gbl`) were both kept as `iso-board.nc`, so the second silently replaced the first. When two layers would share a name, each is now kept with its whole name (`iso+board.gtl.nc`). A file name that two layers share is no longer chosen by guess with `--layer`: the path says which.
- **The limits of the machine reach every program:** a drill file or a plot of holes and a plot of the isolation were written without looking at the table of the machine; they are refused now when they leave it (`--force` writes them from the command line and says why). In the window, a program written with the box that forces it now says which limit it breaks instead of saying nothing.
- **The header names the layer that was really read:** the window took the SHA-256 of the header from whatever lay on disk at that name when it wrote (another file next to a project, or a layer changed since it was opened); it is the one of the bytes that were read.
- **Nothing is written over a project or over a file the run reads:** an output that ends in `.eh3d` is refused, and so is one that is the settings file, the table of marks, the height map or the table of tools.
- **The window says when keeping a program removed a signature** of the project.
- 8 new tests with invented projects and layers.

## [0.1.7] - Isolation programs straight from the shared project of the suite

- **The reading and writing of the job of an `.eh3d` project are shared:** they are the module `eh3d_project::manufacturing` of EH3D-COMMON, the same for every manufacturing program; the commands, the window and the files of a project do not change.
- **The project of the suite (`.eh3d`):** `project info FILE` shows the layers of the job (the branch `manufacturing/`, a `.eh3dproj` package) and the programs kept in the project, and `project isolate FILE` isolates each copper layer of the job (or the one named with `--layer`) into a program kept in the branch `isocam/` only, with a copy of the layer and a reference to the content of the job. A job that changes afterwards makes the programs out of date (exit 2). In the window, a dropped `.eh3d` file opens the copper layers of its job, chosen from a list, and the program can be saved back to the project; the words are in the eight languages and no person has looked at the window yet. 5 new tests with invented projects.
- The crate `eh3d-project` of EH3D-COMMON is now used; Rust 1.89 or newer is needed.
- **An artifact cannot be named `.` or `..`, nor with a character that reverses or hides text:** the name of a file kept on the server was cut to the last part of its path, but `..` (or `dir/..`) was a name of its own, and a right-to-left override could make a name read as another file; they are refused now. 34 new tests cover base64 against the standard, the media types, the pen map and the range of a plot, the times and the depths of a job, the settings text and damaged or huge drill files.
- The shared workflow checker (`tools/workflow_hygiene.py`) is the current one of the documentation hub: the filters under a trigger (branches, paths, types) are no longer read as events.
- **Built against the released shared library:** the workflows take the tag v0.3.3 of EH3D-COMMON instead of its main branch; EH3D-GERBERVIEWER is taken at the tag v0.1.0.

## [0.1.6] - Arcs fitted to the paths of the cut, the silkscreen layer engraved, a report of the job before it is cut with the tools checked against the crib and a check of the limits of the machine that sees where an arc bulges

- **Arcs fitted to the paths, within a tolerance:** `arc_fit_tolerance_mm` (0 by default, which keeps every piece straight so the programs stay the same text; 0.001 to 0.5 mm) replaces each run of short moves that lies on a circle with one `G2` or `G3` (`src/arcs.rs`, `gcode::write_fitted`). A run is replaced only when its farthest point from the circle plus the bulge of its longest piece stay within the tolerance, so an arc is never farther from the polygon than that; a run turns one way, at most three quarters of a turn, and a corner or an S bend ends it. `isolate` and the window say how many moves were saved and compare the length of the cut with arcs and as straight pieces; the program is walked by the interpreter of the suite, so the limits of the machine see where an arc bulges. It is for G-code only, is refused together with a height map and is a parameter of the window. Tests with a fixed seed draw circles of every size and keep the deviation under the tolerance, in inches too, and read the program back with no finding.
- **The silkscreen layer is engraved:** `eh3d-isocam silk LAYER.gto OUT.nc|OUT.dxf` (`src/silk.rs`) joins the strokes that touch end to end into runs, cuts a region round its edge and engraves them at `silk_depth_mm` (0.05 by default) with a tool of `silk_tool_mm` (0.2 by default); `silk_width_tolerance_mm` (0.1 by default) sets how far a stroke may differ from the tool before it is reported. It warns every time that the layer is cut into the board and not printed, tells the strokes drawn wider or thinner than the tool, and counts the stamped pads that are left out. A plot is refused and the limits of the machine apply as for the paths.
- **A report before the job, with the tools set against the crib:** `eh3d-isocam report LAYER.gtl` (`src/report.rs`) tells the passes, the paths, the length of the cut, the tools in the order they are used, the arcs, the time and the findings of the dry run, then sets each tool against the CSV table of the tool crib (`crib_file`; an end mill by its diameter, a V-bit or an engraver by the width it cuts at `depth_mm`) and adds the checks of the layer: places the tool does not fit, problem zones and design rules. The report is in the language of the system (eight languages) and the command ends with the exit code 2, which means a verification that is not passed, when there is anything to look at.
- **The window makes the same checks and report without a screen:** `Window::checks_text` and `Window::report_text` give the checks of the layer and the report of the job (with the table of the crib when it is given) in the language of the window, and `arc_fit_tolerance_mm` is a parameter of the window. The sentences are new in the eight languages; the buttons that call them are not written because the window has not been looked at on a screen.
- **The pictures of the README are new:** they were written again by the picture mode (`--shot`) of the published program.
- **Requirements with identifiers and tests that name them:** `docs/REQUIREMENTS.md` is the register of what the program must do, one row for each capability with an identifier (`ISOC-001` on), its state (planned, prototype, implemented or validated), how far it is (done, partial, pending or blocked), its evidence and the test that shows it; a capability that is not written names the test that will show it. `tests/reqs.rs` reads the table and fails when a test does not exist, when a state does not agree with the progress or the evidence, when `docs/STATUS.md` does not say the same numbers, when a README does not link the documents or when a document holds a date or a private reference. The five documents of the family (`docs/SCOPE.md`, `docs/REQUIREMENTS.md`, `docs/STATUS.md`, `docs/NOT_YET.md` and `AGENTS.md`) are in the repository and are linked from the eight READMEs.

## [0.1.5] - Send results to the EH3D server and a server status command

- **A server mode over the client of the suite:** the keys `server_address`, `server_token`, `server_machine`, `server_timeout_s` (1 to 120, 15 by default), `server_retries` (0 to 5, 2 by default), `server_mdns` (`off` by default) and `server_max_answer_mib` (1 to 256, 8 by default) are settings of the configuration file and of the command line (`--server-address HOST:PORT`), read with their ranges by `eh3d-serverclient` of EH3D-COMMON; a value out of its range is an error that says the line; the mode is off until `server_address` is set and the local work never depends on it.
- **`eh3d-isocam server status`:** shows the link (the token as `***`) and what the server answers at `/health`, with the refusals and the failures of the network told by their code in the language of the system (taken from `LC_ALL`, `LC_MESSAGES` or `LANG`).
- **`--to-server` keeps the output on the server:** the file that `isolate`, `drills`, `route`, `mask` or `rubout-area` writes is kept on the EH3D server as an artifact once it is written locally (one request, never repeated by the client); the option is refused before any work when there is no `server_address` or `server_token`, and a refusal of the server is told after the local file was written.
- **The report of a dry run can be kept on the server:** `simulate PROGRAM.nc --to-server` keeps the report as the artifact `PROGRAM.nc.report.txt` (plain text), even when the program has findings and the command ends with an error.
- **The artifact says what it is and how it was made:** its media type follows the file (G-code, HP-GL plot, DXF drawing, drill file, Gerber layer, picture, table or text) and its parameters carry the command, the width of the fine and the coarse tool, the depth and the feed.
- **The CI and the release build take `EH3D-COMMON` at `v0.2.5`:** the sibling that is checked out is the release that has the client of the server, and the manifest asks for `min_common` 0.2.5.

## [0.1.4] - Rounded corners, small cutouts left out and a cut kept inside the table

- **Rounded corners on the cut round the board, off by default:** `outline_corner_radius_mm` (0 by default, which keeps the corners as sharp as they are drawn; 0 to 100 mm) rounds every corner of the closed paths of the outline with an arc of that radius before the tool goes round it (`src/corners.rs`; the arcs are drawn in straight pieces no further than half a cell from the true arc). A corner whose sides are too short for the radius, since an arc takes at most half of each side, gets the biggest radius that fits; `route` says how many corners were rounded and warns about the ones that got less. It applies to `route` and to the cut of `plot_outline`, and is a parameter of the window. Nine tests in `src/corners.rs` check the area taken off a square, both ways round, the cut-down radius, straight joins and the radius of 0.
- **Small cutouts of the outline can be left out:** `outline_min_cutout_mm` (0 by default, which keeps them all; 0 to 1000 mm) leaves out of the cut the cutouts of the outline (a closed path inside an odd number of others, so an island inside a cutout stays) whose box has no side longer than it, such as the holes a drawing of the board has for marks that the tool of the cut should not mill. `route` tells how many were left out and the window says so in its notes. It is a parameter of the window and shares its tests with the rounded corners (six in `tests/outline_shape.rs`, through the shared job and the command line).
- **The cut round the board is checked against the table of the machine:** when the settings describe a table, `route` refuses a cut that leaves it, naming the path and the place it goes to, and `--force` writes it with a warning; the window refuses it too and writes nothing. Nothing is checked, as before, while no table is described.
- **The window tells what the shape of the cut did:** after saving the cut, its notes say how many corners got a smaller radius than asked for and how many small cutouts were left out, in the eight languages of the window, next to the note about the bridges that stay on a corner. `outline_corner_radius_mm` and `outline_min_cutout_mm` are in the outline group of its parameters, and a new test of the window covers the notes and the refusal of a cut off the table.
- **The picture of the window in the README is taken again with the newest build:** the sample layer after Compute paths, with the parameters of the tool at the left.

## [0.1.3] - A dry run and a path view in the window, the time of the G-code that isolate writes, bridges kept off the corners, clearing with rings and a move of the whole job on the table

- **Where the work goes on the table:** `offset_x_mm` and `offset_y_mm` (0 by default; -10000 to 10000 mm) move every output by the same amount, after the scale and the reference points: the paths of `isolate`, the holes of `drills` and the cut of `route` (the move is part of the one transform the three share), so that a job can be put anywhere on the table of the machine. The limits of the machine still refuse a program that the offset takes off the table.
- **Clearing an area with rings, and the table checked path by path:** `rubout_style = rings` (`lines` by default) makes `rubout-area` fill a box or the closed paths of a file with closed rings that follow the edge inwards (`src/clearing.rs`, an even-odd fill with the exact distance of the isolation passes): the first ring is half a tool from the edge, the next ones a step of `tool * (1 - rubout_overlap)` further in, and one more along the middle when a strip would be left; `rubout_ring_order` (`outside-in` by default, or `inside-out`) is kept in the G-code whatever `ordering` says. Rings do not cut to a layer. `rubout-area` also checks its paths against the table of the machine before writing (`machine::check_passes`): a path that leaves it is refused as `path N of M (pass P)` with the place it goes to, and `--force` writes it with a warning, for lines as well as for rings; a limit that is not set checks nothing.
- **Bridges kept off the corners of the cut:** `tab_corner_clearance_mm` (0 by default, which keeps the even spread of before; 0 to 1000 mm) moves a bridge that would fall on a corner along the path, in steps of a quarter of the clearance, to the nearest place where the path turns by no more than 20 degrees within the gap and the clearance on either side of it (`drill::add_tabs_clear_of_corners`). A bridge that finds no such place stays where it was; `TabReport::corner_bridges` counts them, `route` warns and the window adds a note. The window also takes `tab_min_length_mm` and `tab_corner_clearance_mm` as parameters, next to the number and the width of the bridges.
- **The path of the tool in the picture of the window:** the box "Show the path of the tool" walks the G-code the paths would be written as and draws what the machine would do instead of the bands of the passes (`src/toolpath.rs`, `Window::set_toolpath`): rapid moves in grey, moves down in red and every cutting stretch in a colour from blue to amber by its depth below Z 0, with arcs drawn as arcs and cuts at the same depth joined in one stroke; the zoom, the pan and "Fit" work on it. `depth_step_mm` is now a parameter of the window, so the steps of depth show as several colours.
- **The dry run in the window:** the button "Dry run" walks the G-code that the paths would be written as, with nothing written, and opens a window with its time, the box it moves in, the deepest cut and its findings, in the eight languages of the window; `Window::simulate` and `dry_run_text` do it without a screen. A new group of parameters, "Machine" (`rapid_mm_min`, `machine_profile`, `machine_x_mm`, `machine_y_mm`, `machine_margin_mm`, `machine_max_depth_mm` and `machine_max_rpm`, all with the defaults of the settings, which check nothing), gives the speed of the rapid moves and the limits that a program may not break; a broken limit is a finding of the dry run. The result is thrown away when the paths are worked out again.
- **`isolate` prints the estimated time:** when `rapid_mm_min` is above 0, the line `estimated time: ...` (cutting, going down and moving, without the waits of the spindle) follows the summary of the G-code that was written, from the same walk of the program that `simulate` makes; it is a new line of the standard output, only there when the speed of the rapid moves is set, and not for a plot or a DXF drawing. `simulate` and the new `simulate::run_checked` share the machine limits as findings.
- **The CI and the release build take the shared libraries at their newest releases:** the pins of the sibling repositories in the workflows are raised to the releases the program now needs, so that the build and the binaries of a release use them.

## [0.1.2] - Limits of the machine checked in the G-code, a dry run with its time, cuts in steps of depth along a height map, the depth from the width of a V-bit track and holes in a short order

- **Machine profile and safe limits for the G-code:** `machine_profile` (`none` by default; `ccd-mtc` is the 495 x 325 mm table of the Bungard CCD MTC and `ccd2-mtc` the 325 x 270 mm table of the CCD/2 MTC), `machine_x_mm` and `machine_y_mm` (a table of your own, or another size for the profile; 0 takes the profile), `machine_margin_mm` (the distance kept from every edge, 0 by default), `machine_max_depth_mm` and `machine_max_rpm` (the deepest cut and the fastest spindle; 0 does not check them). `isolate`, `rubout-area` and the window walk the G-code move by move with the interpreter of the suite before it is saved and refuse it with the line, the place and the number of moves made when a move leaves the table or comes nearer to an edge than the margin, the tool goes deeper than the limit or the spindle runs faster than it; `--force` writes it anyway and tells the reason on the standard error. A depth or a spindle speed of the job above the limits is refused when the settings are read. All of it is off by default, so nothing changes until a machine is described. The sizes of the tables are the ones of the documents of EH3D-DRILLPRO, the origin of the table is taken at a corner, and nothing has run on a machine. Seventeen tests (`src/machine.rs` and `tests/job_safety.rs`) cover the profiles, inches, relative moves, the margin, the limits, the settings file and the command line.
- **A dry run of a G-code program, with its time and its findings:** `eh3d-isocam simulate PROGRAM.nc` walks the program move by move with the interpreter of the suite and prints the number of moves, the length of the cutting and of the rapid moves, the box it moves in, the deepest cut and the time (cutting along the surface at the feed, going down at the plunge feed, the rapid moves at `rapid_mm_min` and the `G4` waits; the stops for a tool change by hand are counted and not timed; with `rapid_mm_min` at 0 the time says what is missing instead of guessing). It reports a rapid move into the material, a cut with the spindle off or with no feed, a program that does not end, the notices of the reader of the program and every limit of the machine settings that it breaks, each with its line; any finding makes the exit code 1. Arcs are measured by their arc length. The report is told in the eight languages of the suite (the language of the system, English for any other). Twelve tests (`src/simulate.rs` and `tests/job_safety.rs`) cover the times worked out by hand, arcs, the stops, each kind of finding, the eight languages, the limits and the exit codes.
- **Cutting in steps of depth:** `depth_step_mm` (0 by default, which cuts all the depth at once; otherwise 0.005 to 2 mm) makes every path be cut again at each depth, a step more each time and the whole `depth_mm` at the end. A closed path goes round again from its start and an open run is cut back the way it came, with no lift of the tool between the depths. Nothing changes while it is 0: the G-code is the same text as before.
- **Cutting along a height map of the table:** `--height-map FILE` (`heightmap_file`) reads the map that EH3D-AUTOLEVEL writes (`levelling 1`, a `grid x0 y0 x1 y1 cols rows` line and the heights in mm, a row of the grid on each line); the two programs share only that text file. The Z of every cut is the depth under the height of the table at that point, taken from the height at the place where Z zero was set (`heightmap_ref_x_mm`, `heightmap_ref_y_mm`, 0 by default), and cutting moves are left in pieces of at most `heightmap_max_segment_mm` (2 mm by default, 0.1 to 50) so that the Z follows the table along them; the safe height and the rapid moves stay where they are. A map with a point not measured, a short row or a number that is not finite is refused, and so is a table more than `heightmap_max_range_mm` (0.5 mm by default, 0.01 to 5) above or below its height at the zero, or a map with G-code in inches. The file is read with the size limit of every other file, the G-code says which map it follows, and the limits of the machine apply to the Z that results. The window follows the map too. Nineteen tests (`src/heightmap.rs` and `tests/depth_and_levelling.rs`) walk the G-code back with the interpreter of the suite and compare every Z with the surface.
- **The depth for the width of a V-bit track:** `--crib-fine-width-mm W` (`crib_fine_width_mm`, 0 by default, which keeps `depth_mm`; needs `crib_fine`) works out the depth at which the V-bit or engraver of the crib cuts a track `W` wide, `(W - flat) / (2 * tan(angle / 2))` to a ten-thousandth of a millimetre with the flat `crib_vbit_flat_mm`, and puts it in `depth_mm`; the other crib tools then cut at that depth, and a note on the standard error tells the depth. A width at or below the flat, above the diameter of the tool or below 0.01 mm, an end mill (which cuts the same width at any depth) and a depth that `depth_mm` does not allow are refused with the setting named. Five tests in `tests/crib.rs` check the depth against values worked out by hand and against the width it gives back.
- **A short path for the drill:** `drill_order` (`file` by default, which keeps the order of the file; `nearest` or `optimized`) orders the holes of a drill file or a plot of holes. The tools stay in the order they first appear in and the holes of a tool stay together; within a tool the nearest hole to where the drill stands comes next, starting each tool where the one before it ended and the first from `start_x_mm`, `start_y_mm`, and `optimized` then shortens each tool's path by turning stretches of it round while that makes it shorter (up to 600 holes of one tool; more stay in the nearest order). `drills` tells on the standard error how far the drill travels in the order written against the order of the file. Ten tests (`src/drill.rs` and `tests/files.rs`) cover a scrambled line of holes, the order of the tools, a seeded scatter where the shortened path is never longer than the nearest-hole one and the nearest-hole one never longer than the file, and the command line.

## [0.1.1] - A size limit for the settings file and a simulation of a Bungard machine with its table travel

- **A settings file given with `--config` is read with a size limit of one mebibyte:** a larger file is refused instead of being read whole, like every other file the program reads.
- **Simulation of a Bungard machine with the travel of its table:** add `tests/machine_travel.rs`, a twin of a Bungard CCD that runs the G-code of the program and halts with an alarm at the first move that leaves its table, saying the line, where it was and how many moves it had made. The sizes are the ones written in the documents of EH3D-DRILLPRO: 495 x 325 mm for the CCD MTC and 325 x 270 mm for the CCD/2 MTC; the position of the home switches and the margin the real machine keeps around them are not documented there, so none is assumed. Six tests cover a board that fits, a board that fits one table and not the smaller, boards left of the origin or beyond the far edge, putting the board back inside as the way back (and a board larger than the table, which has none), the agreement of the twin with the geometry for 120 boards from a seeded generator, and the same run every time. The manifest now says `evidence: simulator`; nothing has run on a machine.

- **The shared validation tools are updated:** the validator also runs the workflow and lessons checks of the suite with their latest rules, including a check to run before every push.
- **The CI validation checks the workflows and the lessons of past CI failures against a baseline:** `tools/workflow_hygiene.py` and `tools/lessons_lint.py` (copies of the shared tools) run in the validation, and only findings that are not in `tools/workflow_hygiene_baseline.json` and `tools/lessons_lint_baseline.json` fail it, so what exists today stays as it is and a new one is caught. `python tools/workflow_hygiene.py --root . --detail` and `python tools/lessons_lint.py --repo .` list the findings.
- **The validation of the CI is the reusable one of the documentation hub:** the job `validate` calls `validate.yml` of EH3D-DOCS (pinned by commit) and the check of the CHANGELOG is a job of its own.
- **The pins follow the new releases:** the CI and the release build take `EH3D-COMMON` at `v0.2.1` and `EH3D-CORE-LIBS` at `v0.0.9`, and the manifest asks for `min_common` 0.2.1. The picture of the window in the README is taken again with the program of today.

## [0.1.0] - Tool crib, width of a V-bit at depth and exit codes

- Tests with a fixed seed read damaged drill files, outlines, settings and tool tables (every cut and many copies with bytes changed) without a panic.

- The exit code follows the convention of the suite on the command line: 64 for a wrong use (an unknown command, option or setting, or something that is missing), 1 for a failure of the work.

- **Tools from the tool crib:** `--crib FILE` (`crib_file`) reads the CSV table that `eh3d-tools` exports (the five columns it needs, `id`, `name`, `kind`, `diameter_mm` and `tip_angle_deg`, in any order; the others are ignored; a byte order mark, Windows line ends, quoted names and the quote mark the crib puts before a name that starts like a formula are read), and `--crib-fine N`, `--crib-coarse N` and `--crib-route N` (`crib_fine`, `crib_coarse`, `crib_route`, 0 by default) take the tools with those numbers from it: the width an end mill, a V-bit or an engraver cuts with becomes `fine_tool_mm` or `coarse_tool_mm`, and the diameter of an end mill becomes `route_tool_mm`. Each replacement is told on the standard error. The table is read only when a tool is chosen; a drill, a laser or a nozzle, a number the table does not have, a V-bit for the cut round the board, a table with a missing column, a repeated number, a diameter outside 0 to 50 mm or an angle outside 10 to 170 degrees, and a tool number without `crib_file` are refused with the row or the setting named, and a crib tool that is too thin for `min_tool_mm` is refused by the name of the setting. `config` prints the settings as they are, without reading the table.
- **The width of a V-bit or an engraver at the depth of the cut:** `2 * depth_mm * tan(angle / 2) + crib_vbit_flat_mm` (0.1 mm by default, from 0 to 5), no more than its diameter and no less than 0.01 mm, cut down to a ten-thousandth of a millimetre so that the tool is never said to be wider than it is (30 degrees at 0.06 mm with the default flat: 0.1321 mm). The window does not use the crib yet.
- **A sample crib and 22 tests:** `examples/crib.csv` (two end mills, a 30 degree V-bit and a drill) and `tests/crib.rs` check the table with damaged input, the widths against values worked out by hand, the settings and the command line.

## [0.0.9] - Minimum tool, estimated time of the job, resolution of the plot file and the picture mode

- **The resolution of the HP-GL plots is a setting:** `hpgl_units_per_mm` (40 by default, from 10 to 1000) sets the units of a plot file to the millimetre, for the isolation plot, the cut round the outline and the plot of the holes alike; 4000 units are 100 mm at 40 and 40 mm at 100. The check that refuses a coordinate beyond 32767 units follows it and says the resolution in its message (327 mm at 100). Nothing changes while it is left at 40.

- **The thinnest tool is a setting, and `info` can estimate the time:** `min_tool_mm` (0.02 by default, from 0.02 to 10) is the thinnest tool any tool setting may name (`fine_tool_mm`, `coarse_tool_mm` and `rubout_tool_mm` when they are on, `net_tool_mm`, `rubout_lines_tool_mm`); a tool below it is refused with the name of the setting, and the gap that counts as a conflict and the tolerance that must leave a tool follow it. `rapid_mm_min` (0 by default, which gives no estimate; otherwise 100 to 100000) is the speed of the rapid moves, and with it `info` prints an estimate of the time of the job (cutting at the feed, going down at the plunge feed, and the travel and the rise at the rapid speed; the spindle wait and the tool changes by hand are not counted). Nothing changes while the two are left as they are.

- **Drill and routing files in the 2.4 format:** `--excellon-format 2.4` (or `excellon_format = 2.4` in the settings file; `auto` is the default and changes nothing) reads and writes the coordinates of a drill file, and writes those of the routing Excellon file of `route` (the same head, six digits, signs for negative positions and the same range check, sharing the code of the drill files), as two digits before the point and four after, six digits in inches (`X012340` is 1.2340 in), with the zeros as the header says (`INCH,TZ` or `INCH,LZ`). The file is read by the reader of the suite, which is given the format as the default of a file that says nothing; a file that states its own format (a `FILE_FORMAT` comment or `INCH,TZ,00.0000`) keeps it and is no longer read as whole mils. The written file says `INCH,TZ` and `FILE_FORMAT=2:4`. A position beyond 99.9999 in, a format that is not `auto` or `2.4` and the plain style of `ncd_isocam_style` together with 2.4 are errors with stable words, and a line number in an error is the one of the file.

- **Binaries for every system:** `release-binaries.yml` builds the program with its window for Windows (64 and 32 bits), Linux and macOS (Apple silicon and Intel), packs each one with the licence, the readme, the icon and the examples, writes `SHA256SUMS` and a build manifest, attests their provenance, verifies the artifact as a stranger would, prepares a draft release only after the owner approves it (a dry run is the default) and opens an issue `build-failed` when anything does not finish.
- **A picture mode for the window:** `--shot FILE.png` (built with `--features gui`) opens the window at the size of `--size WxH` (320 to 8192, 1180x760 by default), with `--theme forge|dark|light`, `--lang CODE` and the layer of `--open FILE`, waits `--wait N` frames (0 to 3600, 6 by default), saves what it drew as a PNG file and closes by itself. An existing file is never replaced unless `--replace` is given, the window keeps no settings in this mode, the exit code is 0 when the file was written, 1 when it was not (also when the picture does not come back within 600 frames) and 2 for wrong arguments, and a build without the window says so. The arguments are read by plain code with its tests.

## [0.0.8] - The window covers drills, outline, mirror, panel, marks and mask, tested generated G-code and the Windows icon

- **The dependencies on the shared readers name the version that has what is used:** the G-code crate (and for ISOCAM the Excellon one) is required from 0.0.7, the version that brought the way of writing a number, the header of a program and the units given by the caller.
- **The drill file says what its coordinates are:** a comment under `M48` states that they are whole mils without a decimal point and that each is rounded to the nearest mil, at most 0.0127 mm off.
- **The G-code is read back in the tests:** the passes, the tool change, the spindle wait, the inch file and the file of the command line are read with the reader of the suite and walked the way the strict mode of the G-code debugger walks them; there is no warning, no rapid move into the material and no cut with the spindle off. The header of the command line is compared with the expected text.
- **The Windows executable carries the icon of the program:** the file shows it in the explorer and the taskbar, together with the name, the description and the version, embedded by `build.rs`; other systems are not affected.
- **A window:** built with `--features gui`, `eh3d-isocam` with no arguments (or with a single layer file, or `gui [LAYER]`) opens a window in the look of the other programs of the suite (amber on charcoal, the icon of the program). A layer is opened from the list of files of the window or dropped on it; the copper and the paths of every pass are drawn with zoom (wheel) and pan (drag); the tool, passes, stepover, depth, feeds, safe height, spindle speed and grid can be edited; a box allows writing although the tool does not fit; and the paths are exported as G-code, HP-GL or DXF by the name of the file. The command line works as before, and a build without the feature is only a command line.
- **The window speaks the eight languages:** English, Spanish, German, French, Italian, Japanese, Chinese and Portuguese of Portugal, chosen from the system and changeable in the window.
- **The window covers the drills, the outline, the mirror, the panel, the reference points and the mask:** a drill file (Excellon, with the units of the file or the ones the person gives), the outline of the board (Gerber, DXF or HP-GL) and a solder mask layer are opened from the list of files or dropped on the window and are drawn with the copper; the board can be turned over and repeated on a panel, a table of reference points (CSV) scales and corrects the work, and the holes, the cut round the board with its bridges and the openings of the mask are exported by the name of the file with the protections of the command line: an output that is also an input is refused, a plot beyond the range of the format is refused, and a cut with a path too short for a bridge is reported.
- **One set of steps for the command line and the window:** `board` holds reading a drill file or an outline with the check of the kind of file, laying the board out, the plots, the drill files, the cut round the board and the openings of the mask, and both use it, so the same work gives the same file.
- **The logic of the window needs no screen:** `window` (files, parameters, paths, exports, status), `viewport` (zoom and pan), `draw` (the shapes and the triangles of the regions), `browse` (the list of files) and `lang` (the words) are plain code with their own tests; `gui` only draws them.
- **Marks from a table:** `--fiducials-csv FILE` reads the pairs of marks, one row each (a header row and lines that start with `#` are left out).
- **The G-code starts with the standard header:** the generator and its version, the units, the file the work came from with its SHA-256, and a path with a coordinate that is not a number is refused.
- **An output that is also an input is refused:** the result is never written over the layer, the outline, the holes, the mask or the apertures of the run.
- **A plot beyond the range of the format is refused:** a coordinate over 32767 units (819 mm) fails with a message instead of wrapping round.
- **The units of a drill file can be given:** `--units mm|inch`; a file that does not say its units and whose holes are tiny is refused without it.
- **The outline of separate strokes is joined with an index:** fifty thousand segments take moments.
- **The application icon and the logos of the program:** `images/brand/` holds the icon (SVG, PNG sizes, `.ico` and `.icns`), the horizontal and vertical logos in a light and a dark version and the social preview image.
- **Shared checks updated:** the validator also compares the badge and the Version row of the README with the manifest, fails when one of its checks cannot run, and the CHANGELOG step of the workflow reads the base branch from the environment.
- **Limited reading and arc tolerance:** files are read with the size limit of the reader before they are loaded (`max_input_mb`, 64 MiB by default, refusal in eight languages) and `arc_tolerance_mm` sets how closely arcs are followed.
- **One shift for the plots of a board:** with the shift on, the isolation plot and the hole plot are moved by the same amount (the box of the board less `hpgl_margin_mm`), so they no longer end up a fraction of a millimetre apart.
- **Spindle wait:** `spindle_wait_s` writes a `G4` wait after each spindle start in the G-code.
- **The workflows are hardened:** every action is pinned by its commit with its version in a comment, and the checkouts keep no credentials.

## [0.0.7] - CI hardening and shared validator

- **Faster, bounded CI:** the Cargo build is cached, a run that a newer push supersedes is cancelled, every job has a time limit, and the Rust jobs live in their own workflow that is skipped when only documents or images change.
- **A fixed Rust toolchain:** `rust-toolchain.toml` names the compiler version (with rustfmt and clippy) that the CI installs, so a new stable release cannot turn the lints red without a change here.
- **Monthly dependency updates:** Dependabot opens one grouped pull request a month for the GitHub Actions.
- **A line for every change:** a pull request that changes code must add a line under `[Unreleased]` of this file (`tools/changelog_pr_check.py`; the label `no-changelog` skips it).
- **Shared checks updated:** the validator of the suite checks the text of the banner against the manifest and reads the files that git tracks.
- **Tool numbers above 255 are no longer merged:** a drill file with tools numbered above 255 gets them renumbered to free numbers so two tools never become one, and the reader reports a `tool-number-too-large` notice for each.
- **More tests:** the limits of the job, the G-code with tool changes and in inches, the HP-GL plots with pens, speeds and the style of the original program, the DXF drawings, the kind of a file and the reading of drill files.

## [0.0.6] - Library parts moved to the shared crates and reading with limits

- **The pure CAM comes from the shared `eh3d-cam` crate:** the copper on a grid, the passes, the checks, the order and the shortening of paths, the fiducials, the board transforms, the solder mask openings and old-style Gerber moved to the shared libraries and are re-exported with the same public paths, so the library and the command line do not change.
- **Units, distance transform and contour lines come from `eh3d-raster`:** the three modules moved to the shared library of the suite; `eh3d_isocam::units`, `edt` and `contour` still work as before.
- **The CI builds against the tag of each sibling:** the sibling repositories are read from `depends_on` of the manifest (the ones they need in turn included) and checked out at the tag the repository is built from, so a build does not move when a sibling changes; a separate job, `Siblings at main`, builds against the main branch of every sibling to show a break before the sibling is tagged and does not hold a merge. The manifest now names its three siblings in `depends_on`.

- **Files are read with a size limit and an encoding check:** `--max-bytes N` refuses a file over the limit (256 MiB by default), and text that is not UTF-8 is read as Latin-1 with a warning that carries the code `input-not-utf8`.
- **The notices of the Gerber reader are shown by their stable code** on the error output, and `--hide CODE[,CODE]` leaves out the notices of those codes (a misspelt code is an error).
- **No note when nothing changed:** the note about the lighter paths and the one about the bridges of the cut are printed only when they changed something.
- **Tests that run what the README and the scripts promise:** the sample of `run.sh`, `run.bat` and the README is the same command, and it is run on the files of `examples/`.

## [0.0.5] - A plot that keeps the origin of the board, the cut round the outline and a plain drill file

- **A plot that keeps the origin of the board** (`hpgl_shift_negative`, yes by default as before): with `no`, the coordinates of a plot (and of a plot of holes) stay as they are, negative ones included, so that a plot and a drill file made from the same design share one origin.
- **The cut round the outline in the plot of `isolate`** (`plot_outline = yes`, `--outline FILE`, `hpgl_outline_pen`, `hpgl_isolation_pen`): the cut of the tool of `route_tool_mm` round the outline comes first, on its own pen, followed by the isolation on its pen; 0 for a pen takes the usual one (the outline after the others).
- **A plain drill file** (`ncd_isocam_style`, `ncd_digits`; both off by default): the drill file is written as the Bungard programs do (`M48` and `%`, tools by number only, a repeated coordinate left out, CR LF, `M00` at the end), and the coordinates can be filled with zeros in front (five digits for whole mils).
- **A drill file with no header line is known:** a `%`, tools by number and the holes are taken for Excellon by `kind` and by the readers.
- **Tests for turning the holes over about the middle of the outline** with `--mirror vertical` (a board milled on its other side finds its holes where they were).

## [0.0.4] - Plots as the original program wrote them, tolerance for pads, filling by contours and DXF output

- **Plots as the original program wrote them** (`hpgl_isocam_style`, on by default; off keeps the compact form): every point of a path is its own `PA`, lines are ended with CR LF after about 75 columns, `IN`, `VS` and `SP` stand on lines of their own, and the plot ends with `PU;` and `PA0,0;SP;`.
- **Tolerance only for pads** (`conflict_tolerance_scope = pads`; `all` by default, as before): a gap narrower than the tool by up to the tolerance is accepted only when a pad is beside it, every other gap is judged against the whole tool, and the thin-copper warning looks at pads alone.
- **Filling by contours** (`rubout-area OUT [LAYER.gtl] --contour FILE`, or `--area`; `rubout_fill_margin_mm`): the closed paths of a file are filled even-odd (an inner path is a hole) with back-and-forth lines of `rubout_lines_tool_mm`; with a layer the lines are cut to the copper, the whole tool lying on copper plus the margin.
- **The kind of an input file** (`kind FILE...`): Gerber with a format statement, old-style Gerber, Excellon, HP-GL, DXF or unknown; a layer that is really a drill file, a plot or a drawing (or a drill file that is a Gerber layer) is refused with a plain message that names what it is and what to do.
- **DXF output:** `isolate` and `rubout-area` write a DXF drawing (polylines in millimetres, one layer for each pass) when the output name ends in `.dxf`.
- **Plot of the holes with pens** (`drills IN OUT.plt`, `hpgl_pen_map = tool:pen, ...`) and **pen speed** (`hpgl_pen_speed_cm_s`, 0 by default = the plot is as before and the machine uses its own speed): each drill tool is a pen, the tools the map leaves out take the lowest free pens, and a non-zero speed adds `VS` to any plot.
- **Bridges on the cut of the board** (`tab_count`, `tab_width_mm`, `tab_min_length_mm`; 0 bridges by default): `route` opens each closed path into runs with a gap at every bridge, so the board stays held in the sheet; the cut stops half a bridge and half a tool short of the middle of the bridge, a path too short for a bridge is left closed and said so, and a bridge of less than 0.1 mm or pieces of less than two tools are refused.
- **One net by itself** (`isolate --net X,Y`, `net_tool_mm`): only the copper joined to the point (up to half a millimetre from it) is isolated, with its own tool.
- **Clearing an area with parallel lines** (`rubout-area OUT --area X0,Y0,X1,Y1`, `rubout_lines_tool_mm`, `rubout_lines_direction`, and `rubout_overlap`): back-and-forth lines whose tool reaches the edge of the area.
- **Six alignment holes and a special pattern** (`alignment_holes` 2, 3 or 6; `alignment_pattern` normal or special; `alignment_special_a_mm` 40 and `alignment_special_b_mm` 60 by default): six is the pair and the four corners outside the board; special puts the pair about the middle of the board, and six adds four more level with them.
- **A warning for a tolerance that is high against thin copper** (`tolerance_warning_margin_mm`, 0.05 by default): with a conflict tolerance, `check` and `isolate` list the tracks and rectangular pads thinner than twice the tolerance plus the margin.
- **Better guess of the format of an old-style Gerber layer:** it uses the units the file states and how big the board is (a short coordinate in inch is 2.3, not 1.3), and a list of apertures may give both sides in one cell (`60x40`).
- **Each dependency on a sibling repository by path says the version it needs** (`version = ">=0.0.1", path = "../EH3D-..."`), so Cargo stops at once when the sibling next to this one is older than the program expects.
- **Rectangular pens in the viewer:** a track drawn with a rectangular or obround aperture is now the swept rectangle (the segment and the pen, a polygon), not a round-ended line as wide as the narrow side of the pen.
- **Problem zones in `check`:** inner corners sharper than `problem_corner_angle_deg` and tracks that run between two pads nearer than `problem_track_gap_factor` times the tool are listed as warnings; both criteria are settings.
- **Wide tools only round pads** (`around_pads_min_mm`, 0 = off, as before): with a value above 0 every tool except the narrowest cuts only the rings round pads whose smaller side is at least that wide, and the narrowest tool does the rest (tracks and small pads), leaving out what the wider ones have cut when `trim_fine` is on.
- **Tolerance for small conflicts** (`conflict_tolerance_mm`, 0 by default: as before): gaps narrower than the tool by at most that much are accepted by `check` and `isolate`.
- **The distance of the alignment holes** is documented as the setting `alignment_margin_mm` (5 mm by default; 10 mm is what some other programs use).
- **Copper that is not drawn stops `isolate`:** a layer with macro apertures, clear polarity or step and repeat, which the reader cannot draw, is refused with the reasons (the cutter would go over pads that are not there); `--force` writes anyway.

## [0.0.3] - Forced isolation, optimization, scale and fiducials, solder mask, units and a preview

- **Forced isolation** (off by default, `forced_isolation = yes`): a path is also laid along the middle of every gap that the finest tool does not fit in, as long as the gap is not narrower than `forced_min_gap_mm`; every place is reported with its coordinates and its gap, the narrower gaps are listed and left alone, and `isolate` still refuses to write for those unless `--force` is given. With the setting off, the places are only reported, as before. The tool is wider than such a gap, so it touches the copper on both sides there; that is only warned about, with the place.
- **Lighter paths** (`optimize_tolerance_mm` = 0.01 and `spike_max_mm` = 0.02 by default, 0 switches each off; `spike_angle_deg`): spikes where the path turns back on itself are taken out, repeated points are joined and points on a straight line within the tolerance become one move; arcs are not fitted, by decision: the paths stay straight moves.
- **Scale and correction of the board:** `scale_x` and `scale_y` scale the work about the centre of the board (the centre stays where it is, and a scale of 1 changes nothing), and pairs of reference points, given relative to that centre (`--fiducial "DESIGN_X,DESIGN_Y,MEASURED_X,MEASURED_Y"`, two or more times) give a similarity (two pairs) or a least-squares affine fit (three or more) applied to every path, hole and outline; a fit that turns the board over, collapses it, scales an axis more than `fiducial_max_scale_deviation` away from 1 or leaves a mark more than `fiducial_max_residual_mm` from where it should be is refused with the reason.
- **Solder mask:** `mask COPPER.gtl OUT.gts` writes the openings as a Gerber layer, from the mask layer of the design (`--mask-layer`) or from the flashed pads of the copper, each grown by `mask_margin_mm` (negative shrinks); tracks stay covered. Silkscreen is not produced.
- **Units:** a length in the settings file or on the command line may carry `mm`, `mil` or `in` (`--fine-tool-mm 8mil`), a bare number is in `input_units`, the G-code can be written in inches (`output_units = inch`, `G20`) and the lengths printed on the screen follow `report_units`.
- **Preview without a window:** `preview LAYER.gtl [OUT.svg|OUT.txt]` draws the copper and every pass (as wide as its tool) as an SVG drawing, or as text with a key (`preview_cols`).
- **Fixed:** a layer with a coordinate that is not a number is refused with the number of the shape instead of being drawn.
- **91 tests** run on a computer, with damaged input; none of this has run on a machine, and the correction has not been compared with real measurements.

## [0.0.2] - Excellon, several tools, direction and order of the cuts, alignment holes and design rules

- **The order of the paths is optimized by default** (`ordering = optimized`: nearest first and then shortened by turning stretches round, with the limit of `optimize_max_paths`); `ordering = nearest` and `ordering = original` still choose the others.

- **Holes and board outline:** drill files are read (Bungard files in mils with the reader of the Bungard formats, metric and decimal files with the reader of the suite) and written back in whole mils; a board outline is read from a Gerber outline layer, a DXF drawing or an HP-GL plot file, strokes drawn one by one are joined into closed paths, and the path of the tool round the board and inside its cutouts is written as HP-GL or as a routing Excellon file (`drills` and `route`).
- **Several tools and the leftover copper:** up to four tools, the widest cutting first; a stretch of a narrower tool that a wider one has already cut along is left out and the rest is kept as open runs; rings of a wider tool, each overlapping the one before, clear the copper that is left beyond the passes; the G-code stops for a tool change when the width changes and the plot file gives each tool its pen.
- **Direction, start and order of the cuts:** the paths are traced with the copper on the right of the tool; the direction can be climb, conventional, clockwise or counterclockwise, each closed path can start at its nearest point, its lowest point or where it was traced, the tool starts from a chosen point, and the paths are put in the order they were traced, nearest first, or shortened further by turning stretches of the order round; `info` shows how many paths go each way and the travel through the air.
- **Both sides, panels and alignment holes:** the layer, the holes and the outline are turned over, turned by quarter turns and repeated on a panel together; alignment holes are put where a turned-over board finds them again.
- **Design rules:** copper narrower than the rule, pieces of copper closer than the rule or than the tool is wide, and holes with too little copper round them, each with its place (`drc`).
- **One settings file:** every tuned value is a setting with a default, read from a `key = value` file (`--config`, `examples/isocam.cfg`, printed by `config`) or given as an option with the same name.
- **Fixed:** a region with fewer than three points no longer stops the drawing of a layer.
- **60 tests** run on a computer, with damaged input; the Rust version needed is now 1.88 (the Bungard formats).

## [0.0.1] - Isolation milling of copper from a Gerber layer: exact offsets, several passes and gap checks

- **The copper on a grid:** pads, tracks and regions drawn on cells of the chosen size, with a limit on the memory it may take.
- **The exact distance:** the Euclidean distance from every cell to the copper (checked against a brute force), and the paths of the passes traced where it equals the radius of the tool, one stepover farther for each further pass.
- **The gap check:** pieces of copper that are closer than the tool is wide are listed; `isolate` refuses to write unless `--force` is given.
- **The G-code:** lifts between paths, plunges to the depth chosen and cuts the nearest path next; an output file that ends in `.plt` gets an HP-GL plot file with one pen for each pass, for the routing program of the Bungard machines.
- **The command line** `eh3d-isocam` with `isolate` and `check`, and a sample layer.
- **17 tests** run on a computer, with damaged input.
