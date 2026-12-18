//! Head: a person's head and neck, for a small figure, with a face made to resemble someone.
//!
//! - `face.rs` holds MediaPipe's canonical face mesh and moves it so each face field's landmark
//!   ratio is what was asked; `tools/face-from-photo` measures the same ratios on a photo.
//! - `shape.rs` turns the face into the head's sections, skull, neck, ears and the outlines of
//!   eyes, brows, lips, hair and beard (life size).
//! - `plan.rs` lists the SolidCraft commands that build it; `build.rs` runs them for Add Head and
//!   Edit Head, `store.rs` keeps each head's settings, `dialog.rs` fills the forms.
//! - `settings.rs` reads and checks the fields (the same for the dialog, MCP and scripts) and
//!   reads and writes face codes.

// The SolidCraft side only exists in the WebAssembly build: `head-tool` (native) uses the
// geometry alone.
#[cfg(target_arch = "wasm32")]
wit_bindgen::generate!({ path: "wit", world: "command-dialog-plugin" });

pub mod face;
pub mod plan;
pub mod settings;
pub mod shape;
#[cfg(target_arch = "wasm32")]
mod build;
#[cfg(target_arch = "wasm32")]
mod dialog;
#[cfg(target_arch = "wasm32")]
mod host;
#[cfg(target_arch = "wasm32")]
mod store;

#[cfg(target_arch = "wasm32")]
use craft::plugin::types::PluginError;
#[cfg(target_arch = "wasm32")]
use host::invalid;
#[cfg(target_arch = "wasm32")]
use serde_json::Value;

#[cfg(target_arch = "wasm32")]
struct Plugin;

#[cfg(target_arch = "wasm32")]
impl exports::craft::plugin::entry::Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: Value = serde_json::from_str(&params).map_err(|e| invalid("params", e))?;
        let reply = match entry.as_str() {
            "add" => build::add_head(&params)?,
            "edit" => build::edit_head(&params)?,
            _ => return Err(invalid("entry", format!("no entry `{entry}`: the entries are add and edit"))),
        };
        Ok(reply.to_string())
    }
}

#[cfg(target_arch = "wasm32")]
impl exports::craft::plugin::dialog_provider::Guest for Plugin {
    fn update_fields(entry: String, values: String) -> Result<String, PluginError> {
        let values: Value = serde_json::from_str(&values).map_err(|e| invalid("values", e))?;
        let values = if values.get("values").is_some_and(Value::is_object) { &values["values"] } else { &values };
        Ok(dialog::update(&entry, values)?.to_string())
    }
}

#[cfg(target_arch = "wasm32")]
export!(Plugin);
