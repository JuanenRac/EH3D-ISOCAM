# Threat model - EH3D-ISOCAM

This note says what the program protects, who or what it does not trust, where an attacker or a mistake could enter, what stops it and what is left open. It is written from the code of the repository. Nothing here has been tried on a real milling machine: no board has been milled with these paths, and the checks run on text, on files made by hand and on bytes in memory.

## What is protected

* The person at the machine and the machine itself: a program that plunges too deep, runs the spindle too fast, or moves the tool off the table, or paths that are cut in the wrong place because a file was read only in part.
* The board: isolation paths, drill files and the cut round the board that come from a layer that was damaged, cut short or in other units than the program thought.
* The files of the person: a result is never written over a file it was made from, nor over a project, and a failed write leaves the old file whole.
* The memory and the time of the computer: a hostile file must not make the program allocate without end or run for hours.

## What is not trusted

* Every layer, drill file, outline, DXF drawing, HP-GL plot, CSV tool table and height map, whoever made it. They are data, size-limited and parsed with errors, never executed.
* The settings file (`isocam.cfg`): every key is checked against its range, and a file above 1 MiB is refused (`src/main.rs`, `MAX_SETTINGS_BYTES`).
* The answers of the EH3D server: a missing or odd answer is a failure.
* The G-code that the program is about to write or that it is asked to walk: it is read again by the interpreter of the suite before it is judged against the limits of the machine.

## Entry points

1. **Layer, drill and outline files.** Read with a size limit (`max_input_mb`, 64 MiB by default; the command line can change it) through the readers of EH3D-CORE-LIBS. Anything the readers lost or doubted (errors, a file that may be cut short or in other units, holes or slots left out) is collected, and the program refuses to write until the person has looked at it (`refuse_unchecked` in `src/main.rs`); `--force` writes anyway and says what was left out. Drill coordinates beyond 5000 mm and non-finite numbers are refused (`src/drill.rs`).
2. **HP-GL and DXF input and output.** A plot coordinate beyond 32767 units fails the plot instead of wrapping round on the plotter (`src/hpgl.rs`); a pen number above 8 is refused (`src/config.rs`); arcs are fitted only inside a tolerance of 0.5 mm at most and a radius of 10 000 mm at most (`src/arcs.rs`).
3. **The tool table (CSV).** At most 10 000 tools, a diameter above 0 and at most 50 mm, angles and flats inside fixed ranges (`src/crib.rs`).
4. **The height map.** At most 10 000 points on a side and 250 000 points in all, checked with a multiplication that cannot overflow (`src/heightmap.rs`).
5. **The amount of work a file can ask for.** Clearing is limited to 2000 rings (`src/clearing.rs`), the drawing of a polygon to 400 corners (`src/draw.rs`), the optimisation of the order of holes to 600 holes (`src/drill.rs`), reference points to 50 (`src/config.rs`); the settings `compose_max_items`, `compose_max_cuts` and `step_repeat_max_commands` are checked to be at most 10 000 000 (`src/config.rs`).
6. **The program about to be written.** When a machine profile or limits are set (`machine_profile`, `machine_margin_mm`, `machine_max_depth_mm`, `machine_max_rpm`), the program, the holes and the passes are walked against the table, the depth and the spindle speed. A program with an unreadable part, a command of the controller, text after the end, or a code that moves the origin cannot be judged and is refused (`check_program` in `src/machine.rs`, called from `src/board.rs` and `src/main.rs`). `--force` writes it anyway and the reason is kept as a note.
7. **The output file.** `write_program` (`src/gcode.rs`) writes a new file beside the target with `create_new`, syncs it and renames it over the target, so a cut or a full disk leaves the old file whole, and removes the new file when anything fails. The command line refuses an output that is also an input of the run, and refuses to write over a `.eh3d` project (`src/main.rs`); the window refuses the same (`output_allowed` in `src/window.rs`).
8. **The project (`.eh3d`).** A program made for a layer is kept in the project only when no other program saved it since it was read (`save_program_since` in `src/eh3dfile.rs`); programs made from an older job are dropped.
9. **The link to the EH3D server.** Off until `server_address` is set. It uses the client of EH3D-COMMON (ranges for the timeout, the retries and the size of an answer; a `POST` is never sent twice). The token is never printed (`status` shows it as `***`). A single artifact is at most 8 MiB.
10. **The window** (feature `gui`) shows the same results; it does not read anything the command line does not.

## Controls that stand

* Fail closed: what cannot be read whole or judged is a refusal, not a warning that lets a program go.
* Every limit above is a constant or a setting with a range; the options that could widen what is written (`--force`, `machine_profile`) default to the conservative value (`Profile::Off` means no limit, the checks of the reader still run).
* Damaged files with a fixed seed are read without a panic and the holes that come out are finite (`tests/fuzz.rs`); the exit codes are tested (`tests/exit_codes.rs`); the safety of a job in `tests/job_safety.rs` and the travel against the table in `tests/machine_travel.rs`.
* A collection of private sample files can be run against the readers; it counts samples and never prints their content or names (`tests/private_corpus.rs`).

## What is left open

* **The limits are off by default.** With `machine_profile = off` and no limits set, nothing is checked against a table, a depth or a speed; the person has to set them. A program that passes is not a safe one: the program knows nothing of the stock, the clamps or the tool.
* **No board has been milled** with these paths, so no tolerance, arc fitting or offset has been confirmed on a machine, and the files written have only been read back by the readers of the suite, not by other programs or controllers.
* **`--force`** writes a program that the checks refused. It is a choice of the person, and it is said on the screen.
* **A file that is a link or a device.** `write_program` writes directly to a path that exists and is not a regular file (it cannot be replaced), and the same-file check compares canonical names only when both paths exist.
* **The readers live in other repositories** (EH3D-CORE-LIBS, EH3D-COMMON, EH3D-GERBERVIEWER). This repository relies on their limits and codes; a flaw there is not changed from here.
* **Time.** The limits above bound the memory and the number of items, but there is no clock that stops a job that takes long on a large board.
* **Not reviewed independently:** the whole program has had no review by anybody outside the project. Not reviewed at all: the paths on a real machine, the Voronoi strategy (off by default), the window as drawn on a screen, and the server routes beyond the calls the program makes.

## Not a boundary

The program is a tool on the computer of the person who runs it. It does not defend against someone who already has that account, the settings file or the machine: those people can do what the person can. The protection is against a wrong or damaged file, a wrong number and a wrong click.
