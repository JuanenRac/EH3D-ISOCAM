# EH3D-ISOCAM: requirements

This register is the single source of the state of each capability: `STATUS.md` and the README files cite it and never state a state that it does not. A state is one of `planned`, `prototype`, `implemented` and `validated`. `validated` means that a person has run the capability on a real machine and the evidence of the manifest says `bench` or `field`; nothing here is validated, because no board has been milled with these paths and nothing of this program has run on a real machine.

The register has 65 requirements: 55 implemented, 7 prototype, 3 planned and 0 validated. By progress: 55 done, 7 partial, 0 pending and 3 blocked. High coverage is not proof of correctness, so each row says how it is checked: the test that names it, and what it shows.

## How to read the register

* **ID:** `ISOC-NNN`, never reused and never renumbered; a new capability takes the next number.
* **State:** `implemented` is code that is complete and tested on a computer, `prototype` is part of the capability, `planned` is not written.
* **Progress:** `done`, `partial`, `pending` (can be written without hardware) or `blocked` (waits for hardware or for another program of the suite).
* **Evidence:** `simulator` when the test runs against a simulated machine (the walk of the G-code over the table of the machine) or a server in memory, `host-test` when it checks a calculation, a reader or a screen-less piece, `none` when nothing is written yet.
* **Test:** the acceptance criterion: `file::name` is the test `name` of `tests/file.rs` (`src/file::name` is a test inside `src/file.rs`), which must exist. For a capability that is not written the cell says `planned:` and the name of the test that will show it; the day that test exists, the row must change.
* **Limits:** what is not done or not proven; a row that is `partial` or `blocked` always says it.

The check is `tests/reqs.rs`: it reads this table, finds each test and fails when a state, a test or a count does not agree.

## Isolation paths

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| ISOC-001 | The distance from every cell to the nearest copper is exact. | implemented | done | host-test | `isocam::the_distance_transform_is_exact` | - |
| ISOC-002 | The first pass is one tool radius from the copper and more passes go one stepover farther each. | implemented | done | host-test | `isocam::more_passes_go_one_stepover_farther_each` | - |
| ISOC-003 | The tool never gets closer to the copper than its radius, and the simplified path stays within the tolerance. | implemented | done | host-test | `isocam::the_tool_never_gets_closer_to_the_copper_than_its_radius` | Exact to half a cell, not to the curve itself. |
| ISOC-004 | Two pieces of copper closer than the tool are reported, and the G-code is not written until they are looked at. | implemented | done | host-test | `isocam::two_pieces_closer_than_the_tool_are_reported_and_distant_ones_are_not` | - |
| ISOC-005 | A path is laid along the middle of a gap the tool does not fit in, only when forced isolation is on. | implemented | done | host-test | `advanced::a_path_is_laid_along_the_middle_of_a_gap_the_tool_does_not_fit_in` | A forced path lets a tool wider than the gap touch the copper on both sides. |
| ISOC-006 | The widest tool cuts first and where it has cut the finer tool does not go again. | implemented | done | host-test | `multi::where_the_wide_tool_has_cut_the_fine_tool_does_not_go_again` | - |
| ISOC-007 | Rings of a wider tool clear the leftover copper and keep off the copper. | implemented | done | host-test | `multi::the_rings_of_leftover_copper_overlap_and_keep_off_the_copper` | Places narrower than the tool keep their copper. |
| ISOC-008 | Isolating one net cuts round that net alone. | implemented | done | host-test | `problems::isolate_with_a_net_cuts_round_that_net_alone_with_the_net_tool` | - |
| ISOC-009 | Garbage layers do not panic. | implemented | done | host-test | `isocam::garbage_layers_do_not_panic` | - |

## Files written

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| ISOC-010 | The G-code cuts each closed path at the depth, lifts between paths and stops for the tool only when its width changes. | implemented | done | host-test | `formats::the_program_stops_for_the_tool_only_when_the_width_changes` | - |
| ISOC-011 | The same passes give the same G-code every time, and a number never says minus zero. | implemented | done | host-test | `formats::the_same_passes_give_the_same_gcode_every_time` | - |
| ISOC-012 | The G-code of the passes has the standard header and no alert when it is read back. | implemented | done | host-test | `generated_gcode::the_command_line_starts_the_gcode_with_the_standard_header_and_the_program_has_no_alert` | Read back with the checker of the suite, not run on a machine. |
| ISOC-013 | The passes are written as HP-GL with one pen for each pass at forty units to the millimetre. | implemented | done | host-test | `isocam::the_passes_as_hpgl_use_one_pen_for_each_pass_and_forty_units_to_the_millimetre` | Read back by the reader of this suite, not by the routing program of the machines. |
| ISOC-014 | The passes are written as a DXF drawing with a layer for each pass. | implemented | done | host-test | `formats::the_dxf_has_a_layer_for_each_pass_a_flag_for_closed_paths_and_all_the_vertices` | - |
| ISOC-015 | Each cut is made again at each depth with steps of depth, and an open run is cut back the way it came. | implemented | done | host-test | `depth_and_levelling::an_open_run_is_cut_back_the_way_it_came_at_the_next_depth` | - |
| ISOC-016 | The Z of every cut follows the height map of AUTOLEVEL, in pieces of at most the set length. | implemented | done | host-test | `depth_and_levelling::the_cut_follows_the_surface_in_pieces_no_longer_than_asked` | Only maps from the program of the suite or hand-written ones. |
| ISOC-017 | Inches convert every length and the feeds, and mils are refused. | implemented | done | host-test | `formats::inches_convert_every_length_and_the_feeds_but_not_the_speed_and_mils_are_refused` | - |

## Holes, outline and layout

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| ISOC-018 | A drill file in mils is read with its tools, and a metric one with the reader of the suite. | implemented | done | host-test | `files::a_bungard_drill_file_in_mils_is_read_with_its_tools` | - |
| ISOC-019 | Drills written are read back the same, and damaged drill files are errors and never panic. | implemented | done | host-test | `files::drills_written_are_read_back_the_same` | Only read back by the readers of this suite. |
| ISOC-020 | The order of the holes is kept unless the settings ask for a short path, and the travel is told. | implemented | done | host-test | `files::the_drill_travel_is_told_and_the_start_of_the_tool_counts` | - |
| ISOC-021 | The tool goes round the board outside and inside the cutouts. | implemented | done | host-test | `files::the_tool_goes_round_the_board_outside_and_inside_the_cutouts` | - |
| ISOC-022 | Bridges open the cut into runs with gaps and can be kept off the corners. | implemented | done | host-test | `files::bridges_are_moved_off_the_corners_when_a_clearance_is_asked_for` | - |
| ISOC-023 | An outline is read from a Gerber layer, a DXF or an HP-GL plot, and strokes drawn one by one join into a closed outline. | implemented | done | host-test | `files::an_outline_is_read_from_gerber_and_from_a_plotter_file` | - |
| ISOC-024 | Turning a board over twice gives it back, and the alignment holes are where the board finds them turned over. | implemented | done | host-test | `layout::the_alignment_holes_are_where_the_board_finds_them_after_it_is_turned_over` | - |
| ISOC-025 | A panel repeats the board with a gap. | implemented | done | host-test | `layout::a_panel_repeats_the_board_with_a_gap` | - |
| ISOC-026 | The corners of the cut round the board can be rounded, and both settings are off by default. | implemented | done | host-test | `outline_shape::rounding_the_corners_shortens_the_cut_and_a_cutout_that_is_left_out_leaves_no_path` | - |
| ISOC-027 | The solder-mask openings are written as a Gerber layer that reads back. | implemented | done | host-test | `advanced::the_mask_is_written_as_a_gerber_layer_that_reads_back` | Follows the pads as drawn; tracks stay covered. |

## Checks and limits of the machine

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| ISOC-028 | Copper narrower than the rule and copper closer than the rule are reported where they are. | implemented | done | host-test | `layout::copper_closer_than_the_rule_is_reported_where_it_is` | Rules do not check against the board edge or the solder mask. |
| ISOC-029 | A sharper corner is reported as copper left in its tip, and a right angle is not. | implemented | done | host-test | `problems::a_narrow_notch_is_reported_and_a_right_angle_is_not` | - |
| ISOC-030 | A board larger than the table is refused with the line and nothing is written. | implemented | done | host-test | `job_safety::a_board_larger_than_the_table_is_refused_with_the_line_and_nothing_is_written` | - |
| ISOC-031 | A simulated machine halts at the first move out of the table. | prototype | partial | simulator | `machine_travel::a_board_that_does_not_fit_the_smaller_table_halts_the_machine_at_the_first_move_out` | A model made for the tests, not a real machine. |
| ISOC-032 | The dry run of a program has a time, a box and its findings, and the limits of the machine apply. | implemented | done | host-test | `job_safety::the_dry_run_applies_the_limits_of_the_machine` | The time is estimated from the speeds, not measured. |
| ISOC-033 | The offset of the work moves every output by the same amount and nothing else. | implemented | done | host-test | `offset::the_paths_of_the_copper_move_by_the_offset_and_by_nothing_else` | - |

## Crib, server and window

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| ISOC-034 | The tool of the crib sets the width an end mill or a V-bit cuts with at the depth, and a tool that is too thin is refused. | implemented | done | host-test | `crib::the_command_line_takes_the_tool_from_the_crib_and_tells_it` | Read from the CSV table, not from the JSON file of the crib. |
| ISOC-035 | The output is kept on the server with the values it was made with, and nothing is sent without an address. | prototype | partial | simulator | `cli_reading::the_output_of_isolate_is_kept_on_the_server_with_the_values_it_was_made_with` | Tried against a server in memory, not against a real server. |
| ISOC-036 | The window opens the sample, works out the paths and refuses a value the job cannot use. | prototype | partial | host-test | `src/window::opening_the_sample_draws_it_and_works_out_the_paths` | The logic is tested without a screen; no person has looked at the drawing. |
| ISOC-037 | The path of the tool is drawn with its depth from blue to amber. | prototype | partial | host-test | `src/toolpath::the_colours_go_from_blue_to_amber_with_the_depth_and_the_other_kinds_have_their_own` | The logic is tested without a screen; no person has looked at the drawing. |
| ISOC-038 | Every sentence of the window has a text in each of the eight languages. | implemented | done | host-test | `src/lang::every_sentence_has_a_text_in_each_of_the_eight_languages` | - |

## Curves, layers and what is still open

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| ISOC-039 | Arcs are fitted to the paths within a tolerance of the settings, and the program is compared with the one of straight pieces. | implemented | done | host-test | `curve_paths::the_path_follows_the_curve_within_the_tolerance` | G-code only, and not with a height map; the paths are exact to half a cell, and the arcs stay within the tolerance of those paths. |
| ISOC-040 | A Voronoi strategy traces the paths along the middle of the gap between two pieces of copper, only when `voronoi` is on (it is off by default), lists the places where the tool does not fit and lays nothing there, and lays nothing where the copper is farther than `voronoi_max_gap_mm`. | implemented | done | host-test | `voronoi::the_path_runs_along_the_middle_of_the_gap` | Tried on synthetic tracks only; the path is exact to about a cell and has not been compared with the paths round the copper on a milled board; one pass of open runs made with the finest tool, and it cannot be on together with forced isolation. |
| ISOC-041 | The silkscreen layer is engraved with a tool and a depth of its own, with a warning that it is cut and not printed. | implemented | done | host-test | `silkscreen::the_silkscreen_layer_is_written` | The line is as wide as the tool, and stamped pads are left out. |
| ISOC-042 | The checks `check`, `drc` and `preview` are in the window. | prototype | partial | host-test | `window_checks::the_window_runs_check_drc_and_preview` | The logic is tested without a screen; the window has buttons for the checks and the report but not for the preview, and no person has looked at it. |
| ISOC-043 | A board is milled with the paths and measured against the design. | planned | blocked | none | `planned:milled_board::a_milled_board_matches_the_design` | Needs a machine, a board and a person. |
| ISOC-044 | The files written are read by the Bungard routing program and by a machine. | planned | blocked | none | `planned:other_readers::the_files_are_read_by_the_programs_of_the_machine` | Needs those programs and a machine. |
| ISOC-045 | The window is looked at on a screen and matches the picture the program takes of itself. | planned | blocked | none | `planned:window_screen::the_window_matches_the_reference_picture` | Needs a person at a screen. |

## Reports before the job

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| ISOC-046 | The report of a job tells its passes, paths, tools, arcs, time and the findings of the dry run, in the eight languages. | implemented | done | host-test | `job_report::the_report_lists_the_passes_the_tools_and_what_is_not_checked` | The time is estimated from the speeds, not measured. |
| ISOC-047 | Every tool of the job is set against the tool crib by the width it cuts at the depth of the job, and a tool the crib lacks is a finding. | implemented | done | host-test | `job_report::every_tool_is_set_against_the_crib_by_the_width_it_cuts` | Read from the CSV table of the crib program, not from its JSON file. |
| ISOC-048 | A verification that is not passed ends the command with the exit code 1. | implemented | done | host-test | `job_report::the_command_tells_the_report_and_ends_with_1_when_there_is_something_to_look_at` | `check`, `drc`, `report` and `simulate` end with 1 for a finding and for a part that could not be checked (`exit_codes::a_verification_with_a_part_that_could_not_be_checked_is_not_a_pass`); `inconclusive_exit_zero` gives the exit code 0 back for the second. A rule that was not asked for (no `--drills`, no crib) is not counted as left out. |

## The project of the suite

| ID | Requirement | State | Progress | Evidence | Test | Limits |
|---|---|---|---|---|---|---|
| ISOC-049 | The copper layers are read from the job of a `.eh3d` project, chosen by path or file name, and a job without one is refused. | implemented | done | host-test | `project::the_copper_layers_are_chosen_by_path_or_name_and_name_their_programs` | Invented projects; no project of a real board. The drills and the outline of the job are not taken yet. |
| ISOC-050 | Each program is kept in the branch `isocam/` only, and a refused isolation leaves the project as it was. | implemented | done | host-test | `project::isolate_keeps_a_program_for_each_copper_layer_in_its_own_branch_only` | - |
| ISOC-051 | A job that changes makes the programs out of date, and one made again keeps the others only while the job is the same. | implemented | done | host-test | `project::a_job_that_changes_makes_the_programs_out_of_date_until_they_are_made_again` | - |
| ISOC-052 | The window opens the copper layers of a project and saves their programs. | prototype | partial | host-test | `project::the_window_opens_the_copper_of_a_project_and_saves_its_programs` | The logic is tested without a screen; no person has looked at the window. |
| ISOC-053 | Every output is written to a new file and renamed over the old one, so that a failure leaves the old file whole, and a read-only file is not replaced. | implemented | done | host-test | `files::a_program_replaces_the_old_one_whole_and_leaves_nothing_beside_it` | A power cut during the rename has not been tried. |
| ISOC-054 | The window asks before a write that would remove a signature of the project and writes nothing unless it is agreed. | implemented | done | host-test | `project::the_window_says_when_keeping_a_program_removed_the_signature_of_the_project` | - |
| ISOC-055 | The copper is the layer as its file composes it (step and repeat, clear polarity, block apertures, holes), and what cannot be composed stops the isolation. | implemented | done | host-test | `layout::a_clearance_in_a_pour_is_not_copper_and_the_tool_goes_round_it` | Tried on synthetic layers only; no board has been milled. |
| ISOC-056 | The outline of a Gerber file has every board of a step and repeat and every block aperture in place, or is refused. | implemented | done | host-test | `gerber_paths::every_board_of_a_step_and_repeat_is_in_the_outline` | Tried on synthetic files only; no board has been cut. |
| ISOC-057 | The openings of a mask made from the copper hold every shape of its flashes, and openings that would be missing are refused. | implemented | done | host-test | `gerber_paths::a_pad_drawn_by_a_macro_is_opened_whole` | Tried on synthetic files only. |
| ISOC-058 | `isolate` refuses a layer whose reader found errors or doubts (cut short, other units) or a drill file that leaves holes or slots out, unless `--force` is given. | implemented | done | host-test | `exit_codes::isolate_refuses_a_layer_that_may_be_cut_short_unless_forced` | Tried on synthetic files only. |
| ISOC-059 | The window refuses to write the paths of a layer whose reader found errors or doubts or of a drill file that leaves holes or slots out, unless the box to write anyway is ticked, and says it in the eight languages. | implemented | done | host-test | `window_checks::the_window_refuses_a_layer_that_may_be_cut_short_unless_the_box_is_ticked` | Tried without a screen on synthetic files; the window has not been looked at. |
| ISOC-060 | The drawing (DXF) of the paths has arcs where a run of a path lies on a circle, with the same tolerance as the G-code, and is the same drawing as before when the tolerance is 0. | implemented | done | host-test | `dxf_arcs::a_circle_is_written_as_arcs_that_lie_on_it` | Only the DXF drawing (the plot has its own requirement, `ISOC-061`). No program that reads DXF has been tried with it. |
| ISOC-061 | The plot (HP-GL) of the isolation has arcs (`AA`, centre and angle) where a run of a path lies on a circle, with the tolerance `hpgl_arc_fit_tolerance_mm`, and is the same plot as before when it is 0 (the default); the centre of an arc is checked against the range of the plot. | implemented | done | host-test | `hpgl_arcs::a_circle_is_written_with_arcs_whose_angles_add_up_to_it` | Off by default: no program that reads plots of a Bungard machine has been tried with `AA`, and the angle is written with three decimals. |
| ISOC-062 | The diameters that a drill file does not say are taken by tool number from a list read as the settings say; a tool that is not listed is an error and no diameter is supposed. | implemented | done | host-test | `drill_tools::no_diameter_is_ever_supposed` | Made-up files only; nothing has been drilled. The window chooses the list with a file picker and reads it with the default columns and units (`drill_tools::the_window_reads_the_refused_drill_file_again_with_the_chosen_list`; the window has not been looked at). |
| ISOC-063 | The copper against the board edge, the margin of the solder mask round a pad and the mask between two openings are checked by `drc` and `report` when their settings are above 0, are off by default, and are said as not checked when their file is missing. | implemented | done | host-test | `design_rules::copper_near_the_edge_is_found_and_copper_far_from_it_is_not` | Synthetic shapes only; no figure of a maker is set. |
| ISOC-064 | The crib is read from the JSON file of the crib program as from its CSV table. | implemented | done | host-test | `design_rules::the_crib_is_read_from_its_json_file_as_from_its_table` | Made-up files; the sheets of the file are not read. |
| ISOC-065 | The window has a button for the checks and another for the report and shows what they say. | prototype | partial | host-test | `design_rules::the_buttons_of_the_window_keep_what_the_checks_and_the_report_say` | The buttons are not tested without a screen and no person has looked at the window. |
