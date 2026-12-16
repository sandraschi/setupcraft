//! SetupCraft's MCP tool table. Every tool runs the same code path as the
//! command line (`crate::run`), so CLI, MCP and the window cannot drift apart.

use craft_biz::mcp::{self, ToolHost};
use serde_json::{json, Value};

/// Tools that only read. Marked `readOnlyHint` so an agent or the in-app chat
/// may call them without asking; every other tool writes files or bus events.
const READ_ONLY: &[&str] = &[
    "setup_status",
    "setup_prepare",
    "setup_dry_run",
    "setup_fingerprint",
];

fn with_hint(mut t: Value) -> Value {
    let read_only = t["name"].as_str().is_some_and(|n| READ_ONLY.contains(&n));
    if let Some(o) = t.as_object_mut() {
        o.insert("annotations".into(), json!({ "readOnlyHint": read_only }));
    }
    t
}

pub fn tools() -> Vec<Value> {
    let s = |d: &str| json!({"type": "string", "description": d});
    let b = |d: &str| json!({"type": "boolean", "description": d});
    vec![
        mcp::tool(
            "setup_status",
            "Version, number of guide sections and the forms this wizard founds (GmbH, FlexKapG)",
            json!({}),
            &[],
        ),
        mcp::tool(
            "setup_prepare",
            "The founding guide (Gruendung in Austria) as Markdown, or as sections with json=true",
            json!({"json": b("Return the sections as JSON instead of Markdown")}),
            &[],
        ),
        mcp::tool(
            "setup_template",
            "Write a blank company dossier (seat Graz) to a file, not yet acknowledged",
            json!({"out": s("Dossier file to write (JSON)")}),
            &["out"],
        ),
        mcp::tool(
            "setup_acknowledge",
            "Mark a dossier as prepared: its owner has read the founding guide",
            json!({"dossier": s("Dossier file")}),
            &["dossier"],
        ),
        mcp::tool(
            "setup_dry_run",
            "Validate a dossier and list the files the onboarding package would contain; writes nothing",
            json!({"dossier": s("Dossier file")}),
            &["dossier"],
        ),
        mcp::tool(
            "setup_fingerprint",
            "The dossier's fingerprint (company, UID, people, vendor) for comparing packages",
            json!({"dossier": s("Dossier file")}),
            &["dossier"],
        ),
        mcp::tool(
            "setup_apply",
            "Write the onboarding package for a dossier and send the seed events to the craft apps on the bus",
            json!({
                "dossier": s("Dossier file"),
                "out": s("Output folder for the package"),
                "accept_demo": b("Allow the labelled sandrasteve demo company"),
                "bus": s("Bus folder (default: the craft-biz bus)"),
                "no_bus": b("Write the package only, send no events")
            }),
            &["dossier", "out"],
        ),
        mcp::tool(
            "setup_publish",
            "Send the seed events of an already written package to the craft apps on the bus",
            json!({
                "dossier": s("Dossier file"),
                "out": s("Package folder"),
                "bus": s("Bus folder (default: the craft-biz bus)")
            }),
            &["dossier", "out"],
        ),
        mcp::tool(
            "setup_demo_write",
            "Write the labelled sandrasteve demo company package (needs accept_demo)",
            json!({
                "out": s("Output folder"),
                "accept_demo": b("Required: confirms this is the demo company"),
                "bus": s("Bus folder (default: the craft-biz bus)"),
                "no_bus": b("Write the package only, send no events")
            }),
            &["out"],
        ),
    ]
    .into_iter()
    .map(with_hint)
    .collect()
}

/// Run one tool. Arguments become the CLI flags of the same command.
pub fn call(name: &str, args: &Value) -> Result<Value, String> {
    let name = mcp::normalize_tool_name(name);
    let str_arg = |k: &str| args.get(k).and_then(Value::as_str).map(str::to_string);
    let flag = |k: &str| args.get(k).and_then(Value::as_bool).unwrap_or(false);
    let mut cli: Vec<String> = Vec::new();
    let mut push = |flag_name: &str, key: &str| {
        if let Some(v) = str_arg(key) {
            cli.push(flag_name.to_string());
            cli.push(v);
        }
    };
    let cmd = match name.as_str() {
        "setup_status" => {
            return Ok(json!({
                "app": "SetupCraft",
                "version": env!("CARGO_PKG_VERSION"),
                "advice_sections": craft_biz::advice::sections().len(),
                "forms": ["GmbH", "FlexKapG"],
                "bus_root": craft_biz::bus::Bus::default_root().to_string_lossy(),
            }))
        }
        "setup_prepare" => "prepare",
        "setup_template" => {
            push("--out", "out");
            "template"
        }
        "setup_acknowledge" => {
            push("--dossier", "dossier");
            "acknowledge"
        }
        "setup_dry_run" => {
            push("--dossier", "dossier");
            "dry-run"
        }
        "setup_fingerprint" => {
            push("--dossier", "dossier");
            "fingerprint"
        }
        "setup_apply" => {
            push("--dossier", "dossier");
            push("--out", "out");
            push("--bus", "bus");
            "apply"
        }
        "setup_publish" => {
            push("--dossier", "dossier");
            push("--out", "out");
            push("--bus", "bus");
            "publish"
        }
        "setup_demo_write" => {
            push("--out", "out");
            push("--bus", "bus");
            "demo-write"
        }
        other => return Err(format!("unknown tool {other}")),
    };
    if name == "setup_prepare" && flag("json") {
        cli.push("--json".into());
    }
    if flag("accept_demo") {
        cli.push("--accept-demo".into());
    }
    if flag("no_bus") {
        cli.push("--no-bus".into());
    }
    let mut argv = vec![cmd.to_string()];
    argv.extend(cli);
    let text = crate::run(argv)?;
    Ok(serde_json::from_str(&text).unwrap_or_else(|_| json!({ "markdown": text })))
}

/// `setupcraft mcp`: the stdio MCP server.
pub struct Host;

impl ToolHost for Host {
    fn server_name(&self) -> &str {
        "setupcraft"
    }
    fn server_version(&self) -> &str {
        env!("CARGO_PKG_VERSION")
    }
    fn tools(&self) -> Vec<Value> {
        tools()
    }
    fn call(&mut self, name: &str, args: &Value) -> Result<Value, String> {
        call(name, args)
    }
}
