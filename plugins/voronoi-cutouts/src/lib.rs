//! Voronoi Cutouts: organic lightening holes. `panel` makes a new plate with the pattern cut
//! through it; `cut` cuts the pattern into a flat face you pick; `edit` and `edit-cutout` change
//! one in place. The dialog hook previews how many holes the settings give and how much
//! material they take away, before anything is built.
//!
//! - `voronoi.rs`: the pattern, pure geometry (tested with `cargo test --lib`).
//! - `settings.rs`: the fields, read and checked the same for every door.
//! - `make.rs`: the entries: what a run builds and leaves, and Edit.
//! - `store.rs`: names, saved settings, and what the design holds now.
//! - `face.rs`: the picked face and the check that the window lies on it.
//! - `dialog.rs`: the dialogs' hints and the Edit dialogs' choices.

wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

mod dialog;
mod face;
mod host;
mod make;
mod settings;
mod store;
mod voronoi;

use craft::plugin::types::PluginError;
use host::invalid;
use serde_json::Value;

struct Plugin;

impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let reply = match entry.as_str() {
            "panel" => make::panel(&params)?,
            "cut" => make::cut(&params)?,
            "edit" => make::edit_panel(&params)?,
            "edit-cutout" => make::edit_cutout(&params)?,
            _ => return Err(invalid("entry", format!("no entry `{entry}`: the entries are panel, cut, edit and edit_cutout"))),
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
