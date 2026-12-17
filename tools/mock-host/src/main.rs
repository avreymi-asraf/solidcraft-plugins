//! mock-host: run a SolidCraft command plugin without SolidCraft.
//!
//! It loads the plugin's component with wasmtime (the engine SolidCraft uses), calls one entry
//! (or the entry's dialog hook) with the parameters you give, answers every `commands::run` call
//! with a plausible made-up reply, and prints what happened as JSON: the entry's result or error,
//! the fuel it burned, and every command it ran with its arguments. With `--svg` it also draws the
//! closed outlines the plugin sketched (corners it filleted are drawn round).
//!
//! It checks the plugin's own logic: its parameters, its geometry, the commands and arguments it
//! sends, its fuel. It does not check SolidCraft's answers: for that, use `solidcraft-cli plugin
//! test`. Replies for commands the mock can't make up (`model.faces`...) come from `--replies`.
//!
//! ```text
//! mock-host <component.wasm> <entry> '<params json>' [--hook] [--replies replies.json]
//!           [--svg out.svg] [--fuel N] [--calls]
//! mock-host test <component.wasm> <tests folder> [--replies replies.json] [--fuel N]
//! ```
//!
//! `test` runs every case in the folder (the `tests/*.json` cases `solidcraft-cli plugin test`
//! runs) and checks what the mock can check: `expect.reply.result` (as a subset, numbers within
//! `expect.tolerance`) or `expect.error` and `expect.message`. It ignores `expect.model` and
//! `expect.files`, which need SolidCraft's real geometry.

use std::collections::HashMap;

use wasmtime::error::Context;
use wasmtime::{Result, bail, format_err as anyhow};
use serde_json::{Value, json};
use wasmtime::component::{Component, Linker};
use wasmtime::{Config, Engine, Store};

mod command {
    wasmtime::component::bindgen!({ path: "wit", world: "mock-command" });
}
mod dialog {
    wasmtime::component::bindgen!({ path: "wit", world: "mock-dialog" });
}

use command::craft::plugin::types::{CommandFailure, PluginError};

/// What the plugin did, as the mock saw it.
#[derive(Default)]
struct Host {
    /// Canned replies by command id, from `--replies`.
    replies: HashMap<String, Value>,
    calls: Vec<Value>,
    logs: Vec<String>,
    /// Sketches: id -> closed outlines (2D points, with their line ids) and fillets.
    sketches: Vec<Sketch>,
    next_feature: u64,
}

#[derive(Default)]
struct Sketch {
    id: u64,
    outlines: Vec<Outline>,
    /// Corner point reference (`l3.end`) -> radius.
    fillets: HashMap<String, f64>,
}

struct Outline {
    points: Vec<[f64; 2]>,
    lines: Vec<String>,
    closed: bool,
}

impl Host {
    fn run(&mut self, command: &str, args: &str) -> Result<String, PluginError> {
        let args: Value = serde_json::from_str(args).map_err(|e| failed(command, &format!("arguments are not JSON: {e}")))?;
        self.calls.push(json!({"command": command, "params": args}));
        let reply = match command {
            "sketch.create" => {
                let id = self.sketches.len() as u64 + 1;
                self.sketches.push(Sketch { id, ..Sketch::default() });
                json!({"sketch": id})
            }
            "sketch.line" => {
                let sketch = self.sketches.last_mut().ok_or_else(|| failed(command, "no sketch is being edited"))?;
                let points: Vec<[f64; 2]> = args["points"]
                    .as_array()
                    .ok_or_else(|| failed(command, "`points` must be a list"))?
                    .iter()
                    .map(|p| Some([p.get(0)?.as_f64()?, p.get(1)?.as_f64()?]))
                    .collect::<Option<_>>()
                    .ok_or_else(|| failed(command, "each point must be [x, y]"))?;
                if points.len() < 2 {
                    return Err(failed(command, "a line needs two points or more"));
                }
                let closed = args["closed"].as_bool().unwrap_or(false);
                let count = points.len() - 1 + closed as usize;
                let first = sketch.outlines.iter().map(|o| o.lines.len()).sum::<usize>() + 1;
                let lines: Vec<String> = (first..first + count).map(|k| format!("l{k}")).collect();
                sketch.outlines.push(Outline { points, lines: lines.clone(), closed });
                json!({"curves": lines})
            }
            "sketch.fillet" => {
                let sketch = self.sketches.last_mut().ok_or_else(|| failed(command, "no sketch is being edited"))?;
                let radius = args["radius"].as_f64().ok_or_else(|| failed(command, "`radius` must be a number"))?;
                let corners: Vec<String> = match args["points"].as_array() {
                    Some(list) => list.iter().filter_map(|c| c.as_str().map(String::from)).collect(),
                    None => args["point"].as_str().map(String::from).into_iter().collect(),
                };
                if corners.is_empty() || corners.len() > 500 {
                    return Err(failed(command, "`points` must list 1…500 corners"));
                }
                for c in corners {
                    sketch.fillets.insert(c, radius);
                }
                json!({})
            }
            "solid.extrude" => {
                self.next_feature += 1;
                let created = match args["operation"].as_str() {
                    None | Some("new") | Some("new_body") => {
                        vec![args["body_name"].as_str().unwrap_or("Body1").to_string()]
                    }
                    _ => vec![],
                };
                json!({"feature": self.next_feature, "created_bodies": created, "changed_bodies": args["targets"]})
            }
            other => self.replies.get(other).cloned().unwrap_or_else(|| json!({})),
        };
        Ok(reply.to_string())
    }
}

fn failed(command: &str, reason: &str) -> PluginError {
    PluginError::CommandFailed(CommandFailure { command: command.into(), reason: reason.into() })
}

impl command::craft::plugin::types::Host for Host {}
impl command::craft::plugin::commands::Host for Host {
    fn run(&mut self, command: String, args: String) -> Result<String, PluginError> {
        Host::run(self, &command, &args)
    }
}
impl command::craft::plugin::log::Host for Host {
    fn log(&mut self, level: command::craft::plugin::log::Level, message: String) {
        self.logs.push(format!("{level:?}: {message}"));
    }
}
impl dialog::craft::plugin::types::Host for Host {}
impl dialog::craft::plugin::commands::Host for Host {
    fn run(&mut self, command: String, args: String) -> Result<String, dialog::craft::plugin::types::PluginError> {
        Host::run(self, &command, &args).map_err(|e| match e {
            PluginError::CommandFailed(f) => dialog::craft::plugin::types::PluginError::CommandFailed(
                dialog::craft::plugin::types::CommandFailure { command: f.command, reason: f.reason },
            ),
            other => dialog::craft::plugin::types::PluginError::Trap(format!("{other:?}")),
        })
    }
}
impl dialog::craft::plugin::log::Host for Host {
    fn log(&mut self, level: dialog::craft::plugin::log::Level, message: String) {
        self.logs.push(format!("{level:?}: {message}"));
    }
}

struct Args {
    wasm: String,
    entry: String,
    params: String,
    hook: bool,
    replies: Option<String>,
    svg: Option<String>,
    fuel: u64,
    calls: bool,
}

fn args() -> Result<Args> {
    let mut it = std::env::args().skip(1);
    let mut positional = Vec::new();
    let mut a = Args { wasm: String::new(), entry: String::new(), params: "{}".into(), hook: false, replies: None, svg: None, fuel: 100_000_000_000, calls: false };
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--hook" => a.hook = true,
            "--calls" => a.calls = true,
            "--replies" => a.replies = Some(it.next().context("--replies needs a file")?),
            "--svg" => a.svg = Some(it.next().context("--svg needs a file")?),
            "--fuel" => a.fuel = it.next().context("--fuel needs a number")?.parse()?,
            _ => positional.push(arg),
        }
    }
    match positional.as_slice() {
        [w, e] => (a.wasm, a.entry) = (w.clone(), e.clone()),
        [w, e, p] => (a.wasm, a.entry, a.params) = (w.clone(), e.clone(), p.clone()),
        _ => bail!("usage: mock-host <component.wasm> <entry> ['<params json>'] [--hook] [--replies f] [--svg f] [--fuel n] [--calls]"),
    }
    Ok(a)
}

fn main() -> Result<()> {
    if std::env::args().nth(1).as_deref() == Some("test") {
        return test_cases();
    }
    let a = args()?;
    let (outcome, fuel_used, host) = run_once(&a)?;
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for c in &host.calls {
        *counts.entry(c["command"].as_str().unwrap_or("")).or_default() += 1;
    }
    let mut report = json!({"outcome": outcome, "fuel_used": fuel_used, "host_calls": host.calls.len(), "commands": counts, "logs": host.logs});
    if a.calls {
        report["calls"] = Value::Array(host.calls.clone());
    }
    println!("{}", serde_json::to_string_pretty(&report)?);
    if let Some(path) = &a.svg {
        std::fs::write(path, svg(&host.sketches))?;
    }
    Ok(())
}

/// `mock-host test <wasm> <folder>`: run every case, print pass/fail, exit 1 on a failure.
fn test_cases() -> Result<()> {
    let rest: Vec<String> = std::env::args().skip(2).collect();
    let (mut positional, mut replies, mut fuel) = (Vec::new(), None, 100_000_000_000u64);
    let mut it = rest.into_iter();
    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--replies" => replies = it.next(),
            "--fuel" => fuel = it.next().context("--fuel needs a number")?.parse()?,
            _ => positional.push(arg),
        }
    }
    let [wasm, folder] = positional.as_slice() else { bail!("usage: mock-host test <component.wasm> <tests folder> [--replies f]") };
    let mut paths: Vec<_> = std::fs::read_dir(folder)?.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    let (mut passed, mut failed) = (0, 0);
    for path in paths {
        let Ok(case) = serde_json::from_str::<Value>(&std::fs::read_to_string(&path)?) else { continue };
        let Some(entry) = case["entry"].as_str() else { continue }; // a design, not a case
        let name = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let a = Args {
            wasm: wasm.clone(), entry: entry.into(), params: case.get("params").cloned().unwrap_or(json!({})).to_string(),
            hook: false, replies: replies.clone(), svg: None, fuel, calls: false,
        };
        let (outcome, fuel_used, _) = run_once(&a)?;
        let expect = &case["expect"];
        let tol = expect["tolerance"].as_f64().unwrap_or(1e-6);
        let problem = match (expect.get("error"), outcome.get("error")) {
            (Some(kind), Some(err)) => {
                let text = err.as_str().unwrap_or("");
                let kind_ok = kind == "any" || text.to_lowercase().replace('_', "").contains(&kind.as_str().unwrap_or("").replace('_', ""));
                let msg_ok = expect["message"].as_str().is_none_or(|m| text.contains(m));
                (!(kind_ok && msg_ok)).then(|| format!("error {text} does not match {kind} / {}", expect["message"]))
            }
            (Some(kind), None) => Some(format!("expected error {kind}, got {}", outcome["result"])),
            (None, Some(err)) => Some(format!("failed: {err}")),
            (None, None) => subset(&expect["reply"]["result"], &outcome["result"], tol, "result"),
        };
        match problem {
            None => {
                passed += 1;
                println!("pass  {name} ({entry}), {fuel_used} fuel{}", if expect.get("model").is_some() { "; expect.model not checked" } else { "" });
            }
            Some(why) => {
                failed += 1;
                println!("FAIL  {name} ({entry}): {why}");
            }
        }
    }
    println!("{passed} passed, {failed} failed (reply and error checks only; run solidcraft-cli plugin test for geometry)");
    if failed > 0 {
        std::process::exit(1);
    }
    Ok(())
}

/// Whether `got` holds every key of `want` (arrays item by item, numbers within `tol`, relative
/// or absolute below 1); `None` when it does, or the first difference.
fn subset(want: &Value, got: &Value, tol: f64, at: &str) -> Option<String> {
    match (want, got) {
        (Value::Null, _) => None,
        (Value::Object(w), Value::Object(g)) => w.iter().find_map(|(k, v)| match g.get(k) {
            Some(gv) => subset(v, gv, tol, &format!("{at}.{k}")),
            None => Some(format!("{at}.{k} is missing")),
        }),
        (Value::Array(w), Value::Array(g)) if w.len() == g.len() => {
            w.iter().zip(g).enumerate().find_map(|(i, (a, b))| subset(a, b, tol, &format!("{at}[{i}]")))
        }
        (Value::Number(w), Value::Number(g)) => {
            let (w, g) = (w.as_f64().unwrap_or(f64::NAN), g.as_f64().unwrap_or(f64::NAN));
            ((w - g).abs() > tol * w.abs().max(1.0)).then(|| format!("{at} is {g}, expected {w}"))
        }
        _ => (want != got).then(|| format!("{at} is {got}, expected {want}")),
    }
}

/// Load the component and run the entry (or its dialog hook) once.
fn run_once(a: &Args) -> Result<(Value, u64, Host)> {
    let mut config = Config::new();
    config.consume_fuel(true);
    let engine = Engine::new(&config)?;
    let component = Component::from_file(&engine, &a.wasm).with_context(|| format!("loading {}", a.wasm))?;
    let mut host = Host::default();
    if let Some(path) = &a.replies {
        let replies: Value = serde_json::from_str(&std::fs::read_to_string(path)?)?;
        host.replies = replies.as_object().ok_or_else(|| anyhow!("--replies must hold a JSON object"))?.clone().into_iter().collect();
    }
    let mut store = Store::new(&engine, host);
    store.set_fuel(a.fuel)?;
    let mut linker = Linker::<Host>::new(&engine);

    let outcome: Value = if a.hook {
        dialog::MockDialog::add_to_linker::<_, wasmtime::component::HasSelf<Host>>(&mut linker, |h| h)?;
        let plugin = dialog::MockDialog::instantiate(&mut store, &component, &linker)?;
        match plugin.craft_plugin_dialog_provider().call_update_fields(&mut store, &a.entry, &a.params)? {
            Ok(reply) => json!({"patch": serde_json::from_str::<Value>(&reply).unwrap_or(Value::String(reply))}),
            Err(e) => json!({"error": format!("{e:?}")}),
        }
    } else {
        command::MockCommand::add_to_linker::<_, wasmtime::component::HasSelf<Host>>(&mut linker, |h| h)?;
        let plugin = command::MockCommand::instantiate(&mut store, &component, &linker)?;
        match plugin.craft_plugin_entry().call_execute(&mut store, &a.entry, &a.params)? {
            Ok(reply) => json!({"result": serde_json::from_str::<Value>(&reply).unwrap_or(Value::String(reply))}),
            Err(e) => json!({"error": format!("{e:?}")}),
        }
    };
    let fuel_used = a.fuel - store.get_fuel()?;
    Ok((outcome, fuel_used, store.into_data()))
}

/// Every sketch's closed outlines, first sketch grey and the others blue, filleted corners round.
fn svg(sketches: &[Sketch]) -> String {
    let all = sketches.iter().flat_map(|s| s.outlines.iter().flat_map(|o| o.points.iter()));
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in all {
        for k in 0..2 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    if !lo[0].is_finite() {
        return r#"<svg xmlns="http://www.w3.org/2000/svg"/>"#.into();
    }
    let pad = 0.03 * (hi[0] - lo[0]).max(hi[1] - lo[1]);
    let (w, h) = (hi[0] - lo[0] + 2.0 * pad, hi[1] - lo[1] + 2.0 * pad);
    let mut out = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{} {} {w} {h}" width="{}" height="{}">"#,
        lo[0] - pad, -hi[1] - pad, 900.0, 900.0 * h / w
    );
    out.push_str(&format!(r#"<rect x="{}" y="{}" width="{w}" height="{h}" fill="white"/>"#, lo[0] - pad, -hi[1] - pad));
    for (i, s) in sketches.iter().enumerate() {
        let (fill, stroke) = if i == 0 && sketches.len() > 1 { ("#e2e8ef", "#34465b") } else { ("#328bd3", "#34465b") };
        let mut d = String::new();
        for o in &s.outlines {
            d.push_str(&outline_path(o, &s.fillets));
        }
        out.push_str(&format!(
            r#"<path d="{d}" fill="{fill}" fill-rule="evenodd" stroke="{stroke}" stroke-width="{}" data-sketch="{}"/>"#,
            0.002 * w.max(h),
            s.id
        ));
    }
    out.push_str("</svg>\n");
    out
}

/// An outline as SVG path data (y flipped), each filleted corner as an arc.
fn outline_path(o: &Outline, fillets: &HashMap<String, f64>) -> String {
    let n = o.points.len();
    let flip = |p: [f64; 2]| [p[0], -p[1]];
    if !o.closed {
        let pts: Vec<String> = o.points.iter().map(|&p| format!("{} {}", p[0], -p[1])).collect();
        return format!("M{}", pts.join(" L"));
    }
    // Corner k is where line k ends: point k+1.
    let mut d = String::new();
    for k in 0..n {
        let v = o.points[(k + 1) % n];
        let a = o.points[k];
        let b = o.points[(k + 2) % n];
        let r = fillets.get(&format!("{}.end", o.lines[k])).copied().unwrap_or(0.0);
        let (e1, e2) = ([v[0] - a[0], v[1] - a[1]], [b[0] - v[0], b[1] - v[1]]);
        let (l1, l2) = (e1[0].hypot(e1[1]), e2[0].hypot(e2[1]));
        let turn = (e1[0] * e2[1] - e1[1] * e2[0]).atan2(e1[0] * e2[0] + e1[1] * e2[1]);
        let t = r * (turn.abs() / 2.0).tan();
        let p1 = flip([v[0] - e1[0] / l1 * t, v[1] - e1[1] / l1 * t]);
        let p2 = flip([v[0] + e2[0] / l2 * t, v[1] + e2[1] / l2 * t]);
        d.push_str(&format!("{}{} {}", if k == 0 { "M" } else { "L" }, p1[0], p1[1]));
        if t > 0.0 {
            // y is flipped, so a left (counter-clockwise) turn draws clockwise.
            d.push_str(&format!(" A{r} {r} 0 0 {} {} {}", if turn > 0.0 { 0 } else { 1 }, p2[0], p2[1]));
        }
        d.push(' ');
    }
    d.push('Z');
    d
}
