//! Talking to SolidCraft: commands, read-only granted files, refusals, and JSON helpers.

use crate::craft::plugin::commands;
use crate::craft::plugin::files;
use crate::craft::plugin::types::{FieldFailure, PluginError};
use serde_json::Value;

/// The granted read-only folder containing pre-generated `.obj` and optional `.head.json` files.
pub const HEADS_GRANT: &str = "heads";

/// Runs one SolidCraft command and parses its JSON reply. A command that fails fails the whole
/// run with SolidCraft's message, even if the error is caught here, so validate everything first.
pub fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| PluginError::Trap(format!("{command} replied with no JSON: {e}")))
}

/// Reads a file from the granted `heads` folder.
pub fn read_granted_file(filename: &str) -> Result<Vec<u8>, PluginError> {
    files::read_file(HEADS_GRANT, filename)
}

/// A refusal of one field. The text stands alone (names the field and the exact fix).
pub fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

/// Rounds to a micrometer's thousandth, so replies and stored settings read cleanly.
pub fn round6(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}
