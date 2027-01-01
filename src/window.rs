// =============================================================================
// EH3D-ISOCAM - src/window.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The state of the window, without any screen: the files that are open (the copper layer, the drills, the outline, the mask layer and the reference points), the parameters being
//! edited, the paths worked out from them, what was last said to the person and the zoom of the picture. The screen (`gui`, built with the `gui` feature) only draws this and passes
//! on what the person does, so everything here is tested as plain code. The steps that write files are the ones of the command line (`board`).

use crate::board::{self, DrillFile, OutlineFile};
use crate::config::Settings;
use crate::contour::Loop;
use crate::draw::Drawing;
use crate::drill::{Hole, NumberFormat};
use crate::drill_tools;
use crate::eh3dfile;
use crate::forced::{forced_passes, insert};
use crate::isolate::{plan_with_pads, Pass};
use crate::lang::{fill, Lang, Msg};
use crate::optimize::optimize_passes;
use crate::simulate;
use crate::tolerance::close_pieces_scoped;
use crate::toolpath::{self, Trace};
use crate::transform::{Axis, Board};
use crate::units::Unit;
use crate::viewport::Viewport;
use crate::{dxf, filetype};
use eh3d_gerberviewer::scene::{Bounds, Scene, SceneOptions};
use eh3d_parser_gcode::emit::{header_with_units, sha256_hex, Header};
use eh3d_parser_gerber::{parse_bytes_with, InputLimits};
use eh3d_project::manufacturing::{self as suite, JobFile};
use eh3d_project::suitetext::{Said, S};
use eh3d_project::suiteview;
use std::fs;
use std::path::{Path, PathBuf};

/// The extensions of the files the window offers to open as a Gerber layer.
pub const LAYER_EXTENSIONS: [&str; 15] = [
    "gtl", "gbl", "gts", "gbs", "gto", "gbo", "gtp", "gbp", "gko", "gm1", "gbr", "ger", "pho",
    "art", "eh3d",
];

/// The extensions of the files the window offers to open as a drill file.
pub const DRILL_EXTENSIONS: [&str; 6] = ["drl", "ncd", "txt", "xln", "exc", "drd"];

/// The extensions of the files the window offers to open as a list of drill tools.
pub const DRILL_TOOLS_EXTENSIONS: [&str; 4] = ["txt", "csv", "tsv", "lst"];

/// The extensions of the files the window offers to open as the outline of the board (a Gerber layer, a DXF drawing or a plot file).
pub const OUTLINE_EXTENSIONS: [&str; 10] = [
    "gko", "gm1", "gml", "gbr", "ger", "pho", "art", "dxf", "plt", "hpgl",
];

/// The extensions of the files the window offers to open as a solder mask layer.
pub const MASK_EXTENSIONS: [&str; 6] = ["gts", "gbs", "gbr", "ger", "pho", "art"];

/// The extensions of the files the window offers to open as a table of reference points.
pub const MARKS_EXTENSIONS: [&str; 3] = ["csv", "tsv", "txt"];

/// The extensions the window offers for the file of the paths of the copper.
pub const PATHS_EXTENSIONS: [&str; 3] = ["nc", "plt", "dxf"];

/// The extensions the window offers for the drill file or the plot of the holes.
pub const DRILL_OUT_EXTENSIONS: [&str; 3] = ["ncd", "drl", "plt"];

/// The extensions the window offers for the file of the cut round the board.
pub const ROUTE_EXTENSIONS: [&str; 2] = ["ncd", "plt"];

/// The extensions the window offers for the openings of the solder mask.
pub const MASK_OUT_EXTENSIONS: [&str; 3] = ["gts", "gbs", "gbr"];

/// What the window of files is asked for: a file to open or a file to write.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Job {
    OpenLayer,
    OpenDrills,
    OpenDrillTools,
    OpenOutline,
    OpenMask,
    OpenMarks,
    ExportPaths,
    ExportDrills,
    ExportRoute,
    ExportMask,
    /// A copy of the project under another name, with the program in it.
    SaveProjectAs,
}

impl Job {
    /// Whether a file is written (the window asks for a name) rather than opened.
    pub fn is_export(self) -> bool {
        matches!(
            self,
            Job::ExportPaths
                | Job::ExportDrills
                | Job::ExportRoute
                | Job::ExportMask
                | Job::SaveProjectAs
        )
    }

    /// The extensions the list of files shows first.
    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            Job::OpenLayer => &LAYER_EXTENSIONS,
            Job::OpenDrills => &DRILL_EXTENSIONS,
            Job::OpenDrillTools => &DRILL_TOOLS_EXTENSIONS,
            Job::OpenOutline => &OUTLINE_EXTENSIONS,
            Job::OpenMask => &MASK_EXTENSIONS,
            Job::OpenMarks => &MARKS_EXTENSIONS,
            Job::ExportPaths => &PATHS_EXTENSIONS,
            Job::ExportDrills => &DRILL_OUT_EXTENSIONS,
            Job::ExportRoute => &ROUTE_EXTENSIONS,
            Job::ExportMask => &MASK_OUT_EXTENSIONS,
            Job::SaveProjectAs => &["eh3d"],
        }
    }

    /// The title of the window of files.
    pub fn title(self) -> Msg {
        match self {
            Job::OpenLayer => Msg::OpenTitle,
            Job::OpenDrills => Msg::TitleDrills,
            Job::OpenDrillTools => Msg::TitleDrillTools,
            Job::OpenOutline => Msg::TitleOutline,
            Job::OpenMask => Msg::TitleMask,
            Job::OpenMarks => Msg::TitleMarks,
            Job::ExportPaths => Msg::ExportTitle,
            Job::ExportDrills => Msg::TitleExportDrills,
            Job::ExportRoute => Msg::TitleExportRoute,
            Job::ExportMask => Msg::TitleExportMask,
            // the window of files writes the words of the suite over this one
            Job::SaveProjectAs => Msg::SaveProject,
        }
    }
}

/// The group of the window that a parameter belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Section {
    Isolation,
    Drills,
    Outline,
    Layout,
    Mask,
    Machine,
}

impl Section {
    /// The title of the group.
    pub fn title(self) -> Msg {
        match self {
            Section::Isolation => Msg::Parameters,
            Section::Drills => Msg::SectionDrills,
            Section::Outline => Msg::SectionOutline,
            Section::Layout => Msg::SectionLayout,
            Section::Mask => Msg::SectionMask,
            Section::Machine => Msg::SectionMachine,
        }
    }
}

/// A parameter of the window: the setting it changes, the sentence that names it and the text being typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub section: Section,
    pub key: &'static str,
    pub label: Msg,
    pub text: String,
}

/// The parameters the window offers, in the order they are shown, with the values of the settings.
pub fn default_fields(s: &Settings) -> Vec<Field> {
    let f = |section: Section, key: &'static str, label: Msg, text: String| Field {
        section,
        key,
        label,
        text,
    };
    let iso = Section::Isolation;
    vec![
        f(
            iso,
            "fine_tool_mm",
            Msg::ToolDiameter,
            s.fine_tool_mm.to_string(),
        ),
        f(iso, "fine_passes", Msg::Passes, s.fine_passes.to_string()),
        f(
            iso,
            "fine_stepover_mm",
            Msg::Stepover,
            s.fine_stepover_mm.to_string(),
        ),
        f(iso, "depth_mm", Msg::Depth, s.depth_mm.to_string()),
        f(iso, "feed_mm_min", Msg::Feed, s.feed_mm_min.to_string()),
        f(
            iso,
            "plunge_mm_min",
            Msg::Plunge,
            s.plunge_mm_min.to_string(),
        ),
        f(iso, "safe_z_mm", Msg::SafeZ, s.safe_z_mm.to_string()),
        f(iso, "spindle_rpm", Msg::Spindle, s.spindle_rpm.to_string()),
        f(iso, "res_mm", Msg::Resolution, s.res_mm.to_string()),
        f(
            iso,
            "depth_step_mm",
            Msg::DepthStep,
            s.depth_step_mm.to_string(),
        ),
        f(
            iso,
            "arc_fit_tolerance_mm",
            Msg::ArcFit,
            s.arc_fit_tolerance_mm.to_string(),
        ),
        f(
            iso,
            "hpgl_arc_fit_tolerance_mm",
            Msg::PlotArcFit,
            s.hpgl_arc_fit_tolerance_mm.to_string(),
        ),
        f(
            iso,
            "voronoi",
            Msg::Voronoi,
            if s.voronoi { "yes" } else { "no" }.to_string(),
        ),
        f(
            iso,
            "voronoi_max_gap_mm",
            Msg::VoronoiGap,
            s.voronoi_max_gap_mm.to_string(),
        ),
        f(
            Section::Drills,
            "alignment_hole_mm",
            Msg::AlignHole,
            s.alignment_hole_mm.to_string(),
        ),
        f(
            Section::Drills,
            "alignment_margin_mm",
            Msg::AlignMargin,
            s.alignment_margin_mm.to_string(),
        ),
        f(
            Section::Drills,
            "alignment_holes",
            Msg::AlignCount,
            s.alignment_holes.to_string(),
        ),
        f(
            Section::Outline,
            "route_tool_mm",
            Msg::RouteTool,
            s.route_tool_mm.to_string(),
        ),
        f(
            Section::Outline,
            "tab_count",
            Msg::TabCount,
            s.tab_count.to_string(),
        ),
        f(
            Section::Outline,
            "tab_width_mm",
            Msg::TabWidth,
            s.tab_width_mm.to_string(),
        ),
        f(
            Section::Outline,
            "tab_min_length_mm",
            Msg::TabMinLength,
            s.tab_min_length_mm.to_string(),
        ),
        f(
            Section::Outline,
            "tab_corner_clearance_mm",
            Msg::TabCorner,
            s.tab_corner_clearance_mm.to_string(),
        ),
        f(
            Section::Outline,
            "outline_corner_radius_mm",
            Msg::OutlineRadius,
            s.outline_corner_radius_mm.to_string(),
        ),
        f(
            Section::Outline,
            "outline_min_cutout_mm",
            Msg::OutlineMinCutout,
            s.outline_min_cutout_mm.to_string(),
        ),
        f(
            Section::Outline,
            "rule_edge_clearance_mm",
            Msg::RuleEdge,
            s.rule_edge_clearance_mm.to_string(),
        ),
        f(
            Section::Layout,
            "rotate_quarters",
            Msg::Quarters,
            s.rotate_quarters.to_string(),
        ),
        f(
            Section::Layout,
            "panel_cols",
            Msg::PanelCols,
            s.panel_cols.to_string(),
        ),
        f(
            Section::Layout,
            "panel_rows",
            Msg::PanelRows,
            s.panel_rows.to_string(),
        ),
        f(
            Section::Layout,
            "panel_gap_mm",
            Msg::PanelGap,
            s.panel_gap_mm.to_string(),
        ),
        f(
            Section::Layout,
            "scale_x",
            Msg::ScaleX,
            s.scale_x.to_string(),
        ),
        f(
            Section::Layout,
            "scale_y",
            Msg::ScaleY,
            s.scale_y.to_string(),
        ),
        f(
            Section::Mask,
            "mask_margin_mm",
            Msg::MaskMargin,
            s.mask_margin_mm.to_string(),
        ),
        f(
            Section::Mask,
            "rule_mask_margin_mm",
            Msg::RuleMaskMargin,
            s.rule_mask_margin_mm.to_string(),
        ),
        f(
            Section::Mask,
            "rule_mask_web_mm",
            Msg::RuleMaskWeb,
            s.rule_mask_web_mm.to_string(),
        ),
        f(
            Section::Machine,
            "rapid_mm_min",
            Msg::RapidSpeed,
            s.rapid_mm_min.to_string(),
        ),
        f(
            Section::Machine,
            "machine_profile",
            Msg::MachineProfile,
            s.machine_profile.name().to_string(),
        ),
        f(
            Section::Machine,
            "machine_x_mm",
            Msg::MachineX,
            s.machine_x_mm.to_string(),
        ),
        f(
            Section::Machine,
            "machine_y_mm",
            Msg::MachineY,
            s.machine_y_mm.to_string(),
        ),
        f(
            Section::Machine,
            "machine_margin_mm",
            Msg::MachineMargin,
            s.machine_margin_mm.to_string(),
        ),
        f(
            Section::Machine,
            "machine_max_depth_mm",
            Msg::MachineMaxDepth,
            s.machine_max_depth_mm.to_string(),
        ),
        f(
            Section::Machine,
            "machine_max_rpm",
            Msg::MachineMaxRpm,
            s.machine_max_rpm.to_string(),
        ),
    ]
}

/// The units of a drill file that does not say them (or says them wrong).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DrillUnits {
    /// The ones the file says.
    #[default]
    Auto,
    Mm,
    Inch,
}

impl DrillUnits {
    pub const ALL: [DrillUnits; 3] = [DrillUnits::Auto, DrillUnits::Mm, DrillUnits::Inch];

    /// The units for the reader, or `None` to take the ones of the file.
    pub fn units(self) -> Option<eh3d_parser_excellon::Units> {
        match self {
            DrillUnits::Auto => None,
            DrillUnits::Mm => Some(eh3d_parser_excellon::Units::Millimetres),
            DrillUnits::Inch => Some(eh3d_parser_excellon::Units::Inches),
        }
    }

    /// The word that names them.
    pub fn label(self) -> Msg {
        match self {
            DrillUnits::Auto => Msg::UnitsAuto,
            DrillUnits::Mm => Msg::UnitsMm,
            DrillUnits::Inch => Msg::UnitsInch,
        }
    }
}

/// What the window last said to the person.
#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Ready,
    /// A configuration file was read: its settings are the ones of the window now.
    SettingsOpened(String),
    Opened {
        name: String,
        shapes: usize,
        width_mm: f64,
        height_mm: f64,
    },
    Computed {
        passes: usize,
        paths: usize,
        cut_mm: f64,
    },
    Exported {
        file: String,
    },
    /// The file to write is there already and the person has not said to write over it.
    Exists(String),
    NoLayer,
    Failed(String),
    Gaps(usize),
    Joined(usize),
    CutoutMissed(String),
    NotDrawn(String),
    /// The reader found errors or doubts in a file, or the drill file leaves something out: the paths cannot be trusted.
    Unchecked(String),
    /// The openings of the mask would be missing or wrong.
    MaskNotDrawn(String),
    Stale,
    BadValue {
        label: Msg,
        why: String,
    },
    SameFile,
    HolesOpened {
        name: String,
        holes: usize,
        tools: usize,
    },
    OutlineOpened {
        name: String,
        paths: usize,
        open_runs: usize,
    },
    MaskOpened {
        name: String,
        shapes: usize,
    },
    MarksLoaded(usize),
    /// A list of drill tools was chosen: how many tools it gives.
    ToolListLoaded(usize),
    NoMarks(String),
    NeedDrills,
    NeedOutline,
    /// Written, but some paths of the outline are too short for a bridge and are cut right round.
    ExportedLoose {
        file: String,
        paths: usize,
    },
    /// The dry run of the program: how many moves it makes and how many findings it has.
    Simulated {
        moves: usize,
        findings: usize,
    },
    /// A copper layer of the job of a project was opened.
    ProjectOpened {
        name: String,
        layers: usize,
    },
    /// The program was kept in the branch of this program.
    ProjectSaved {
        file: String,
    },
    /// The programs of the project were made from an older job.
    ProjectStale {
        name: String,
    },
    NoProject,
    /// Another program saved the project since it was read here: nothing was written.
    ProjectChanged {
        name: String,
    },
}

impl Status {
    /// The sentence, in the language of the person.
    pub fn text(&self, lang: Lang) -> String {
        match self {
            Status::Ready => Msg::Ready.tr(lang).to_string(),
            Status::Opened {
                name,
                shapes,
                width_mm,
                height_mm,
            } => {
                let (shapes, width, height) = (
                    shapes.to_string(),
                    format!("{width_mm:.2}"),
                    format!("{height_mm:.2}"),
                );
                fill(
                    Msg::Opened.tr(lang),
                    &[
                        name.as_str(),
                        shapes.as_str(),
                        width.as_str(),
                        height.as_str(),
                    ],
                )
            }
            Status::Computed {
                passes,
                paths,
                cut_mm,
            } => {
                let (passes, paths, cut) = (
                    passes.to_string(),
                    paths.to_string(),
                    format!("{cut_mm:.1}"),
                );
                fill(
                    Msg::Computed.tr(lang),
                    &[passes.as_str(), paths.as_str(), cut.as_str()],
                )
            }
            Status::Exported { file } => fill(Msg::Exported.tr(lang), &[file.as_str()]),
            Status::Exists(file) => fill(Msg::OverwriteAsk.tr(lang), &[file.as_str()]),
            Status::SettingsOpened(file) => fill(Msg::SettingsOpened.tr(lang), &[file.as_str()]),
            Status::NoLayer => Msg::NoLayer.tr(lang).to_string(),
            Status::Failed(why) => fill(
                Msg::Failed.tr(lang),
                &[crate::drill::explain(why, lang.code()).as_str()],
            ),
            Status::Gaps(n) => fill(Msg::Gaps.tr(lang), &[n.to_string().as_str()]),
            Status::Joined(n) => fill(Msg::VoronoiJoined.tr(lang), &[n.to_string().as_str()]),
            Status::CutoutMissed(why) => why.clone(),
            Status::NotDrawn(why) => fill(Msg::NotDrawn.tr(lang), &[why.as_str()]),
            Status::Unchecked(why) => fill(Msg::UncheckedBlocked.tr(lang), &[why.as_str()]),
            Status::MaskNotDrawn(why) => fill(Msg::MaskNotDrawn.tr(lang), &[why.as_str()]),
            Status::Stale => Msg::Stale.tr(lang).to_string(),
            Status::BadValue { label, why } => {
                fill(Msg::BadValue.tr(lang), &[label.tr(lang), why.as_str()])
            }
            Status::SameFile => Msg::SameFile.tr(lang).to_string(),
            Status::HolesOpened { name, holes, tools } => {
                let (holes, tools) = (holes.to_string(), tools.to_string());
                fill(
                    Msg::HolesOpened.tr(lang),
                    &[name.as_str(), holes.as_str(), tools.as_str()],
                )
            }
            Status::OutlineOpened {
                name,
                paths,
                open_runs,
            } => {
                let paths = paths.to_string();
                let base = fill(
                    Msg::OutlineOpened.tr(lang),
                    &[name.as_str(), paths.as_str()],
                );
                if *open_runs > 0 {
                    let runs = open_runs.to_string();
                    format!(
                        "{base}; {}",
                        fill(Msg::NoteOpenRuns.tr(lang), &[runs.as_str()])
                    )
                } else {
                    base
                }
            }
            Status::MaskOpened { name, shapes } => fill(
                Msg::MaskOpened.tr(lang),
                &[name.as_str(), shapes.to_string().as_str()],
            ),
            Status::MarksLoaded(n) => fill(Msg::MarksLoaded.tr(lang), &[n.to_string().as_str()]),
            Status::ToolListLoaded(n) => {
                fill(Msg::ToolListLoaded.tr(lang), &[n.to_string().as_str()])
            }
            Status::NoMarks(name) => fill(Msg::NoMarks.tr(lang), &[name.as_str()]),
            Status::NeedDrills => Msg::NeedDrills.tr(lang).to_string(),
            Status::NeedOutline => Msg::NeedOutline.tr(lang).to_string(),
            Status::ExportedLoose { file, paths } => fill(
                Msg::ExportedLoose.tr(lang),
                &[file.as_str(), paths.to_string().as_str()],
            ),
            Status::Simulated { moves, findings } => fill(
                Msg::Simulated.tr(lang),
                &[moves.to_string().as_str(), findings.to_string().as_str()],
            ),
            Status::ProjectOpened { name, layers } => fill(
                Msg::ProjectOpened.tr(lang),
                &[name.as_str(), layers.to_string().as_str()],
            ),
            Status::ProjectSaved { file } => fill(Msg::ProjectSaved.tr(lang), &[file.as_str()]),
            Status::ProjectStale { name } => fill(Msg::ProjectStale.tr(lang), &[name.as_str()]),
            Status::NoProject => Msg::NoProject.tr(lang).to_string(),
            Status::ProjectChanged { name } => {
                Said(S::ChangedOnDisk, vec![name.clone()]).text(lang.code())
            }
        }
    }

    /// Whether the sentence is a problem or a warning (the window shows it in another colour).
    pub fn is_problem(&self) -> bool {
        match self {
            Status::Ready
            | Status::Opened { .. }
            | Status::Computed { .. }
            | Status::Exported { .. }
            | Status::HolesOpened { .. }
            | Status::MaskOpened { .. }
            | Status::MarksLoaded(_)
            | Status::SettingsOpened(_)
            | Status::ProjectOpened { .. }
            | Status::ProjectSaved { .. } => false,
            Status::Simulated { findings, .. } => *findings > 0,
            Status::OutlineOpened { open_runs, .. } => *open_runs > 0,
            _ => true,
        }
    }
}

/// The layer that is open.
#[derive(Debug, Clone)]
pub struct Layer {
    /// What the reader lost or doubted of the file: the checks of the layer cannot be a pass while there is any.
    pub unread: Option<String>,
    pub path: PathBuf,
    pub name: String,
    pub scene: Scene,
    /// Every shape of every flash of the copper: what the openings of the solder mask are made from when there is no mask layer.
    pub pads: Scene,
    /// The tracks and regions of the copper, which stay covered by such a mask.
    pub covered: usize,
    pub drawing: Drawing,
    /// The SHA-256 of the bytes the layer was read from: what a program made from it names as its source.
    pub sha256: Option<String>,
}

/// What the picture shows: the copper, the holes and the outline, laid out as the parameters say (turned over, repeated on a panel).
#[derive(Debug, Clone, Default)]
pub struct View {
    pub drawing: Drawing,
    pub holes: Vec<Hole>,
    pub outline: Vec<Loop>,
}

/// What the reference points make of the work.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MarksFit {
    pub scale_x: f64,
    pub scale_y: f64,
    pub rotation_deg: f64,
    /// How far the farthest mark is from where the fit puts it.
    pub worst_mm: f64,
}

impl MarksFit {
    fn of(f: &crate::fiducial::Fit) -> MarksFit {
        MarksFit {
            scale_x: f.scale_x,
            scale_y: f.scale_y,
            rotation_deg: f.rotation_deg,
            worst_mm: f.residuals_mm.iter().copied().fold(0.0, f64::max),
        }
    }
}

/// How many lines of a list of drill tools the preview shows, and how long each may be.
const PREVIEW_LINES: usize = 12;
const PREVIEW_WIDTH: usize = 100;

/// A list of drill tools that was picked and is not loaded yet: how it would be read with the columns and the units chosen.
#[derive(Debug, Clone)]
pub struct ToolPreview {
    pub path: PathBuf,
    pub name: String,
    pub units: Unit,
    pub tool_column: usize,
    pub diameter_column: usize,
    /// The first lines of the file, as they are.
    pub lines: Vec<String>,
    /// The diameter of each tool in mm, or why the list cannot be read that way.
    pub read: Result<Vec<(u8, f64)>, String>,
    text: String,
    lang: Lang,
}

/// The window.
pub struct Window {
    pub lang: Lang,
    pub fields: Vec<Field>,
    /// Write although the tool does not fit between pieces of copper or the layer has copper that is not drawn.
    pub force: bool,
    /// The job and the file that wait for a yes because the file is there already.
    pub overwrite: Option<(Job, PathBuf)>,
    pub layer: Option<Layer>,
    /// The holes of a drill file.
    pub drills: Option<DrillFile>,
    /// The outline of the board.
    pub outline: Option<OutlineFile>,
    /// A solder mask layer, when the openings are to follow it instead of the pads of the copper.
    pub mask: Option<Layer>,
    /// What the checks or the report said, to be shown until it is closed.
    pub told: Option<(Msg, String)>,
    /// The rows of the table of reference points, as the settings read them.
    pub marks: Vec<String>,
    /// The file the reference points came from.
    pub marks_file: Option<PathBuf>,
    /// Turn the board over (the line it is turned on).
    pub mirror: Option<Axis>,
    /// Add the holes that hold the board when it is turned over to the drill file.
    pub align: bool,
    /// Put the cut round the board first in a plot of the paths.
    pub plot_outline: bool,
    /// The units of the drill file when it does not say them.
    pub drill_units: DrillUnits,
    /// A drill file that was refused because it does not declare its number format, while the person is asked for it.
    pub format_ask: Option<PathBuf>,
    /// The last drill file that was refused: it is read again when a list of drill tools is chosen.
    refused_drills: Option<PathBuf>,
    pub passes: Vec<Pass>,
    /// The places where the tool does not fit and no path was laid.
    pub unfixed: usize,
    /// The pieces of copper the Voronoi paths leave joined.
    pub joined: usize,
    pub status: Status,
    /// What the readers did not understand or did not use, from the last file that was opened.
    pub notes: Vec<String>,
    /// The parameters changed after the paths were worked out.
    pub stale: bool,
    pub viewport: Viewport,
    pub view: View,
    /// What the reference points make of the work, when there are some.
    pub fit_note: Option<MarksFit>,
    /// The result of the last dry run of the program, until the paths are worked out again.
    pub dry_run: Option<simulate::Report>,
    /// Draw the path of the tool of the program (rapid moves, plunges and cuts coloured by depth) instead of the bands of the passes.
    pub toolpath_on: bool,
    /// The path of the tool of the program the paths would be written as, kept while `toolpath_on` and the paths are up to date.
    pub toolpath: Option<Trace>,
    /// The project whose job is open.
    pub project: Option<PathBuf>,
    /// The copper layers of that job.
    pub job_layers: Vec<JobFile>,
    /// The one of `job_layers` that is open.
    pub job_index: Option<usize>,
    /// The boxes of the other copper layers of that job, as they were read.
    job_boxes: Vec<Bounds>,
    /// The list of drill tools that is being looked at before it is loaded.
    pub tool_preview: Option<ToolPreview>,
    /// What a person has to agree to before the program is written into the project; `None` while nothing is asked.
    pub pending: Option<Vec<Said>>,
    /// The project a write was refused for because another program saved it meanwhile, until the person chooses what to do.
    pub changed: Option<PathBuf>,
    /// The mark of the project when it was read or written here: what another program saved since then is not written over.
    seen: Option<String>,
    base: Settings,
}

impl Window {
    pub fn new(lang: Lang) -> Window {
        let base = Settings::default();
        Window {
            lang,
            fields: default_fields(&base),
            force: false,
            overwrite: None,
            layer: None,
            drills: None,
            outline: None,
            mask: None,
            told: None,
            marks: Vec::new(),
            marks_file: None,
            mirror: None,
            align: false,
            plot_outline: false,
            drill_units: DrillUnits::Auto,
            format_ask: None,
            refused_drills: None,
            passes: Vec::new(),
            unfixed: 0,
            joined: 0,
            status: Status::Ready,
            notes: Vec::new(),
            stale: false,
            viewport: Viewport::default(),
            view: View::default(),
            fit_note: None,
            dry_run: None,
            toolpath_on: false,
            toolpath: None,
            project: None,
            job_layers: Vec::new(),
            job_index: None,
            job_boxes: Vec::new(),
            tool_preview: None,
            pending: None,
            changed: None,
            seen: None,
            base,
        }
    }

    /// The settings with the values typed in the parameters. A value that is not valid says which parameter it is.
    pub fn settings(&self) -> Result<Settings, Status> {
        let mut s = self.base.clone();
        for f in &self.fields {
            s.set(f.key, &f.text).map_err(|why| Status::BadValue {
                label: f.label,
                why,
            })?;
        }
        s.mirror = self.mirror;
        s.plot_outline = self.plot_outline;
        for row in &self.marks {
            s.set("fiducial", row).map_err(Status::Failed)?;
        }
        s.validate().map_err(Status::Failed)?;
        Ok(s)
    }

    /// The settings, or the reason they cannot be used (which is then what the window says).
    fn ready_settings(&mut self) -> Option<Settings> {
        match self.settings() {
            Ok(s) => Some(s),
            Err(st) => {
                self.status = st;
                None
            }
        }
    }

    /// Changes the text of a parameter; the paths shown are then out of date.
    pub fn set_field(&mut self, index: usize, text: String) {
        if let Some(f) = self.fields.get_mut(index) {
            if f.text != text {
                f.text = text;
                self.stale = true;
            }
        }
    }

    /// Turns the board over on a line (or not at all); the paths shown are then out of date.
    pub fn set_mirror(&mut self, mirror: Option<Axis>) {
        if self.mirror != mirror {
            self.mirror = mirror;
            self.stale = true;
        }
    }

    /// Chooses the units of the drill file. A drill file that is open is read again with them.
    pub fn set_drill_units(&mut self, units: DrillUnits) {
        if self.drill_units == units {
            return;
        }
        self.drill_units = units;
        if let Some(path) = self.drills.as_ref().map(|d| d.path.clone()) {
            self.open_drills(&path);
        }
    }

    /// How a drill file that does not declare its number format is read; `None` refuses it.
    pub fn drill_format(&self) -> Option<NumberFormat> {
        self.base.drill_format
    }

    /// Chooses that format for as long as the window is open. The drill file that is open, or the one that was refused, is read again with it; holes read with another
    /// choice do not stay.
    pub fn set_drill_format(&mut self, chosen: Option<NumberFormat>) {
        let refused = self.format_ask.take();
        if self.base.drill_format == chosen && refused.is_none() {
            return;
        }
        self.base.drill_format = chosen;
        let open = self.drills.as_ref().map(|d| d.path.clone());
        let asked = refused.is_some();
        if let Some(path) = refused.or(open) {
            if !self.open_drills(&path) && !asked {
                let why = std::mem::replace(&mut self.status, Status::Ready);
                self.clear_drills();
                self.status = why;
            }
        }
    }

    /// Leaves the refused file refused.
    pub fn dismiss_format(&mut self) {
        self.format_ask = None;
    }

    /// Whether there is anything to show: a layer, drills or an outline.
    pub fn has_work(&self) -> bool {
        self.layer.is_some() || self.drills.is_some() || self.outline.is_some()
    }

    /// The folder of the work: where the layer is, or else the drills or the outline.
    pub fn work_folder(&self) -> Option<PathBuf> {
        let paths = [
            self.layer.as_ref().map(|l| l.path.as_path()),
            self.drills.as_ref().map(|d| d.path.as_path()),
            self.outline.as_ref().map(|o| o.path.as_path()),
        ];
        paths
            .into_iter()
            .flatten()
            .filter_map(Path::parent)
            .find(|p| !p.as_os_str().is_empty())
            .map(Path::to_path_buf)
    }

    /// The name of the file that is open for a job (none for the jobs that write).
    pub fn open_name(&self, job: Job) -> Option<String> {
        match job {
            Job::OpenLayer => self.layer.as_ref().map(|l| l.name.clone()),
            Job::OpenDrills => self.drills.as_ref().map(|d| d.name.clone()),
            Job::OpenDrillTools => (!self.base.drill_tools.is_empty())
                .then(|| board::file_name(Path::new(&self.base.drill_tools))),
            Job::OpenOutline => self.outline.as_ref().map(|o| o.name.clone()),
            Job::OpenMask => self.mask.as_ref().map(|m| m.name.clone()),
            Job::OpenMarks => self.marks_file.as_deref().map(board::file_name),
            _ => None,
        }
    }

    /// The sentence about what the reference points make of the work, in the language of the person.
    pub fn marks_fit_text(&self) -> Option<String> {
        self.fit_note.map(|f| {
            let (sx, sy, rot, worst) = (
                format!("{:.5}", f.scale_x),
                format!("{:.5}", f.scale_y),
                format!("{:.4}", f.rotation_deg),
                format!("{:.3}", f.worst_mm),
            );
            fill(
                Msg::MarksFit.tr(self.lang),
                &[sx.as_str(), sy.as_str(), rot.as_str(), worst.as_str()],
            )
        })
    }

    /// What the picture shows before the board is laid out: the files as they were read.
    fn raw_view(&self) -> View {
        View {
            drawing: self
                .layer
                .as_ref()
                .map(|l| l.drawing.clone())
                .unwrap_or_default(),
            holes: self
                .drills
                .as_ref()
                .map(|d| d.holes.clone())
                .unwrap_or_default(),
            outline: self
                .outline
                .as_ref()
                .map(|o| o.closed.clone())
                .unwrap_or_default(),
        }
    }

    /// The box of the picture: the copper, the holes, the outline and the paths.
    fn extent(&self) -> Option<((f64, f64), (f64, f64))> {
        let (mut lo, mut hi) = self.view.drawing.extent().unwrap_or((
            (f64::INFINITY, f64::INFINITY),
            (f64::NEG_INFINITY, f64::NEG_INFINITY),
        ));
        let mut put = |x: f64, y: f64, pad: f64| {
            lo = (lo.0.min(x - pad), lo.1.min(y - pad));
            hi = (hi.0.max(x + pad), hi.1.max(y + pad));
        };
        for h in &self.view.holes {
            put(h.x_mm, h.y_mm, h.diameter_mm / 2.0);
        }
        for q in self.view.outline.iter().flatten() {
            put(q.0, q.1, 0.0);
        }
        for q in self
            .passes
            .iter()
            .flat_map(|p| p.paths.iter().chain(p.open.iter()))
            .flatten()
        {
            put(q.0, q.1, 0.0);
        }
        (lo.0 <= hi.0 && lo.1 <= hi.1).then_some((lo, hi))
    }

    /// Shows the whole drawing in a picture of this size.
    pub fn fit(&mut self, width_px: f64, height_px: f64) {
        if let Some((lo, hi)) = self.extent() {
            self.viewport = Viewport::fit(lo, hi, width_px, height_px, 24.0);
        }
    }

    /// Lays the copper, the holes and the outline out together as the parameters say. Returns the board and the box of the whole panel.
    fn lay_all(&self, s: &Settings) -> Result<(Board, Bounds), String> {
        let none = Scene::default();
        let scene = match &self.layer {
            Some(l) => &l.scene,
            None => &none,
        };
        let holes: &[Hole] = match &self.drills {
            Some(d) => &d.holes,
            None => &[],
        };
        let outline: &[Loop] = match &self.outline {
            Some(o) => &o.closed,
            None => &[],
        };
        // the mask layer and the other copper layers of a job are loaded layers too: they count in the box of a board with no outline
        let mut others: Vec<Bounds> = self.mask.iter().map(|m| m.scene.bounds()).collect();
        others.extend(self.job_boxes.iter().copied());
        board::lay(scene, holes, outline, &others, s)
    }

    /// Keeps what the picture shows from a board that was laid out, and what the reference points make of it. Says why when the reference points cannot be used.
    fn show(&mut self, board: Board, whole: &Bounds, s: &Settings) -> Result<(), String> {
        let fit = s.transform(board::centre_of(whole));
        self.view = View {
            drawing: Drawing::new(&board.scene.shapes),
            holes: board.holes,
            outline: board.outline,
        };
        match fit {
            Ok((_, f)) => {
                self.fit_note = f.as_ref().map(MarksFit::of);
                Ok(())
            }
            Err(why) => {
                self.fit_note = None;
                Err(why)
            }
        }
    }

    /// Lays the files out again for the picture. Returns whether it could (the status says why not).
    pub fn refresh_view(&mut self) -> bool {
        if !self.has_work() {
            self.view = View::default();
            self.fit_note = None;
            return true;
        }
        let Some(settings) = self.ready_settings() else {
            return false;
        };
        let (board, whole) = match self.lay_all(&settings) {
            Ok(b) => b,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        match self.show(board, &whole, &settings) {
            Ok(()) => {
                self.stale = false;
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// After a file was opened or taken away: the picture and, when the copper has paths, the paths are worked out again. `opened` is what the window says unless something is wrong.
    fn settle(&mut self, opened: Status) {
        self.view = self.raw_view();
        self.status = Status::Ready;
        let done = if self.layer.is_some() && !self.passes.is_empty() {
            self.compute()
        } else {
            self.refresh_view()
        };
        if done && !self.status.is_problem() {
            self.status = opened;
        }
    }

    /// Opens the first copper layer of the job of a project, and says when the programs kept in it are out of date. The old layer stays open when the job cannot be used.
    pub fn open_project(&mut self, path: &Path) -> bool {
        // the mark is taken before the layers are read: what is saved after it is not written over
        let read = suiteview::view(path, eh3dfile::KIT.branch).and_then(|view| {
            let layers = eh3dfile::copper_layers(path)?;
            Ok((view.own_hash, layers, suite::state(&eh3dfile::KIT, path)?))
        });
        let (mark, layers, state) = match read {
            Ok(found) => found,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        let before = (
            self.project.take(),
            std::mem::take(&mut self.job_layers),
            self.job_index.take(),
        );
        self.project = Some(path.to_path_buf());
        self.job_layers = layers;
        self.pending = None;
        if !self.choose_job_layer(0) {
            (self.project, self.job_layers, self.job_index) = before;
            return false;
        }
        self.seen = mark;
        self.changed = None;
        let name = board::file_name(path);
        if state.out_of_date {
            self.status = Status::ProjectStale { name };
        } else if !self.status.is_problem() {
            self.status = Status::ProjectOpened {
                name,
                layers: self.job_layers.len(),
            };
        }
        true
    }

    /// Works with the copper layer of the job at `index`.
    pub fn choose_job_layer(&mut self, index: usize) -> bool {
        let (Some(project), Some(file)) = (self.project.clone(), self.job_layers.get(index)) else {
            return false;
        };
        let name = file.file_name().to_string();
        let read_one = |file: &JobFile| {
            scratch_copy(file).and_then(|(dir, copy)| {
                let layer = read_layer(&copy, &self.base);
                let _ = fs::remove_dir_all(&dir);
                layer
            })
        };
        // the other layers of the job place the board too: every program of a job with no outline shares one box
        let read = read_one(file).and_then(|layer| {
            let others = self
                .job_layers
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != index)
                .map(|(_, f)| read_one(f).map(|l| l.scene.bounds()))
                .collect::<Result<Vec<_>, _>>()?;
            Ok((layer, others))
        });
        match read {
            Ok((mut layer, others)) => {
                // the programs are suggested next to the project, with the name of the layer
                layer.path = project.with_file_name(name);
                self.job_boxes = others;
                self.take_layer(layer);
                self.job_index = Some(index);
                self.pending = None;
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Reads again the project that another program saved, with the same copper layer when the job still has it.
    pub fn reopen_project(&mut self) -> bool {
        let Some(path) = self.changed.take() else {
            return false;
        };
        let layer = self
            .job_index
            .and_then(|i| self.job_layers.get(i))
            .map(|f| f.rel.clone());
        if !self.open_project(&path) {
            self.changed = Some(path);
            return false;
        }
        let at = self
            .job_layers
            .iter()
            .position(|f| Some(&f.rel) == layer.as_ref());
        if let Some(at) = at.filter(|at| Some(*at) != self.job_index) {
            self.choose_job_layer(at);
        }
        true
    }

    /// What writing the program into the project would take away: its signature, or the one of the branch of this program. Refused when another
    /// program saved the project since the mark `seen` was taken.
    fn signature_warnings(project: &Path, seen: Option<&str>) -> Result<Vec<Said>, String> {
        suiteview::warnings(project, Some(project), seen, eh3dfile::KIT.branch)
    }

    /// The mark of the project as it is now.
    fn mark_of(project: &Path) -> Option<String> {
        suiteview::view(project, eh3dfile::KIT.branch)
            .ok()
            .and_then(|view| view.own_hash)
    }

    /// A write that failed. When the reason is that another program saved the project, it is said in the language of the window and
    /// the window offers to read it again or to save under another name.
    fn refused(&mut self, project: &Path, why: String) {
        if suiteview::is_changed_refusal(&why) {
            self.changed = Some(project.to_path_buf());
            self.status = Status::ProjectChanged {
                name: project
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            };
        } else {
            self.status = Status::Failed(why);
        }
    }

    /// The person closed the notice of a project that another program saved: nothing is read and nothing is written.
    pub fn dismiss_changed(&mut self) {
        self.changed = None;
    }

    /// Keeps the program in a copy of the project under another name, with every branch as it is now: the way out when another program saved
    /// the project meanwhile. A file that is there is never written over.
    pub fn save_project_as(&mut self, target: &Path) -> bool {
        let Some(from) = self.project.clone() else {
            self.status = Status::NoProject;
            return false;
        };
        let target = suiteview::with_extension(target);
        if !suiteview::is_project(&target) {
            self.status = Status::Failed(S::NeedExtension.tr(self.lang.code()).to_string());
            return false;
        }
        if target.exists() {
            let name = target.display().to_string();
            self.status = Status::Failed(fill(Msg::ProjectExists.tr(self.lang), &[name.as_str()]));
            return false;
        }
        if let Err(why) = suiteview::copy_project(&from, &target) {
            self.status = Status::Failed(why);
            return false;
        }
        let before = self.seen.clone();
        self.project = Some(target.clone());
        self.seen = Self::mark_of(&target);
        if self.save_project() || self.pending.is_some() {
            return true;
        }
        // a copy that could not be written to is not left behind
        let _ = fs::remove_file(&target);
        self.project = Some(from);
        self.seen = before;
        self.changed = None;
        false
    }

    /// Keeps the program of the layer of the job in the project, but asks first (`pending`) when writing would remove a signature: nothing is written until
    /// [`Window::confirm_save`].
    pub fn save_project(&mut self) -> bool {
        self.pending = None;
        self.changed = None;
        let (Some(project), Some(_)) = (
            self.project.clone(),
            self.job_index.and_then(|i| self.job_layers.get(i)),
        ) else {
            self.status = Status::NoProject;
            return false;
        };
        match Self::signature_warnings(&project, self.seen.as_deref()) {
            Ok(asked) if asked.is_empty() => self.write_project(),
            Ok(asked) => {
                self.pending = Some(asked);
                false
            }
            Err(why) => {
                self.refused(&project, why);
                false
            }
        }
    }

    /// The person agreed: the program is written. Nothing happens when nothing was asked.
    pub fn confirm_save(&mut self) -> bool {
        self.pending.take().is_some() && self.write_project()
    }

    /// The person did not agree: the project stays as it is.
    pub fn cancel_save(&mut self) {
        self.pending = None;
    }

    /// Makes the G-code of the layer of the job and keeps it in the branch `isocam/` of the project. What stops an export stops this too.
    fn write_project(&mut self) -> bool {
        let file = self.job_index.and_then(|i| self.job_layers.get(i)).cloned();
        let (Some(project), Some(file)) = (self.project.clone(), file) else {
            self.status = Status::NoProject;
            return false;
        };
        let name = eh3dfile::result_name(&self.job_layers, &file, "nc");
        let dir = match eh3dfile::scratch_dir() {
            Ok(dir) => dir,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        let out = dir.join(&name);
        let made = self.export(&out);
        let bytes = if made { fs::read(&out).ok() } else { None };
        let _ = fs::remove_dir_all(&dir);
        let Some(bytes) = bytes else {
            return false;
        };
        // the person may have taken long to answer, and the program takes time to make: the write looks at the project again
        let seen = self.seen.clone().unwrap_or_default();
        match eh3dfile::save_program_since(&project, &seen, &file, &name, bytes) {
            Ok(said) => {
                // a signature that the write removed is told in the words of the window
                let (words, other) = eh3d_project::suiteview::notices(&said);
                self.notes
                    .extend(words.iter().map(|w| w.text(self.lang.code())));
                self.notes.extend(other);
                self.seen = Self::mark_of(&project);
                self.status = Status::ProjectSaved { file: name };
                true
            }
            Err(why) => {
                self.refused(&project, why);
                false
            }
        }
    }

    fn take_layer(&mut self, layer: Layer) {
        self.layer = Some(layer);
        self.passes.clear();
        self.unfixed = 0;
        self.joined = 0;
        self.stale = false;
        self.view = self.raw_view();
        self.compute();
    }

    /// Opens a Gerber layer and works out the paths with the parameters. The layer stays closed (and the old one open) when it cannot be read. A `.eh3d` project opens the copper of
    /// its job.
    pub fn open(&mut self, path: &Path) -> bool {
        if suite::is_project(path) {
            return self.open_project(path);
        }
        match read_layer(path, &self.base) {
            Ok(layer) => {
                self.project = None;
                self.job_layers.clear();
                self.job_index = None;
                self.job_boxes.clear();
                self.pending = None;
                self.changed = None;
                self.seen = None;
                self.layer = Some(layer);
                self.passes.clear();
                self.unfixed = 0;
                self.joined = 0;
                self.stale = false;
                self.view = self.raw_view();
                self.compute();
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Opens a drill file (Excellon) and shows its holes. It is refused when it is not a drill file.
    pub fn open_drills(&mut self, path: &Path) -> bool {
        self.format_ask = None;
        match board::read_drill_file_in(path, &self.base, self.drill_units.units(), self.lang) {
            Ok(d) => {
                let opened = Status::HolesOpened {
                    name: d.name.clone(),
                    holes: d.holes.len(),
                    tools: d.tools(),
                };
                self.notes = d.notes.clone();
                self.drills = Some(d);
                self.refused_drills = None;
                self.settle(opened);
                true
            }
            Err(why) => {
                // a file that does not say how its numbers are written is not guessed: the person is asked
                if why.contains(crate::drill::FORMAT_NEEDED) {
                    self.format_ask = Some(path.to_path_buf());
                }
                self.refused_drills = Some(path.to_path_buf());
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Chooses the list of drill tools that gives the diameters a drill file does not say. A list that cannot be read is refused and the one before it stays; the
    /// drill file that is open, or the one that was refused, is read again with the new list.
    pub fn load_drill_tools(&mut self, path: &Path) -> bool {
        let mut probe = self.base.clone();
        probe.drill_tools = path.to_string_lossy().into_owned();
        let tools = match drill_tools::load(&probe, self.lang) {
            Ok(list) => list.map_or(0, |l| l.diameters.len()),
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        self.base.drill_tools = probe.drill_tools;
        let open = self.drills.as_ref().map(|d| d.path.clone());
        match self.refused_drills.clone().or(open) {
            Some(drills) => self.read_drills_again(&drills),
            None => self.status = Status::ToolListLoaded(tools),
        }
        true
    }

    /// Looks at a list of drill tools without loading it: its first lines and what they give with the columns and the units in use. Nothing changes until
    /// [`Window::confirm_drill_tools`].
    pub fn preview_drill_tools(&mut self, path: &Path) -> bool {
        let text = match board::read_text(path, &self.base) {
            Ok(text) => text,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        let lines = text
            .lines()
            .take(PREVIEW_LINES)
            .map(|l| l.chars().take(PREVIEW_WIDTH).collect())
            .collect();
        self.tool_preview = Some(ToolPreview {
            path: path.to_path_buf(),
            name: board::file_name(path),
            units: self.base.drill_tools_units,
            tool_column: self.base.drill_tools_tool_column,
            diameter_column: self.base.drill_tools_diameter_column,
            lines,
            read: Ok(Vec::new()),
            text,
            lang: self.lang,
        });
        self.read_preview();
        true
    }

    /// Changes the units and the columns of the list that is being looked at. A column is from 1 to [`drill_tools::MAX_COLUMN`].
    pub fn set_preview_columns(&mut self, units: Unit, tool_column: usize, diameter_column: usize) {
        let Some(p) = &mut self.tool_preview else {
            return;
        };
        let tool_column = tool_column.clamp(1, drill_tools::MAX_COLUMN);
        let diameter_column = diameter_column.clamp(1, drill_tools::MAX_COLUMN);
        if (p.units, p.tool_column, p.diameter_column) != (units, tool_column, diameter_column) {
            (p.units, p.tool_column, p.diameter_column) = (units, tool_column, diameter_column);
            self.read_preview();
        }
    }

    /// Reads the preview again when the language of the window changed.
    pub fn refresh_preview_language(&mut self) {
        if self
            .tool_preview
            .as_ref()
            .is_some_and(|p| p.lang != self.lang)
        {
            self.read_preview();
        }
    }

    fn preview_settings(&self, p: &ToolPreview) -> Settings {
        let mut s = self.base.clone();
        s.drill_tools = p.path.to_string_lossy().into_owned();
        s.drill_tools_units = p.units;
        s.drill_tools_tool_column = p.tool_column;
        s.drill_tools_diameter_column = p.diameter_column;
        s
    }

    fn read_preview(&mut self) {
        let Some(mut p) = self.tool_preview.take() else {
            return;
        };
        p.lang = self.lang;
        p.read = drill_tools::ToolList::parse(&p.text, &self.preview_settings(&p), self.lang)
            .map(|list| list.diameters.into_iter().collect());
        self.tool_preview = Some(p);
    }

    /// Loads the list that was looked at, with the columns and the units chosen. A list that cannot be read that way is not loaded and stays in the preview.
    pub fn confirm_drill_tools(&mut self) -> bool {
        let Some(p) = self.tool_preview.take() else {
            return false;
        };
        if p.read.is_err() {
            self.tool_preview = Some(p);
            return false;
        }
        let before = self.base.clone();
        self.base = self.preview_settings(&p);
        self.base.drill_tools = before.drill_tools.clone();
        if !self.load_drill_tools(&p.path) {
            self.base = before;
            return false;
        }
        true
    }

    /// Leaves the list that was looked at: nothing changes.
    pub fn cancel_drill_tools(&mut self) {
        self.tool_preview = None;
    }

    /// Takes the list of drill tools away; the drill file that is open is read again without it.
    pub fn clear_drill_tools(&mut self) {
        self.base.drill_tools.clear();
        match self.drills.as_ref().map(|d| d.path.clone()) {
            Some(drills) => self.read_drills_again(&drills),
            None => self.status = Status::Ready,
        }
    }

    /// Reads a drill file after the list of drill tools changed. Holes read with another list do not stay when it is refused.
    fn read_drills_again(&mut self, path: &Path) {
        if !self.open_drills(path) {
            let why = std::mem::replace(&mut self.status, Status::Ready);
            self.clear_drills();
            self.status = why;
            self.refused_drills = Some(path.to_path_buf());
        }
    }

    /// Opens the outline of the board (a Gerber outline layer, a DXF drawing or a plot file).
    pub fn open_outline(&mut self, path: &Path) -> bool {
        match board::read_outline_file(path, &self.base) {
            Ok(o) => {
                let opened = Status::OutlineOpened {
                    name: o.name.clone(),
                    paths: o.closed.len(),
                    open_runs: o.open_runs,
                };
                self.notes.clear();
                if o.flashes > 0 {
                    self.notes.push(fill(
                        Msg::NoteOutlineFlashes.tr(self.lang),
                        &[o.flashes.to_string().as_str()],
                    ));
                }
                self.outline = Some(o);
                self.settle(opened);
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Opens a solder mask layer; the openings of the mask then follow it instead of the pads of the copper.
    pub fn open_mask(&mut self, path: &Path) -> bool {
        match read_layer(path, &self.base) {
            Ok(layer) => {
                let opened = Status::MaskOpened {
                    name: layer.name.clone(),
                    shapes: layer.scene.shapes.len(),
                };
                self.notes = layer.scene.notes.clone();
                self.mask = Some(layer);
                self.settle_mask(opened);
                true
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Reads a table of reference points (one pair on each row) and uses it. A file with no pairs, or with pairs that cannot be fitted, is refused.
    pub fn load_marks(&mut self, path: &Path) -> bool {
        let name = board::file_name(path);
        let text = match board::read_text(path, &self.base) {
            Ok(t) => t,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        let rows: Vec<String> = board::mark_rows(&text)
            .into_iter()
            .map(str::to_string)
            .collect();
        if rows.is_empty() {
            self.status = Status::NoMarks(name);
            return false;
        }
        let mut probe = self.base.clone();
        for row in &rows {
            if let Err(why) = probe.set("fiducial", row) {
                self.status = Status::Failed(format!("{name}: {why}"));
                return false;
            }
        }
        if let Err(why) = probe.transform((0.0, 0.0)) {
            self.status = Status::Failed(format!("{name}: {why}"));
            return false;
        }
        let count = rows.len();
        self.marks = rows;
        self.marks_file = Some(path.to_path_buf());
        self.notes.clear();
        self.settle(Status::MarksLoaded(count));
        true
    }

    /// Reads a configuration file, the same as `--config` of the command line: its settings become the parameters of the window.
    pub fn open_settings(&mut self, path: &Path) -> bool {
        let settings = board::read_text(path, &self.base).and_then(|text| {
            Settings::parse(&text).map_err(|why| format!("{}: {why}", path.display()))
        });
        let settings = match settings {
            Ok(s) => s,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        self.fields = default_fields(&settings);
        self.mirror = settings.mirror;
        self.plot_outline = settings.plot_outline;
        self.base = settings;
        self.stale = true;
        self.notes.clear();
        // a drill file is read by the settings (its number format): it is read again
        if let Some(drills) = self.drills.as_ref().map(|d| d.path.clone()) {
            if !self.open_drills(&drills) {
                self.drills = None;
                return false;
            }
        }
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        self.settle(Status::SettingsOpened(name));
        true
    }

    /// Opens a file by what it is: a drill file, an outline (a DXF drawing, a plot file or an outline layer) or else a copper layer.
    pub fn open_dropped(&mut self, path: &Path) -> bool {
        if suite::is_project(path) {
            return self.open_project(path);
        }
        if board::extension(path).eq_ignore_ascii_case("cfg") {
            return self.open_settings(path);
        }
        let text = match board::read_text(path, &self.base) {
            Ok(t) => t,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        match filetype::detect(&text) {
            filetype::FileKind::Excellon => self.open_drills(path),
            filetype::FileKind::Hpgl | filetype::FileKind::Dxf => self.open_outline(path),
            _ if matches!(board::extension(path).as_str(), "gko" | "gm1" | "gml") => {
                self.open_outline(path)
            }
            _ => self.open(path),
        }
    }

    /// Takes the drill file away.
    pub fn clear_drills(&mut self) {
        self.drills = None;
        self.refused_drills = None;
        self.notes.clear();
        self.settle(Status::Ready);
    }

    /// Takes the outline away.
    pub fn clear_outline(&mut self) {
        self.outline = None;
        self.notes.clear();
        self.settle(Status::Ready);
    }

    /// Takes the solder mask layer away (the openings follow the pads of the copper again).
    pub fn clear_mask(&mut self) {
        self.mask = None;
        self.notes.clear();
        self.settle_mask(Status::Ready);
    }

    /// The mask layer counts in the box of a board with no outline: what is shown is worked out again when it comes or goes.
    fn settle_mask(&mut self, said: Status) {
        if self.has_work() {
            self.settle(said);
        } else {
            self.status = said;
        }
    }

    /// Takes the reference points away.
    pub fn clear_marks(&mut self) {
        self.marks.clear();
        self.marks_file = None;
        self.fit_note = None;
        self.notes.clear();
        self.settle(Status::Ready);
    }

    /// Does what a window of files was asked for with the file the person chose. A file that is there is written over only after the person says so
    /// ([`Window::confirm_overwrite`]).
    pub fn run_job(&mut self, job: Job, path: &Path) -> bool {
        let writes = matches!(
            job,
            Job::ExportPaths | Job::ExportDrills | Job::ExportRoute | Job::ExportMask
        );
        if writes && path.is_file() && self.output_allowed(path) {
            self.status = Status::Exists(board::file_name(path));
            self.overwrite = Some((job, path.to_path_buf()));
            return true;
        }
        self.do_job(job, path)
    }

    /// The person said yes to writing over the file that was asked about.
    pub fn confirm_overwrite(&mut self) -> bool {
        match self.overwrite.take() {
            Some((job, path)) => self.do_job(job, &path),
            None => false,
        }
    }

    /// The person said no: nothing is written.
    pub fn cancel_overwrite(&mut self) {
        self.overwrite = None;
        self.status = Status::Ready;
    }

    fn do_job(&mut self, job: Job, path: &Path) -> bool {
        match job {
            Job::OpenLayer => self.open(path),
            Job::OpenDrills => self.open_drills(path),
            Job::OpenDrillTools => self.preview_drill_tools(path),
            Job::OpenOutline => self.open_outline(path),
            Job::OpenMask => self.open_mask(path),
            Job::OpenMarks => self.load_marks(path),
            Job::ExportPaths => self.export(path),
            Job::ExportDrills => self.export_drills(path),
            Job::ExportRoute => self.export_route(path),
            Job::ExportMask => self.export_mask(path),
            Job::SaveProjectAs => self.save_project_as(path),
        }
    }

    /// What stops the paths being written: copper that is not drawn, or places where the tool does not fit. The box "write anyway" lifts it.
    fn blocker(&self) -> Option<Status> {
        if self.force {
            return None;
        }
        let notes = self.layer.as_ref().map(|l| l.scene.notes.clone())?;
        if !notes.is_empty() {
            return Some(Status::NotDrawn(notes.join("; ")));
        }
        // a layer whose reader found errors or doubts, or holes left out of the drill file: the paths cannot be trusted, as the command line says
        let unchecked = self.unchecked();
        if !unchecked.is_empty() {
            return Some(Status::Unchecked(unchecked.join("; ")));
        }
        if self.joined > 0 {
            return Some(Status::Joined(self.joined));
        }
        (self.unfixed > 0).then_some(Status::Gaps(self.unfixed))
    }

    /// Works out the paths of the layer with the parameters (and shows the board as it is laid out). Returns whether it could. With no layer only the picture is laid out again.
    pub fn compute(&mut self) -> bool {
        if !self.has_work() {
            self.status = Status::NoLayer;
            return false;
        }
        if self.layer.is_none() {
            self.passes.clear();
            self.unfixed = 0;
            self.joined = 0;
            return self.refresh_view();
        }
        let Some(settings) = self.ready_settings() else {
            return false;
        };
        self.dry_run = None;
        self.toolpath = None;
        let (board, whole) = match self.lay_all(&settings) {
            Ok(b) => b,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        let built = build(&board.scene, &settings).and_then(|(passes, unfixed, joined)| {
            board::move_passes(&passes, &settings, &whole)
                .map(|(moved, _)| (moved, unfixed, joined))
        });
        let shown = self.show(board, &whole, &settings);
        match (built, shown) {
            (Ok((passes, unfixed, joined)), Ok(())) => {
                self.passes = passes;
                self.unfixed = unfixed;
                self.joined = joined;
                self.stale = false;
                self.status = self.blocker().unwrap_or_else(|| self.computed_status());
                if self.toolpath_on {
                    self.rebuild_toolpath(&settings);
                }
                true
            }
            (Err(why), _) | (_, Err(why)) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// The sentence for paths that are worked out and nothing stops: how many passes and paths and how much cut.
    fn computed_status(&self) -> Status {
        Status::Computed {
            passes: self.passes.len(),
            paths: self.passes.iter().map(|p| p.cuts().len()).sum(),
            cut_mm: self
                .passes
                .iter()
                .flat_map(Pass::cuts)
                .map(|c| c.length_mm())
                .sum(),
        }
    }

    /// Switches "write anyway" on or off; the sentence of the status follows when paths are shown.
    pub fn set_force(&mut self, force: bool) {
        self.force = force;
        if self.layer.is_some() && !self.passes.is_empty() && !self.stale {
            self.status = self.blocker().unwrap_or_else(|| self.computed_status());
        }
    }

    /// Switches the picture of the path of the tool on or off. Switching it on works the paths out first when they are out of date.
    pub fn set_toolpath(&mut self, on: bool) {
        self.toolpath_on = on;
        if !on {
            self.toolpath = None;
        } else if self.layer.is_some() && (self.stale || self.passes.is_empty()) {
            self.compute();
        } else if self.layer.is_some() && self.toolpath.is_none() {
            if let Some(settings) = self.ready_settings() {
                self.rebuild_toolpath(&settings);
            }
        }
    }

    /// Walks the G-code the paths would be written as and keeps its strokes for the picture.
    fn rebuild_toolpath(&mut self, settings: &Settings) {
        match board::gcode_program(&self.passes, settings, true) {
            Ok((g, _)) => self.toolpath = Some(toolpath::trace(&g)),
            Err(why) => {
                self.toolpath = None;
                self.status = Status::Failed(why);
            }
        }
    }

    /// A dry run of the G-code the paths would be written as, with the speed of the rapid moves and the limits of the machine of the parameters: its time, the box it moves in and
    /// its findings, kept in `dry_run`. The paths are worked out again first when the parameters changed; nothing is written, and what the machine limits refuse is a finding here.
    pub fn simulate(&mut self) -> bool {
        if self.layer.is_none() {
            self.status = Status::NoLayer;
            return false;
        }
        if (self.stale || self.passes.is_empty()) && !self.compute() {
            return false;
        }
        if let Some(block) = self.blocker() {
            self.status = block;
            return false;
        }
        let Some(settings) = self.ready_settings() else {
            return false;
        };
        let program = match board::gcode_program(&self.passes, &settings, true) {
            Ok((g, _)) => g,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        let report =
            simulate::run_checked(&program, settings.rapid_mm_min, &settings.machine_limits());
        self.status = Status::Simulated {
            moves: report.moves,
            findings: report.warnings.len(),
        };
        self.dry_run = Some(report);
        true
    }

    /// The result of the dry run, in the language of the person; none before a dry run or after the paths were worked out again.
    pub fn dry_run_text(&self) -> Option<String> {
        self.dry_run
            .as_ref()
            .filter(|_| !self.stale)
            .map(|r| r.text(self.lang.code(), &|mm| format!("{mm:.3} mm")))
    }

    /// The name suggested for the file of a job that writes, next to the file it comes from; none when the file it comes from is not open.
    pub fn suggested_output_for(&self, job: Job) -> Option<PathBuf> {
        let beside = |path: &Path, tail: &str, ext: &str| {
            let stem = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "board".to_string());
            path.with_file_name(format!("{stem}{tail}.{ext}"))
        };
        match job {
            Job::ExportPaths => self.layer.as_ref().map(|l| l.path.with_extension("nc")),
            Job::ExportDrills => self
                .drills
                .as_ref()
                .map(|d| beside(d.path.as_path(), "-out", "ncd")),
            Job::ExportRoute => self
                .outline
                .as_ref()
                .map(|o| beside(o.path.as_path(), "-cut", "ncd")),
            Job::ExportMask => self
                .layer
                .as_ref()
                .map(|l| beside(l.path.as_path(), "-mask", "gts")),
            Job::SaveProjectAs => self
                .project
                .as_ref()
                .map(|p| beside(p.as_path(), "-isocam", "eh3d")),
            _ => None,
        }
    }

    /// The name suggested for the file of the paths: the name of the layer with `.nc`, next to it.
    pub fn suggested_output(&self) -> Option<PathBuf> {
        self.suggested_output_for(Job::ExportPaths)
    }

    /// The files the work reads: an output may not be one of them, or it would be destroyed.
    fn inputs(&self) -> Vec<PathBuf> {
        let mut v = Vec::new();
        v.extend(self.layer.as_ref().map(|l| l.path.clone()));
        v.extend(self.drills.as_ref().map(|d| d.path.clone()));
        v.extend(self.outline.as_ref().map(|o| o.path.clone()));
        v.extend(self.mask.as_ref().map(|m| m.path.clone()));
        v.extend(self.marks_file.clone());
        v.extend(self.project.clone());
        v.extend(
            [
                &self.base.heightmap_file,
                &self.base.crib_file,
                &self.base.drill_tools,
            ]
            .into_iter()
            .filter(|p| !p.is_empty())
            .map(PathBuf::from),
        );
        v
    }

    /// Whether a file may be written there: it may not be one of the files that are open, nor a `.eh3d` project. Says so when it may not.
    fn output_allowed(&mut self, out: &Path) -> bool {
        let inputs = self.inputs();
        let refs: Vec<&Path> = inputs.iter().map(PathBuf::as_path).collect();
        if board::extension(out) == "eh3d" || board::is_input(out, &refs) {
            self.status = Status::SameFile;
            false
        } else {
            true
        }
    }

    /// Writes a file and says where.
    fn write_out(&mut self, out: &Path, text: String) -> bool {
        match crate::gcode::write_program(out, text.as_bytes()) {
            Ok(()) => {
                self.status = Status::Exported {
                    file: board::file_name(out),
                };
                true
            }
            Err(e) => {
                self.status = Status::Failed(format!("{}: {e}", out.display()));
                false
            }
        }
    }

    /// Writes the paths: G-code, or HP-GL for a name that ends in `.plt` and a DXF drawing for `.dxf`. They are worked out again first when the parameters changed.
    pub fn export(&mut self, out: &Path) -> bool {
        if self.layer.is_none() {
            self.status = Status::NoLayer;
            return false;
        }
        if (self.stale || self.passes.is_empty()) && !self.compute() {
            return false;
        }
        if !self.output_allowed(out) {
            return false;
        }
        const KINDS: [&str; 11] = [
            "nc", "ngc", "gcode", "gc", "tap", "cnc", "dxf", "plt", "hpgl", "hp", "hgl",
        ];
        if !KINDS.contains(&board::extension(out).as_str()) {
            self.status = Status::Failed(fill(
                Msg::OutputKind.tr(self.lang),
                &[board::file_name(out).as_str(), KINDS.join(", ").as_str()],
            ));
            return false;
        }
        if let Some(block) = self.blocker() {
            self.status = block;
            return false;
        }
        let Some(settings) = self.ready_settings() else {
            return false;
        };
        match self.render_paths(&settings, out) {
            Ok((text, warnings)) => {
                let written = self.write_out(out, text);
                // written with `force` although it breaks a limit of the machine: said, never silently
                if written && !warnings.is_empty() {
                    self.notes = warnings;
                }
                written
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// What to tell when the plots of this board are moved: the other files of the same board stay where they are.
    fn plot_moved(&self, s: &Settings, whole: &eh3d_gerberviewer::scene::Bounds) -> Option<String> {
        board::plot_shift(s, whole).map(|(x, y)| {
            fill(
                Msg::NotePlotMoved.tr(self.lang),
                &[format!("{x:.3}").as_str(), format!("{y:.3}").as_str()],
            )
        })
    }

    /// The text of the file of the paths for its name.
    fn render_paths(&self, s: &Settings, out: &Path) -> Result<(String, Vec<String>), String> {
        let Some(layer) = &self.layer else {
            return Err(String::new());
        };
        match board::extension(out).as_str() {
            "plt" | "hpgl" | "hp" | "hgl" => {
                let (laid, whole) = self.lay_all(s)?;
                let mut warnings = Vec::new();
                if let Some(why) =
                    board::plot_outside_table(&self.passes, s, &whole, &laid.outline)?
                {
                    if !self.force {
                        return Err(why);
                    }
                    warnings.push(why);
                }
                let text = board::isolation_plot(&self.passes, s, &whole, &laid.outline)?;
                warnings.extend(self.plot_moved(s, &whole));
                Ok((text, warnings))
            }
            "dxf" => {
                let mut warnings = Vec::new();
                if let Err(why) = crate::machine::check_passes(&self.passes, &s.machine_limits()) {
                    if !self.force {
                        return Err(why);
                    }
                    warnings.push(why);
                }
                Ok((
                    dxf::write_with_arcs(&self.passes, s.arc_fit_tolerance_mm)?,
                    warnings,
                ))
            }
            _ => {
                let (g, warnings) = board::gcode_program(&self.passes, s, self.force)?;
                Ok((format!("{}{g}", gcode_header(layer, s)), warnings))
            }
        }
    }

    /// What the person should look at before the job, in the language of the window: the report of the job with its tools set against the table of the crib when `crib` is given,
    /// the dry run of the program and the places where the tool does not fit. The paths are worked out again first when the parameters changed. None when there is no layer or the
    /// paths cannot be worked out.
    pub fn report_text(&mut self, crib: Option<&[crate::crib::CribTool]>) -> Option<String> {
        if self.layer.is_none() {
            self.status = Status::NoLayer;
            return None;
        }
        if (self.stale || self.passes.is_empty()) && !self.compute() {
            return None;
        }
        let settings = self.ready_settings()?;
        let parts = match self.lay_all(&settings) {
            Ok((board, _)) => self.not_checked(&board),
            Err(why) => {
                self.status = Status::Failed(why);
                return None;
            }
        };
        match crate::report::job_report(&self.passes, &settings, self.unfixed, crib) {
            Ok(mut r) => {
                r.not_checked = parts.len();
                let mm = |v: f64| format!("{v:.3} mm");
                let mut text = r.text(self.lang, &mm);
                if let Ok(Some(a)) = board::arc_comparison(&self.passes, &settings) {
                    text.push_str(&a.note(self.lang, settings.arc_fit_tolerance_mm));
                    text.push('\n');
                }
                Some(text)
            }
            Err(why) => {
                self.status = Status::Failed(why);
                None
            }
        }
    }

    /// What the readers lost or doubted of the open files (the layer and the drill file), without the copper that is not drawn.
    fn unchecked(&self) -> Vec<String> {
        let mut parts: Vec<String> = self.layer.iter().filter_map(|l| l.unread.clone()).collect();
        parts.extend(
            self.drills
                .iter()
                .flat_map(|d| &d.notes)
                .filter(|n| crate::report::leaves_out(n))
                .cloned(),
        );
        parts.extend(self.outline.iter().filter_map(|o| o.unread.clone()));
        parts
    }

    /// Everything of the open files that a check cannot look at, as the command line counts it.
    fn not_checked(&self, board: &Board) -> Vec<String> {
        let mut parts = self.unchecked();
        parts.extend(board.scene.notes.iter().cloned());
        parts
    }

    /// The checks of the layer as the command line makes them (`check` and `drc`), in the language of the window: the summary first and then one line for each finding with its place.
    pub fn checks_text(&mut self) -> Option<String> {
        if self.layer.is_none() {
            self.status = Status::NoLayer;
            return None;
        }
        let settings = self.ready_settings()?;
        let found = self.lay_all(&settings).and_then(|(board, _)| {
            let mut c = crate::report::checks(&board, &settings)?;
            c.not_checked = self.not_checked(&board);
            let files = self.layer.as_ref().map(|l| crate::rules::MaskFiles {
                pads: &l.pads,
                mask: self.mask.as_ref().map(|m| &m.scene),
            });
            c.add_design_rules(&board, files, &settings)?;
            Ok(c)
        });
        match found {
            Ok(c) => {
                let mut text = c.text(self.lang);
                for d in c.details.iter().chain(&c.not_checked) {
                    text.push_str("\n  ");
                    text.push_str(d);
                }
                Some(text)
            }
            Err(why) => {
                self.status = Status::Failed(why);
                None
            }
        }
    }

    /// The button of the checks: keeps what `checks_text` says, to be shown.
    pub fn run_checks(&mut self) -> bool {
        self.told = self.checks_text().map(|text| (Msg::RunChecks, text));
        self.told.is_some()
    }

    /// The button of the report: the report of the job, with its tools set against the crib file of the settings when there is one, and the checks, as the command `report` does.
    pub fn run_report(&mut self) -> bool {
        self.told = None;
        let file = self.base.crib_file.clone();
        let crib = if file.is_empty() {
            None
        } else {
            match board::read_text(Path::new(&file), &self.base)
                .and_then(|text| crate::crib::parse(&text).map_err(|e| format!("{file}: {e}")))
            {
                Ok(tools) => Some(tools),
                Err(why) => {
                    self.status = Status::Failed(why);
                    return false;
                }
            }
        };
        let Some(mut text) = self.report_text(crib.as_deref()) else {
            return false;
        };
        let Some(checks) = self.checks_text() else {
            return false;
        };
        text.push_str(&checks);
        self.told = Some((Msg::RunReport, text));
        true
    }

    /// Writes the holes of the drill file as the command line does: turned, repeated on a panel and corrected as the parameters say, with the holes that hold the board when that is
    /// asked, as a drill file or (for a name that ends in `.plt`) as a plot with a pen for each drill.
    pub fn export_drills(&mut self, out: &Path) -> bool {
        if self.drills.is_none() {
            self.status = Status::NeedDrills;
            return false;
        }
        let Some(settings) = self.ready_settings() else {
            return false;
        };
        if !self.output_allowed(out) {
            return false;
        }
        // a drill file with holes or slots left out would be drilled short of them: written only with the box that forces it
        let left_out: Vec<String> = self
            .drills
            .iter()
            .flat_map(|d| &d.notes)
            .filter(|n| crate::report::leaves_out(n))
            .cloned()
            .collect();
        let mut left_out = left_out;
        left_out.extend(self.outline.iter().filter_map(|o| o.unread.clone()));
        if !self.force && !left_out.is_empty() {
            self.status = Status::Unchecked(left_out.join("; "));
            return false;
        }
        let (laid, whole) = match self.lay_all(&settings) {
            Ok(b) => b,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        let plot = matches!(
            board::extension(out).as_str(),
            "plt" | "hpgl" | "hp" | "hgl"
        );
        match board::drills_job(laid.holes, &whole, &settings, self.align, plot) {
            Ok(job) => match job.outside_table {
                Some(why) if !self.force => {
                    self.status = Status::Failed(why);
                    false
                }
                outside => {
                    let written = self.write_out(out, job.text);
                    let mut notes: Vec<String> = outside.into_iter().collect();
                    notes.extend(self.plot_moved(&settings, &whole).filter(|_| plot));
                    if written && !notes.is_empty() {
                        self.notes = notes;
                    }
                    written
                }
            },
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }

    /// Writes the cut round the board, with the bridges the parameters ask for, as a routing file or (for a name that ends in `.plt`) as a plot. A path too short for a bridge is
    /// said, because the piece would not be held.
    pub fn export_route(&mut self, out: &Path) -> bool {
        if self.outline.is_none() {
            self.status = Status::NeedOutline;
            return false;
        }
        let Some(settings) = self.ready_settings() else {
            return false;
        };
        if !self.output_allowed(out) {
            return false;
        }
        // an outline that was not read whole is cut only with the box that forces it
        if let Some(why) = self.outline.as_ref().and_then(|o| o.unread.clone()) {
            if !self.force {
                self.status = Status::Unchecked(why);
                return false;
            }
        }
        let (laid, whole) = match self.lay_all(&settings) {
            Ok(b) => b,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        let plot = matches!(
            board::extension(out).as_str(),
            "plt" | "hpgl" | "hp" | "hgl"
        );
        let job = match board::route_job(&laid.outline, &whole, &settings, plot) {
            Ok(j) => j,
            Err(why) => {
                self.status = Status::Failed(why);
                return false;
            }
        };
        if let Some((x, y)) = job.cutouts_missed.first() {
            if !self.force {
                self.status = Status::CutoutMissed(fill(
                    Msg::CutoutTooNarrow.tr(self.lang),
                    &[
                        job.cutouts_missed.len().to_string().as_str(),
                        format!("{x:.3}, {y:.3}").as_str(),
                    ],
                ));
                return false;
            }
        }
        if let Some(why) = job.outside_table.as_ref().filter(|_| !self.force) {
            self.status = Status::Failed(why.clone());
            return false;
        }
        let loose = job.tabs.paths_left_closed;
        if !self.write_out(out, job.text) {
            return false;
        }
        let mut notes: Vec<String> = job.outside_table.iter().cloned().collect();
        notes.extend(self.plot_moved(&settings, &whole).filter(|_| plot));
        let at_corners = job.tabs.corner_bridges;
        if at_corners > 0 {
            notes.push(fill(
                Msg::NoteCornerBridges.tr(self.lang),
                &[at_corners.to_string().as_str()],
            ));
        }
        if job.corners_limited > 0 {
            notes.push(fill(
                Msg::NoteCornersLimited.tr(self.lang),
                &[job.corners_limited.to_string().as_str()],
            ));
        }
        if job.cutouts_dropped > 0 {
            notes.push(fill(
                Msg::NoteCutoutsDropped.tr(self.lang),
                &[job.cutouts_dropped.to_string().as_str()],
            ));
        }
        if !notes.is_empty() {
            self.notes = notes;
        }
        if loose > 0 {
            self.status = Status::ExportedLoose {
                file: board::file_name(out),
                paths: loose,
            };
        }
        true
    }

    /// Writes the openings of the solder mask as a Gerber file: from the mask layer when one is open, else from the pads of the copper layer.
    pub fn export_mask(&mut self, out: &Path) -> bool {
        let Some((pads, covered)) = self.layer.as_ref().map(|l| (l.pads.clone(), l.covered)) else {
            self.status = Status::NoLayer;
            return false;
        };
        let mask_scene = self.mask.as_ref().map(|m| m.scene.clone());
        let Some(settings) = self.ready_settings() else {
            return false;
        };
        if !self.output_allowed(out) {
            return false;
        }
        let source = mask_scene.as_ref().unwrap_or(&pads);
        let mut notes = source.notes.clone();
        // openings that would leave pads covered or open the wrong places are written only with the box that forces it
        if !self.force && !notes.is_empty() {
            self.status = Status::MaskNotDrawn(notes.join("; "));
            return false;
        }
        // openings made from a layer that was not read whole would miss pads: the copper and, when one is open, the mask
        let unread: Vec<String> = self
            .layer
            .iter()
            .chain(self.mask.iter())
            .filter_map(|l| l.unread.clone())
            .collect();
        if !self.force && !unread.is_empty() {
            self.status = Status::Unchecked(unread.join("; "));
            return false;
        }
        if mask_scene.is_none() && covered > 0 {
            notes.push(fill(
                Msg::NoteMaskCovered.tr(self.lang),
                &[covered.to_string().as_str()],
            ));
        }
        match board::openings_job(&pads, mask_scene.as_ref(), settings.mask_margin_mm) {
            Ok(job) => {
                notes.extend(job.notes);
                self.notes = notes;
                self.write_out(out, job.text)
            }
            Err(why) => {
                self.status = Status::Failed(why);
                false
            }
        }
    }
}

/// Reads a Gerber layer the way the command line does: with the size limit, refusing what is not a Gerber file, and with the arc tolerance of the settings.
pub fn read_layer(path: &Path, settings: &Settings) -> Result<Layer, String> {
    let name = board::file_name(path);
    let text = board::read_text(path, settings)?;
    // taken as the layer is read: the file on disk may be another one when a program is written
    let sha256 = fs::read(path).ok().map(|bytes| sha256_hex(&bytes));
    filetype::expect_gerber(&name, filetype::detect(&text))?;
    let text = settings
        .gerber_text(&text, None)
        .map_err(|e| format!("{name}: {e}"))?;
    let limits = InputLimits {
        max_bytes: board::input_limit(settings),
    };
    let file = parse_bytes_with(text.as_bytes(), &limits).map_err(|e| format!("{name}: {e}"))?;
    let options = SceneOptions {
        arc_tolerance_mm: settings.arc_tolerance_mm,
    };
    let scene = crate::layers::layer_scene(&file, &options, &settings.compose());
    let pads = crate::layers::pads_scene(&file, &options, &settings.compose());
    if scene.shapes.is_empty() {
        return Err(format!("{name}: has nothing to draw"));
    }
    let drawing = Drawing::new(&scene.shapes);
    Ok(Layer {
        unread: crate::report::unread_layer(&file.diagnostics),
        path: path.to_path_buf(),
        name,
        scene,
        pads: pads.scene,
        covered: pads.covered,
        drawing,
        sha256,
    })
}

/// The passes of a layer for these settings and the number of places where the tool does not fit and nothing was laid (as the command line works them out).
fn build(scene: &Scene, s: &Settings) -> Result<(Vec<Pass>, usize, usize), String> {
    let pl = s.plan()?;
    pl.validate()?;
    let close = close_pieces_scoped(
        scene,
        pl.finest_mm(),
        s.conflict_tolerance_mm,
        s.conflict_tolerance_scope,
        pl.res_mm,
    )?;
    let mut unfixed = close.len();
    let mut joined = 0;
    let mut passes = if s.voronoi {
        let v = crate::voronoi::passes(scene, &pl, s.voronoi_max_gap_mm)?;
        unfixed = v.narrow.len();
        joined = v.joined;
        v.passes
    } else {
        plan_with_pads(scene, &pl, s.around_pads())?
    };
    if let Some(f) = s.forced() {
        let r = forced_passes(scene, &pl, &f)?;
        unfixed = r.too_narrow.len();
        insert(&mut passes, r.passes);
    }
    let o = s.optimize();
    if !o.is_off() {
        optimize_passes(&mut passes, &o)?;
    }
    Ok((passes, unfixed, joined))
}

/// A copy of a file of the job in a new folder of the system, with its name; the caller removes the folder.
fn scratch_copy(file: &JobFile) -> Result<(PathBuf, PathBuf), String> {
    let dir = eh3dfile::scratch_dir()?;
    let copy = dir.join(file.file_name());
    if let Err(e) = fs::write(&copy, &file.bytes) {
        let _ = fs::remove_dir_all(&dir);
        return Err(format!("{}: {e}", copy.display()));
    }
    Ok((dir, copy))
}

/// The standard header of a G-code file: the generator and its version, the units, the file the work came from with its SHA-256 and the tools.
fn gcode_header(layer: &Layer, s: &Settings) -> String {
    let name = board::file_name(&layer.path);
    let units = if s.output_units == Unit::Inch {
        "inch (G20)"
    } else {
        "mm (G21)"
    };
    header_with_units(
        &Header {
            generator: "eh3d-isocam",
            version: env!("CARGO_PKG_VERSION"),
            source: layer.sha256.clone().map(|hash| (name.as_str(), hash)),
            tools: "one tool per pass, see the comment of each pass",
        },
        units,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/sample.gtl")
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("eh3d-isocam-window-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn the_parameters_start_with_the_values_of_the_settings() {
        let w = Window::new(Lang::En);
        let s = w.settings().unwrap();
        assert_eq!(s, Settings::default());
        assert_eq!(w.fields[0].key, "fine_tool_mm");
        assert_eq!(w.fields[0].text, "0.2");
    }

    #[test]
    fn a_value_that_is_not_a_number_names_its_parameter() {
        let mut w = Window::new(Lang::En);
        w.set_field(0, "abc".into());
        match w.settings() {
            Err(Status::BadValue { label, .. }) => assert_eq!(label, Msg::ToolDiameter),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_value_the_job_cannot_use_is_refused_by_the_checks_of_the_settings() {
        let mut w = Window::new(Lang::En);
        w.set_field(1, "0".into());
        assert!(w.settings().is_err());
    }

    #[test]
    fn a_refused_drill_file_asks_for_its_format_and_nothing_is_chosen_by_itself() {
        let dir = scratch("format-ask");
        let bare = dir.join("bare.ncd");
        std::fs::write(&bare, "%\r\nT01\r\nX1000Y2000\r\nM30\r\n").unwrap();
        let mut w = Window::new(Lang::En);
        assert!(!w.open_drills(&bare));
        assert_eq!(w.format_ask.as_deref(), Some(bare.as_path()));
        assert_eq!(w.drill_format(), None);
        assert!(w.drills.is_none());
        // leaving the question leaves the file refused
        w.dismiss_format();
        assert!(w.drills.is_none() && w.format_ask.is_none());
        assert!(!w.open_drills(&bare));
        w.set_drill_format(Some(NumberFormat::Mils));
        assert!(w.format_ask.is_none());
        assert_eq!(w.drills.as_ref().map(|d| d.holes.len()), Some(1));
    }

    #[test]
    fn taking_the_format_away_does_not_keep_the_holes_that_were_read_with_it() {
        let dir = scratch("format-away");
        let bare = dir.join("bare.ncd");
        std::fs::write(&bare, "%\r\nT01\r\nX1000Y2000\r\nM30\r\n").unwrap();
        let mut w = Window::new(Lang::En);
        w.set_drill_format(Some(NumberFormat::Mils));
        assert!(w.open_drills(&bare));
        w.set_drill_format(None);
        assert!(w.drills.is_none());
        assert!(w.format_ask.is_some());
    }

    #[test]
    fn changing_a_parameter_makes_the_paths_out_of_date_only_when_the_text_changes() {
        let mut w = Window::new(Lang::En);
        w.set_field(0, "0.2".into());
        assert!(!w.stale);
        w.set_field(0, "0.3".into());
        assert!(w.stale);
        w.set_field(99, "1".into());
    }

    #[test]
    fn opening_the_sample_draws_it_and_works_out_the_paths() {
        let mut w = Window::new(Lang::En);
        assert!(w.open(&sample()));
        assert!(!w.passes.is_empty());
        assert!(matches!(w.status, Status::Computed { .. }));
        assert!(w.layer.as_ref().unwrap().drawing.extent().is_some());
        w.fit(800.0, 600.0);
        assert!(w.viewport.px_per_mm > 0.0);
    }

    #[test]
    fn more_passes_give_more_paths() {
        let mut w = Window::new(Lang::En);
        assert!(w.open(&sample()));
        let one = w.passes.len();
        w.set_field(1, "3".into());
        assert!(w.stale);
        assert!(w.compute());
        assert!(!w.stale);
        assert!(w.passes.len() > one);
    }

    #[test]
    fn a_file_that_is_not_a_layer_is_refused_and_the_old_layer_stays() {
        let dir = scratch("refuse");
        let bad = dir.join("notes.gtl");
        fs::write(&bad, "this is not a Gerber file\n").unwrap();
        let mut w = Window::new(Lang::En);
        assert!(w.open(&sample()));
        assert!(!w.open(&bad));
        assert!(matches!(w.status, Status::Failed(_)));
        assert!(w.status.is_problem());
        assert_eq!(w.layer.as_ref().unwrap().name, "sample.gtl");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_is_missing_is_an_error_not_a_panic() {
        let mut w = Window::new(Lang::En);
        assert!(!w.open(Path::new("/this/file/does/not/exist.gtl")));
        assert!(matches!(w.status, Status::Failed(_)));
    }

    #[test]
    fn exporting_writes_gcode_with_the_header_and_the_status_says_where() {
        let dir = scratch("gcode");
        let out = dir.join("sample.nc");
        let mut w = Window::new(Lang::En);
        assert!(w.open(&sample()));
        assert!(w.export(&out));
        let text = fs::read_to_string(&out).unwrap();
        assert!(text.contains("eh3d-isocam"));
        assert!(text.contains("G21"));
        assert_eq!(
            w.status,
            Status::Exported {
                file: "sample.nc".into()
            }
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn exporting_with_a_changed_parameter_works_the_paths_out_again() {
        let dir = scratch("again");
        let out = dir.join("again.nc");
        let mut w = Window::new(Lang::En);
        assert!(w.open(&sample()));
        w.set_field(3, "0.1".into());
        assert!(w.export(&out));
        assert!(fs::read_to_string(&out).unwrap().contains("G1 Z-0.1 F"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn exporting_by_the_name_of_a_plot_or_a_drawing_gives_that_format() {
        let dir = scratch("formats");
        let mut w = Window::new(Lang::En);
        assert!(w.open(&sample()));
        assert!(w.export(&dir.join("sample.plt")));
        assert!(fs::read_to_string(dir.join("sample.plt"))
            .unwrap()
            .contains("PD"));
        assert!(w.export(&dir.join("sample.dxf")));
        assert!(fs::read_to_string(dir.join("sample.dxf"))
            .unwrap()
            .contains("POLYLINE"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_output_may_not_be_the_layer_itself() {
        let dir = scratch("same");
        let copy = dir.join("copy.gtl");
        fs::copy(sample(), &copy).unwrap();
        let mut w = Window::new(Lang::En);
        assert!(w.open(&copy));
        assert!(!w.export(&copy));
        assert_eq!(w.status, Status::SameFile);
        assert_eq!(
            fs::read_to_string(&copy).unwrap(),
            fs::read_to_string(sample()).unwrap()
        );
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn exporting_without_a_layer_says_so() {
        let mut w = Window::new(Lang::En);
        assert!(!w.export(Path::new("nothing.nc")));
        assert_eq!(w.status, Status::NoLayer);
        assert!(!w.compute());
    }

    #[test]
    fn where_the_tool_does_not_fit_nothing_is_written_unless_asked() {
        let dir = scratch("gaps");
        let layer = dir.join("close.gtl");
        // two tracks 0.1 mm apart (edge to edge) and a tool of 0.2 mm
        fs::write(
            &layer,
            "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.3*%\nD10*\nX0Y0D02*\nX100000Y0D01*\nX0Y4000D02*\nX100000Y4000D01*\nM02*\n",
        )
        .unwrap();
        let out = dir.join("close.nc");
        let mut w = Window::new(Lang::En);
        assert!(w.open(&layer));
        assert!(w.unfixed > 0);
        assert!(matches!(w.status, Status::Gaps(_)));
        assert!(!w.export(&out));
        assert!(!out.exists());
        w.force = true;
        assert!(w.export(&out));
        assert!(out.exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_sentences_of_the_status_are_in_the_language_chosen() {
        let st = Status::Computed {
            passes: 2,
            paths: 7,
            cut_mm: 123.456,
        };
        assert_eq!(st.text(Lang::En), "2 passes, 7 paths, 123.5 mm of cut");
        assert_eq!(
            st.text(Lang::Es),
            "2 pasadas, 7 trayectorias, 123.5 mm de corte"
        );
        assert_eq!(Status::Ready.text(Lang::De), "Bereit");
        assert!(!st.is_problem());
        assert!(Status::Stale.is_problem());
    }

    const DRILLS: &str =
        "M48\nMETRIC,TZ\nT01C0.8\nT02C3.2\n%\nT01\nX1.0Y2.0\nX3.0Y2.0\nT02\nX5.0Y5.0\nM30\n";
    const OUTLINE: &str = "%FSLAX24Y24*%\n%MOMM*%\n%ADD10C,0.1*%\nD10*\nG01*\nX0Y0D02*\nX500000Y0D01*\nX500000Y300000D01*\nX0Y300000D01*\nX0Y0D01*\nM02*\n";

    fn set(w: &mut Window, key: &str, text: &str) {
        let i = w.fields.iter().position(|f| f.key == key).unwrap();
        w.set_field(i, text.to_string());
    }

    /// A drill file and an outline in a scratch folder.
    fn board_files(dir: &Path) -> (PathBuf, PathBuf) {
        let d = dir.join("board.drl");
        let o = dir.join("board.gko");
        fs::write(&d, DRILLS).unwrap();
        fs::write(&o, OUTLINE).unwrap();
        (d, o)
    }

    fn min_x(passes: &[Pass]) -> f64 {
        passes
            .iter()
            .flat_map(|p| p.paths.iter().chain(p.open.iter()))
            .flatten()
            .map(|q| q.0)
            .fold(f64::INFINITY, f64::min)
    }

    #[test]
    fn the_parameters_are_in_groups_and_the_first_group_is_the_isolation() {
        let w = Window::new(Lang::En);
        assert!(w
            .fields
            .iter()
            .take(9)
            .all(|f| f.section == Section::Isolation));
        for s in [
            Section::Drills,
            Section::Outline,
            Section::Layout,
            Section::Mask,
        ] {
            assert!(w.fields.iter().any(|f| f.section == s), "{s:?}");
        }
        let keys: Vec<&str> = w.fields.iter().map(|f| f.key).collect();
        for (i, k) in keys.iter().enumerate() {
            assert!(!keys[i + 1..].contains(k), "{k} is listed twice");
        }
    }

    #[test]
    fn every_job_has_extensions_and_a_title_and_four_of_them_write() {
        let jobs = [
            Job::OpenLayer,
            Job::OpenDrills,
            Job::OpenDrillTools,
            Job::OpenOutline,
            Job::OpenMask,
            Job::OpenMarks,
            Job::ExportPaths,
            Job::ExportDrills,
            Job::ExportRoute,
            Job::ExportMask,
        ];
        for j in jobs {
            assert!(!j.extensions().is_empty(), "{j:?}");
            assert!(!j.title().tr(Lang::En).is_empty());
        }
        assert_eq!(jobs.iter().filter(|j| j.is_export()).count(), 4);
        assert!(Job::OpenDrills.extensions().contains(&"drl"));
        assert!(Job::OpenOutline.extensions().contains(&"dxf"));
    }

    #[test]
    fn opening_a_drill_file_shows_its_holes_and_says_how_many() {
        let dir = scratch("drills-open");
        let (d, _) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        assert!(w.open_drills(&d));
        assert_eq!(
            w.status,
            Status::HolesOpened {
                name: "board.drl".into(),
                holes: 3,
                tools: 2
            }
        );
        assert_eq!(w.status.text(Lang::En), "board.drl: 3 holes, 2 tools");
        assert_eq!(w.view.holes.len(), 3);
        assert!(w.has_work());
        w.fit(800.0, 600.0);
        assert!(w.viewport.px_per_mm > 0.0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_that_is_not_a_drill_file_is_refused_and_a_drill_file_is_not_a_layer() {
        let dir = scratch("drills-refuse");
        let (d, _) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        assert!(!w.open_drills(&sample()));
        assert!(matches!(w.status, Status::Failed(_)));
        assert!(w.drills.is_none());
        assert!(!w.open(&d));
        assert!(w.layer.is_none());
        assert!(!w.open_drills(Path::new("/this/file/does/not/exist.drl")));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_units_of_a_drill_file_can_be_given_and_the_file_is_read_again() {
        let dir = scratch("drills-units");
        let d = dir.join("small.drl");
        fs::write(
            &d,
            "M48
METRIC
T1C0.8
%
T1
X1.0Y1.0
M30
",
        )
        .unwrap();
        let mut w = Window::new(Lang::En);
        assert!(w.open_drills(&d));
        let before = w.drills.as_ref().unwrap().holes[0].x_mm;
        assert!((before - 1.0).abs() < 1e-6);
        w.set_drill_units(DrillUnits::Inch);
        let after = w.drills.as_ref().unwrap().holes[0].x_mm;
        assert!((after - 25.4).abs() < 0.1, "{after}");
        assert!(DrillUnits::Auto.units().is_none());
        assert!(matches!(
            DrillUnits::Mm.units(),
            Some(eh3d_parser_excellon::Units::Millimetres)
        ));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn opening_an_outline_shows_its_paths_and_a_file_without_one_is_refused() {
        let dir = scratch("outline-open");
        let (_, o) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        assert!(w.open_outline(&o));
        assert_eq!(
            w.status,
            Status::OutlineOpened {
                name: "board.gko".into(),
                paths: 1,
                open_runs: 0
            }
        );
        assert!(!w.status.is_problem());
        assert_eq!(w.view.outline.len(), 1);
        let junk = dir.join("junk.gko");
        fs::write(&junk, "nothing here\n").unwrap();
        assert!(!w.open_outline(&junk));
        assert!(matches!(w.status, Status::Failed(_)));
        assert_eq!(w.outline.as_ref().unwrap().name, "board.gko");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_outline_with_runs_that_do_not_close_says_so_in_every_language() {
        let st = Status::OutlineOpened {
            name: "a.gko".into(),
            paths: 1,
            open_runs: 3,
        };
        assert!(st.is_problem());
        for l in Lang::ALL {
            let t = st.text(l);
            assert!(t.contains("a.gko") && t.contains('3'), "{}: {t}", l.code());
        }
        let loose = Status::ExportedLoose {
            file: "a.ncd".into(),
            paths: 2,
        };
        assert!(loose.is_problem());
        for l in Lang::ALL {
            assert!(loose.text(l).contains("a.ncd"), "{}", l.code());
        }
    }

    #[test]
    fn a_file_dropped_on_the_window_is_opened_as_what_it_is() {
        let dir = scratch("dropped");
        let (d, o) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        assert!(w.open_dropped(&d));
        assert!(w.drills.is_some() && w.layer.is_none());
        assert!(w.open_dropped(&o));
        assert!(w.outline.is_some() && w.layer.is_none());
        assert!(w.open_dropped(&sample()));
        assert!(w.layer.is_some());
        assert!(!w.open_dropped(Path::new("/this/file/does/not/exist.gtl")));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_drills_are_written_as_a_drill_file_that_reads_back() {
        let dir = scratch("drills-export");
        let (d, _) = board_files(&dir);
        let out = dir.join("out.ncd");
        let mut w = Window::new(Lang::En);
        assert!(!w.export_drills(&out));
        assert_eq!(w.status, Status::NeedDrills);
        assert!(w.open_drills(&d));
        assert!(w.export_drills(&out));
        assert_eq!(
            w.status,
            Status::Exported {
                file: "out.ncd".into()
            }
        );
        let text = fs::read_to_string(&out).unwrap();
        assert!(text.starts_with("M48"));
        assert_eq!(crate::drill::read_drills(&text).unwrap().holes.len(), 3);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_drills_are_written_as_a_plot_for_a_plt_name() {
        let dir = scratch("drills-plot");
        let (d, _) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        assert!(w.open_drills(&d));
        assert!(w.export_drills(&dir.join("holes.plt")));
        assert!(fs::read_to_string(dir.join("holes.plt"))
            .unwrap()
            .contains("PD"));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_alignment_holes_the_mirror_and_the_panel_change_the_drill_file() {
        let dir = scratch("drills-layout");
        let (d, o) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        assert!(w.open_drills(&d));
        assert!(w.open_outline(&o));
        w.align = true;
        let out = dir.join("aligned.ncd");
        assert!(w.export_drills(&out));
        let aligned = crate::drill::read_drills(&fs::read_to_string(&out).unwrap()).unwrap();
        assert_eq!(aligned.holes.len(), 3 + 3);
        w.align = false;
        w.set_mirror(Some(Axis::Vertical));
        assert!(w.stale);
        let mirrored = dir.join("mirrored.ncd");
        assert!(w.export_drills(&mirrored));
        let back = crate::drill::read_drills(&fs::read_to_string(&mirrored).unwrap()).unwrap();
        assert!(back.holes.iter().any(|h| (h.x_mm - 49.0).abs() < 0.05));
        w.set_mirror(None);
        set(&mut w, "panel_cols", "2");
        let panel = dir.join("panel.ncd");
        assert!(w.export_drills(&panel));
        let wide = crate::drill::read_drills(&fs::read_to_string(&panel).unwrap()).unwrap();
        assert_eq!(wide.holes.len(), 6);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_drill_file_is_never_written_over_an_input() {
        let dir = scratch("drills-same");
        let (d, o) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        assert!(w.open_drills(&d));
        assert!(w.open_outline(&o));
        assert!(!w.export_drills(&d));
        assert_eq!(w.status, Status::SameFile);
        assert_eq!(fs::read_to_string(&d).unwrap(), DRILLS);
        assert!(!w.export_drills(&dir.join(".").join("board.gko")));
        assert_eq!(w.status, Status::SameFile);
        assert_eq!(fs::read_to_string(&o).unwrap(), OUTLINE);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_cut_round_the_board_is_written_as_a_routing_file_or_a_plot() {
        let dir = scratch("route");
        let (_, o) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        set(&mut w, "res_mm", "0.05");
        assert!(!w.export_route(&dir.join("cut.ncd")));
        assert_eq!(w.status, Status::NeedOutline);
        assert!(w.open_outline(&o));
        assert!(w.export_route(&dir.join("cut.ncd")));
        assert!(fs::read_to_string(dir.join("cut.ncd"))
            .unwrap()
            .contains("M15"));
        assert!(w.export_route(&dir.join("cut.plt")));
        assert!(fs::read_to_string(dir.join("cut.plt"))
            .unwrap()
            .contains("PD"));
        assert!(!w.export_route(&o));
        assert_eq!(w.status, Status::SameFile);
        assert_eq!(fs::read_to_string(&o).unwrap(), OUTLINE);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn bridges_open_the_cut_and_a_cutter_out_of_range_is_refused() {
        let dir = scratch("route-tabs");
        let (_, o) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        set(&mut w, "res_mm", "0.05");
        assert!(w.open_outline(&o));
        set(&mut w, "tab_count", "2");
        assert!(w.export_route(&dir.join("tabs.ncd")));
        assert_eq!(
            w.status,
            Status::Exported {
                file: "tabs.ncd".into()
            }
        );
        set(&mut w, "route_tool_mm", "50");
        assert!(!w.export_route(&dir.join("big.ncd")));
        assert!(matches!(w.status, Status::Failed(_)));
        assert!(!dir.join("big.ncd").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_openings_of_the_mask_follow_the_pads_or_the_mask_layer() {
        let dir = scratch("mask");
        let mut w = Window::new(Lang::En);
        assert!(!w.export_mask(&dir.join("m.gts")));
        assert_eq!(w.status, Status::NoLayer);
        assert!(w.open(&sample()));
        assert!(w.export_mask(&dir.join("pads.gts")));
        assert!(fs::read_to_string(dir.join("pads.gts"))
            .unwrap()
            .contains("D03"));
        let mask = dir.join("mask.gts");
        fs::copy(sample(), &mask).unwrap();
        assert!(w.open_mask(&mask));
        assert!(matches!(w.status, Status::MaskOpened { .. }));
        assert!(w.export_mask(&dir.join("layer.gts")));
        assert!(!w.export_mask(&mask));
        assert_eq!(w.status, Status::SameFile);
        assert!(!w.open_mask(&dir.join("missing.gts")));
        w.clear_mask();
        assert!(w.mask.is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_reference_points_shift_the_paths_and_can_be_taken_away() {
        let dir = scratch("marks");
        let table = dir.join("marks.csv");
        fs::write(&table, "dx,dy,mx,my\n# a note\n-5,0,-4.9,0\n5,0,5.1,0\n").unwrap();
        let mut w = Window::new(Lang::En);
        assert!(w.open(&sample()));
        let before = min_x(&w.passes);
        assert!(w.load_marks(&table));
        assert_eq!(w.status, Status::MarksLoaded(2));
        assert_eq!(w.open_name(Job::OpenMarks).as_deref(), Some("marks.csv"));
        assert!(w.marks_fit_text().unwrap().contains("1.00000"));
        assert!((min_x(&w.passes) - before - 0.1).abs() < 1e-6);
        // the table is an input: nothing is written over it
        assert!(!w.export(&table));
        assert_eq!(w.status, Status::SameFile);
        w.clear_marks();
        assert!(w.marks.is_empty() && w.fit_note.is_none());
        assert!((min_x(&w.passes) - before).abs() < 1e-6);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_table_without_pairs_or_with_one_pair_is_refused() {
        let dir = scratch("marks-bad");
        let empty = dir.join("empty.csv");
        fs::write(&empty, "dx,dy,mx,my\n").unwrap();
        let one = dir.join("one.csv");
        fs::write(&one, "1,2,1.1,2.1\n").unwrap();
        let mut w = Window::new(Lang::En);
        assert!(!w.load_marks(&empty));
        assert_eq!(w.status, Status::NoMarks("empty.csv".into()));
        assert!(!w.load_marks(&one));
        assert!(matches!(w.status, Status::Failed(_)));
        assert!(!w.load_marks(Path::new("/this/file/does/not/exist.csv")));
        assert!(w.marks.is_empty() && w.marks_file.is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_panel_and_the_mirror_are_laid_out_in_the_picture_and_in_the_paths() {
        let mut w = Window::new(Lang::En);
        assert!(w.open(&sample()));
        let single = w.passes.len();
        let shapes = w.view.drawing.shapes.clone();
        assert!(!shapes.is_empty());
        w.set_mirror(Some(Axis::Vertical));
        assert!(w.stale);
        assert!(w.compute());
        assert_ne!(w.view.drawing.shapes, shapes);
        assert_eq!(w.view.drawing.shapes.len(), shapes.len());
        w.set_mirror(None);
        set(&mut w, "panel_cols", "2");
        assert!(w.stale);
        assert!(w.compute());
        assert_eq!(w.view.drawing.shapes.len(), 2 * shapes.len());
        assert_eq!(w.passes.len(), single);
    }

    #[test]
    fn a_value_of_the_layout_that_is_not_valid_names_its_parameter_even_with_no_layer() {
        let dir = scratch("layout-bad");
        let (d, _) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        assert!(w.open_drills(&d));
        set(&mut w, "rotate_quarters", "7");
        assert!(!w.compute());
        match &w.status {
            Status::BadValue { label, .. } => assert_eq!(*label, Msg::Quarters),
            other => panic!("{other:?}"),
        }
        set(&mut w, "rotate_quarters", "1");
        assert!(w.compute());
        assert!(w.passes.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_names_suggested_for_the_files_follow_the_files_that_are_open() {
        let dir = scratch("suggest");
        let (d, o) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        assert!(w.suggested_output_for(Job::ExportDrills).is_none());
        assert!(w.suggested_output().is_none());
        assert!(w.work_folder().is_none());
        assert!(w.open_drills(&d));
        assert!(w.open_outline(&o));
        assert_eq!(w.work_folder().as_deref(), Some(dir.as_path()));
        let name = |j: Job| {
            w.suggested_output_for(j)
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        };
        assert_eq!(name(Job::ExportDrills).as_deref(), Some("board-out.ncd"));
        assert_eq!(name(Job::ExportRoute).as_deref(), Some("board-cut.ncd"));
        assert_eq!(name(Job::ExportMask), None);
        assert_eq!(name(Job::OpenLayer), None);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_window_of_files_does_what_it_was_asked_for() {
        let dir = scratch("jobs");
        let (d, o) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        set(&mut w, "res_mm", "0.05");
        assert!(w.run_job(Job::OpenLayer, &sample()));
        assert!(w.run_job(Job::OpenDrills, &d));
        assert!(w.run_job(Job::OpenOutline, &o));
        assert!(w.run_job(Job::ExportPaths, &dir.join("p.nc")));
        assert!(w.run_job(Job::ExportDrills, &dir.join("d.ncd")));
        assert!(w.run_job(Job::ExportRoute, &dir.join("r.ncd")));
        assert!(w.run_job(Job::ExportMask, &dir.join("m.gts")));
        assert_eq!(w.open_name(Job::OpenDrills).as_deref(), Some("board.drl"));
        assert_eq!(w.open_name(Job::ExportMask), None);
        w.clear_drills();
        w.clear_outline();
        assert!(w.drills.is_none() && w.outline.is_none());
        assert!(w.view.holes.is_empty() && w.view.outline.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_machine_parameters_are_a_group_with_the_defaults_of_the_settings() {
        let w = Window::new(Lang::En);
        let keys: Vec<&str> = w
            .fields
            .iter()
            .filter(|f| f.section == Section::Machine)
            .map(|f| f.key)
            .collect();
        assert_eq!(
            keys,
            [
                "rapid_mm_min",
                "machine_profile",
                "machine_x_mm",
                "machine_y_mm",
                "machine_margin_mm",
                "machine_max_depth_mm",
                "machine_max_rpm"
            ]
        );
        assert_eq!(w.settings().unwrap(), Settings::default());
    }

    #[test]
    fn a_dry_run_gives_the_time_the_box_and_no_findings_for_the_paths_of_the_sample() {
        let mut w = Window::new(Lang::En);
        assert!(!w.simulate());
        assert_eq!(w.status, Status::NoLayer);
        assert!(w.open(&sample()));
        set(&mut w, "rapid_mm_min", "3000");
        assert!(w.simulate());
        let r = w.dry_run.as_ref().unwrap();
        assert!(r.moves > 0 && r.rapid_known && r.warnings.is_empty());
        assert_eq!(
            w.status,
            Status::Simulated {
                moves: r.moves,
                findings: 0
            }
        );
        assert!(!w.status.is_problem());
        let text = w.dry_run_text().unwrap();
        assert!(
            text.contains("time: ") && text.contains("no warnings"),
            "{text}"
        );
        // the paths worked out again leave the old result away, and so does a changed parameter
        set(&mut w, "depth_mm", "0.05");
        assert!(w.dry_run_text().is_none());
        assert!(w.compute() && w.dry_run.is_none());
    }

    #[test]
    fn a_dry_run_names_what_the_machine_does_not_allow_and_is_a_problem() {
        let mut w = Window::new(Lang::En);
        assert!(w.open(&sample()));
        set(&mut w, "machine_x_mm", "15");
        set(&mut w, "machine_y_mm", "10");
        assert!(w.simulate(), "{:?}", w.status);
        let r = w.dry_run.as_ref().unwrap();
        assert!(
            r.warnings.iter().any(
                |x| matches!(&x.kind, simulate::Kind::Limit(m) if m.contains("outside the table"))
            ),
            "{:?}",
            r.warnings
        );
        assert!(w.status.is_problem());
        // nothing was written and the paths are still there
        assert!(!w.passes.is_empty());
        // a value of the machine that is not a number names its parameter
        set(&mut w, "machine_profile", "lathe");
        assert!(!w.simulate());
        assert!(matches!(
            w.status,
            Status::BadValue {
                label: Msg::MachineProfile,
                ..
            }
        ));
    }

    #[test]
    fn the_dry_run_is_told_in_every_language_of_the_window() {
        let mut w = Window::new(Lang::En);
        assert!(w.open(&sample()));
        assert!(w.simulate());
        let mut seen = Vec::new();
        for l in Lang::ALL {
            w.lang = l;
            seen.push((w.dry_run_text().unwrap(), w.status.text(l)));
        }
        for i in 0..seen.len() {
            for j in i + 1..seen.len() {
                assert_ne!(seen[i].0, seen[j].0);
                assert_ne!(seen[i].1, seen[j].1);
            }
        }
        assert!(seen[1].1.starts_with("Pasada en seco: "));
        assert!(seen[7].1.starts_with("Passagem em seco: "));
    }

    #[test]
    fn the_path_of_the_tool_is_kept_only_while_it_is_shown_and_up_to_date() {
        let mut w = Window::new(Lang::En);
        w.set_toolpath(true);
        assert!(w.toolpath.is_none(), "no layer, nothing to walk");
        // asked for before there is a layer, it is walked when the layer is open
        assert!(w.open(&sample()));
        assert!(w.toolpath.is_some());
        w.set_toolpath(false);
        assert!(w.toolpath.is_none(), "not asked for");
        w.set_toolpath(true);
        let t = w.toolpath.as_ref().expect("the path of the tool");
        assert!(t.count(toolpath::Kind::Cut) > 0 && t.count(toolpath::Kind::Rapid) > 0);
        assert!(t.count(toolpath::Kind::Plunge) > 0);
        assert!((t.deepest_mm - 0.06).abs() < 1e-9, "{}", t.deepest_mm);
        // new paths make a new walk, and steps of depth give cuts at several depths
        set(&mut w, "depth_mm", "0.1");
        assert!(w.compute());
        let t = w.toolpath.as_ref().expect("walked again");
        assert!((t.deepest_mm - 0.1).abs() < 1e-9, "{}", t.deepest_mm);
        // a changed parameter switched it on again works the paths out first
        set(&mut w, "depth_mm", "0.08");
        w.set_toolpath(true);
        assert!(!w.stale);
        assert!((w.toolpath.as_ref().unwrap().deepest_mm - 0.08).abs() < 1e-9);
        w.set_toolpath(false);
        assert!(w.toolpath.is_none() && !w.toolpath_on);
    }

    #[test]
    fn the_path_of_the_tool_follows_the_levels_of_the_depth_step() {
        let mut w = Window::new(Lang::En);
        assert!(w.open(&sample()));
        set(&mut w, "depth_step_mm", "0.02");
        w.set_toolpath(true);
        let t = w.toolpath.as_ref().unwrap();
        let mut depths: Vec<f64> = t
            .strokes
            .iter()
            .filter(|s| s.kind == toolpath::Kind::Cut)
            .map(|s| (s.depth_mm * 1000.0).round())
            .collect();
        depths.sort_by(|a, b| a.partial_cmp(b).unwrap());
        depths.dedup();
        assert_eq!(depths, [20.0, 40.0, 60.0]);
    }

    #[test]
    fn a_bridge_that_cannot_leave_a_corner_is_said_in_the_notes() {
        let dir = scratch("route-corners");
        let (_, o) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        assert!(w.open_outline(&o));
        for key in [
            "tab_count",
            "tab_width_mm",
            "tab_min_length_mm",
            "tab_corner_clearance_mm",
        ] {
            assert!(w.fields.iter().any(|f| f.key == key), "{key}");
        }
        set(&mut w, "tab_count", "2");
        // within a clearance of 400 mm of any place there is a corner
        set(&mut w, "tab_corner_clearance_mm", "400");
        assert!(w.export_route(&dir.join("far.ncd")));
        assert_eq!(w.notes, ["2 bridges could not be moved off a corner"]);
        // a clearance that fits leaves nothing to say
        w.notes.clear();
        set(&mut w, "tab_corner_clearance_mm", "5");
        assert!(w.export_route(&dir.join("near.ncd")));
        assert!(w.notes.is_empty(), "{:?}", w.notes);
        let text = fs::read_to_string(dir.join("near.ncd")).unwrap();
        assert_eq!(text.matches("M15").count(), 2, "{text}");
        for l in Lang::ALL {
            assert!(Msg::NoteCornerBridges.tr(l).contains("{0}"), "{l:?}");
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_shape_of_the_cut_is_a_parameter_and_a_cut_off_the_table_is_refused() {
        let dir = scratch("route-shape");
        let (_, o) = board_files(&dir);
        let mut w = Window::new(Lang::En);
        assert!(w.open_outline(&o));
        for key in ["outline_corner_radius_mm", "outline_min_cutout_mm"] {
            assert!(w.fields.iter().any(|f| f.key == key), "{key}");
        }
        for l in Lang::ALL {
            assert!(!Msg::OutlineRadius.tr(l).is_empty(), "{l:?}");
            assert!(!Msg::OutlineMinCutout.tr(l).is_empty(), "{l:?}");
        }
        set(&mut w, "outline_corner_radius_mm", "1");
        assert!(w.export_route(&dir.join("round.ncd")));
        assert!(w.notes.is_empty(), "{:?}", w.notes);
        // a radius that the short sides do not take is said in the notes
        set(&mut w, "outline_corner_radius_mm", "100");
        assert!(w.export_route(&dir.join("big.ncd")));
        assert_eq!(w.notes.len(), 1, "{:?}", w.notes);
        assert!(w.notes[0].contains("smaller radius"), "{:?}", w.notes);
        for l in Lang::ALL {
            assert!(Msg::NoteCornersLimited.tr(l).contains("{0}"), "{l:?}");
            assert!(Msg::NoteCutoutsDropped.tr(l).contains("{0}"), "{l:?}");
        }
        w.notes.clear();
        set(&mut w, "outline_corner_radius_mm", "1");
        // a table smaller than the board: the cut leaves it and nothing is written
        set(&mut w, "machine_x_mm", "10");
        set(&mut w, "machine_y_mm", "10");
        let out = dir.join("off.ncd");
        assert!(!w.export_route(&out));
        assert!(!out.exists());
        // refused for the table and not for a value the settings do not take
        assert!(
            matches!(&w.status, Status::Failed(why) if why.contains("outside the table")),
            "{:?}",
            w.status
        );
        let _ = fs::remove_dir_all(&dir);
    }
}
