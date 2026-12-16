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
    "setup_desk_status",
    "setup_legal_forms",
    "setup_employer_cost",
    "setup_dilution",
    "setup_grants",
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
    .chain(desk_tools())
    .map(with_hint)
    .collect()
}

/// The founding desk (AT / UK / US): `desk.rs`. Every desk tool takes an
/// optional `desk` file; default `%LOCALAPPDATA%\setupcraft\desk.json`.
fn desk_tools() -> Vec<Value> {
    let s = |d: &str| json!({"type": "string", "description": d});
    let i = |d: &str| json!({"type": "integer", "description": d});
    let b = |d: &str| json!({"type": "boolean", "description": d});
    let n = |d: &str| json!({"type": "number", "description": d});
    let desk = s("Desk file (default: %LOCALAPPDATA%\\setupcraft\\desk.json)");
    let with_desk = |mut props: Value| {
        if let Some(o) = props.as_object_mut() {
            o.insert("desk".into(), desk.clone());
        }
        props
    };
    vec![
        mcp::tool("setup_desk_status", "Founding desk: company, country, legal form, checklist progress, cap table totals, runway, queued grants", with_desk(json!({})), &[]),
        mcp::tool("setup_desk_set", "Set company name, country (AT, UK, US), founder mode (solo, mates) or legal form id", with_desk(json!({"company_name": s("Company or trade name"), "country": s("AT, UK or US"), "mode": s("solo or mates"), "form_id": s("Legal form id, e.g. at_gmbh (see setup_legal_forms)")})), &[]),
        mcp::tool("setup_desk_check", "Tick or untick one step of the legal form's filing checklist", with_desk(json!({"step_id": s("Step id from setup_legal_forms"), "done": b("true: done, false: open")})), &["step_id", "done"]),
        mcp::tool("setup_grant_add", "Add a founder or shareholder grant to the cap table (48/12 vesting by default)", with_desk(json!({"name": s("Shareholder name"), "role": s("Role, e.g. Co-Founder"), "shares": i("Number of shares"), "vesting_months": i("Vesting months (default 48)"), "cliff_months": i("Cliff months (default 12)"), "start_date": s("Vesting start YYYY-MM-DD (default today)"), "paid_in_cents": i("Capital paid in, cents")})), &["name", "shares"]),
        mcp::tool("setup_grant_remove", "Remove a grant from the cap table", with_desk(json!({"id": s("Grant id, e.g. sh-1")})), &["id"]),
        mcp::tool("setup_grant_toggle_83b", "Mark or unmark the US Section 83(b) election as filed for a grant", with_desk(json!({"id": s("Grant id")})), &["id"]),
        mcp::tool("setup_sim_set", "Set runway and convertible note inputs (amounts in cents)", with_desk(json!({"founder_cash_cents": i("Founder cash"), "angel_cents": i("Angel money"), "grant_cents": i("Grants"), "hw_capex_cents": i("Hardware batch CapEx"), "opex_monthly_cents": i("Fixed OpEx per month"), "hire_gross_monthly_cents": i("Gross salary per hire per month"), "hire_count": i("Headcount"), "geringfuegig": b("Austrian marginal employment"), "note_principal_cents": i("Note principal"), "note_cap_cents": i("Valuation cap"), "note_discount_pct": n("Discount percent"), "note_pre_money_cents": i("Priced pre-money")})), &[]),
        mcp::tool("setup_grant_queue", "Queue a grant program as an application (sent to SMBCraft as a task on publish)", with_desk(json!({"grant_id": s("Grant program id from setup_grants")})), &["grant_id"]),
        mcp::tool("setup_legal_forms", "Legal forms with capital, liability, tax, accounting and the filing steps, for a country and founder mode", json!({"country": s("AT, UK or US (default: the desk's)"), "mode": s("solo or mates (default: the desk's)"), "desk": desk.clone()}), &[]),
        mcp::tool("setup_employer_cost", "True employer cost of one hire: AT 14 salaries plus Lohnnebenkosten, UK NIC and pension, US FICA", json!({"monthly_gross_cents": i("Gross salary per month, cents"), "country": s("AT, UK or US (default AT)"), "geringfuegig": b("Austrian marginal employment")}), &["monthly_gross_cents"]),
        mcp::tool("setup_dilution", "How a Wandeldarlehen / SAFE converts at a priced round: effective valuation, angel and founder share", json!({"principal_cents": i("Principal"), "cap_cents": i("Valuation cap"), "discount_pct": n("Discount percent"), "pre_money_cents": i("Priced pre-money")}), &["principal_cents", "cap_cents", "discount_pct", "pre_money_cents"]),
        mcp::tool("setup_grants", "Non-dilutive grant programs for a country (FFG, aws, Wirtschaftsagentur Wien, Innovate UK, SBIR)", json!({"country": s("AT, UK or US (default AT)")}), &[]),
        mcp::tool("setup_desk_export", "Write the startup briefing pack (HTML) or the cap table (CSV) to a file", with_desk(json!({"kind": s("startup_pack or cap_table"), "out": s("File to write")})), &["kind", "out"]),
        mcp::tool("setup_desk_publish", "Send the desk to SMBCraft (company.founding: jurisdiction, currency, form, checklist, cap table, grant applications)", with_desk(json!({"bus": s("Bus folder (default: the craft-biz bus)")})), &[]),
    ]
}

fn desk_call(name: &str, args: &Value) -> Option<Result<Value, String>> {
    use crate::desk::{Desk, ShareholderGrant};
    use craft_biz::founding::{
        estimate_employer_cost, forms_for, grants_for, simulate_convertible_dilution, FounderMode,
        Jurisdiction,
    };
    let path = args
        .get("desk")
        .and_then(Value::as_str)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(Desk::default_path);
    let st = |k: &str| args.get(k).and_then(Value::as_str).map(str::trim);
    let int = |k: &str| args.get(k).and_then(Value::as_i64);
    let country = |k: &str, fallback: Jurisdiction| -> Result<Jurisdiction, String> {
        match st(k) {
            Some(c) => {
                Jurisdiction::from_str_loose(c).ok_or_else(|| format!("unknown country {c}"))
            }
            None => Ok(fallback),
        }
    };
    let mut desk = Desk::load(&path);
    let save = |d: &Desk| d.save(&path).map(|()| d.status());
    let r = (|| -> Result<Value, String> {
        match name {
            "setup_desk_status" => Ok(desk.status()),
            "setup_desk_set" => {
                if let Some(n) = st("company_name") {
                    desk.company_name = n.to_string();
                }
                desk.set_country(country("country", desk.country)?);
                if let Some(m) = st("mode") {
                    desk.set_mode(
                        FounderMode::from_str_loose(m)
                            .ok_or_else(|| format!("unknown mode {m}"))?,
                    );
                }
                if let Some(f) = st("form_id") {
                    if !forms_for(desk.country, desk.mode).iter().any(|x| x.id == f) {
                        return Err(format!("{f} is not a legal form for this country and mode"));
                    }
                    desk.form_id = f.to_string();
                }
                save(&desk)
            }
            "setup_desk_check" => {
                let step = st("step_id").ok_or("step_id is required")?;
                let done = args
                    .get("done")
                    .and_then(Value::as_bool)
                    .ok_or("done is required")?;
                desk.set_step(step, done)?;
                save(&desk)
            }
            "setup_grant_add" => {
                let id = desk.add_grant(ShareholderGrant {
                    id: String::new(),
                    name: st("name").unwrap_or_default().to_string(),
                    role: st("role").unwrap_or("Co-Founder").to_string(),
                    shares: int("shares").unwrap_or(0).max(0) as u64,
                    vesting_months: int("vesting_months").unwrap_or(48).clamp(0, 240) as u32,
                    cliff_months: int("cliff_months").unwrap_or(12).clamp(0, 240) as u32,
                    start_date: st("start_date").unwrap_or_default().to_string(),
                    paid_in_cents: int("paid_in_cents").unwrap_or(0),
                    eighty_three_b_filed: false,
                })?;
                desk.save(&path)?;
                Ok(json!({"added": id, "status": desk.status()}))
            }
            "setup_grant_remove" => {
                let id = st("id").ok_or("id is required")?;
                if !desk.remove_grant(id) {
                    return Err(format!("no grant {id}"));
                }
                save(&desk)
            }
            "setup_grant_toggle_83b" => {
                let id = st("id").ok_or("id is required")?;
                let on = desk
                    .toggle_83b(id)
                    .ok_or_else(|| format!("no grant {id}"))?;
                desk.save(&path)?;
                Ok(json!({"id": id, "eighty_three_b_filed": on}))
            }
            "setup_sim_set" => {
                let s = &mut desk.sim;
                let set = |k: &str, v: &mut i64| {
                    if let Some(x) = args.get(k).and_then(Value::as_i64) {
                        *v = x;
                    }
                };
                set("founder_cash_cents", &mut s.founder_cash_cents);
                set("angel_cents", &mut s.angel_cents);
                set("grant_cents", &mut s.grant_cents);
                set("hw_capex_cents", &mut s.hw_capex_cents);
                set("opex_monthly_cents", &mut s.opex_monthly_cents);
                set("hire_gross_monthly_cents", &mut s.hire_gross_monthly_cents);
                set("hire_count", &mut s.hire_count);
                set("note_principal_cents", &mut s.note_principal_cents);
                set("note_cap_cents", &mut s.note_cap_cents);
                set("note_pre_money_cents", &mut s.note_pre_money_cents);
                if let Some(g) = args.get("geringfuegig").and_then(Value::as_bool) {
                    s.geringfuegig = g;
                }
                if let Some(d) = args.get("note_discount_pct").and_then(Value::as_f64) {
                    s.note_discount_pct = d;
                }
                desk.save(&path)?;
                Ok(json!({"runway": desk.runway(), "dilution": desk.dilution()}))
            }
            "setup_grant_queue" => {
                desk.queue_grant(st("grant_id").ok_or("grant_id is required")?)?;
                save(&desk)
            }
            "setup_legal_forms" => {
                let c = country("country", desk.country)?;
                let m = match st("mode") {
                    Some(m) => {
                        FounderMode::from_str_loose(m).ok_or_else(|| format!("unknown mode {m}"))?
                    }
                    None => desk.mode,
                };
                serde_json::to_value(forms_for(c, m)).map_err(|e| e.to_string())
            }
            "setup_employer_cost" => {
                let c = country("country", Jurisdiction::Austria)?;
                let gross = int("monthly_gross_cents").ok_or("monthly_gross_cents is required")?;
                let g = args
                    .get("geringfuegig")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                serde_json::to_value(estimate_employer_cost(c, gross, g)).map_err(|e| e.to_string())
            }
            "setup_dilution" => {
                let need = |k: &str| int(k).ok_or_else(|| format!("{k} is required"));
                let disc = args
                    .get("discount_pct")
                    .and_then(Value::as_f64)
                    .ok_or("discount_pct is required")?;
                let d = simulate_convertible_dilution(
                    need("principal_cents")?,
                    need("cap_cents")?,
                    disc,
                    need("pre_money_cents")?,
                );
                serde_json::to_value(d).map_err(|e| e.to_string())
            }
            "setup_grants" => {
                let c = country("country", Jurisdiction::Austria)?;
                serde_json::to_value(grants_for(c)).map_err(|e| e.to_string())
            }
            "setup_desk_export" => {
                let out = std::path::PathBuf::from(st("out").ok_or("out is required")?);
                let body = match st("kind") {
                    Some("startup_pack") => desk.startup_pack_html(),
                    Some("cap_table") => desk.cap_table_csv(),
                    other => {
                        return Err(format!(
                            "kind must be startup_pack or cap_table, not {other:?}"
                        ))
                    }
                };
                if let Some(dir) = out.parent().filter(|d| !d.as_os_str().is_empty()) {
                    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
                }
                std::fs::write(&out, body).map_err(|e| e.to_string())?;
                Ok(json!({"wrote": out.to_string_lossy()}))
            }
            "setup_desk_publish" => {
                let bus = craft_biz::bus::Bus::new(
                    st("bus")
                        .map(std::path::PathBuf::from)
                        .unwrap_or_else(craft_biz::bus::Bus::default_root),
                );
                let id = desk.publish(&bus)?;
                desk.save(&path)?;
                Ok(json!({"event": id, "target": "smbcraft", "kind": "company.founding"}))
            }
            _ => Err(String::new()),
        }
    })();
    match r {
        Err(e) if e.is_empty() => None,
        other => Some(other),
    }
}

/// Run one tool. Arguments become the CLI flags of the same command.
pub fn call(name: &str, args: &Value) -> Result<Value, String> {
    let name = mcp::normalize_tool_name(name);
    if let Some(r) = desk_call(&name, args) {
        return r;
    }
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
