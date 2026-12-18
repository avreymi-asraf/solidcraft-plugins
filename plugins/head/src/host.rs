//! Talking to SolidCraft: one command call, the plugin's refusals, and reading JSON replies.

use crate::craft::plugin::commands;
use crate::craft::plugin::types::{FieldFailure, PluginError};
use serde_json::Value;

/// Runs one SolidCraft command and parses its JSON reply. A command that fails fails the whole
/// run with SolidCraft's message, even if the error is caught here, so call only what will work.
pub fn run(command: &str, args: Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| PluginError::Trap(format!("{command} replied with no JSON: {e}")))
}

/// A refusal of one field. The text says what to change: the CLI drops the field's name from
/// the message, so a reason that only makes sense beside the field would read as noise there.
pub fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

/// Rounds to a micrometer's thousandth, so replies and stored settings read cleanly.
pub fn round6(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}
