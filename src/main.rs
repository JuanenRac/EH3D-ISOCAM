// =============================================================================
// EH3D-ISOCAM - src/main.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// EH3D-ISOCAM - command line.
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D). GPL-3.0-or-later.
#![forbid(unsafe_code)]

use eh3d_gerberviewer::scene::{Scene, SceneOptions};
use eh3d_isocam::board::{
    centre_of, drills_job, finish_plot, gcode_program, isolation_plot, lay_board, mark_rows,
    openings_job, plot_options, plot_outside_table, route_job,
};
use eh3d_isocam::clearing::{fill_rings, Rings, Style as RuboutStyle};
use eh3d_isocam::config::Settings;
use eh3d_isocam::crib;
use eh3d_isocam::drc;
use eh3d_isocam::drill::{read_outline, Outline};
use eh3d_isocam::dxf;
use eh3d_isocam::eh3dfile;
use eh3d_isocam::fiducial::apply_to_passes;
use eh3d_isocam::filetype;
use eh3d_isocam::fill::{rubout_contours, Fill};
use eh3d_isocam::forced::{forced_passes, insert};
use eh3d_isocam::hpgl::{write_opts, PenBy};
use eh3d_isocam::isolate::{net_scene, plan_with_pads, rubout_lines, Pass};
use eh3d_isocam::lang::{fill, Lang, Msg};
use eh3d_isocam::layers::{layer_scene, outline_flashes, pads_scene};
use eh3d_isocam::machine::check_passes;
use eh3d_isocam::optimize::optimize_passes;
use eh3d_isocam::order::{arrange, directions, travel_mm, Cut, Strategy};
use eh3d_isocam::preview;
use eh3d_isocam::problems::{problem_zones, thin_for_tolerance_in};
use eh3d_isocam::rules;
use eh3d_isocam::server;
use eh3d_isocam::simulate;
use eh3d_isocam::tolerance::{close_pieces_scoped, ToleranceScope};
use eh3d_isocam::transform::Board;
use eh3d_isocam::units::{parse_length, Unit};
use eh3d_parser_gcode::emit::{header_with_units, sha256_hex, Header};
use eh3d_parser_gerber::{
    codes, parse_bytes_with, read_file_limited, InputError, InputLimits, ReadError, Severity,
};
use eh3d_project::manufacturing as suite;
use std::cell::RefCell;
use std::env;
use std::fs;
use std::process::ExitCode;

const HELP: &str = "eh3d-isocam: isolation milling of copper from a Gerber layer

  eh3d-isocam isolate LAYER.gtl OUT.nc|OUT.plt|OUT.dxf  the paths of the tools round the copper (G-code, HP-GL for a .plt, a DXF drawing for a .dxf)
  eh3d-isocam check LAYER.gtl                    the places where two pieces of copper are closer than the tool is wide
  eh3d-isocam info LAYER.gtl                     the passes: how many paths, which way round, and the travel through the air
  eh3d-isocam preview LAYER.gtl [OUT.svg|OUT.txt] the passes drawn over the copper: an SVG drawing, or text (on the screen when there is no file)
  eh3d-isocam drc LAYER.gtl [--drills F.ncd]     the design rules, with the place of every finding
  eh3d-isocam drills IN.ncd OUT.ncd|OUT.plt [--align]  read a drill file and write it back (turned over, repeated on a panel, with alignment holes), or as a plot with a pen for each drill (hpgl_pen_map)
  eh3d-isocam route OUTLINE OUT.plt|OUT.ncd      the path of the tool round the board (OUTLINE is a Gerber outline layer, a .dxf or a .plt)
  eh3d-isocam mask COPPER.gtl OUT.gts [--mask-layer F.gts]  the openings of the solder mask, from the mask layer or from the pads of the copper
  eh3d-isocam rubout-area OUT.nc|OUT.plt|OUT.dxf [LAYER.gtl] --area X0,Y0,X1,Y1|--contour FILE  parallel lines of a tool (or, with --rubout-style rings, closed rings) that clear an area or fill closed paths, cut to the copper of LAYER when it is given (lines only)
  eh3d-isocam silk LAYER.gto OUT.nc|OUT.dxf      the silkscreen layer engraved (silk_tool_mm, silk_depth_mm): strokes joined end to end, regions cut round the edge, with a warning that it is cut and not printed
  eh3d-isocam report LAYER.gtl                   what to look at before the job: its passes, tools set against the crib table (crib_file), arcs, time, the dry run and the checks; ends with 1 when there is something to look at
  eh3d-isocam kind FILE...                       say what kind of file each one is (Gerber, old-style Gerber, Excellon, HP-GL, DXF)
  eh3d-isocam simulate PROGRAM.nc                a dry run of a G-code program: its time, the box it moves in, the deepest cut and what is wrong with it (the machine limits of the settings apply)
  eh3d-isocam project info FILE.eh3d             the copper layers of the job of a project, the programs kept in it and whether they are out of date (then it ends with 1)
  eh3d-isocam project isolate FILE.eh3d [--layer NAME] [--plt] [options of isolate]   a program for each copper layer of the job (or the one named), kept in the branch isocam/ of the project
  eh3d-isocam config                             every setting with its default, as a configuration file
  eh3d-isocam server status [--config FILE]      the link to the EH3D server (the keys server_address, server_token, server_machine, server_timeout_s, server_retries, server_mdns and server_max_answer_mib of the configuration file) and what the server answers
  eh3d-isocam [gui] [LAYER.gtl]                  the window (a build with --features gui): with no arguments, or with a single layer, it opens; the commands above never open it
  eh3d-isocam gui [LAYER.gtl] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]   a picture of the window (a build with --features gui)

--to-server keeps the file that isolate, drills, route, mask or rubout-area writes (and the report of simulate) on the EH3D server as an artifact, with the command and the main values it was made with; it needs server_address and server_token and is refused before any work when they are missing.
One box places every output of a board (turning, turning over, panel, scale and the origin of the plots), for drills, route and isolate alike: the box of the outline (--outline FILE, or
the outline that route is given); with no outline, the union of the layers that are named (the layer, --drills, --mask-layer and --with-layer FILE, once for each), so name the same ones
in every command of a board.
Every option is a setting of the configuration file: --config FILE reads one, and --fine-tool-mm 0.15 is fine_tool_mm = 0.15 (the old --tool, --passes, --stepover, --res,
--depth, --feed, --plunge, --safe and --rpm still work). A length may carry its unit (--fine-tool-mm 8mil, --depth-mm 0.002in); a bare number is in --input-units (mm, mil or
inch). --output-units inch writes G20 and inches, --report-units changes what the screen shows. --units mm|inch gives the units of a drill file that does not say them, and --fiducials-csv FILE reads the pairs of marks of --fiducial from a table (design x, design y, measured x, measured y).
Also --outline FILE and --drills FILE name the outline and the holes that go
with the layer, --align adds the holes that hold the board when it is turned over, and --force writes although the tool does not fit between pieces of copper.
A file that is there already is written over only with --replace.
An old-style Gerber layer (no format statement) needs --apertures FILE, the list of its apertures (one D code and its size per line), and the format it is written in
(--gerber-format 2.3, --gerber-zeros leading|trailing, --gerber-units inch|mm, --aperture-units mil|mm|inch, --aperture-size-column 1).
isolate refuses to write when the tool does not fit between pieces of copper (run check to see where) unless --force is given; with --forced-isolation yes it lays a path along
every such gap that is not narrower than --forced-min-gap-mm and refuses only for the narrower ones. Files are read with a size limit (--max-bytes N, else max_input_mb, 64 MiB by default); text that
is not UTF-8 is read as Latin-1 with a warning, and the notices of the Gerber reader are shown with their code: --hide CODE[,CODE] leaves out the notices of those codes. --optimize-tolerance-mm and --spike-max-mm make the paths lighter;
--scale-x/--scale-y (about the centre of the board) and --fiducial \"DESIGN_X,DESIGN_Y,MEASURED_X,MEASURED_Y\" (two or more times) scale and correct the work for a stretched or turned board; --offset-x-mm and --offset-y-mm then move every output on the table.
isolate --net X,Y isolates only the net that holds the point (up to half a millimetre from its copper) with the tool of net_tool_mm. route puts bridges on the cut with tab_count,
tab_width_mm and tab_min_length_mm; tab_corner_clearance_mm moves a bridge off a corner. outline_corner_radius_mm (0 = sharp) rounds the corners of the cut and outline_min_cutout_mm leaves out the small cutouts of the outline; route refuses a cut that leaves the table of the machine settings unless --force is given. With a conflict tolerance, check and isolate warn about the tracks and pads that are thin for it (tolerance_warning_margin_mm). The alignment
holes are 2, 3 or 6, outside the board or in a special pattern (alignment_pattern, alignment_special_a_mm and alignment_special_b_mm).
check, drc, report and simulate end with 1 when they find something, and also when they find nothing but could not look at part of the files (copper that is not drawn, a file
that may be cut short, slots left out of the holes, a program with no move): that is inconclusive, not a pass; --inconclusive-exit-zero yes (inconclusive_exit_zero) ends
an inconclusive one with 0, and the output still says it.
conflict_tolerance_scope = pads keeps the tolerance for the gaps beside a pad. A layer that is really a drill file, a plot or a drawing (and the other way round) is refused by name; kind says
what a file is. hpgl_pen_map and hpgl_pen_speed_cm_s (0 = the machine's own) set the pens of a plot of holes and the speed of a plot. hpgl_isocam_style (on) writes a plot with a PA for each point and lines of about 75 columns, as the original program did. hpgl_arc_fit_tolerance_mm (0 = straight pieces) writes the runs of a plot of the isolation that lie on a circle as AA arcs. voronoi (no) lays one path along the middle of the gap between two pieces of copper instead of a path round each piece, along gaps no wider than voronoi_max_gap_mm.
hpgl_shift_negative = no keeps the coordinates of the board in a plot, negative ones included, so that a plot and a drill file share one origin. isolate with plot_outline = yes and
--outline FILE puts the cut round the outline (the tool of route_tool_mm) last in the plot, on hpgl_outline_pen (0 = the pen after the others), the isolation on hpgl_isolation_pen
(0 = as usual). ncd_isocam_style = yes writes a drill file as the Bungard programs do (M48 and %, tools by number, a repeated coordinate left out, CR LF, M00), and ncd_digits fills
the coordinates with zeros in front (5 for whole mils in five digits).
--drill-format mils|inch-2.4-tz|inch-2.4-lz|metric-3.3-tz|metric-3.3-lz (drill_format) is how a drill file that does not declare its number format is read; without it such a file is refused.
--drill-tools FILE (drill_tools) is a list of the drills, one line for each tool, that gives the diameters a drill file does not say; drill_tools_units (mm, mil or inch), drill_tools_skip_lines,
drill_tools_max_lines (0 = all), drill_tools_tool_column and drill_tools_diameter_column say how it is read. A tool that drills and is not in the list is an error: no diameter is supposed.
--excellon-format 2.4 (excellon_format = 2.4) reads and writes the coordinates of a drill file, and writes those of the routing file of route, as two digits before the point and four after, six digits in inches (X012340 is 1.2340 in),
with the zeros as the header says (INCH,TZ or INCH,LZ); a file that states its own format (a FILE_FORMAT comment or INCH,TZ,00.0000) keeps it. The default, auto, is what the file says and whole mils
for inches that say nothing. The plain style of ncd_isocam_style is whole mils only.
--crib FILE (crib_file) reads the CSV table that eh3d-tools exports (the tool crib) and --crib-fine N, --crib-coarse N and --crib-route N (crib_fine, crib_coarse, crib_route) take the tools with
those numbers from it: the width an end mill, a V-bit or an engraver cuts with at depth_mm becomes fine_tool_mm or coarse_tool_mm (a V-bit cuts 2 * depth * tan(angle / 2) + crib_vbit_flat_mm wide,
at most its diameter) and the diameter of an end mill becomes route_tool_mm; each replacement is told on the standard error. 0 (the default) leaves the setting as it is.";

#[derive(Clone)]
struct Cli {
    positional: Vec<String>,
    settings: Settings,
    force: bool,
    align: bool,
    outline: Option<String>,
    drills: Option<String>,
    mask_layer: Option<String>,
    /// The other layers of the same board (`--with-layer FILE`, once for each): they count in the box of a board with no outline.
    with_layers: Vec<String>,
    apertures: Option<String>,
    /// A file whose closed paths are filled with lines (`--contour FILE`).
    contour: Option<String>,
    /// A point of the net to isolate by itself (`--net X,Y`).
    net: Option<(f64, f64)>,
    /// The area to clear with lines (`--area X0,Y0,X1,Y1`).
    area: Option<(f64, f64, f64, f64)>,
    /// The largest file that is read, in bytes (`--max-bytes N`).
    max_bytes: usize,
    /// The codes of the notices of the Gerber reader that are not shown (`--hide CODE,CODE`).
    hide: Vec<String>,
    /// The units of a drill file that does not say them, or says them wrong (`--units mm|inch`).
    units: Option<eh3d_parser_excellon::Units>,
    /// Keeps the file that is written on the EH3D server as an artifact (`--to-server`).
    to_server: bool,
    /// Writes over a file that is there already (`--replace`).
    replace: bool,
    /// The command that is run, told to the server with the artifact.
    command: String,
    /// The files read while the command line was understood (the settings file and the table of marks).
    read_files: Vec<String>,
    /// What the readers lost or doubted of the files: a verification that finds nothing is not a pass while there is any.
    unchecked: RefCell<Vec<String>>,
}

/// Numbers separated by commas, each one a length that may carry its unit.
fn lengths(v: &str, unit: Unit, n: usize, what: &str) -> Result<Vec<f64>, String> {
    let parts: Vec<&str> = v.split(',').collect();
    if parts.len() != n {
        return Err(format!(
            "{what} needs {n} numbers separated by commas, like 1,2"
        ));
    }
    parts
        .iter()
        .map(|p| parse_length(p, unit).map_err(|e| format!("{what}: {e}")))
        .collect()
}

/// Marks what `parse_cli` could not read from a file: that is a failure of the work, not a wrong use.
const FROM_A_FILE: char = '\u{1}';
/// Marks what was refused on the command line itself (an option, a value or a setting that does not make sense): `main` ends it with 2.
const WRONG_LINE: char = '\u{2}';

fn from_a_file(message: String) -> String {
    format!("{FROM_A_FILE}{message}")
}

fn parse_cli(args: Vec<String>) -> Result<Cli, String> {
    let mut cli = Cli {
        positional: Vec::new(),
        settings: Settings::default(),
        force: false,
        align: false,
        outline: None,
        drills: None,
        mask_layer: None,
        with_layers: Vec::new(),
        apertures: None,
        contour: None,
        net: None,
        area: None,
        max_bytes: InputLimits::default().max_bytes,
        hide: Vec::new(),
        units: None,
        to_server: false,
        replace: false,
        command: String::new(),
        read_files: Vec::new(),
        unchecked: RefCell::new(Vec::new()),
    };
    let mut explicit_limit = false;
    // the configuration file first, so that the options on the command line win over it
    if let Some(i) = args.iter().position(|a| a == "--config") {
        let file = args
            .get(i + 1)
            .ok_or_else(|| "--config needs a file".to_string())?;
        let text = read_settings_file(file).map_err(from_a_file)?;
        cli.settings = Settings::parse(&text).map_err(|e| format!("{file}: {e}"))?;
        cli.max_bytes = (cli.settings.max_input_mb * 1_048_576.0) as usize;
        cli.read_files.push(file.clone());
    }
    // the unit of the bare numbers counts wherever it is on the line
    if let Some(i) = args.iter().position(|a| a == "--input-units") {
        let v = args
            .get(i + 1)
            .ok_or_else(|| "--input-units needs a value".to_string())?;
        cli.settings.set("input_units", v)?;
    }
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--force" => cli.force = true,
            "--to-server" => cli.to_server = true,
            "--replace" => cli.replace = true,
            "--align" => cli.align = true,
            "--config" | "--input-units" => {
                it.next();
            }
            "--with-layer" => {
                let v = it.next().ok_or_else(|| format!("{a} needs a file"))?;
                cli.with_layers.push(v);
            }
            "--outline" | "--drills" | "--mask-layer" | "--apertures" | "--contour" => {
                let v = it.next().ok_or_else(|| format!("{a} needs a file"))?;
                match a.as_str() {
                    "--outline" => cli.outline = Some(v),
                    "--drills" => cli.drills = Some(v),
                    "--apertures" => cli.apertures = Some(v),
                    "--contour" => cli.contour = Some(v),
                    _ => cli.mask_layer = Some(v),
                }
            }
            "--max-bytes" => {
                let v = it.next().ok_or_else(|| format!("{a} needs a value"))?;
                explicit_limit = true;
                cli.max_bytes = v
                    .trim()
                    .parse::<usize>()
                    .map_err(|_| format!("--max-bytes '{v}' is not a whole number"))?;
            }
            "--units" => {
                let v = it.next().ok_or_else(|| format!("{a} needs mm or inch"))?;
                cli.units = Some(match v.trim().to_ascii_lowercase().as_str() {
                    "mm" | "metric" => eh3d_parser_excellon::Units::Millimetres,
                    "inch" | "in" | "inches" => eh3d_parser_excellon::Units::Inches,
                    _ => return Err(format!("--units '{v}' is not mm or inch")),
                });
            }
            "--fiducials-csv" => {
                // the pairs of marks, one row each: design x, design y, measured x, measured y (a header row and lines that start with # are left out)
                let file = it.next().ok_or_else(|| format!("{a} needs a file"))?;
                let text = read(&cli, &file).map_err(from_a_file)?;
                for line in mark_rows(&text) {
                    cli.settings
                        .set("fiducial", line)
                        .map_err(|e| from_a_file(format!("{file}: {e}")))?;
                }
                cli.read_files.push(file);
            }
            "--hide" => {
                let v = it.next().ok_or_else(|| format!("{a} needs a value"))?;
                for c in v.split(',').map(str::trim).filter(|c| !c.is_empty()) {
                    if !codes::ALL.contains(&c) {
                        return Err(format!("--hide: '{c}' is not a code of the reader"));
                    }
                    cli.hide.push(c.to_string());
                }
            }
            "--net" | "--area" => {
                let v = it.next().ok_or_else(|| format!("{a} needs a value"))?;
                let unit = cli.settings.input_units;
                if a == "--net" {
                    let n = lengths(&v, unit, 2, "--net")?;
                    cli.net = Some((n[0], n[1]));
                } else {
                    let n = lengths(&v, unit, 4, "--area")?;
                    cli.area = Some((n[0], n[1], n[2], n[3]));
                }
            }
            o if o.starts_with("--") => {
                let v = it.next().ok_or_else(|| format!("{o} needs a value"))?;
                cli.settings.set(o, &v)?;
            }
            _ => cli.positional.push(a),
        }
    }
    cli.settings.validate()?;
    // without --max-bytes the limit is the setting, the same one the window and the server use
    if !explicit_limit {
        cli.max_bytes = eh3d_isocam::board::input_limit(&cli.settings);
    }
    Ok(cli)
}

/// The language of the person from the variables of the system (`en`, `es`, `de`, `fr`, `it`, `ja`, `zh`, `pt`); English when it is none of them.
fn language() -> &'static str {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(v) = env::var(var) {
            if v.is_empty() {
                continue;
            }
            let code = v.chars().take(2).collect::<String>().to_ascii_lowercase();
            return ["es", "de", "fr", "it", "ja", "zh", "pt"]
                .into_iter()
                .find(|l| *l == code)
                .unwrap_or("en");
        }
    }
    "en"
}

/// The message of a file that is over the size limit, in the language of the person.
fn too_large(size: usize, limit: usize) -> String {
    let human = |n: usize| {
        if n >= 1_048_576 {
            format!("{} MiB", n / 1_048_576)
        } else {
            format!("{n} bytes")
        }
    };
    let (s, l) = (human(size), human(limit));
    match language() {
        "es" => format!("el archivo supera el límite ({s} frente a {l}); suba max_input_mb en el archivo de configuración (o --max-bytes) si es correcto"),
        "de" => format!("die Datei überschreitet die Grenze ({s} gegenüber {l}); max_input_mb in der Konfigurationsdatei (oder --max-bytes) erhöhen, wenn das richtig ist"),
        "fr" => format!("le fichier dépasse la limite ({s} contre {l}) ; augmentez max_input_mb dans le fichier de configuration (ou --max-bytes) si c'est voulu"),
        "it" => format!("il file supera il limite ({s} contro {l}); aumentare max_input_mb nel file di configurazione (o --max-bytes) se è corretto"),
        "ja" => format!("ファイルが上限を超えています（{s}、上限 {l}）。正しい場合は設定ファイルの max_input_mb（または --max-bytes）を増やしてください"),
        "zh" => format!("文件超过上限（{s}，上限 {l}）；如无误，请在配置文件中调高 max_input_mb（或使用 --max-bytes）"),
        "pt" => format!("o ficheiro excede o limite ({s} contra {l}); aumente max_input_mb no ficheiro de configuração (ou --max-bytes) se estiver correto"),
        _ => format!("the file is above the limit ({s} against {l}); raise max_input_mb in the configuration file (or --max-bytes) if that is right"),
    }
}

/// How a layer is turned into shapes: with the arc tolerance of the settings.
fn scene_options(cli: &Cli) -> SceneOptions {
    SceneOptions {
        arc_tolerance_mm: cli.settings.arc_tolerance_mm,
    }
}

/// The shapes of a Gerber layer, composed as the settings say.
fn scene_of(cli: &Cli, file: &eh3d_parser_gerber::GerberFile) -> eh3d_gerberviewer::scene::Scene {
    layer_scene(file, &scene_options(cli), &cli.settings.compose())
}

/// The outline of a board from a file, saying what of it is not part of the cut.
fn outline_of(cli: &Cli, path: &str) -> Result<Outline, String> {
    let text = read(cli, path)?;
    let outline = read_outline(path, &text).map_err(|e| format!("{path}: {e}"))?;
    let lower = path.to_ascii_lowercase();
    let plotted = [".dxf", ".plt", ".hpgl", ".hp", ".hgl"]
        .iter()
        .any(|x| lower.ends_with(x));
    let flashes = if plotted { 0 } else { outline_flashes(&text) };
    if flashes > 0 {
        let said = fill(
            Msg::NoteOutlineFlashes.tr(Lang::from_env()),
            &[flashes.to_string().as_str()],
        );
        eprintln!("note: {path}: {said}");
    }
    // an outline that was not read whole is a cut in the wrong place: whatever is made from it is refused as with a layer
    if let Some(why) = eh3d_isocam::board::outline_unread(path, &text) {
        eprintln!("warning: {path}: {why}");
        cli.unchecked.borrow_mut().push(format!("{path}: {why}"));
    }
    Ok(outline)
}

/// The most a settings file may hold; a file of settings is a few lines, so a larger one is not one.
const MAX_SETTINGS_BYTES: u64 = 1 << 20;

/// The text of a settings file, read with a limit like every other file of the program.
fn read_settings_file(file: &str) -> Result<String, String> {
    use std::io::Read;
    let mut text = String::new();
    fs::File::open(file)
        .and_then(|f| f.take(MAX_SETTINGS_BYTES + 1).read_to_string(&mut text))
        .map_err(|e| format!("{file}: {e}"))?;
    if text.len() as u64 > MAX_SETTINGS_BYTES {
        return Err(format!(
            "{file}: a settings file above {MAX_SETTINGS_BYTES} bytes is refused"
        ));
    }
    Ok(text)
}

/// The text of a file, read the way the readers of the suite read bytes: a file over the size limit is refused, UTF-8 (with or without a byte order mark) is taken as it is, and
/// anything else is read as Latin-1 with a warning that carries the stable code of the reader.
fn read(cli: &Cli, path: &str) -> Result<String, String> {
    let limits = InputLimits {
        max_bytes: cli.max_bytes,
    };
    let bytes = read_file_limited(std::path::Path::new(path), &limits).map_err(|e| match e {
        ReadError::TooLarge(InputError::TooLarge { size, limit }) => {
            format!("{path}: {}", too_large(size, limit))
        }
        other => format!("{path}: {other}"),
    })?;
    match String::from_utf8(bytes) {
        Ok(text) => Ok(text
            .strip_prefix('\u{feff}')
            .map(str::to_string)
            .unwrap_or(text)),
        Err(e) => {
            if !cli.hide.iter().any(|c| c == codes::INPUT_NOT_UTF8) {
                eprintln!(
                    "warning: {path}: the text is not UTF-8 and was read as Latin-1 [{}]",
                    codes::INPUT_NOT_UTF8
                );
            }
            Ok(e.into_bytes().iter().map(|&b| char::from(b)).collect())
        }
    }
}

/// A Gerber layer read from a file: extended Gerber as it is, an old-style layer with the format and the list of apertures of the settings.
fn read_layer(cli: &Cli, path: &str) -> Result<eh3d_parser_gerber::GerberFile, String> {
    let text = read(cli, path)?;
    filetype::expect_gerber(path, filetype::detect(&text))?;
    let list = match &cli.apertures {
        Some(f) => Some(read(cli, f)?),
        None => None,
    };
    let text = cli
        .settings
        .gerber_text(&text, list.as_deref())
        .map_err(|e| format!("{path}: {e}"))?;
    let limits = InputLimits {
        max_bytes: cli.max_bytes,
    };
    let file = parse_bytes_with(text.as_bytes(), &limits).map_err(|e| format!("{path}: {e}"))?;
    // what the reader says, by its stable code: a notice can be hidden with --hide
    for d in &file.diagnostics {
        if d.severity != Severity::Info && !cli.hide.iter().any(|c| c.as_str() == d.code) {
            let kind = if d.severity == Severity::Error {
                "error"
            } else {
                "warning"
            };
            eprintln!(
                "{kind}: {path}: line {}: {} [{}]",
                d.line, d.message, d.code
            );
        }
    }
    if let Some(why) = eh3d_isocam::report::unread_layer(&file.diagnostics) {
        cli.unchecked.borrow_mut().push(format!("{path}: {why}"));
    }
    Ok(file)
}

fn arg<'a>(cli: &'a Cli, i: usize, what: &str) -> Result<&'a str, String> {
    cli.positional
        .get(i)
        .map(String::as_str)
        .ok_or_else(|| what.to_string())
}

/// A length for the screen, in the unit chosen by `report_units`.
fn len(cli: &Cli, mm: f64) -> String {
    let u = cli.settings.report_units;
    match u {
        Unit::Mm => format!("{mm:.3} mm"),
        Unit::Mil => format!("{:.1} mil", u.from_mm(mm)),
        Unit::Inch => format!("{:.4} in", u.from_mm(mm)),
    }
}

/// The layer, with the holes and the outline that go with it, laid out as the settings say. Returns the box of the whole panel as well.
fn load_board(
    cli: &Cli,
    layer: Option<&str>,
) -> Result<(Board, eh3d_gerberviewer::scene::Bounds), String> {
    let mut board = Board::default();
    if let Some(l) = layer {
        board.scene = scene_of(cli, &read_layer(cli, l)?);
        for n in &board.scene.notes {
            eprintln!("note: {n}");
        }
    }
    if let Some(d) = &cli.drills {
        let text = read(cli, d)?;
        filetype::expect_drills(d, filetype::detect(&text))?;
        let drills = eh3d_isocam::drill_tools::read_drills(
            &text,
            cli.units,
            &cli.settings,
            Lang::from_env(),
        )
        .map_err(|e| format!("{d}: {e}"))?;
        for n in &drills.notes {
            eprintln!("note: {d}: {n}");
            if eh3d_isocam::report::leaves_out(n) {
                cli.unchecked.borrow_mut().push(format!("{d}: {n}"));
            }
        }
        board.holes = drills.holes;
    }
    if let Some(o) = &cli.outline {
        let outline = outline_of(cli, o)?;
        if !outline.open.is_empty() {
            eprintln!(
                "note: {o}: {} runs of the outline do not close and are left out",
                outline.open.len()
            );
            cli.unchecked.borrow_mut().push(format!(
                "{o}: {}",
                eh3d_isocam::board::loose_ends(&outline.open)
            ));
        }
        board.outline = outline.closed;
    }
    // the other layers that are named count in the box of a board with no outline
    let mut others = Vec::new();
    for l in cli.mask_layer.iter().chain(&cli.with_layers) {
        others.push(scene_of(cli, &read_layer(cli, l)?).bounds());
    }
    lay_board(board, &others, &cli.settings)
}

/// Everything of the files that a verification could not look at: what the readers lost or doubted and the copper that is not drawn as its file says.
fn not_checked(cli: &Cli, board: &Board) -> Vec<String> {
    let mut parts = cli.unchecked.borrow().clone();
    parts.extend(board.scene.notes.iter().cloned());
    parts
}

/// Refuses to write when a reader lost or doubted a part of a file the output is made from (errors, a file that may be cut short or in other units, holes or slots left out);
/// with `--force` it is only said.
fn refuse_unchecked(cli: &Cli) -> Result<(), String> {
    let parts = cli.unchecked.borrow();
    if parts.is_empty() {
        return Ok(());
    }
    if !cli.force {
        return Err(fill(
            Msg::UncheckedRefused.tr(Lang::from_env()),
            &[parts.join("; ").as_str()],
        ));
    }
    for part in parts.iter() {
        eprintln!("warning: {part}");
    }
    Ok(())
}

/// The end of a verification that found nothing. With nothing left out it is a pass; otherwise it says that it is inconclusive and ends as a verification that is not passed,
/// unless `inconclusive_exit_zero` asks for the exit code 0.
fn inconclusive(cli: &Cli, parts: &[String]) -> Result<(), String> {
    if parts.is_empty() || cli.settings.inconclusive_exit_zero {
        Ok(())
    } else {
        Err(format!(
            "verification not passed: inconclusive, {} parts of the files could not be checked",
            parts.len()
        ))
    }
}

/// Writes what could not be looked at.
fn say_not_checked(parts: &[String]) {
    for p in parts {
        println!("  not checked: {p}");
    }
}

/// The standard header of a G-code file: the generator and its version, the units, the file the work came from with its SHA-256 and the tools.
fn gcode_header(cli: &Cli, source: Option<&str>) -> String {
    let named = source.and_then(|p| fs::read(p).ok().map(|bytes| (p, sha256_hex(&bytes))));
    let units = if cli.settings.output_units == Unit::Inch {
        "inch (G20)"
    } else {
        "mm (G21)"
    };
    header_with_units(
        &Header {
            generator: "eh3d-isocam",
            version: env!("CARGO_PKG_VERSION"),
            source: named.as_ref().map(|(p, hash)| {
                (
                    std::path::Path::new(p)
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("input"),
                    hash.clone(),
                )
            }),
            tools: "one tool per pass, see the comment of each pass",
        },
        units,
    )
}

/// The extensions of a program of paths: G-code, a DXF drawing or a plot.
const PROGRAM_OUTPUTS: [&str; 11] = [
    "nc", "ngc", "gcode", "gc", "tap", "cnc", "dxf", "plt", "hpgl", "hp", "hgl",
];
/// The extensions of a drill or routing file and of a plot of one.
const DRILL_OUTPUTS: [&str; 10] = [
    "ncd", "drl", "drd", "xln", "exc", "txt", "plt", "hpgl", "hp", "hgl",
];

/// Writes an output file. The output may not be a file the run reads (the layer, the outline, the holes, the mask, the apertures, the settings, the table of marks, the height map or
/// the table of tools): that would destroy the input. Nor may it be a `.eh3d` project, which holds the work of other programs. `out_index` is the place of the output among the
/// positional arguments, so that it is not compared with itself.
fn write_text(cli: &Cli, out_index: usize, out: &str, text: String) -> Result<(), String> {
    let same = |other: &str| match (fs::canonicalize(other), fs::canonicalize(out)) {
        (Ok(a), Ok(b)) => a == b,
        _ => other == out,
    };
    let extras = [
        &cli.outline,
        &cli.drills,
        &cli.mask_layer,
        &cli.apertures,
        &cli.contour,
    ];
    let named = [
        &cli.settings.heightmap_file,
        &cli.settings.crib_file,
        &cli.settings.drill_tools,
    ];
    if std::path::Path::new(out)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("eh3d"))
    {
        return Err(format!(
            "{out}: nothing is written over a project (.eh3d); `project isolate` keeps a program inside it"
        ));
    }
    let reads = cli
        .positional
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != out_index)
        .map(|(_, p)| p)
        .chain(extras.into_iter().flatten())
        .chain(cli.with_layers.iter())
        .chain(cli.read_files.iter())
        .chain(named.into_iter().filter(|p| !p.is_empty()))
        .any(|p| same(p));
    if reads {
        return Err(format!(
            "{out}: the output file is also an input of this run; write the result to a new file"
        ));
    }
    let kinds: &[&str] = match cli.command.as_str() {
        "isolate" | "silk" | "rubout-area" => &PROGRAM_OUTPUTS,
        "drills" | "route" => &DRILL_OUTPUTS,
        _ => &[],
    };
    let extension = eh3d_isocam::board::extension(std::path::Path::new(out));
    if !kinds.is_empty() && !kinds.contains(&extension.as_str()) {
        return Err(fill(
            Msg::OutputKind.tr(Lang::from_env()),
            &[out, kinds.join(", ").as_str()],
        ));
    }
    // a file that is there is written over only when the person says so
    if !cli.replace && std::path::Path::new(out).is_file() {
        return Err(fill(Msg::OutputExists.tr(Lang::from_env()), &[out]));
    }
    eh3d_isocam::gcode::write_program(std::path::Path::new(out), text.as_bytes())
        .map_err(|e| format!("{out}: {e}"))?;
    if cli.to_server {
        keep(cli, out, text.as_bytes(), server::media_type(out))?;
    }
    Ok(())
}

/// Keeps a file on the EH3D server as an artifact, with the command that made it and the main values it was made with, and says so on the standard output.
fn keep(cli: &Cli, name: &str, data: &[u8], format: &str) -> Result<(), String> {
    let s = &cli.settings;
    let (fine, coarse, depth, feed) = (
        s.fine_tool_mm.to_string(),
        s.coarse_tool_mm.to_string(),
        s.depth_mm.to_string(),
        s.feed_mm_min.to_string(),
    );
    let params = [
        ("command", cli.command.as_str()),
        ("fine_tool_mm", fine.as_str()),
        ("coarse_tool_mm", coarse.as_str()),
        ("depth_mm", depth.as_str()),
        ("feed_mm_min", feed.as_str()),
    ];
    let line = server::keep(s.server.clone(), name, format, data, &params)
        .map_err(|e| format!("{name}: not kept on the server: {e}"))?;
    println!("{line}");
    Ok(())
}

/// The places where the finest tool does not fit, with the conflict tolerance applied as the settings say (to every gap, or only beside pads).
fn close_scoped(
    s: &Settings,
    scene: &eh3d_gerberviewer::scene::Scene,
    pl: &eh3d_isocam::isolate::Plan,
) -> Result<Vec<eh3d_isocam::isolate::Closeness>, String> {
    close_pieces_scoped(
        scene,
        pl.finest_mm(),
        s.conflict_tolerance_mm,
        s.conflict_tolerance_scope,
        pl.res_mm,
    )
}

fn is_dxf(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".dxf")
}

/// Says that a plot has been moved off the coordinates of a drill file of the same design, which is never moved.
fn note_plot_shift(cli: &Cli, s: &Settings, whole: &eh3d_gerberviewer::scene::Bounds) {
    if let Some((x, y)) = eh3d_isocam::board::plot_shift(s, whole) {
        eprintln!(
            "note: the plot is moved by {} in X and {} in Y so that no coordinate is negative, and a drill file is not; to share one origin, move the job further from zero with offset_x_mm and offset_y_mm, or set hpgl_shift_negative = no",
            len(cli, x),
            len(cli, y)
        );
    }
}

fn is_plot(path: &str) -> bool {
    let lower = path.to_ascii_lowercase();
    [".plt", ".hpgl", ".hp", ".hgl"]
        .iter()
        .any(|end| lower.ends_with(end))
}

/// A DXF drawing of paths has no program to walk: its paths are checked against the table before it is written; with `--force` it is only said.
fn dxf_within_table(cli: &Cli, passes: &[Pass]) -> Result<(), String> {
    if let Err(why) = check_passes(passes, &cli.settings.machine_limits()) {
        if !cli.force {
            return Err(format!("{why}; --force writes it anyway"));
        }
        eprintln!("warning: {why}");
    }
    Ok(())
}

/// The warning about copper that is thin for the tolerance, when there is a tolerance (the first few, then how many more).
fn warn_thin(
    cli: &Cli,
    scene: &eh3d_gerberviewer::scene::Scene,
    out: &mut dyn FnMut(String),
) -> Result<(), String> {
    let s = &cli.settings;
    let thin = thin_for_tolerance_in(
        scene,
        s.conflict_tolerance_mm,
        s.tolerance_warning_margin_mm,
        s.conflict_tolerance_scope == ToleranceScope::Pads,
    )?;
    for c in thin.iter().take(5) {
        out(format!(
            "the tolerance is high against a track or pad {} wide near ({:.3}, {:.3}): below {} (twice the tolerance plus {}) it may be eaten away",
            len(cli, c.size_mm),
            c.x,
            c.y,
            len(cli, 2.0 * s.conflict_tolerance_mm + s.tolerance_warning_margin_mm),
            len(cli, s.tolerance_warning_margin_mm)
        ));
    }
    if thin.len() > 5 {
        out(format!(
            "{} more tracks or pads are as thin",
            thin.len() - 5
        ));
    }
    Ok(())
}

fn describe(passes: &[Pass], cli: &Cli) {
    let order = cli.settings.order();
    for (k, p) in passes.iter().enumerate() {
        let cuts = p.cuts();
        let (arranged, _) = arrange(&cuts, &order, order.start);
        let (cw, ccw, open) = directions(&arranged);
        println!(
            "{} {} (tool {}, {} from the copper): {} closed paths ({} clockwise, {} counterclockwise), {} open runs",
            if p.rubout { "ring" } else { "pass" },
            k + 1,
            len(cli, p.diameter_mm),
            len(cli, p.offset_mm),
            cw + ccw,
            cw,
            ccw,
            open
        );
    }
}

/// The passes of a layer: the paths of the tools, the forced paths when they are switched on, the lighter paths. With `moved` the scale and the correction from the reference
/// points are applied as well. Returns the passes and the number of gaps where the tool does not fit and nothing was laid.
fn build_passes(
    cli: &Cli,
    board: &Board,
    centre: (f64, f64),
    moved: bool,
) -> Result<(Vec<Pass>, usize, usize), String> {
    let s = &cli.settings;
    let pl = s.plan()?;
    warn_thin(cli, &board.scene, &mut |m| eprintln!("warning: {m}"))?;
    let close = close_scoped(s, &board.scene, &pl)?;
    let mut unfixed = close.len();
    let mut joined = 0;
    let mut passes = if s.voronoi {
        let v = eh3d_isocam::voronoi::passes(&board.scene, &pl, s.voronoi_max_gap_mm)?;
        for n in &v.narrow {
            eprintln!(
                "warning: {}",
                eh3d_isocam::voronoi::narrow_note(n, pl.finest_mm())
            );
        }
        unfixed = v.narrow.len();
        joined = v.joined;
        if joined > 0 {
            eprintln!(
                "warning: {joined} pieces of copper stay joined by the copper that the Voronoi paths leave"
            );
        }
        v.passes
    } else {
        plan_with_pads(&board.scene, &pl, s.around_pads())?
    };
    if let Some(f) = s.forced() {
        let r = forced_passes(&board.scene, &pl, &f)?;
        for site in &r.forced {
            eprintln!(
                "warning: forced isolation near ({:.3}, {:.3}): the gap is {} and the tool is {}; {} of path laid along the middle of it",
                site.x,
                site.y,
                len(cli, site.gap_mm),
                len(cli, pl.finest_mm()),
                len(cli, site.length_mm)
            );
        }
        for site in &r.too_narrow {
            eprintln!(
                "warning: near ({:.3}, {:.3}) the gap is {}, narrower than forced_min_gap_mm ({}): nothing is laid there",
                site.x,
                site.y,
                len(cli, site.gap_mm),
                len(cli, f.min_gap_mm)
            );
        }
        unfixed = r.too_narrow.len();
        insert(&mut passes, r.passes);
    } else {
        for c in &close {
            eprintln!(
                "warning: {} pieces of copper are closer than {} near ({:.3}, {:.3})",
                c.pieces,
                len(cli, pl.finest_mm()),
                c.x,
                c.y
            );
        }
    }
    let o = s.optimize();
    if !o.is_off() {
        let st = optimize_passes(&mut passes, &o)?;
        // nothing to say when the paths came out as they went in
        if st.points_after != st.points_before || st.spikes > 0 || st.dropped_paths > 0 {
            eprintln!(
                "note: the paths have {} points instead of {} ({} spikes taken out, {} paths dropped)",
                st.points_after, st.points_before, st.spikes, st.dropped_paths
            );
        }
    }
    if moved {
        let (t, fit) = s.transform(centre)?;
        if let Some(f) = &fit {
            eprintln!(
                "note: the reference points give a scale of {:.5} x {:.5} and a turn of {:.4} degrees; the farthest mark is {} from where the fit puts it",
                f.scale_x,
                f.scale_y,
                f.rotation_deg,
                len(cli, f.residuals_mm.iter().copied().fold(0.0, f64::max))
            );
        }
        if !t.is_identity() {
            apply_to_passes(&mut passes, &t)?;
        }
    }
    Ok((passes, unfixed, joined))
}

/// The pads of the copper layer and the solder mask layer as their files have them, read only when a rule of the mask is asked for and a mask layer is named.
fn mask_files(cli: &Cli, layer: &str) -> Result<(Option<Scene>, Option<Scene>), String> {
    let s = &cli.settings;
    if s.rule_mask_margin_mm <= 0.0 && s.rule_mask_web_mm <= 0.0 {
        return Ok((None, None));
    }
    let Some(mask) = &cli.mask_layer else {
        return Ok((None, None));
    };
    let pads = pads_scene(&read_layer(cli, layer)?, &scene_options(cli), &s.compose()).scene;
    let mask = scene_of(cli, &read_layer(cli, mask)?);
    Ok((Some(pads), Some(mask)))
}

/// The tools of the crib that the settings name, put into the settings (see `crib::apply`); the table is only read when a tool is chosen.
fn apply_crib(cli: &mut Cli) -> Result<(), String> {
    let s = &cli.settings;
    if s.crib_fine == 0 && s.crib_coarse == 0 && s.crib_route == 0 {
        return Ok(());
    }
    let file = s.crib_file.clone();
    let text = read(cli, &file)?;
    let tools = crib::parse(&text).map_err(|e| format!("{file}: {e}"))?;
    for note in crib::apply(&mut cli.settings, &tools).map_err(|e| format!("{file}: {e}"))? {
        eprintln!("note: {note}");
    }
    cli.settings.validate()
}

/// `project info FILE` and `project isolate FILE [--layer NAME] [--plt] [options of isolate]`: the copper layers of the job of a `.eh3d` project and the programs kept in the branch
/// `isocam/`. Each layer is isolated by `isolate` itself, with the same options and the same refusals.
fn project(mut args: Vec<String>) -> Result<(), String> {
    const USAGE: &str = "project needs info or isolate and a project (usage: project info FILE.eh3d, project isolate FILE.eh3d [--layer NAME] [--plt] [options of isolate])";
    if args.len() < 2 {
        return Err(USAGE.into());
    }
    let what = args.remove(0);
    let file = std::path::PathBuf::from(args.remove(0));
    match what.as_str() {
        "info" => {
            if let Some(extra) = args.first() {
                return Err(format!("{extra}: unknown option (see help)"));
            }
            let (lines, state) = suite::describe(&eh3dfile::KIT, &file)?;
            for line in lines {
                println!("{line}");
            }
            if state.out_of_date {
                return Err(
                    "verification not passed: the programs of isocam are OUT OF DATE: manufacturing changed since they were made"
                        .into(),
                );
            }
            Ok(())
        }
        "isolate" => {
            let named = match args.iter().position(|a| a == "--layer") {
                Some(i) if i + 1 < args.len() => args.drain(i..=i + 1).nth(1),
                Some(_) => return Err("--layer needs a name".into()),
                None => None,
            };
            let plt = args.iter().any(|a| a == "--plt");
            args.retain(|a| a != "--plt");
            // the mark is taken before the layers are read: what another program saves after it is not written over
            let seen = eh3dfile::mark_of(&file)?;
            let layers = eh3dfile::copper_layers(&file)?;
            let chosen = match &named {
                Some(name) => vec![eh3dfile::choose(&layers, name)?.clone()],
                None => layers.clone(),
            };
            // every program is made before one is kept, so a refusal leaves the project as it was
            let mut made = Vec::new();
            for layer in chosen {
                // the other copper layers of the job count in the box, so that every program of it shares one
                let others: Vec<_> = layers.iter().filter(|l| l.rel != layer.rel).collect();
                let name = eh3dfile::result_name(&layers, &layer, if plt { "plt" } else { "nc" });
                let dir = eh3dfile::scratch_dir()?;
                let input = dir.join(layer.file_name());
                let output = dir.join(&name);
                let bytes = fs::write(&input, &layer.bytes)
                    .map_err(|e| format!("{}: {e}", input.display()))
                    .and_then(|()| {
                        let mut line = vec![
                            "isolate".to_string(),
                            input.to_string_lossy().into_owned(),
                            output.to_string_lossy().into_owned(),
                        ];
                        line.extend(args.iter().cloned());
                        for (i, other) in others.iter().enumerate() {
                            let folder = dir.join(format!("with{i}"));
                            let path = folder.join(other.file_name());
                            fs::create_dir_all(&folder)
                                .and_then(|()| fs::write(&path, &other.bytes))
                                .map_err(|e| format!("{}: {e}", path.display()))?;
                            line.push("--with-layer".to_string());
                            line.push(path.to_string_lossy().into_owned());
                        }
                        run(line)
                    })
                    .and_then(|()| {
                        fs::read(&output).map_err(|e| format!("{}: {e}", output.display()))
                    });
                let _ = fs::remove_dir_all(&dir);
                made.push((layer, name, bytes?));
            }
            for (layer, name, bytes) in made {
                for notice in eh3dfile::save_program_since(&file, &seen, &layer, &name, bytes)? {
                    eprintln!("note: {notice}");
                }
                println!(
                    "{name} kept in the branch {} of {}",
                    eh3dfile::KIT.branch,
                    file.display()
                );
            }
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

fn run(mut args: Vec<String>) -> Result<(), String> {
    if args.is_empty() || args[0] == "help" || args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let cmd = args.remove(0);
    if cmd == "gui" {
        // the window takes one layer at most: anything more, or an option of no window, is a wrong use
        if let Some(extra) = args
            .iter()
            .find(|a| a.starts_with('-'))
            .or_else(|| args.get(1))
        {
            return Err(format!("{extra}: unexpected argument (see help)"));
        }
        // a build with the window never gets here (main opens it): this one is only a command line
        return Err("this build has no window: build it with --features gui".into());
    }
    if cmd == "project" {
        return project(args);
    }
    let mut cli = parse_cli(args).map_err(|e| match e.strip_prefix(FROM_A_FILE) {
        Some(read) => read.to_string(),
        None => format!("{WRONG_LINE}{e}"),
    })?;
    cli.command = cmd.clone();
    // the words a command takes: one more is a wrong use, never left out in silence (`kind` takes any number of files)
    let words = match cmd.as_str() {
        "config" => 0,
        "server" | "check" | "info" | "simulate" | "report" | "drc" => 1,
        "isolate" | "preview" | "rubout-area" | "silk" | "mask" | "drills" | "route" => 2,
        _ => usize::MAX,
    };
    if let Some(extra) = cli.positional.get(words) {
        return Err(format!(
            "{WRONG_LINE}{extra}: unexpected argument (see help)"
        ));
    }
    // a file that is to be kept on the server needs the server to be there before any work is done
    if cli.to_server {
        server::require(&cli.settings.server)?;
    }
    if cmd != "config" {
        apply_crib(&mut cli)?;
    }
    // one net by itself: the tool of the net is the only tool, whatever the plan said
    if cli.net.is_some() && matches!(cmd.as_str(), "isolate" | "info" | "preview") {
        let s = &mut cli.settings;
        s.fine_tool_mm = s.net_tool_mm;
        s.fine_passes = 1;
        s.coarse_tool_mm = 0.0;
        s.rubout_tool_mm = 0.0;
        s.around_pads_min_mm = 0.0;
        s.res_mm = s.res_mm.min(s.net_tool_mm / 2.0);
        s.conflict_tolerance_mm = s.conflict_tolerance_mm.min(s.net_tool_mm / 2.0);
        s.validate()?;
    }
    let s = &cli.settings;
    match cmd.as_str() {
        "kind" => {
            if cli.positional.is_empty() {
                return Err("kind needs a file".into());
            }
            for f in &cli.positional {
                println!("{f}: {}", filetype::detect(&read(&cli, f)?).name());
            }
            Ok(())
        }
        "config" => {
            print!("{}", s.to_text());
            Ok(())
        }
        "server" => {
            match cli.positional.first().map(String::as_str) {
                Some("status") | None => {}
                Some(other) => return Err(format!("server {other}: unknown (use: server status)")),
            }
            print!("{}", server::status_report(s.server.clone())?);
            Ok(())
        }
        "check" | "isolate" | "info" | "preview" => {
            let layer = arg(&cli, 0, &format!("{cmd} needs a Gerber layer"))?;
            let (mut board, whole) = load_board(&cli, Some(layer))?;
            if let (Some(at), true) = (cli.net, cmd != "check") {
                board.scene = net_scene(&board.scene, at, s.res_mm)?;
                eprintln!(
                    "note: the net at ({}, {}) has {} shapes; it is isolated with a tool of {}",
                    at.0,
                    at.1,
                    board.scene.shapes.len(),
                    len(&cli, s.net_tool_mm)
                );
            }
            let pl = s.plan()?;
            pl.validate()?;
            if cmd == "check" {
                let close = close_scoped(s, &board.scene, &pl)?;
                for z in problem_zones(&board.scene, &s.problem_rules(), pl.res_mm)? {
                    println!("warning: {}", z.describe());
                }
                warn_thin(&cli, &board.scene, &mut |m| println!("warning: {m}"))?;
                for c in &close {
                    println!(
                        "{} pieces of copper are closer than {} near ({:.3}, {:.3})",
                        c.pieces,
                        len(&cli, pl.finest_mm()),
                        c.x,
                        c.y
                    );
                }
                let parts = not_checked(&cli, &board);
                if close.is_empty() && parts.is_empty() {
                    println!("the tool fits between every piece of copper");
                } else if !parts.is_empty() {
                    println!(
                        "{}",
                        eh3d_isocam::report::inconclusive_text(Lang::from_env())
                    );
                    say_not_checked(&parts);
                }
                return if close.is_empty() {
                    inconclusive(&cli, &parts)
                } else {
                    Err(format!(
                        "verification not passed: {} places where the tool does not fit",
                        close.len()
                    ))
                };
            }
            let (passes, unfixed, joined) =
                build_passes(&cli, &board, centre_of(&whole), cmd == "isolate")?;
            if cmd == "isolate" && joined > 0 && !cli.force {
                return Err(fill(
                    Msg::VoronoiJoined.tr(Lang::from_env()),
                    &[joined.to_string().as_str()],
                ));
            }
            // copper that is not drawn as the file says (a macro primitive, a limit of the composition passed) is not isolated: the cutter would go over it
            if cmd == "isolate" && !board.scene.notes.is_empty() && !cli.force {
                return Err(format!(
                    "the layer has copper that is not drawn, so the paths would be wrong ({}); --force writes anyway",
                    board.scene.notes.join("; ")
                ));
            }
            // a layer whose reader found errors or doubts, or holes that were left out, may be cut short or in other units: the paths cannot be trusted
            if cmd == "isolate" && !cli.unchecked.borrow().is_empty() && !cli.force {
                return Err(fill(
                    Msg::UncheckedRefused.tr(Lang::from_env()),
                    &[cli.unchecked.borrow().join("; ").as_str()],
                ));
            }
            if cmd == "isolate" && unfixed > 0 && !cli.force {
                return Err(format!("the tool does not fit between pieces of copper in {unfixed} places (run check to see them, or --force{})", if s.forced_isolation { "" } else { "; forced_isolation = yes lays a path along the wider ones" }));
            }
            if cmd == "preview" {
                let out = cli.positional.get(1);
                let svg = out.is_some_and(|o| o.to_ascii_lowercase().ends_with(".svg"));
                let text = if svg {
                    preview::svg(&board.scene, &passes)?
                } else {
                    preview::text(&board.scene, &passes, s.preview_cols)?
                };
                match out {
                    Some(o) => {
                        write_text(&cli, 1, o, text)?;
                        println!("the preview of {} passes written to {o}", passes.len());
                    }
                    None => print!("{text}"),
                }
                return Ok(());
            }
            if cmd == "info" {
                describe(&passes, &cli);
                let all: Vec<Cut> = passes.iter().flat_map(Pass::cuts).collect();
                let order = s.order();
                let original = eh3d_isocam::order::Order {
                    strategy: Strategy::Original,
                    ..order
                };
                let (as_traced, _) = arrange(&all, &original, order.start);
                let (chosen, _) = arrange(&all, &order, order.start);
                println!(
                    "travel through the air: {} in the order they were traced, {} with ordering = {}",
                    len(&cli, travel_mm(&as_traced, order.start)),
                    len(&cli, travel_mm(&chosen, order.start)),
                    order.strategy.name()
                );
                // the time, when the settings give the speed of the rapid moves
                if s.rapid_mm_min > 0.0 {
                    let cut: f64 = all.iter().map(|c| c.length_mm()).sum();
                    let t = eh3d_isocam::gcode::estimate_time(
                        &s.job(),
                        s.rapid_mm_min,
                        cut,
                        travel_mm(&chosen, order.start),
                        all.len(),
                    )?;
                    println!(
                        "estimated time: {} ({} cutting, {} going down, {} moving); the spindle wait and the tool changes by hand are not counted",
                        eh3d_isocam::gcode::duration_text(t.total_s()),
                        eh3d_isocam::gcode::duration_text(t.cutting_s),
                        eh3d_isocam::gcode::duration_text(t.plunging_s),
                        eh3d_isocam::gcode::duration_text(t.rapid_s)
                    );
                }
                return Ok(());
            }
            let out = arg(&cli, 1, "isolate needs an output file")?;
            let text = if is_plot(out) {
                if let Some(why) = plot_outside_table(&passes, s, &whole, &board.outline)? {
                    if cli.force {
                        eprintln!("warning: {why}");
                    } else {
                        return Err(format!("{why}; --force writes it anyway"));
                    }
                }
                let plot = isolation_plot(&passes, s, &whole, &board.outline)?;
                note_plot_shift(&cli, s, &whole);
                plot
            } else if is_dxf(out) {
                dxf_within_table(&cli, &passes)?;
                dxf::write_with_arcs(&passes, s.arc_fit_tolerance_mm)?
            } else {
                let (g, notes) = gcode_program(&passes, s, cli.force)?;
                for n in notes {
                    eprintln!("warning: {n}");
                }
                if let Some(a) = eh3d_isocam::board::arc_comparison(&passes, s)? {
                    eprintln!(
                        "note: {}; the cut is {} long with arcs and {} as straight pieces",
                        a.note(eh3d_isocam::lang::Lang::from_env(), s.arc_fit_tolerance_mm),
                        len(&cli, a.fitted_cut_mm),
                        len(&cli, a.polygon_cut_mm)
                    );
                }
                format!(
                    "{}{g}",
                    gcode_header(&cli, cli.positional.first().map(String::as_str))
                )
            };
            // the time of a program of G-code, when the settings give the speed of the rapid moves
            let time = if s.rapid_mm_min > 0.0 && !is_plot(out) && !is_dxf(out) {
                simulate::run(&text, s.rapid_mm_min).time_line()
            } else {
                None
            };
            write_text(&cli, 1, out, text)?;
            let total: f64 = passes
                .iter()
                .flat_map(Pass::cuts)
                .map(|c| c.length_mm())
                .sum();
            println!(
                "{} passes, {} paths, {} of cut written to {out}",
                passes.len(),
                passes.iter().map(|ps| ps.cuts().len()).sum::<usize>(),
                len(&cli, total)
            );
            if let Some(t) = time {
                println!("{t}");
            }
            Ok(())
        }
        "simulate" => {
            let file = arg(&cli, 0, "simulate needs a G-code program")?;
            let text = read(&cli, file)?;
            let report = simulate::run_checked(&text, s.rapid_mm_min, &s.machine_limits());
            let report_text = report.text(language(), &|mm| len(&cli, mm));
            print!("{report_text}");
            if cli.to_server {
                keep(
                    &cli,
                    &format!("{file}.report.txt"),
                    report_text.as_bytes(),
                    "text/plain",
                )?;
            }
            if !report.warnings.is_empty() {
                return Err(format!(
                    "verification not passed: {} findings",
                    report.warnings.len()
                ));
            }
            // a program with no move at all gave the dry run nothing to walk
            let parts: Vec<String> = (report.moves == 0)
                .then(|| format!("{file}: the program has no move"))
                .into_iter()
                .collect();
            if !parts.is_empty() {
                println!(
                    "{}",
                    eh3d_isocam::report::inconclusive_text(Lang::from_env())
                );
                say_not_checked(&parts);
            }
            inconclusive(&cli, &parts)
        }
        "rubout-area" => {
            let out = arg(&cli, 0, "rubout-area needs an output file")?;
            // the lines are written where the area says: a job that is moved would be cleared somewhere else
            let moved = !s.transform((0.0, 0.0))?.0.is_identity()
                || s.mirror.is_some()
                || s.rotate_quarters != 0
                || s.panel_cols > 1
                || s.panel_rows > 1;
            if moved && !cli.force {
                return Err(Msg::RuboutNotMoved.tr(Lang::from_env()).to_string());
            }
            let layer = cli.positional.get(1).map(String::as_str);
            let pass = if s.rubout_style == RuboutStyle::Rings {
                if layer.is_some() {
                    return Err("rubout_style = rings fills the contours as they are: it does not cut them to a layer (use rubout_style = lines for that)".into());
                }
                let contours = match (&cli.contour, cli.area) {
                    (Some(f), _) => outline_of(&cli, f)?.closed,
                    (None, Some((x0, y0, x1, y1))) => {
                        vec![vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]]
                    }
                    (None, None) => {
                        return Err(
                            "rubout-area needs --area X0,Y0,X1,Y1 (the corners of the area) or --contour FILE"
                                .into(),
                        )
                    }
                };
                // rings round a contour that was not read whole would clear the wrong place
                refuse_unchecked(&cli)?;
                fill_rings(
                    &contours,
                    &Rings {
                        tool_mm: s.rubout_lines_tool_mm,
                        overlap: s.rubout_overlap,
                        order: s.rubout_ring_order,
                        res_mm: s.res_mm.min(s.rubout_lines_tool_mm / 2.0),
                    },
                )?
            } else if cli.contour.is_some() || layer.is_some() {
                // contours (a file, or the box of --area), cut to the copper of the layer when one is given
                let contours =
                    match (&cli.contour, cli.area) {
                        (Some(f), _) => outline_of(&cli, f)?.closed,
                        (None, Some((x0, y0, x1, y1))) => {
                            vec![vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]]
                        }
                        (None, None) => return Err(
                            "rubout-area with a layer needs --contour FILE or --area X0,Y0,X1,Y1"
                                .into(),
                        ),
                    };
                let copper = match layer {
                    Some(l) => Some(scene_of(&cli, &read_layer(&cli, l)?)),
                    None => None,
                };
                // lines cut to a layer that was not read whole would go over copper that is missing from it
                refuse_unchecked(&cli)?;
                // lines cut to copper that is not drawn as the file says would go over what is there
                if let Some(scene) = copper.as_ref().filter(|c| !c.notes.is_empty()) {
                    if !cli.force {
                        return Err(format!(
                            "the layer has copper that is not drawn, so the lines would be wrong ({}); --force writes anyway",
                            scene.notes.join("; ")
                        ));
                    }
                    for n in &scene.notes {
                        eprintln!("note: {n}");
                    }
                }
                rubout_contours(
                    &contours,
                    copper.as_ref(),
                    &Fill {
                        tool_mm: s.rubout_lines_tool_mm,
                        overlap: s.rubout_overlap,
                        direction: s.rubout_lines_direction,
                        margin_mm: s.rubout_fill_margin_mm,
                        res_mm: s.res_mm.min(s.rubout_lines_tool_mm / 2.0),
                    },
                )?
            } else {
                let area = cli.area.ok_or(
                    "rubout-area needs --area X0,Y0,X1,Y1 (the corners of the area) or --contour FILE",
                )?;
                rubout_lines(
                    area,
                    s.rubout_lines_tool_mm,
                    s.rubout_overlap,
                    s.rubout_lines_direction,
                )?
            };
            // the table of the machine is checked pass by pass first, so that the refusal names the path
            let limits = s.machine_limits();
            if let Err(why) = check_passes(std::slice::from_ref(&pass), &limits) {
                if cli.force {
                    eprintln!("warning: {why}");
                } else {
                    return Err(format!("{why}; --force writes it anyway"));
                }
            }
            // rings keep the order that was asked for
            let ring_settings;
            let s = if s.rubout_style == RuboutStyle::Rings {
                ring_settings = Settings {
                    ordering: Strategy::Original,
                    ..s.clone()
                };
                &ring_settings
            } else {
                s
            };
            let order = s.order();
            let text = if is_plot(out) {
                finish_plot(
                    s,
                    write_opts(
                        std::slice::from_ref(&pass),
                        &order,
                        PenBy::Pass,
                        &plot_options(s, &eh3d_gerberviewer::scene::Bounds::empty()),
                    ),
                )?
            } else if is_dxf(out) {
                dxf::write_with_arcs(std::slice::from_ref(&pass), s.arc_fit_tolerance_mm)?
            } else {
                let (g, notes) = gcode_program(std::slice::from_ref(&pass), s, cli.force)?;
                for n in notes {
                    eprintln!("warning: {n}");
                }
                format!("{}{g}", gcode_header(&cli, cli.contour.as_deref()))
            };
            write_text(&cli, 0, out, text)?;
            println!(
                "{} {} of {} written to {out}",
                pass.open.len() + pass.paths.len(),
                if s.rubout_style == RuboutStyle::Rings {
                    "rings"
                } else {
                    "lines"
                },
                len(&cli, s.rubout_lines_tool_mm)
            );
            Ok(())
        }
        "silk" => {
            let layer = arg(&cli, 0, "silk needs a silkscreen layer")?;
            let out = arg(&cli, 1, "silk needs an output file")?;
            if is_plot(out) {
                return Err("silk writes G-code or a DXF drawing, not a plot".into());
            }
            let (board, whole) = load_board(&cli, Some(layer))?;
            refuse_unchecked(&cli)?;
            // a silkscreen that is not drawn as the file says would be engraved with a part of it missing
            if !board.scene.notes.is_empty() && !cli.force {
                return Err(format!(
                    "the layer has shapes that are not drawn, so the engraving would be incomplete ({}); --force writes anyway",
                    board.scene.notes.join("; ")
                ));
            }
            let e = eh3d_isocam::silk::engrave(&board.scene, s)?;
            let (passes, _) = eh3d_isocam::board::move_passes(&e.passes, s, &whole)?;
            for w in &e.warnings {
                eprintln!("warning: {w}");
            }
            let text = if is_dxf(out) {
                dxf_within_table(&cli, &passes)?;
                dxf::write_with_arcs(&passes, s.arc_fit_tolerance_mm)?
            } else {
                // the silkscreen is cut at its own depth
                let mut deep = s.clone();
                deep.depth_mm = s.silk_depth_mm;
                deep.validate()?;
                let (g, notes) = gcode_program(&passes, &deep, cli.force)?;
                for n in notes {
                    eprintln!("warning: {n}");
                }
                format!("{}{g}", gcode_header(&cli, Some(layer)))
            };
            write_text(&cli, 1, out, text)?;
            let total: f64 = passes
                .iter()
                .flat_map(Pass::cuts)
                .map(|c| c.length_mm())
                .sum();
            println!(
                "{} strokes and {} regions engraved, {} of cut, written to {out}",
                e.strokes,
                e.regions,
                len(&cli, total)
            );
            Ok(())
        }
        "report" => {
            let layer = arg(&cli, 0, "report needs a Gerber layer")?;
            let (board, whole) = load_board(&cli, Some(layer))?;
            let (passes, unfixed, _) = build_passes(&cli, &board, centre_of(&whole), true)?;
            let tools = if s.crib_file.is_empty() {
                None
            } else {
                let text = read(&cli, &s.crib_file)?;
                Some(crib::parse(&text).map_err(|e| format!("{}: {e}", s.crib_file))?)
            };
            let lang = eh3d_isocam::lang::Lang::from_env();
            let mut r = eh3d_isocam::report::job_report(&passes, s, unfixed, tools.as_deref())?;
            let mut c = eh3d_isocam::report::checks(&board, s)?;
            c.not_checked = not_checked(&cli, &board);
            let (pads, mask) = mask_files(&cli, layer)?;
            let files = pads.as_ref().map(|pads| rules::MaskFiles {
                pads,
                mask: mask.as_ref(),
            });
            c.add_design_rules(&board, files, s)?;
            r.not_checked = c.not_checked.len();
            print!("{}", r.text(lang, &|mm| len(&cli, mm)));
            println!("{}", c.text(lang));
            for d in &c.details {
                println!("  {d}");
            }
            say_not_checked(&c.not_checked);
            if let Some(a) = eh3d_isocam::board::arc_comparison(&passes, s)? {
                println!("{}", a.note(lang, s.arc_fit_tolerance_mm));
            }
            match r.findings() + c.total() {
                0 => inconclusive(&cli, &c.not_checked),
                n => Err(format!("verification not passed: {n} findings")),
            }
        }
        "mask" => {
            let layer = arg(&cli, 0, "mask needs a copper layer")?;
            let out = arg(&cli, 1, "mask needs an output file")?;
            // the openings made from the copper are every shape of its flashes
            let copper = pads_scene(
                &read_layer(&cli, layer)?,
                &scene_options(&cli),
                &s.compose(),
            );
            let mask_scene = match &cli.mask_layer {
                Some(m) => Some(scene_of(&cli, &read_layer(&cli, m)?)),
                None => None,
            };
            refuse_unchecked(&cli)?;
            let source = mask_scene.as_ref().unwrap_or(&copper.scene);
            for n in &source.notes {
                eprintln!("note: {n}");
            }
            // openings that are not drawn as the file says would leave pads covered or open the wrong places
            if !source.notes.is_empty() && !cli.force {
                return Err(format!(
                    "the layer has shapes that are not drawn, so the openings would be missing or wrong ({}); --force writes anyway",
                    source.notes.join("; ")
                ));
            }
            if mask_scene.is_none() && copper.covered > 0 {
                let said = fill(
                    Msg::NoteMaskCovered.tr(Lang::from_env()),
                    &[copper.covered.to_string().as_str()],
                );
                eprintln!("note: {said}");
            }
            let job = openings_job(&copper.scene, mask_scene.as_ref(), s.mask_margin_mm)?;
            for n in &job.notes {
                eprintln!("note: {n}");
            }
            write_text(&cli, 1, out, job.text)?;
            println!(
                "{} openings, {} beyond each pad, written to {out}",
                job.openings,
                len(&cli, s.mask_margin_mm)
            );
            Ok(())
        }
        "drc" => {
            let layer = arg(&cli, 0, "drc needs a Gerber layer")?;
            let (board, _) = load_board(&cli, Some(layer))?;
            let found = drc::check(&board.scene, &board.holes, &s.rules(), s.res_mm)?;
            for v in &found {
                println!("{}", v.describe());
            }
            let (pads, mask) = mask_files(&cli, layer)?;
            let files = pads.as_ref().map(|pads| rules::MaskFiles {
                pads,
                mask: mask.as_ref(),
            });
            let design = rules::check(&board.scene, &board.outline, files, s)?;
            for v in &design.findings {
                println!("{}", v.describe());
            }
            let mut parts = not_checked(&cli, &board);
            parts.extend(design.not_checked);
            let count = found.len() + design.findings.len();
            if count == 0 && parts.is_empty() {
                println!("the layer meets the rules");
            } else if !parts.is_empty() {
                println!(
                    "{}",
                    eh3d_isocam::report::inconclusive_text(Lang::from_env())
                );
                say_not_checked(&parts);
            }
            if count == 0 {
                inconclusive(&cli, &parts)
            } else {
                Err(format!("verification not passed: {count} findings"))
            }
        }
        "drills" => {
            let input = arg(&cli, 0, "drills needs a drill file")?;
            let out = arg(&cli, 1, "drills needs an output file")?;
            let mut cli2 = cli.clone();
            cli2.drills = Some(input.to_string());
            let (board, whole) = load_board(&cli2, None)?;
            // a drill file with holes or slots left out would be drilled short of them
            refuse_unchecked(&cli2)?;
            let job = drills_job(board.holes, &whole, s, cli.align, is_plot(out))?;
            if let Some(why) = &job.outside_table {
                if cli.force {
                    eprintln!("warning: {why}");
                } else {
                    return Err(format!("the holes: {why}; --force writes it anyway"));
                }
            }
            write_text(&cli, 1, out, job.text)?;
            if is_plot(out) {
                note_plot_shift(&cli, s, &whole);
            }
            if s.drill_order != eh3d_isocam::drill::DrillOrder::File {
                eprintln!(
                    "note: with drill_order = {} the drill travels {} over the holes instead of {} in the order of the file",
                    s.drill_order.name(),
                    len(&cli, job.travel_mm),
                    len(&cli, job.travel_file_mm)
                );
            }
            println!("{} holes written to {out}", job.holes);
            Ok(())
        }
        "route" => {
            let file = arg(&cli, 0, "route needs an outline")?;
            let out = arg(&cli, 1, "route needs an output file")?;
            let mut cli2 = cli.clone();
            cli2.outline = Some(file.to_string());
            cli2.drills = None;
            let (board, whole) = load_board(&cli2, None)?;
            // a cut round an outline that was not read whole would go through the board or leave part of it
            refuse_unchecked(&cli2)?;
            let r = route_job(&board.outline, &whole, s, is_plot(out))?;
            if is_plot(out) {
                note_plot_shift(&cli, s, &whole);
            }
            if let Some(why) = &r.outside_table {
                if cli.force {
                    eprintln!("warning: {why}");
                } else {
                    return Err(format!(
                        "the cut round the board: {why}; --force writes it anyway"
                    ));
                }
            }
            if let Some((x, y)) = r.cutouts_missed.first() {
                let why = fill(
                    Msg::CutoutTooNarrow.tr(Lang::from_env()),
                    &[
                        r.cutouts_missed.len().to_string().as_str(),
                        format!("{x:.3}, {y:.3}").as_str(),
                    ],
                );
                if !cli.force {
                    return Err(why);
                }
                eprintln!("warning: {why}");
            }
            if s.tab_count == 0 {
                eprintln!("warning: tab_count is 0: no bridge holds the board when the cut ends");
            }
            if r.cutouts_dropped > 0 {
                eprintln!(
                    "note: {} cutouts smaller than {} are left out of the cut",
                    r.cutouts_dropped,
                    len(&cli, s.outline_min_cutout_mm)
                );
            }
            if r.corners_rounded > 0 {
                eprintln!(
                    "note: {} corners rounded with a radius of {}",
                    r.corners_rounded,
                    len(&cli, s.outline_corner_radius_mm)
                );
            }
            if r.corners_limited > 0 {
                eprintln!(
                    "warning: {} corners got a smaller radius because their sides are too short for {}",
                    r.corners_limited,
                    len(&cli, s.outline_corner_radius_mm)
                );
            }
            if r.tabs.bridges > 0 {
                eprintln!(
                    "note: {} bridges of {} on {} paths",
                    r.tabs.bridges,
                    len(&cli, s.tab_width_mm),
                    r.tabs.paths_cut
                );
            }
            if r.tabs.corner_bridges > 0 {
                eprintln!(
                    "warning: {} bridges stay on a corner: no place within {} of them is clear of corners",
                    r.tabs.corner_bridges,
                    len(&cli, s.tab_corner_clearance_mm)
                );
            }
            if r.tabs.paths_left_closed > 0 {
                eprintln!(
                    "warning: {} paths are too short for a bridge ({} between bridges) and are cut right round: the piece will not be held",
                    r.tabs.paths_left_closed,
                    len(&cli, s.tab_min_length_mm)
                );
            }
            write_text(&cli, 1, out, r.text)?;
            println!(
                "{} paths, {} of cut written to {out}",
                r.paths,
                len(&cli, r.cut_mm)
            );
            Ok(())
        }
        other => Err(format!("{other}: unknown command (see help)")),
    }
}

/// Whether the program opens its window instead of running a command, and the layer to open in it: no arguments, `gui` (with a layer or without), or a single layer file given by the
/// system to open (a name with an extension that is a file; the commands have none).
#[cfg(feature = "gui")]
fn window_request(args: &[String]) -> Option<Option<String>> {
    match args {
        [] => Some(None),
        [a] if a == "gui" => Some(None),
        [a, f] if a == "gui" && !f.starts_with('-') => Some(Some(f.clone())),
        [f] if !f.starts_with('-')
            && std::path::Path::new(f).extension().is_some()
            && std::path::Path::new(f).is_file() =>
        {
            Some(Some(f.clone()))
        }
        _ => None,
    }
}

#[cfg(feature = "gui")]
fn open_window(layer: Option<String>) -> ExitCode {
    let lang = eh3d_isocam::lang::Lang::from_env();
    match eh3d_isocam::gui::run(layer.map(std::path::PathBuf::from), lang) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: the window could not be opened: {e}");
            ExitCode::from(1)
        }
    }
}

/// The picture mode: `--shot FILE.png` opens the window, saves what it draws as a PNG file and closes. The exit code is 0 when the file was written, 1 when it was not and 2 when the
/// arguments are wrong.
#[cfg(feature = "gui")]
fn take_picture(args: &[String]) -> ExitCode {
    let parsed = match eh3d_isocam::shot::parse_window_args(args, 1) {
        Ok(parsed) => parsed,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::from(2);
        }
    };
    let Some(request) = parsed.shot else {
        eprintln!("error: --shot needs a file to write");
        return ExitCode::from(2);
    };
    let lang = parsed
        .lang
        .unwrap_or_else(eh3d_isocam::lang::Lang::from_env);
    match eh3d_isocam::gui::run_shot(parsed.files, lang, request) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: the picture could not be taken: {e}");
            ExitCode::from(1)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if eh3d_isocam::shot::wants_picture(&args) {
        #[cfg(feature = "gui")]
        return take_picture(&args);
        #[cfg(not(feature = "gui"))]
        {
            eprintln!("error: this build has no window: build it with --features gui");
            return ExitCode::from(1);
        }
    }
    #[cfg(feature = "gui")]
    if let Some(layer) = window_request(&args) {
        return open_window(layer);
    }
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let (code, e) = match e.strip_prefix(WRONG_LINE) {
                Some(refused) => (2, refused),
                None => (exit_code(&e), e.as_str()),
            };
            eprintln!("error: {}", eh3d_isocam::drill::explain(e, language()));
            ExitCode::from(code)
        }
    }
}

/// The exit code of the convention of the suite for a run that ended badly: 2 when the command line was used wrongly (an unknown command, option or setting, or something it needs that is missing) and 1 when a verification was not passed (`check`, `drc`, `report` and `simulate` with a finding or with a part that could not be checked) or the work itself failed.
fn exit_code(message: &str) -> u8 {
    const USAGE: [&str; 7] = [
        "unknown command",
        "unknown option",
        "unknown setting",
        " needs ",
        "(usage:",
        "(see help)",
        ": unknown (use:",
    ];
    if !message.starts_with("verification not passed") && USAGE.iter().any(|m| message.contains(m))
    {
        2
    } else {
        1
    }
}
