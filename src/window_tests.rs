//! Window and tool-table tests for the suite-shell SetupCraft.

use crate::app::{SetupApp, COVERAGE, VIEWS};
use crate::tools;
use craft_biz::bus::Bus;
use craft_biz_ui::app::{Args, Shell, SuiteApp};
use serde_json::{json, Value};

fn test_app() -> SetupApp {
    let bus =
        Bus::new(std::env::temp_dir().join(format!("setupcraft-test-bus-{}", std::process::id())));
    SetupApp::new(bus)
}

fn names(list: &[Value]) -> Vec<String> {
    list.iter()
        .filter_map(|t| t.get("name").and_then(Value::as_str).map(String::from))
        .collect()
}

#[test]
fn tool_table_has_the_cli_commands_and_marks_readers() {
    let list = tools::tools();
    let n = names(&list);
    for want in [
        "setup_status",
        "setup_prepare",
        "setup_template",
        "setup_acknowledge",
        "setup_dry_run",
        "setup_fingerprint",
        "setup_apply",
        "setup_publish",
        "setup_demo_write",
    ] {
        assert!(n.contains(&want.to_string()), "missing {want} in {n:?}");
    }
    let read_only: Vec<String> = list
        .iter()
        .filter(|t| t["annotations"]["readOnlyHint"] == json!(true))
        .filter_map(|t| t["name"].as_str().map(String::from))
        .collect();
    assert!(read_only.contains(&"setup_dry_run".to_string()));
    assert!(!read_only.contains(&"setup_apply".to_string()));
}

#[test]
fn tools_run_the_same_code_as_the_cli() {
    let guide = tools::call("setup_prepare", &json!({})).unwrap();
    assert!(guide["markdown"]
        .as_str()
        .unwrap_or("")
        .contains("FlexKapG"));
    let dir = std::env::temp_dir().join(format!("setupcraft-tool-demo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let out = dir.to_string_lossy().to_string();
    let refused = tools::call("setup_demo_write", &json!({"out": out}));
    assert!(refused.is_err(), "a demo needs accept_demo");
    let written = tools::call(
        "setup_demo_write",
        &json!({"out": out, "accept_demo": true, "no_bus": true}),
    )
    .unwrap();
    assert!(written.to_string().contains("employees=2"));
    let dossier = dir.join("dossier.json").to_string_lossy().to_string();
    let dry = tools::call("setup_dry_run", &json!({"dossier": dossier})).unwrap();
    assert_eq!(dry["written"], json!(false));
    assert!(tools::call("setup_nope", &json!({})).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn every_tool_has_a_place_in_the_window() {
    craft_biz_ui::coverage::check(&tools::tools(), COVERAGE).unwrap();
}

#[test]
fn nav_lists_every_view_and_the_guide_gates_the_forms() {
    let mut app = test_app();
    let f = craft_biz_ui::app::Frame::idle();
    assert_eq!(app.nav(&f).len(), VIEWS);
    let status = app.call("setup_status", &json!({})).unwrap();
    assert_eq!(status["advice_read"], json!(0));
    assert_eq!(status["forms_open"], json!(false));
}

#[test]
fn chat_is_on_and_sees_the_wizard_step() {
    let mut app = test_app();
    assert!(app.chat());
    let sel = app.chat_selection(0).unwrap();
    assert_eq!(sel["step"], json!("Welcome"));
    assert_eq!(sel["forms_open"], json!(false));
}

#[test]
fn smoke_checks_menu_parity_and_glyphs() {
    let mut shell = Shell::new(test_app(), None);
    let out = shell.smoke().unwrap();
    assert!(out.get("menu_check").is_some());
}

#[test]
fn english_shell_leaves_no_error() {
    let mut shell = Shell::new(test_app(), None).with_args(&Args {
        lang: Some("en".into()),
        ..Args::default()
    });
    assert!(shell.menu_check().is_ok());
}

#[test]
fn every_view_renders_in_both_themes() {
    use egui_kittest::Harness;
    for dark in [false, true] {
        let shell = Shell::new(test_app(), None).with_args(&Args {
            lang: Some("de".into()),
            dark: Some(dark),
            ..Args::default()
        });
        let mut h = Harness::builder()
            .with_size([1440.0, 900.0])
            .build_ui_state(|ui, sh: &mut Shell<SetupApp>| sh.show(ui), shell);
        for view in 0..VIEWS {
            h.state_mut().view = view;
            h.run_steps(2);
            assert!(
                h.state().last_error.is_none(),
                "view {view} dark={dark}: {:?}",
                h.state().last_error
            );
        }
    }
}
