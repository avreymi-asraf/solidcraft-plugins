//! The fields of the four entries, read and checked in one place, so the dialog's hint, an MCP
//! call and a CLI script are refused in the same words. The defaults match `plugin.json`.

use crate::craft::plugin::types::PluginError;
use crate::host::{invalid, number, positive, round6};
use crate::voronoi::Pattern;
use serde_json::{Map, Value, json};

/// The most cells a pattern may have: each hole is one `sketch.line` call, and a run may make
/// 256 host calls under the app's default ceiling.
pub const MAX_CELLS: usize = 200;
/// Why a pattern has no holes, and what to change.
pub const NO_HOLE: &str = "no hole fits: make the plate larger, or the wall or corner rounding smaller";
pub const NO_HOLE_WINDOW: &str = "no hole fits: make the window larger, or the wall or corner rounding smaller";

/// The fields of a panel and of a cutout, in the dialog's order.
pub const PANEL_FIELDS: [&str; 9] = ["width", "height", "thickness", "border", "cells", "wall", "rounding", "relax", "seed"];
pub const CUT_FIELDS: [&str; 9] = ["width", "height", "extent", "depth", "cells", "wall", "rounding", "relax", "seed"];
/// The fields the hole pattern is computed from: a change to one draws the pattern again.
pub const PATTERN_FIELDS: [&str; 8] = ["width", "height", "border", "cells", "wall", "rounding", "relax", "seed"];

/// A panel's settings, every field filled in and checked.
pub fn panel(v: &Value) -> Result<Value, PluginError> {
    let (width, height, thickness, border) = plate_size(v)?;
    let p = pattern(v, width - 2.0 * border, height - 2.0 * border, 40)?;
    Ok(json!({
        "width": round6(width), "height": round6(height), "thickness": round6(thickness), "border": round6(border),
        "cells": p.cells, "wall": round6(p.wall), "rounding": round6(p.rounding), "relax": p.relax, "seed": p.seed,
    }))
}

/// A cutout's settings, every field filled in and checked.
pub fn cutout(v: &Value) -> Result<Value, PluginError> {
    let p = pattern(v, positive(v, "width", 60.0)?, positive(v, "height", 40.0)?, 24)?;
    let extent = match &v["extent"] {
        Value::Null => "all",
        Value::String(s) if s == "all" || s == "depth" => s.as_str(),
        other => return Err(invalid("extent", format!("Extent must be \"all\" (through all) or \"depth\", not {other}"))),
    };
    let depth = positive(v, "depth", 3.0)?;
    Ok(json!({
        "width": round6(p.width), "height": round6(p.height), "extent": extent, "depth": round6(depth),
        "cells": p.cells, "wall": round6(p.wall), "rounding": round6(p.rounding), "relax": p.relax, "seed": p.seed,
    }))
}

/// Width, height, thickness and border of a panel.
pub fn plate_size(v: &Value) -> Result<(f64, f64, f64, f64), PluginError> {
    let width = positive(v, "width", 120.0)?;
    let height = positive(v, "height", 80.0)?;
    let thickness = positive(v, "thickness", 3.0)?;
    let border = number(v, "border", 6.0)?;
    if border < 0.0 {
        return Err(invalid("border", "Border must be 0 or more"));
    }
    if 2.0 * border >= width.min(height) {
        return Err(invalid("border", "Border leaves no room for holes: make it less than half the plate's smaller side"));
    }
    Ok((width, height, thickness, border))
}

/// The pattern settings shared by both kinds, in a window of `width` × `height`.
pub fn pattern(v: &Value, width: f64, height: f64, default_cells: usize) -> Result<Pattern, PluginError> {
    if !(width > 0.0 && height > 0.0) {
        return Err(invalid("width", "Width must be a number above 0"));
    }
    let wall = positive(v, "wall", 2.5)?;
    let cells = number(v, "cells", default_cells as f64)?;
    if !(1.0..=MAX_CELLS as f64).contains(&cells) || cells.fract() != 0.0 {
        return Err(invalid("cells", format!("Cells must be a whole number from 1 to {MAX_CELLS}")));
    }
    let seed = number(v, "seed", 1.0)?;
    if seed < 0.0 || seed.fract() != 0.0 {
        return Err(invalid("seed", "Seed must be a whole number, 0 or more"));
    }
    let relax = number(v, "relax", 3.0)?;
    if !(0.0..=20.0).contains(&relax) || relax.fract() != 0.0 {
        return Err(invalid("relax", "Evenness must be a whole number from 0 to 20"));
    }
    let rounding = number(v, "rounding", 1.5)?;
    if rounding < 0.0 {
        return Err(invalid("rounding", "Corner rounding must be 0 or more"));
    }
    Ok(Pattern { width, height, wall, cells: cells as usize, seed: seed as u64, relax: relax as usize, rounding })
}

/// The pattern of a panel's settings: in the plate less its border.
pub fn panel_pattern(s: &Value) -> Result<Pattern, PluginError> {
    let (w, h, _, b) = plate_size(s)?;
    pattern(s, w - 2.0 * b, h - 2.0 * b, 40)
}

pub fn cutout_pattern(s: &Value) -> Result<Pattern, PluginError> {
    pattern(s, positive(s, "width", 60.0)?, positive(s, "height", 40.0)?, 24)
}

/// `base` with the fields a call gives laid over it (a field left out, or null, keeps its value).
pub fn overlay(base: &Value, given: &Value, fields: &[&str]) -> Value {
    let mut out = base.clone();
    for f in fields {
        if !given[*f].is_null() {
            out[*f] = given[*f].clone();
        }
    }
    out
}

/// What differs between two full settings: `{field: {from, to}}`.
pub fn changes(before: &Value, after: &Value, fields: &[&str]) -> Map<String, Value> {
    let mut out = Map::new();
    for f in fields {
        let (a, b) = (&before[*f], &after[*f]);
        let same = match (a.as_f64(), b.as_f64()) {
            (Some(x), Some(y)) => (x - y).abs() <= 1e-6,
            _ => a == b,
        };
        if !same {
            out.insert(f.to_string(), json!({"from": a, "to": b}));
        }
    }
    out
}
