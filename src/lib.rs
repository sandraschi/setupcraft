//! SetupCraft turns one company dossier into the onboarding package.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craft_biz::bus::Bus;
use craft_biz::company::{self, ApplyReport, Dossier};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

pub mod app;
pub mod desk;
pub mod desk_ui;
pub mod tools;
pub mod window;
pub mod wizard;

#[cfg(test)]
mod window_tests;

/// SetupCraft inside SMBCraft: the same window (wizard and founding desk) as
/// an embedded suite-shell page, on the default bus and the user's own desk
/// file, so the desk is the same in both apps.
pub fn open_embedded() -> craft_biz_ui::app::Shell<app::SetupApp> {
    craft_biz_ui::app::Shell::new(app::SetupApp::new(Bus::new(Bus::default_root())), None)
        .embedded()
}
/// One event delivered to the local craft-biz / SMB file bus.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BusDelivery {
    pub target: String,
    pub kind: String,
    pub event_id: String,
}

/// Publish a validated dossier's onboarding payloads to the local craft-biz / SMB bus.
///
/// Emits `company.onboarded` to `smbcraft` (carrying the full company summary,
/// fingerprint, package directory, and embedded seed payloads) plus targeted
/// seed events to `buchcraft`, `teamcraft`, `billcraft`, `contractcraft`,
/// `taskcraft`, `assetcraft`, and `wikicraft`.
pub fn publish_to_bus(
    bus: &Bus,
    dossier: &Dossier,
    out_dir: &Path,
) -> Result<Vec<BusDelivery>, String> {
    let fp = company::fingerprint(dossier).map_err(|e| e.to_string())?;
    let files = company::package(dossier).map_err(|e| e.to_string())?;
    let pkg_dir = out_dir.to_string_lossy().to_string();

    let json_part = |rel: &str| -> Value {
        files
            .iter()
            .find(|f| f.relative_path == rel)
            .and_then(|f| serde_json::from_str::<Value>(&f.body).ok())
            .unwrap_or(Value::Null)
    };
    let text_part = |rel: &str| -> String {
        files
            .iter()
            .find(|f| f.relative_path == rel)
            .map(|f| f.body.clone())
            .unwrap_or_default()
    };

    let opening = json_part("buchcraft/opening.json");
    let employees = json_part("teamcraft/employees.json");
    let seller = json_part("billcraft/seller.json");
    let drafts = json_part("contractcraft/drafts.json");
    let tasks = json_part("taskcraft/tasks.json");
    let machine = json_part("assetcraft/machine.json");
    let handbook = text_part("wikicraft/handbook.md");

    let smb_payload = json!({
        "fingerprint": fp,
        "package_dir": pkg_dir,
        "company": {
            "name": dossier.company.name,
            "city": dossier.company.city,
            "uid": dossier.company.uid,
            "fnr": dossier.company.fnr,
            "email": dossier.company.email,
        },
        "opening": opening,
        "employees": employees,
        "seller": seller,
        "tasks": tasks,
        "machine": machine,
        "handbook": handbook,
    });

    let targets: [(&str, &str, Value); 8] = [
        ("smbcraft", "company.onboarded", smb_payload),
        (
            "buchcraft",
            "company.opening",
            json!({"fingerprint": fp, "package_dir": pkg_dir, "opening": opening}),
        ),
        (
            "teamcraft",
            "company.employees",
            json!({"fingerprint": fp, "package_dir": pkg_dir, "employees": employees}),
        ),
        (
            "billcraft",
            "company.seller",
            json!({"fingerprint": fp, "package_dir": pkg_dir, "seller": seller}),
        ),
        (
            "contractcraft",
            "company.drafts",
            json!({"fingerprint": fp, "package_dir": pkg_dir, "drafts": drafts}),
        ),
        (
            "taskcraft",
            "company.tasks",
            json!({"fingerprint": fp, "package_dir": pkg_dir, "tasks": tasks}),
        ),
        (
            "assetcraft",
            "company.machine",
            json!({"fingerprint": fp, "package_dir": pkg_dir, "machine": machine}),
        ),
        (
            "wikicraft",
            "company.handbook",
            json!({"fingerprint": fp, "package_dir": pkg_dir, "relative_path": "wikicraft/handbook.md", "company": dossier.company.name}),
        ),
    ];

    let mut delivered = Vec::with_capacity(targets.len());
    for (target, kind, payload) in targets {
        let ev = bus
            .emit("setupcraft", target, kind, payload)
            .map_err(|e| format!("bus emit {target}/{kind}: {e}"))?;
        delivered.push(BusDelivery {
            target: target.to_string(),
            kind: kind.to_string(),
            event_id: ev.id,
        });
    }
    Ok(delivered)
}

fn resolve_bus(args: &[String]) -> Option<Bus> {
    if has(args, "--no-bus") {
        return None;
    }
    let root = flag(args, "--bus")
        .map(PathBuf::from)
        .unwrap_or_else(|_| Bus::default_root());
    Some(Bus::new(root))
}

fn report_with_bus(
    report: &ApplyReport,
    bus: Option<(&Bus, Vec<BusDelivery>)>,
) -> Result<String, String> {
    let mut val = serde_json::to_value(report).map_err(|e| e.to_string())?;
    if let Some((b, deliveries)) = bus {
        if let Some(obj) = val.as_object_mut() {
            obj.insert(
                "bus_root".into(),
                Value::String(b.root().to_string_lossy().to_string()),
            );
            obj.insert(
                "bus_published".into(),
                Value::Array(
                    deliveries
                        .into_iter()
                        .map(|d| json!({"target": d.target, "kind": d.kind, "id": d.event_id}))
                        .collect(),
                ),
            );
        }
    }
    pretty_value(&val)
}

pub fn run<I, S>(args: I) -> Result<String, String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let args: Vec<String> = args.into_iter().map(|s| s.as_ref().to_string()).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("");
    match cmd {
        "prepare" => prepare(&args[1..]),
        "template" => template(&args[1..]),
        "acknowledge" => acknowledge(&args[1..]),
        "demo-write" => demo_write(&args[1..]),
        "apply" => apply(&args[1..]),
        "publish" => publish(&args[1..]),
        "dry-run" => dry_run(&args[1..]),
        "fingerprint" => fingerprint(&args[1..]),
        _ => Err(help()),
    }
}

fn demo_write(args: &[String]) -> Result<String, String> {
    let out = flag(args, "--out")?;
    let out_path = PathBuf::from(out);
    let accept = has(args, "--accept-demo");
    let dossier = company::sandrasteve_demo();
    let report =
        company::write_package(out_path.as_path(), &dossier, accept).map_err(|e| e.to_string())?;
    let bus_info = match resolve_bus(args) {
        Some(bus) => {
            let deliveries = publish_to_bus(&bus, &dossier, out_path.as_path())?;
            Some((bus, deliveries))
        }
        None => None,
    };
    let bus_ref = bus_info.as_ref().map(|(b, d)| (b, d.clone()));
    report_with_bus(&report, bus_ref)
}

fn prepare(args: &[String]) -> Result<String, String> {
    if has(args, "--json") {
        let sections: Vec<Value> = craft_biz::advice::sections()
            .iter()
            .map(|s| json!({"id": s.id, "title": s.title, "body": s.body}))
            .collect();
        return pretty_value(&json!({"sections": sections}));
    }
    Ok(craft_biz::advice::markdown())
}

fn template(args: &[String]) -> Result<String, String> {
    let out = PathBuf::from(flag(args, "--out")?);
    company::save_dossier(&out, &company::startup_template()).map_err(|e| e.to_string())?;
    pretty_value(&json!({"wrote": out, "acknowledged": false}))
}

fn acknowledge(args: &[String]) -> Result<String, String> {
    let path = PathBuf::from(flag(args, "--dossier")?);
    let mut dossier = company::load_unvalidated(&path).map_err(|e| e.to_string())?;
    company::acknowledge(&mut dossier);
    company::save_dossier(&path, &dossier).map_err(|e| e.to_string())?;
    pretty_value(&json!({"acknowledged": true}))
}

fn apply(args: &[String]) -> Result<String, String> {
    let dossier = company::load_unvalidated(PathBuf::from(flag(args, "--dossier")?).as_path())
        .map_err(|e| e.to_string())?;
    let out = flag(args, "--out")?;
    let out_path = PathBuf::from(out);
    let report = company::write_package(out_path.as_path(), &dossier, has(args, "--accept-demo"))
        .map_err(|e| e.to_string())?;
    let bus_info = match resolve_bus(args) {
        Some(bus) => {
            let deliveries = publish_to_bus(&bus, &dossier, out_path.as_path())?;
            Some((bus, deliveries))
        }
        None => None,
    };
    let bus_ref = bus_info.as_ref().map(|(b, d)| (b, d.clone()));
    report_with_bus(&report, bus_ref)
}

fn publish(args: &[String]) -> Result<String, String> {
    let dossier = company::load_dossier(PathBuf::from(flag(args, "--dossier")?).as_path())
        .map_err(|e| e.to_string())?;
    let out_path = PathBuf::from(flag(args, "--out")?);
    let bus_root = flag(args, "--bus")
        .map(PathBuf::from)
        .unwrap_or_else(|_| Bus::default_root());
    let bus = Bus::new(bus_root);
    let deliveries = publish_to_bus(&bus, &dossier, out_path.as_path())?;
    pretty_value(&json!({
        "bus_root": bus.root().to_string_lossy(),
        "published": deliveries.iter().map(|d| json!({"target": d.target, "kind": d.kind, "id": d.event_id})).collect::<Vec<_>>(),
    }))
}

fn dry_run(args: &[String]) -> Result<String, String> {
    let dossier = company::load_dossier(PathBuf::from(flag(args, "--dossier")?).as_path())
        .map_err(|e| e.to_string())?;
    let files = company::package(&dossier).map_err(|e| e.to_string())?;
    let value = json!({
        "fingerprint": company::fingerprint(&dossier).map_err(|e| e.to_string())?,
        "files": files.iter().map(|f| f.relative_path.clone()).collect::<Vec<_>>(),
        "written": false,
    });
    pretty_value(&value)
}

fn fingerprint(args: &[String]) -> Result<String, String> {
    let dossier = company::load_dossier(PathBuf::from(flag(args, "--dossier")?).as_path())
        .map_err(|e| e.to_string())?;
    let value = json!({
        "fingerprint": company::fingerprint(&dossier).map_err(|e| e.to_string())?,
    });
    pretty_value(&value)
}

fn flag<'a>(args: &'a [String], name: &str) -> Result<&'a str, String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
        .filter(|v| !v.starts_with("--"))
        .ok_or_else(|| format!("{name} needs a value"))
}

fn has(args: &[String], name: &str) -> bool {
    args.iter().any(|a| a == name)
}

fn pretty_value(value: &Value) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| e.to_string())
}

fn help() -> String {
    "commands: prepare [--json] | template --out FILE | acknowledge --dossier FILE | demo-write --out DIR --accept-demo [--bus DIR | --no-bus] | apply --dossier FILE --out DIR [--accept-demo] [--bus DIR | --no-bus] | publish --dossier FILE --out DIR [--bus DIR] | dry-run --dossier FILE | fingerprint --dossier FILE".into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn demo_write_is_idempotent_and_refuses_a_silent_demo() {
        let dir = std::env::temp_dir().join(format!("setupcraft-demo-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let out = dir.to_string_lossy().to_string();
        assert!(run(["demo-write", "--out", &out]).is_err());
        let first = run(["demo-write", "--out", &out, "--accept-demo", "--no-bus"]).unwrap();
        assert!(first.contains("\"unchanged\": []"));
        assert!(first.contains("employees=2"));
        let second = run(["demo-write", "--out", &out, "--accept-demo", "--no-bus"]).unwrap();
        assert!(second.contains("\"changed\": []"));
        let dossier = dir.join("dossier.json");
        let printed = run(["dry-run", "--dossier", dossier.to_str().unwrap()]).unwrap();
        assert!(printed.contains("\"written\": false"));
        assert!(printed.contains("teamcraft/employees.json"));
        assert!(printed.contains("beraterpaket/index.txt"));
        assert!(printed.contains("advice/prepare.md"));
        let guide = run(["prepare"]).unwrap();
        assert!(guide.contains("FlexKapG"));
        assert!(guide.contains("Österreich kennt sie nicht"));
        let form =
            std::env::temp_dir().join(format!("setupcraft-form-{}.json", std::process::id()));
        let form_s = form.to_string_lossy().to_string();
        run(["template", "--out", &form_s]).unwrap();
        let refused = run(["apply", "--dossier", &form_s, "--out", &out]).unwrap_err();
        assert!(refused.contains("prepare"));
        run(["acknowledge", "--dossier", &form_s]).unwrap();
        let still = run(["apply", "--dossier", &form_s, "--out", &out]).unwrap_err();
        assert!(still.contains("UID"));
        let _ = fs::remove_file(&form);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn demo_write_publishes_onboarding_events_to_smb_bus() {
        let dir = std::env::temp_dir().join(format!("setupcraft-bus-pkg-{}", std::process::id()));
        let bus_dir =
            std::env::temp_dir().join(format!("setupcraft-bus-root-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&bus_dir);
        let out = dir.to_string_lossy().to_string();
        let bus_s = bus_dir.to_string_lossy().to_string();

        let res = run([
            "demo-write",
            "--out",
            &out,
            "--accept-demo",
            "--bus",
            &bus_s,
        ])
        .unwrap();
        assert!(res.contains("\"bus_published\""));
        assert!(res.contains("\"company.onboarded\""));

        let bus = Bus::new(&bus_dir);
        let smb_pending = bus.pending("smbcraft").unwrap();
        assert_eq!(smb_pending.len(), 1);
        assert_eq!(smb_pending[0].kind, "company.onboarded");
        assert_eq!(smb_pending[0].source, "setupcraft");
        assert_eq!(bus.pending("buchcraft").unwrap().len(), 1);
        assert_eq!(bus.pending("teamcraft").unwrap().len(), 1);
        assert_eq!(bus.pending("billcraft").unwrap().len(), 1);
        assert_eq!(bus.pending("taskcraft").unwrap().len(), 1);
        assert_eq!(bus.pending("assetcraft").unwrap().len(), 1);

        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir_all(&bus_dir);
    }
}
