// =============================================================================
// EH3D-ISOCAM - src/layers.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// EH3D-ISOCAM - isolation milling of copper from a Gerber layer.
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D). GPL-3.0-or-later.
//! What the outputs are made from when it is not the copper as it is composed: the pads that open the solder mask and the outline of the board. Both have to see everything the file
//! draws (step and repeat, block apertures, the transforms of the image) or say that they cannot: a panel of which one board is cut is worse than a refusal. Plain code: nothing
//! here opens a file.

use crate::lang::Lang;
use eh3d_gerberviewer::compose::{gerber_scene, Compose};
use eh3d_gerberviewer::repeat;
use eh3d_gerberviewer::scene::{Scene, SceneOptions};
use eh3d_parser_gerber::image::{resolve_with, Image, ResolveLimits, Segment, Shape as Drawn};
use eh3d_parser_gerber::{
    parse_bytes_with, Aperture, Command, GerberFile, InputLimits, Operation, Polarity,
    QuadrantMode, Severity, Units,
};

/// The stable code of the refusal of an outline drawn with clear polarity.
pub const OUTLINE_CLEAR: &str = "ISOCAM-OUTLINE-001";
/// The stable code of the refusal of an outline of which a part cannot be put in place.
pub const OUTLINE_UNPLACED: &str = "ISOCAM-OUTLINE-002";

/// The most objects an outline may have once its blocks and repeats are put in place.
const MAX_OUTLINE_ITEMS: usize = 200_000;
/// The farthest a coordinate of an outline may be, in mm.
const MAX_OUTLINE_MM: f64 = 1.0e6;

fn image_note(lang: Lang) -> &'static str {
    [
        "the image parameters of the file (OF, SF, MI, IR, AS) are not applied with compose_layers = no",
        "los parámetros de imagen del fichero (OF, SF, MI, IR, AS) no se aplican con compose_layers = no",
        "die Bildparameter der Datei (OF, SF, MI, IR, AS) werden mit compose_layers = no nicht angewendet",
        "les paramètres d'image du fichier (OF, SF, MI, IR, AS) ne sont pas appliqués avec compose_layers = no",
        "i parametri di immagine del file (OF, SF, MI, IR, AS) non sono applicati con compose_layers = no",
        "compose_layers = no ではファイルのイメージパラメーター (OF, SF, MI, IR, AS) は適用されません",
        "compose_layers = no 时不应用文件的图像参数（OF、SF、MI、IR、AS）",
        "os parâmetros de imagem do ficheiro (OF, SF, MI, IR, AS) não são aplicados com compose_layers = no",
    ][lang as usize]
}

/// The shapes of a layer as `compose` says, with a note for what the plain drawing passes over without one: the parameters of the whole image.
pub fn layer_scene(file: &GerberFile, options: &SceneOptions, compose: &Compose) -> Scene {
    let mut scene = gerber_scene(file, options, compose);
    if !compose.enabled && !file.image.is_identity() {
        scene.notes.push(image_note(Lang::from_env()).to_string());
    }
    scene
}

/// The pads of a copper layer: every shape of every flash of dark polarity.
#[derive(Debug, Clone, Default)]
pub struct Pads {
    pub scene: Scene,
    /// The tracks and regions of the file, which stay covered by the mask.
    pub covered: usize,
}

/// The commands that put a pad on the copper: the flashes of dark polarity and what places them. Tracks and regions are counted and left out.
fn flashes_only(commands: &[Command], covered: &mut usize) -> Vec<Command> {
    let (mut region, mut clear) = (false, false);
    let mut out = Vec::new();
    for c in commands {
        match &c.op {
            Operation::RegionStart => {
                region = true;
                *covered += usize::from(!clear);
            }
            Operation::RegionEnd => region = false,
            Operation::Line { .. } | Operation::Arc { .. } => {
                *covered += usize::from(!region && !clear);
            }
            Operation::Move { .. } => {}
            Operation::Polarity(p) => clear = *p == Polarity::Clear,
            Operation::Flash { .. } if clear => {}
            _ => out.push(c.clone()),
        }
    }
    out
}

/// The pads that open the solder mask when there is no mask layer. A pad keeps its opening whole whatever hole it has, and every shape of a macro or of a block aperture is opened,
/// wherever a step and repeat puts it. What cannot be drawn is in the notes of the scene.
pub fn pads_scene(file: &GerberFile, options: &SceneOptions, compose: &Compose) -> Pads {
    let mut covered = 0;
    let mut copy = file.clone();
    copy.commands = flashes_only(&file.commands, &mut covered);
    for aperture in copy.apertures.values_mut() {
        match aperture {
            Aperture::Circle { hole, .. }
            | Aperture::Rectangle { hole, .. }
            | Aperture::Obround { hole, .. }
            | Aperture::Polygon { hole, .. } => *hole = None,
            Aperture::Block { commands } => *commands = flashes_only(commands, &mut covered),
            Aperture::Macro { .. } => {}
        }
    }
    Pads {
        scene: layer_scene(&copy, options, compose),
        covered,
    }
}

/// An outline file read by the full reader of Gerber, with the text it has when it needs nothing put in place.
fn parsed(text: &str) -> Result<GerberFile, String> {
    parse_bytes_with(text.as_bytes(), &InputLimits::default()).map_err(|e| e.to_string())
}

/// Whether the plain reader of outlines, which follows the lines as they are written, would leave a part out or put it in another place.
fn needs_placing(text: &str, file: &GerberFile) -> bool {
    let incremental = text.contains("G91") || text.contains("%FSLI") || text.contains("%FSTI");
    let old_millimetres = !text.contains("%MO") && file.units == Some(Units::Millimetres);
    incremental
        || old_millimetres
        || !file.image.is_identity()
        || file
            .apertures
            .values()
            .any(|a| matches!(a, Aperture::Block { .. }))
        || file.commands.iter().any(|c| match &c.op {
            Operation::StepRepeat(Some(r)) => u64::from(r.x_repeats) * u64::from(r.y_repeats) > 1,
            Operation::Polarity(p) => *p == Polarity::Clear,
            _ => false,
        })
}

/// The drawing of a file with every copy, block and transform in place.
fn placed(mut file: GerberFile) -> (GerberFile, Image) {
    // an arc of a single quadrant that ends where it starts draws nothing; written again it would be a whole circle
    file.commands.retain(|c| {
        !matches!(&c.op, Operation::Arc { from, to, quadrant: QuadrantMode::Single, .. } if from == to)
    });
    let file = repeat::expand(&file, repeat::DEFAULT_MAX_COMMANDS).into_owned();
    let image = resolve_with(
        &file,
        &ResolveLimits {
            max_items: MAX_OUTLINE_ITEMS,
            ..ResolveLimits::default()
        },
    );
    (file, image)
}

/// Whether an item takes away instead of drawing: its own polarity, turned over once for each block round it that was flashed clear.
fn is_clear(image: &Image, polarity: Polarity, mut group: Option<usize>) -> bool {
    let mut clear = polarity == Polarity::Clear;
    while let Some(g) = group.and_then(|i| image.groups.get(i)) {
        clear ^= g.polarity == Polarity::Clear;
        group = g.parent;
    }
    clear
}

/// A plain Gerber text of lines and arcs in millimetres, 4.6.
struct Writer {
    text: String,
    /// Where the pen is.
    at: Option<(i64, i64)>,
    /// Millimetres in a unit of the file.
    k: f64,
}

impl Writer {
    fn point(&self, p: (f64, f64)) -> Result<(i64, i64), String> {
        let (x, y) = (p.0 * self.k, p.1 * self.k);
        if !(x.is_finite() && y.is_finite() && x.abs() < MAX_OUTLINE_MM && y.abs() < MAX_OUTLINE_MM)
        {
            return Err(unplaced("a coordinate is out of range"));
        }
        Ok(((x * 1e6).round() as i64, (y * 1e6).round() as i64))
    }

    fn move_to(&mut self, p: (i64, i64)) {
        if self.at != Some(p) {
            self.text.push_str(&format!("X{}Y{}D02*\n", p.0, p.1));
            self.at = Some(p);
        }
    }

    fn line(&mut self, from: (f64, f64), to: (f64, f64)) -> Result<(), String> {
        let (a, b) = (self.point(from)?, self.point(to)?);
        self.move_to(a);
        self.text.push_str(&format!("G01*\nX{}Y{}D01*\n", b.0, b.1));
        self.at = Some(b);
        Ok(())
    }

    fn arc(
        &mut self,
        from: (f64, f64),
        to: (f64, f64),
        center: (f64, f64),
        clockwise: bool,
    ) -> Result<(), String> {
        let (a, b, c) = (self.point(from)?, self.point(to)?, self.point(center)?);
        self.move_to(a);
        let g = if clockwise { 2 } else { 3 };
        self.text.push_str(&format!(
            "G0{g}*\nX{}Y{}I{}J{}D01*\n",
            b.0,
            b.1,
            c.0 - a.0,
            c.1 - a.1
        ));
        self.at = Some(b);
        Ok(())
    }
}

fn unplaced(detail: &str) -> String {
    format!(
        "{OUTLINE_UNPLACED}: the outline has blocks, repeats or image transforms that cannot be put in place, so a part of the board could be missing ({detail})"
    )
}

/// The outline of a Gerber file written again as plain lines and arcs, when the file has something the plain reader of outlines does not follow: a step and repeat, a block
/// aperture, a transform of the image, incremental or old-style millimetre coordinates. None when it has nothing of that and is read as it is. Refused when a part cannot be put in
/// place, and when lines are drawn with clear polarity.
pub fn placed_outline(text: &str) -> Result<Option<String>, String> {
    if !text.contains("%FS") {
        return Ok(None);
    }
    let file = parsed(text)?;
    if !needs_placing(text, &file) {
        return Ok(None);
    }
    if let Some(d) = file
        .diagnostics
        .iter()
        .find(|d| d.severity == Severity::Error)
    {
        return Err(unplaced(&format!("line {}: {}", d.line, d.message)));
    }
    let uneven = file.image.scale.0.abs() != file.image.scale.1.abs();
    // a file that declares no units is in inches, as the plain reader takes it
    let k = file.units.map_or(25.4, |u| u.to_mm(1.0));
    let (_, image) = placed(file);
    if let Some(d) = image.diagnostics.first() {
        return Err(unplaced(&d.message));
    }
    let mut w = Writer {
        text: String::from("%FSLAX46Y46*%\n%MOMM*%\nG75*\n"),
        at: None,
        k,
    };
    for item in &image.items {
        if matches!(item.shape, Drawn::Flash { .. }) {
            continue;
        }
        if is_clear(&image, item.polarity, item.group) {
            return Err(format!(
                "{OUTLINE_CLEAR}: the outline draws lines or regions with clear polarity, which takes them away: it is not read as a cut"
            ));
        }
        match &item.shape {
            Drawn::Stroke { from, to, .. } => w.line(*from, *to)?,
            Drawn::ArcStroke {
                from,
                to,
                center,
                clockwise,
                ..
            } => {
                if uneven {
                    return Err(unplaced(
                        "an arc under a scale that is not the same in X and Y",
                    ));
                }
                w.arc(*from, *to, *center, *clockwise)?;
            }
            Drawn::Region { contours } => {
                for contour in contours {
                    let mut at = contour.start;
                    for s in &contour.segments {
                        match s {
                            Segment::Line { to } => w.line(at, *to)?,
                            Segment::Arc {
                                to,
                                center,
                                clockwise,
                            } => {
                                if uneven {
                                    return Err(unplaced(
                                        "an arc under a scale that is not the same in X and Y",
                                    ));
                                }
                                w.arc(at, *to, *center, *clockwise)?;
                            }
                        }
                        at = s.end();
                    }
                }
            }
            Drawn::Flash { .. } => {}
        }
    }
    w.text.push_str("M02*\n");
    Ok(Some(w.text))
}

/// How many shapes an outline file stamps (flashes, the ones of a macro included), once its blocks and repeats are in place. They are not lines of a cut.
pub fn outline_flashes(text: &str) -> usize {
    if !text.contains("%FS") {
        return 0;
    }
    match parsed(text) {
        Ok(file) => placed(file).1.counts().0,
        Err(_) => 0,
    }
}

/// The refusal of an outline in the language of the code `lang`, to follow the English one; none for English and for other errors.
pub fn explain_outline(error: &str, lang: &str) -> Option<&'static str> {
    let k = match lang {
        "es" => 0,
        "de" => 1,
        "fr" => 2,
        "it" => 3,
        "ja" => 4,
        "zh" => 5,
        "pt" => 6,
        _ => return None,
    };
    if error.contains(OUTLINE_CLEAR) {
        Some([
            "El contorno dibuja líneas o regiones con polaridad clear, que las borra: no se lee como corte",
            "Die Kontur zeichnet Linien oder Flächen mit Polarität clear, die sie wegnimmt: sie wird nicht als Schnitt gelesen",
            "Le contour trace des lignes ou des régions en polarité clear, qui les enlève : il n'est pas lu comme une découpe",
            "Il contorno disegna linee o regioni con polarità clear, che le toglie: non è letto come taglio",
            "外形がクリア極性で線や領域を描いています（削除を意味します）。切断線としては読み込みません",
            "外形用清除极性绘制线条或区域（即去除它们）：不作为切割线读取",
            "O contorno desenha linhas ou regiões com polaridade clear, que as retira: não é lido como corte",
        ][k])
    } else if error.contains(OUTLINE_UNPLACED) {
        Some([
            "El contorno tiene bloques, repeticiones o transformaciones que no se pueden colocar y podría faltar una parte de la placa: no se usa",
            "Die Kontur hat Blöcke, Wiederholungen oder Transformationen, die nicht platziert werden können; ein Teil der Platine könnte fehlen: sie wird nicht verwendet",
            "Le contour a des blocs, des répétitions ou des transformations impossibles à placer et une partie de la carte pourrait manquer : il n'est pas utilisé",
            "Il contorno ha blocchi, ripetizioni o trasformazioni che non si possono collocare e potrebbe mancare una parte della scheda: non viene usato",
            "外形に配置できないブロック、繰り返し、変換があり、基板の一部が欠ける恐れがあるため使用しません",
            "外形含有无法放置的块、重复或变换，电路板可能缺少一部分：不予使用",
            "O contorno tem blocos, repetições ou transformações que não se podem colocar e pode faltar uma parte da placa: não é usado",
        ][k])
    } else {
        None
    }
}
