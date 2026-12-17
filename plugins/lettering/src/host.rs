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

/// A curve or feature id from a reply's list, such as `curves[0]`.
pub fn first(reply: &Value, key: &str) -> Result<String, PluginError> {
    reply[key]
        .as_array()
        .and_then(|a| a.first())
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| PluginError::Trap(format!("expected `{key}` in the reply: {reply}")))
}

/// Rounds to a micrometre's thousandth, so replies and stored settings read cleanly.
pub fn round6(x: f64) -> f64 {
    (x * 1e6).round() / 1e6
}
