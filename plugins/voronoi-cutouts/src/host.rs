//! Talking to SolidCraft: one command call, the plugin's refusals, reading numbers from a call's
//! fields, and small vector helpers.

use crate::craft::plugin::commands;
use crate::craft::plugin::types::{FieldFailure, PluginError};
use serde_json::Value;

pub type V3 = [f64; 3];

/// Runs one SolidCraft command and parses its JSON reply. A command that fails fails the whole
/// run with SolidCraft's own message, even if the error is caught here (measured on 0.67), so
/// every caller looks first and calls only what will work.
pub fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| PluginError::Trap(format!("{command} replied with no JSON: {e}")))
}

/// A refusal of one field. The text must stand alone: the CLI drops the field's name.
pub fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

pub fn number(v: &Value, key: &str, default: f64) -> Result<f64, PluginError> {
    match &v[key] {
        Value::Null => Ok(default),
        n => n.as_f64().filter(|n| n.is_finite()).ok_or_else(|| invalid(key, format!("{} must be a number", title(key)))),
    }
}

pub fn positive(v: &Value, key: &str, default: f64) -> Result<f64, PluginError> {
    let n = number(v, key, default)?;
    if n > 0.0 { Ok(n) } else { Err(invalid(key, format!("{} must be a number above 0", title(key)))) }
}

/// The dialog's title of a field, for refusals that name it.
pub fn title(key: &str) -> &str {
    match key {
        "width" => "Width",
        "height" => "Height",
        "thickness" => "Thickness",
        "border" => "Border",
        "cells" => "Cells",
        "wall" => "Wall",
        "rounding" => "Corner rounding",
        "relax" => "Evenness",
        "seed" => "Seed",
        "depth" => "Depth",
        "extent" => "Extent",
        other => other,
    }
}

pub fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

pub fn round6(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}

/// A length for SolidCraft's expressions, in mm.
pub fn mm(x: f64) -> String {
    format!("{} mm", round6(x))
}

pub fn vec3(v: &Value) -> Option<V3> {
    let a = v.as_array()?;
    Some([a.first()?.as_f64()?, a.get(1)?.as_f64()?, a.get(2)?.as_f64()?])
}

pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn unit(a: V3) -> V3 {
    let n = dot(a, a).sqrt();
    if n > 0.0 { scale(a, 1.0 / n) } else { a }
}

/// The strings in a JSON list.
pub fn strings(v: &Value) -> Vec<String> {
    v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect()
}
