// =============================================================================
// EH3D-ISOCAM - src/drill_tools.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The list of drill tools that goes with a drill file that does not say its diameters: a text file with one line for each tool, read by columns as the settings `drill_tools_*` say.
//! No diameter is ever supposed: a tool that drills and is not in the list is an error.

use crate::board;
use crate::config::Settings;
use crate::drill::{read_drills_defining, Drills};
use crate::lang::Msg;
use crate::units::Unit;
use eh3d_i18n::{fill, Lang};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The largest diameter of a drill, in mm.
const MAX_DIAMETER_MM: f64 = 50.0;
/// Two diameters closer than this, in mm, are the same one (as when a drill file is written).
const SAME_MM: f64 = 0.005;
/// The most a column number of the settings may be.
pub const MAX_COLUMN: usize = 100;

/// The diameter of each tool of a list, in mm.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ToolList {
    pub diameters: BTreeMap<u8, f64>,
}

fn say(msg: Msg, lang: Lang, parts: &[&str]) -> String {
    fill(msg.tr(lang), parts)
}

/// A number written plainly: digits, a point and a sign.
fn plain_number(token: &str) -> Option<f64> {
    if !token
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, '.' | '+' | '-'))
    {
        return None;
    }
    token.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Whether a word is two groups of digits with a comma between them: in a line that separates its columns by spaces it is a decimal comma.
fn decimal_comma(token: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit());
    token
        .split_once(',')
        .is_some_and(|(a, b)| digits(a) && digits(b))
}

impl ToolList {
    /// Reads a list. The first `drill_tools_skip_lines` lines are left out and at most `drill_tools_max_lines` are read after them (0 reads them all). The columns are separated
    /// by spaces or commas; a line whose tool column is not a tool number is left out; in the diameter column a word with no digit is passed over.
    pub fn parse(text: &str, s: &Settings, lang: Lang) -> Result<ToolList, String> {
        let max = match s.drill_tools_max_lines {
            0 => usize::MAX,
            n => n,
        };
        let mut list = ToolList::default();
        for (n, line) in text
            .lines()
            .enumerate()
            .skip(s.drill_tools_skip_lines)
            .take(max)
        {
            let number = (n + 1).to_string();
            let spaced: Vec<&str> = line.split_whitespace().collect();
            let columns: Vec<&str> = line
                .split(|c: char| c.is_whitespace() || c == ',')
                .filter(|t| !t.is_empty())
                .collect();
            let Some(tool) = columns
                .get(s.drill_tools_tool_column - 1)
                .map(|t| t.strip_prefix(['T', 't']).unwrap_or(t))
                .filter(|t| !t.is_empty() && t.chars().all(|c| c.is_ascii_digit()))
                .and_then(|t| t.parse::<u8>().ok())
            else {
                continue;
            };
            let name = tool.to_string();
            if let Some(t) = spaced.iter().find(|t| spaced.len() > 1 && decimal_comma(t)) {
                return Err(say(Msg::ToolListNumber, lang, &[&number, t]));
            }
            let mut value = None;
            for t in columns.iter().skip(s.drill_tools_diameter_column - 1) {
                if let Some(v) = plain_number(t) {
                    value = Some(v);
                    break;
                }
                // a number with something joined to it is not passed over: the next number of the line may be another thing
                if t.chars().any(|c| c.is_ascii_digit()) {
                    return Err(say(Msg::ToolListNumber, lang, &[&number, t]));
                }
            }
            let Some(value) = value else {
                return Err(say(Msg::ToolListNoDiameter, lang, &[&number, &name]));
            };
            let mm = match s.drill_tools_units {
                Unit::Mm => value,
                Unit::Mil => value * 0.0254,
                Unit::Inch => value * 25.4,
            };
            if !(0.0..=MAX_DIAMETER_MM).contains(&mm) {
                return Err(say(
                    Msg::ToolListRange,
                    lang,
                    &[&number, &value.to_string()],
                ));
            }
            if list
                .diameters
                .insert(tool, mm)
                .is_some_and(|old| (old - mm).abs() > SAME_MM)
            {
                return Err(say(Msg::ToolListTwice, lang, &[&number, &name]));
            }
        }
        if list.diameters.is_empty() {
            return Err(Msg::ToolListEmpty.tr(lang).to_string());
        }
        Ok(list)
    }

    /// Gives every hole the diameter of its tool. A tool that is not listed, a diameter of 0 and a diameter that differs from the one of the drill file are errors.
    pub fn apply(&self, d: &mut Drills, lang: Lang) -> Result<(), String> {
        if d.notes
            .iter()
            .any(|n| n.starts_with("tool-number-too-large"))
        {
            return Err(Msg::ToolListRenumbered.tr(lang).to_string());
        }
        let mut used: BTreeMap<u8, usize> = BTreeMap::new();
        for h in &d.holes {
            *used.entry(h.tool).or_default() += 1;
        }
        for (&tool, &holes) in &used {
            let (name, holes) = (tool.to_string(), holes.to_string());
            match self.diameters.get(&tool) {
                None => return Err(say(Msg::ToolListMissing, lang, &[&name, &holes])),
                Some(&mm) if mm <= 0.0 => {
                    return Err(say(Msg::ToolListZero, lang, &[&name, &holes]));
                }
                Some(_) => {}
            }
        }
        for h in &mut d.holes {
            let mm = self.diameters[&h.tool];
            if h.diameter_mm > 0.0 && (h.diameter_mm - mm).abs() > SAME_MM {
                return Err(say(
                    Msg::ToolListConflict,
                    lang,
                    &[
                        &h.tool.to_string(),
                        &format!("{:.3}", h.diameter_mm),
                        &format!("{mm:.3}"),
                    ],
                ));
            }
            h.diameter_mm = mm;
        }
        Ok(())
    }
}

/// The list the settings name (`drill_tools`); `None` when they name none.
pub fn load(s: &Settings, lang: Lang) -> Result<Option<ToolList>, String> {
    if s.drill_tools.is_empty() {
        return Ok(None);
    }
    let text = board::read_text(Path::new(&s.drill_tools), s)?;
    ToolList::parse(&text, s, lang)
        .map(Some)
        .map_err(|e| format!("{}: {e}", s.drill_tools))
}

/// The tools a drill file selects and never defines.
fn undefined_tools(text: &str) -> Vec<u32> {
    let mut used = BTreeSet::new();
    let mut defined = BTreeSet::new();
    for line in text.lines() {
        let Some(rest) = line.trim().strip_prefix('T') else {
            continue;
        };
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        match rest[..end].parse::<u32>() {
            Ok(tool) if rest[end..].contains('C') => {
                defined.insert(tool);
            }
            Ok(tool) if tool > 0 => {
                used.insert(tool);
            }
            _ => {}
        }
    }
    used.difference(&defined).copied().collect()
}

/// Reads a drill file as the settings say, with the diameters of the list of tools when they name one.
pub fn read_drills(
    text: &str,
    units: Option<eh3d_parser_excellon::Units>,
    s: &Settings,
    lang: Lang,
) -> Result<Drills, String> {
    let list = load(s, lang)?;
    let undefined = match list {
        Some(_) => undefined_tools(text),
        None => Vec::new(),
    };
    let mut drills =
        read_drills_defining(text, units, s.excellon_format, s.drill_format, &undefined)?;
    if let Some(list) = list {
        list.apply(&mut drills, lang)?;
    }
    Ok(drills)
}
