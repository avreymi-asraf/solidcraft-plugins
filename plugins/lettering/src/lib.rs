//! Lettering: words on any face of a part, along a straight line, an arc, a circle or an edge,
//! in any language, raised, recessed or cut through. Everything it makes is native SolidCraft
//! features (a sketch with live text and an emboss or extrude), grouped as Lettering 1,
//! Lettering 2 and so on, with the words, size and depth as parameters.
//!
//! - `settings.rs` reads and checks the fields, the same for every door (dialog, MCP, CLI).
//! - `layout.rs` works out the guide line and which way the words read: plain geometry.
//! - `fonts.rs` names fonts, and turns a font's missing letters into a refusal with advice.
//! - `build.rs` runs the five steps (frame, line, words, relief, tidy) and Edit Lettering.
//! - `place.rs` keeps where the words are in the design: parameters the sketch follows, read back by Edit.
//! - `store.rs` keeps each lettering's names and settings; `dialog.rs` fills Edit Lettering.

wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

mod build;
mod dialog;
mod fonts;
mod geom;
mod host;
mod layout;
mod place;
mod settings;
mod store;

use craft::plugin::types::PluginError;
use host::invalid;
use serde_json::Value;

struct Plugin;

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let reply = match entry.as_str() {
            "add" => build::add_lettering(&params)?,
            "edit" => build::edit_lettering(&params)?,
            _ => return Err(invalid("entry", format!("no entry `{entry}`: the entries are add and edit"))),
        };
        Ok(reply.to_string())
    }
}

impl exports::craft::plugin::dialog_provider::Guest for Plugin {
    fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
        let values: Value = serde_json::from_str(&values).map_err(|e| invalid("values", e))?;
        let values = if values.get("values").is_some_and(Value::is_object) { &values["values"] } else { &values };
        Ok(dialog::update(&entry, values)?.to_string())
    }
}

export!(Plugin);
