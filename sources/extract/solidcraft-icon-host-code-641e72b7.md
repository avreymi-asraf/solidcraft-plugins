---
type: source
kind: code
origin: "tangency-labs/solidcraft source"
published: "unknown"
captured: 2026-12-17
location: "tangency-labs/solidcraft@641e72b7: crates/icon-svg/src/lib.rs, crates/craft-plugin/src/images.rs, crates/engine/src/plugin/check.rs, crates/ui-egui/src/plugin_menu.rs (line ranges in the text)"
version: 641e72b7
read: part
route: file
---
# How the host checks and parses plugin icons, and labels menu rows (code, 641e72b7)

## Notes
**What it is and what it can establish:** Excerpts of the code that checks plugin images (path, size, viewBox), the shared SVG parser the app and the plugin check both use (elements, paints, defaults, tag tokenizer), how the check builds the role list from palette.toml, and the Plugins-menu line that adds an ellipsis. It establishes behaviour at this commit, which can differ from the docs. Read by us; not run as Rust here (the Python mirror in design-language/check_icons.py was run instead).

**Where it got its information:** First-hand (the source itself).

**Limits:** main 641e72b7, newer than v0.66.0.

**Left out:** The rest of each file (lines 113-122 of lib.rs, the `g` branch, were added in a second passage): path-command parsing details, render-work budget, mask recursion, tests.

## Text
=== crates/icon-svg/src/lib.rs (lines 59-89, 100-101, 145-200, 293-333) ===
pub fn parse(src: &str, role_names: &[&str], role_source_hex: &[&str]) -> Result<Doc, String> {
    Roles { role_names, role_source_hex }.parse(src)
}

struct Roles<'a> {
    role_names: &'a [&'a str],
    role_source_hex: &'a [&'a str],
}

impl Roles<'_> {
    fn role(&self, name: &str) -> Option<usize> {
        self.role_names.iter().position(|role| *role == name)
    }

    fn parse_paint(&self, v: Option<&str>, in_mask: bool) -> Result<Paint, String> {
        let Some(v) = v else { return Ok(Paint::None) };
        match v {
            "none" => Ok(Paint::None),
            "currentColor" => Ok(Paint::Line),
            "white" if in_mask => Ok(Paint::Fixed([255, 255, 255])),
            "black" if in_mask => Ok(Paint::Fixed([0, 0, 0])),
            _ => {
                let lower = v.to_ascii_lowercase();
                self.role_source_hex
                    .iter()
                    .position(|h| *h == lower)
                    .map(|role| if self.role_names.get(role) == Some(&"gap") { Paint::Knockout } else { Paint::Role(role) })
                    .ok_or_else(|| format!("colour {v} is not a palette colour"))
            }
        }
    }
[...]
            match (t.name, t.close) {
                ("svg" | "title", _) => {}
[...]
                }
                ("path" | "circle", _) => {
                    let in_mask = matches!(stack.last(), Some(Frame::Mask(_)));
                    let path = if t.name == "path" {
                        parse_path(t.get("d").ok_or("path without d")?)?
                    } else {
                        sk::PathBuilder::from_circle(t.num("cx")?, t.num("cy")?, t.num("r")?).ok_or("bad circle")?
                    };
                    let mask = match t.get("mask") {
                        Some(value) => {
                            let id = url_ref(value).ok_or("unsupported mask")?;
                            Some(*mask_ids.get(id).ok_or("unknown mask")?)
                        }
                        None => None,
                    };
                    let dash = parse_dash(t.get("stroke-dasharray"));
                    let mut stroke = self.parse_paint(t.get("stroke"), in_mask)?;
                    let visible_stroke = match stroke {
                        Paint::Line => true,
                        Paint::Role(role) => !matches!(self.role_names.get(role).copied(), Some("gap" | "active-1" | "active-2" | "active-3")),
                        _ => false,
                    };
                    // Non-blue dotted/dashed references share the guide colour.
                    // Blue source paints retain their semantic accent; keep
                    // background knockouts and literal mask paints unchanged.
                    if !dash.is_empty() && visible_stroke && !in_mask {
                        stroke = Paint::Role(self.role("guide").ok_or("missing guide colour")?);
                    }
                    let node = Node {
                        path,
                        fill: if t.get("fill").is_none() && in_mask {
                            Paint::None
                        } else {
                            self.parse_paint(t.get("fill").or(Some("none")), in_mask)?
                        },
                        rule: if t.get("fill-rule") == Some("evenodd") { sk::FillRule::EvenOdd } else { sk::FillRule::Winding },
                        stroke,
                        width: t.get("stroke-width").and_then(|w| w.parse().ok()).unwrap_or(1.0),
                        dash,
                        opacity: t.get("opacity").and_then(|o| o.parse().ok()).unwrap_or(1.0),
                        mask,
                    };
                    match stack.last_mut() {
                        Some(Frame::Mask(i)) => doc.masks.get_mut(*i).ok_or("mask")?.push(node),
                        Some(Frame::Clip(i)) => doc.clips.get_mut(*i).ok_or("clip")?.push(node),
                        Some(Frame::Group { items, .. }) => items.push(Item::Node(node)),
                        _ => doc.items.push(Item::Node(node)),
                    }
                }
                (other, _) => return Err(format!("element <{other}> is not supported")),
            }
            let _ = t.selfclose;
        }
        if !stack.is_empty() {
            return Err("unbalanced tags".into());
        }
[...]
fn tags(src: &str) -> Result<Vec<Tag<'_>>, String> {
    let mut out = Vec::new();
    let mut rest = src;
    while let Some(i) = rest.find('<') {
        let after = rest.get(i + 1..).ok_or("truncated")?;
        if let Some(comment) = after.strip_prefix("!--") {
            let end = comment.find("-->").ok_or("unterminated comment")?;
            rest = &comment[end + 3..];
            continue;
        }
        let j = after.find('>').ok_or("unterminated tag")?;
        let body = after.get(..j).ok_or("truncated")?;
        rest = after.get(j + 1..).ok_or("truncated")?;
        if body.starts_with('?') || body.starts_with('!') {
            continue;
        }
        let (close, body) = match body.strip_prefix('/') {
            Some(b) => (true, b),
            None => (false, body),
        };
        let (selfclose, body) = match body.strip_suffix('/') {
            Some(b) => (true, b),
            None => (false, body),
        };
        let body = body.trim();
        let name_end = body.find(char::is_whitespace).unwrap_or(body.len());
        let name = body.get(..name_end).ok_or("bad tag")?;
        let mut attrs = Vec::new();
        let mut a = body.get(name_end..).unwrap_or("");
        while let Some(eq) = a.find('=') {
            let key = a.get(..eq).ok_or("bad attribute")?.trim();
            let v = a.get(eq + 1..).ok_or("bad attribute")?.trim_start();
            let q = v.chars().next().filter(|c| *c == '"' || *c == '\'').ok_or("unquoted attribute")?;
            let v = v.get(1..).ok_or("bad attribute")?;
            let end = v.find(q).ok_or("unterminated attribute")?;
            attrs.push((key, v.get(..end).ok_or("bad attribute")?));
            a = v.get(end + 1..).unwrap_or("");
        }
        out.push(Tag { name, attrs, close, selfclose });
    }
    Ok(out)
=== crates/craft-plugin/src/images.rs (lines 1-11, 34-61) ===
//! Package image annotations shared by the plugin check and the UI.

use serde_json::Value;

/// The schema keyword that names a package image.
pub const KEY: &str = "x-solidcraft-icon";
/// The largest package image file read.
pub const MAX_BYTES: usize = 64 * 1024;
/// The most distinct images one package may name.
pub const MAX_IMAGES: usize = 64;

[...]
/// Forward slashes, plain names, no `.` or `..`, ending in `.svg`, at most 128 characters.
pub fn valid_path(rel: &str) -> bool {
    (5..=128).contains(&rel.len())
        && rel.ends_with(".svg")
        && rel.split('/').all(|part| {
            !part.is_empty() && part != "." && part != ".." && part.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'.' | b'_' | b'-'))
        })
}

/// A package image's bounded UTF-8 source with the view box used by the app's icons.
/// The caller then parses it in the icon set's SVG subset and colour roles.
pub fn source(bytes: &[u8]) -> Result<&str, String> {
    if bytes.len() > MAX_BYTES {
        return Err(format!("not a file of at most {} KiB", MAX_BYTES / 1024));
    }
    let src = std::str::from_utf8(bytes).map_err(|_| "not UTF-8 text".to_string())?;
    let square = src
        .find("<svg")
        .and_then(|start| src[start..].split('>').next())
        .is_some_and(|tag| ["viewBox=\"0 0 64 64\"", "viewBox='0 0 64 64'"].iter().any(|view_box| tag.contains(view_box)));
    if !square {
        return Err("its <svg> needs viewBox=\"0 0 64 64\", as the app's icons have".into());
    }
    Ok(src)
}
=== crates/engine/src/plugin/check.rs (lines 321-340) ===
    let palette = solidcraft_color::ICON_PALETTE.parse::<toml_edit::DocumentMut>();
    let check = |rel: &str| -> std::result::Result<(), String> {
        if !images::valid_path(rel) {
            return Err("not a relative .svg path inside the package".into());
        }
        if named.binary_search_by(|path| path.as_str().cmp(rel)).is_ok_and(|index| index >= images::MAX_IMAGES) {
            return Err(format!("the package names more than {} images", images::MAX_IMAGES));
        }
        let bytes = &files.iter().find(|file| file.path == rel).ok_or("not found in the package")?.bytes;
        let src = images::source(bytes)?;
        let palette = palette.as_ref().map_err(ToString::to_string)?;
        let roles = palette.get("roles").and_then(toml_edit::Item::as_table).ok_or("the icon palette has no roles")?;
        let (names, hexes): (Vec<_>, Vec<_>) = roles
            .iter()
            .map(|(name, role)| role.get("source").or_else(|| role.get("light")).and_then(toml_edit::Item::as_str).map(|hex| (name, hex)))
            .collect::<Option<Vec<_>>>()
            .ok_or("the icon palette has a role without a source colour")?
            .into_iter()
            .unzip();
        solidcraft_icon_svg::parse(src, &names, &hexes).map(|_| ())
=== crates/ui-egui/src/plugin_menu.rs (line 1283) ===
            let mut item = Item::action(&format!("entry:{p}:{e}"), &format!("{}…", command_title(plugin, entry)), icon);

=== crates/icon-svg/src/lib.rs (lines 113-122, added) ===
                ("g", false) => {
                    let clip = match t.get("clip-path") {
                        Some(value) => {
                            let id = url_ref(value).ok_or("unsupported clip-path")?;
                            Some(*clip_ids.get(id).ok_or("unknown clip")?)
                        }
                        None => None,
                    };
                    let opacity = t.get("opacity").and_then(|o| o.parse().ok()).unwrap_or(1.0);
                    stack.push(Frame::Group { clip, opacity, items: Vec::new() });
