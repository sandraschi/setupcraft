//! SetupCraft turns one company dossier into the onboarding package.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craft_biz::company::{self, ApplyReport};
use serde_json::{json, Value};
use std::path::PathBuf;

pub mod wizard;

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
        "dry-run" => dry_run(&args[1..]),
        "fingerprint" => fingerprint(&args[1..]),
        _ => Err(help()),
    }
}

fn demo_write(args: &[String]) -> Result<String, String> {
    let out = flag(args, "--out")?;
    let accept = has(args, "--accept-demo");
    let report = company::write_package(
        PathBuf::from(out).as_path(),
        &company::sandrasteve_demo(),
        accept,
    )
    .map_err(|e| e.to_string())?;
    pretty(&report)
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
    let report = company::write_package(
        PathBuf::from(out).as_path(),
        &dossier,
        has(args, "--accept-demo"),
    )
    .map_err(|e| e.to_string())?;
    pretty(&report)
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

fn pretty(report: &ApplyReport) -> Result<String, String> {
    serde_json::to_string_pretty(report).map_err(|e| e.to_string())
}

fn pretty_value(value: &Value) -> Result<String, String> {
    serde_json::to_string_pretty(value).map_err(|e| e.to_string())
}

fn help() -> String {
    "commands: prepare [--json] | template --out FILE | acknowledge --dossier FILE | demo-write --out DIR --accept-demo | apply --dossier FILE --out DIR [--accept-demo] | dry-run --dossier FILE | fingerprint --dossier FILE".into()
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
        let first = run(["demo-write", "--out", &out, "--accept-demo"]).unwrap();
        assert!(first.contains("\"unchanged\": []"));
        assert!(first.contains("employees=2"));
        let second = run(["demo-write", "--out", &out, "--accept-demo"]).unwrap();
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
}
