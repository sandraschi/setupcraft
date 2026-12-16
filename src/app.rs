//! SetupCraft on the craft-biz-ui suite shell: the six wizard steps are the
//! views; menus, zoom, skins, language, Help Center and the command palette
//! come from the shell like in every other back-office craft.

use crate::tools;
use crate::wizard::{Page, Wizard, DESCRIPTION};
use craft_biz::bus::Bus;
use craft_biz_ui::app::{AppMenus, Frame, NavEntry, SuiteApp, Wiring};
use craft_biz_ui::help::{AppInfo, Doc};
use craft_biz_ui::menu::{Item, Menu};
use craft_biz_ui::Tone;
use egui::Ui;
use serde_json::{json, Value};
use std::path::PathBuf;

pub const VIEWS: usize = Page::ALL.len();

/// Where each tool is done in the window (craft_biz_ui::coverage).
pub const COVERAGE: &[(&str, &str)] = &[
    ("setup_status", "status bar and Founding > Status"),
    ("setup_prepare", "Guide step and Founding > Guide as text"),
    (
        "setup_template",
        "File > New blank company and the Welcome step",
    ),
    (
        "setup_acknowledge",
        "Guide step: reading the last section opens the forms",
    ),
    (
        "setup_dry_run",
        "Review step: the file list behind the fingerprint",
    ),
    ("setup_fingerprint", "Review step: fingerprint card"),
    ("setup_apply", "Review step: Write package"),
    (
        "setup_publish",
        "Review step: Write package also sends the bus events",
    ),
    (
        "setup_demo_write",
        "File > Open sandrasteve demo, then Write package",
    ),
];

pub struct SetupApp {
    wizard: Wizard,
    bus: Bus,
    /// The view the shell showed last frame. A different view this frame means
    /// the user navigated (rail, menu, palette); the same view means the
    /// wizard may have moved itself (Next / Back) and the rail must follow.
    last_view: usize,
}

impl SetupApp {
    pub fn new(bus: Bus) -> SetupApp {
        SetupApp {
            wizard: Wizard::default(),
            bus,
            last_view: 0,
        }
    }

    fn root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
    }
}

/// Settings file of the window (zoom, theme, skin, language, layout).
pub fn settings_file() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("setupcraft").join("ui.json")
}

impl SuiteApp for SetupApp {
    fn name(&self) -> &'static str {
        "SetupCraft"
    }

    fn id(&self) -> &'static str {
        "setupcraft"
    }

    fn tone(&self) -> Tone {
        Tone::Violet
    }

    fn version(&self) -> &'static str {
        env!("CARGO_PKG_VERSION")
    }

    fn tools(&self) -> Vec<Value> {
        tools::tools()
    }

    fn call(&mut self, tool: &str, args: &Value) -> Result<Value, String> {
        if craft_biz::mcp::normalize_tool_name(tool) == "setup_status" {
            let mut v = tools::call("setup_status", args)?;
            let (read, total, open) = self.wizard.progress();
            if let Some(o) = v.as_object_mut() {
                o.insert("step".into(), json!(format!("{:?}", self.wizard.page())));
                o.insert("advice_read".into(), json!(read));
                o.insert("advice_total".into(), json!(total));
                o.insert("forms_open".into(), json!(open));
                o.insert("example".into(), json!(self.wizard.is_example()));
                o.insert("fingerprint".into(), json!(self.wizard.fingerprint()));
            }
            return Ok(v);
        }
        tools::call(tool, args)
    }

    fn reload(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn nav(&self, f: &Frame) -> Vec<NavEntry> {
        let (read, _, _) = self.wizard.progress();
        let labels = [
            ("1", f.t("Willkommen", "Welcome")),
            ("2", f.t("Beratung", "Guide")),
            ("3", f.t("Firma", "Company")),
            ("4", f.t("Leitung", "Management")),
            ("5", f.t("Team", "Team")),
            ("6", f.t("Prüfen", "Review")),
        ];
        labels
            .iter()
            .enumerate()
            .map(|(i, (icon, label))| {
                let mut e = NavEntry::new(icon, *label).view(i);
                if i == 0 {
                    e = e.group(f.t("Ablauf", "Steps"));
                }
                if i == Page::Advice.index() && read > 0 {
                    e = e.badge(read, Tone::Ok);
                }
                e
            })
            .collect()
    }

    fn view(&mut self, ui: &mut Ui, view: usize, f: &mut Frame) {
        if view != self.last_view {
            self.wizard.goto(Page::from_index(view));
        }
        self.wizard.show_page(ui);
        // The wizard moves itself (Next / Back, gating); keep the rail in step.
        let now = self.wizard.page().index();
        if now != view {
            f.goto(now);
        }
        self.last_view = now;
    }

    fn bus(&self) -> &Bus {
        &self.bus
    }

    fn wiring(&self) -> Wiring {
        (
            Vec::new(),
            vec![
                (
                    "company.onboarded",
                    "SMBCraft: the whole company and its seed payloads",
                ),
                ("company.opening", "BuchCraft: opening balance"),
                ("company.employees", "TeamCraft: the founding staff"),
                ("company.seller", "BillCraft: seller data for invoices"),
                ("company.drafts", "ContractCraft: contract drafts"),
                ("company.tasks", "TaskCraft: the founding to-do list"),
                ("company.machine", "AssetCraft: the first machine"),
                ("company.handbook", "WikiCraft: the company handbook"),
            ],
        )
    }

    fn status_info(&self) -> String {
        let (read, total, open) = self.wizard.progress();
        let kind = if self.wizard.is_example() {
            "demo sandrasteve"
        } else {
            "own company"
        };
        let forms = if open {
            "forms open"
        } else {
            "read the guide first"
        };
        format!("guide {read}/{total} | {forms} | {kind}")
    }

    fn smoke_tool(&self) -> &'static str {
        "setup_status"
    }

    fn menus(&self, f: &Frame) -> AppMenus {
        AppMenus {
            file_new: vec![
                Item::action(
                    f.t("Leere Firma beginnen", "New blank company"),
                    "app.template",
                ),
                Item::action(
                    f.t("Beispiel sandrasteve öffnen", "Open sandrasteve demo"),
                    "app.demo",
                ),
            ],
            middle: vec![Menu::new(
                f.t("Gründung", "Founding"),
                vec![
                    Item::run(f.t("Status", "Status"), "setup_status", json!({})),
                    Item::run(
                        f.t("Leitfaden als Text", "Guide as text"),
                        "setup_prepare",
                        json!({}),
                    ),
                ],
            )
            .id("founding")],
            ..AppMenus::default()
        }
    }

    fn menu_action(&mut self, id: &str, f: &mut Frame) {
        match id {
            "app.template" => {
                self.wizard.start_blank();
                f.goto(Page::Advice.index());
            }
            "app.demo" => {
                self.wizard.start_demo();
                f.goto(Page::Advice.index());
            }
            _ => {}
        }
    }

    fn info(&self) -> AppInfo {
        AppInfo {
            name: self.name().into(),
            version: self.version().into(),
            license: "MIT OR Apache-2.0".into(),
            description: DESCRIPTION.into(),
            repository: "https://github.com/sandraschi/setupcraft".into(),
            ..AppInfo::default()
        }
    }

    fn help_md(&self) -> Option<&'static str> {
        Some(include_str!("../HELP.md"))
    }

    /// Shared chat dock (Window > Chat, Ctrl+J) over the setup_* tools.
    fn chat(&self) -> bool {
        true
    }

    /// Where the user is in the wizard, so the chat can explain the step.
    fn chat_selection(&mut self, _view: usize) -> Option<Value> {
        let (read, total, open) = self.wizard.progress();
        Some(json!({
            "step": format!("{:?}", self.wizard.page()),
            "guide_sections_read": format!("{read}/{total}"),
            "forms_open": open,
            "demo_company": self.wizard.is_example(),
        }))
    }

    fn docs(&self) -> Vec<Doc> {
        let root = Self::root();
        vec![
            Doc::embedded(
                "README",
                root.join("README.md"),
                include_str!("../README.md"),
            ),
            Doc::embedded("HELP", root.join("HELP.md"), include_str!("../HELP.md")),
            Doc::embedded(
                "PRD",
                root.join("docs/PRD.md"),
                include_str!("../docs/PRD.md"),
            ),
            Doc::embedded(
                "Jurisdiction plan",
                root.join("docs/JURISDICTION_PLAN.md"),
                include_str!("../docs/JURISDICTION_PLAN.md"),
            ),
            Doc::embedded(
                "Changelog",
                root.join("CHANGELOG.md"),
                include_str!("../CHANGELOG.md"),
            ),
        ]
    }
}
