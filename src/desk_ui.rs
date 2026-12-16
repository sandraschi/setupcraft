//! The founding desk views (after the six wizard steps): legal form and
//! checklist, craft apps by stage, cap table and vesting, funding. Every edit
//! is saved to the desk file at once; the same actions exist as MCP tools.

use crate::desk::{money, Desk, ShareholderGrant};
use craft_biz::bus::Bus;
use craft_biz::founding::{forms_for, grants_for, CurrencyCode, FounderMode, Jurisdiction};
use craft_biz_ui::app::Frame;
use egui::{RichText, Ui};
use std::path::PathBuf;

/// Desk views, counted from the first one.
pub const FORM: usize = 0;
pub const APPS: usize = 1;
pub const CAP_TABLE: usize = 2;
pub const FUNDING: usize = 3;
pub const COUNT: usize = 4;

pub struct DeskUi {
    pub desk: Desk,
    path: PathBuf,
    new_grant: ShareholderGrant,
    /// Last result line (save error, export path, publish result).
    pub note: String,
}

fn blank_grant() -> ShareholderGrant {
    ShareholderGrant {
        id: String::new(),
        name: String::new(),
        role: "Co-Founder".into(),
        shares: 2_500,
        vesting_months: 48,
        cliff_months: 12,
        start_date: chrono::Local::now().format("%Y-%m-%d").to_string(),
        paid_in_cents: 0,
        eighty_three_b_filed: false,
    }
}

/// `Documents\SetupCraft` (or `~/Documents/SetupCraft`) for exports.
pub fn export_dir() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map(|h| PathBuf::from(h).join("Documents"))
        .unwrap_or_else(std::env::temp_dir)
        .join("SetupCraft")
}

/// Cents edited as whole currency units.
fn cents_field(ui: &mut Ui, label: &str, cents: &mut i64, cur: CurrencyCode) -> bool {
    let mut units = (*cents as f64) / 100.0;
    let changed = ui
        .horizontal(|ui| {
            ui.label(label);
            ui.add(
                egui::DragValue::new(&mut units)
                    .speed(100.0)
                    .range(0.0..=1.0e10)
                    .prefix(format!("{} ", cur.code())),
            )
            .changed()
        })
        .inner;
    if changed {
        *cents = (units * 100.0).round() as i64;
    }
    changed
}

impl DeskUi {
    pub fn load(path: PathBuf) -> DeskUi {
        DeskUi {
            desk: Desk::load(&path),
            path,
            new_grant: blank_grant(),
            note: String::new(),
        }
    }

    /// Re-read the file (the MCP tools may have changed it).
    pub fn reload(&mut self) {
        self.desk = Desk::load(&self.path);
    }

    fn save(&mut self) {
        if let Err(e) = self.desk.save(&self.path) {
            self.note = format!("save failed: {e}");
        }
    }

    pub fn publish(&mut self, bus: &Bus, f: &Frame) {
        self.note = match self.desk.publish(bus) {
            Ok(id) => {
                self.save();
                format!("{} ({id})", f.t("An SMBCraft gesendet", "Sent to SMBCraft"))
            }
            Err(e) => e,
        };
    }

    pub fn show(&mut self, ui: &mut Ui, view: usize, bus: &Bus, f: &Frame) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.label(
                    RichText::new(f.t(
                        "Orientierung, keine Rechts- oder Steuerberatung.",
                        "Orientation only, not legal or tax advice.",
                    ))
                    .small()
                    .italics(),
                );
                ui.add_space(4.0);
                match view {
                    FORM => self.form_view(ui, bus, f),
                    APPS => self.apps_view(ui, f),
                    CAP_TABLE => self.cap_table_view(ui, f),
                    _ => self.funding_view(ui, f),
                }
                if !self.note.is_empty() {
                    ui.add_space(6.0);
                    ui.label(RichText::new(&self.note).strong());
                }
            });
    }

    fn form_view(&mut self, ui: &mut Ui, bus: &Bus, f: &Frame) {
        let mut changed = false;
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label(f.t("Firmenname", "Company name"));
                changed |= ui
                    .add(
                        egui::TextEdit::singleline(&mut self.desk.company_name)
                            .desired_width(280.0),
                    )
                    .changed();
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(f.t("Land", "Country"));
                for c in Jurisdiction::ALL {
                    if ui
                        .selectable_label(self.desk.country == c, c.label())
                        .clicked()
                    {
                        self.desk.set_country(c);
                        changed = true;
                    }
                }
                ui.separator();
                ui.label(f.t("Währung", "Currency"));
                for cur in CurrencyCode::ALL {
                    if ui
                        .selectable_label(self.desk.currency == cur, cur.code())
                        .clicked()
                    {
                        self.desk.currency = cur;
                        changed = true;
                    }
                }
            });
            ui.horizontal_wrapped(|ui| {
                ui.label(f.t("Gründung", "Founding"));
                for m in FounderMode::ALL {
                    if ui
                        .selectable_label(self.desk.mode == m, m.label())
                        .clicked()
                    {
                        self.desk.set_mode(m);
                        changed = true;
                    }
                }
            });
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            for form in forms_for(self.desk.country, self.desk.mode) {
                let on = self.desk.form_id == form.id;
                if ui
                    .selectable_label(on, RichText::new(form.short_name).strong())
                    .on_hover_text(form.name)
                    .clicked()
                {
                    self.desk.form_id = form.id.to_string();
                    changed = true;
                }
            }
        });
        if let Some(form) = self.desk.form() {
            ui.group(|ui| {
                ui.label(RichText::new(form.name).strong().size(16.0));
                egui::Grid::new("desk_form_facts")
                    .max_col_width((ui.available_width() - 170.0).max(200.0))
                    .num_columns(2)
                    .striped(true)
                    .show(ui, |ui| {
                        for (k, v) in [
                            (f.t("Mindestkapital", "Minimum capital"), form.min_capital),
                            (f.t("Haftung", "Liability"), form.liability),
                            (f.t("Steuer & SV", "Tax & social"), form.tax_and_social),
                            (f.t("Buchhaltung", "Accounting"), form.accounting),
                            (f.t("Passt für", "Best for"), form.best_for),
                            (f.t("Achtung", "Watch out"), form.watch_outs),
                        ] {
                            ui.label(RichText::new(k).strong());
                            ui.label(v);
                            ui.end_row();
                        }
                    });
            });
            ui.add_space(6.0);
            let (done, total) = self.desk.checklist_progress();
            ui.label(
                RichText::new(format!("{} {done}/{total}", f.t("Checkliste", "Checklist")))
                    .strong(),
            );
            for step in form.steps {
                let mut on = self.desk.checklist_done.iter().any(|d| d == step.id);
                ui.horizontal_wrapped(|ui| {
                    let title = if step.critical {
                        RichText::new(format!("{} !", step.title)).strong()
                    } else {
                        RichText::new(step.title)
                    };
                    if ui.checkbox(&mut on, title).changed() {
                        let _ = self.desk.set_step(step.id, on);
                        changed = true;
                    }
                    ui.label(
                        RichText::new(format!("{} | {}", step.authority, step.timing)).small(),
                    );
                })
                .response
                .on_hover_text(step.detail);
            }
        }
        if changed {
            self.save();
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .button(f.t("An SMBCraft übergeben", "Hand over to SMBCraft"))
                .on_hover_text("company.founding")
                .clicked()
            {
                self.publish(bus, f);
            }
            if let Some(at) = &self.desk.published_at {
                ui.label(RichText::new(format!("{} {at}", f.t("zuletzt", "last"))).small());
            }
        });
    }

    fn apps_view(&mut self, ui: &mut Ui, f: &Frame) {
        ui.label(
            RichText::new(f.t(
                "Welche Craft-Apps du ab wann brauchst",
                "Which craft apps you need, and when",
            ))
            .strong()
            .size(16.0),
        );
        ui.label(format!(
            "{}: {} ({})",
            f.t("Land", "Country"),
            self.desk.country.label(),
            self.desk.currency.code()
        ));
        let rows: &[(&str, &str, &str)] = &[
            ("Day 1: Invoicing & Tax IDs", "BillCraft", "AT: UID (ATU) + ebInterface XML | UK: GBP invoices + VAT tracking | US: USD invoices + W-9/EIN"),
            ("Day 1: Bookkeeping & VAT", "BuchCraft", "AT: EKR double-entry + U30 VAT | UK: Cash/accrual ledger + MTD | US: GAAP / Schedule C categories"),
            ("Day 1: Mileage & Expenses", "SpendCraft", "AT: Sec. 26 EStG per diem + Fahrtenbuch | UK: HMRC AMAP (45p/25p) | US: IRS 2026 business mileage"),
            ("With Mates: Contracts & IP", "ContractCraft", "Store Founders' Agreement, IP Assignment / US PIIA, NDAs, and tamper-evident Ed25519 seals"),
            ("Day 1: Founding Tasks & Sprints", "TaskCraft", "Kanban board auto-populated with your country's registration, bank, tax, and 83(b) deadlines"),
            ("Day 1: Playbooks & SOPs", "WikiCraft", "FTS5-searchable Company Handbook, founding steps, tax calendar, and ADR decision log"),
            ("First Hire: HR & Compliance", "TeamCraft + HireCraft", "AT: AZG/KV + pre-workday OEGK registration | UK: PAYE + leave | US: Onboarding & contractor tracking"),
            ("Cash Runway & Inflation", "MoneyCraft + HelmCraft", "Simulate burn vs runway, reserve tax cash, and monitor live cross-DB fleet health"),
        ];
        egui::Grid::new("desk_app_matrix")
            .max_col_width((ui.available_width() - 340.0).max(200.0))
            .striped(true)
            .min_col_width(140.0)
            .show(ui, |ui| {
                ui.strong(f.t("Phase", "Stage"));
                ui.strong(f.t("Craft-App", "Craft app"));
                ui.strong(f.t("Rolle AT / UK / US", "AT / UK / US role"));
                ui.end_row();
                for (stage, app, desc) in rows {
                    ui.label(*stage);
                    ui.label(RichText::new(*app).strong());
                    ui.label(*desc);
                    ui.end_row();
                }
            });
        ui.add_space(6.0);
        ui.label(RichText::new(f.t(
            "In SMBCraft sind alle diese Apps eingebaut; die Übergabe richtet sie für dein Land ein.",
            "SMBCraft embeds all of these; the hand-over sets them up for your country.",
        )).small());
    }

    fn cap_table_view(&mut self, ui: &mut Ui, f: &Frame) {
        let cur = self.desk.currency;
        let today = chrono::Local::now().date_naive();
        let total = self.desk.total_shares();
        ui.label(
            RichText::new(format!(
                "{}: {} {} | {} {}",
                f.t("Gesamt", "Total"),
                total,
                f.t("Anteile", "shares"),
                f.t("heute gevestet", "vested today"),
                self.desk.vested_today()
            ))
            .strong(),
        );
        let mut remove = None;
        let mut toggle = None;
        egui::Grid::new("desk_cap_table")
            .striped(true)
            .show(ui, |ui| {
                for h in [
                    f.t("Name", "Name"),
                    f.t("Rolle", "Role"),
                    f.t("Anteile", "Shares"),
                    "%",
                    f.t("Vesting / Cliff", "Vesting / cliff"),
                    f.t("Gevestet", "Vested"),
                    f.t("Einlage", "Paid in"),
                    "83(b)",
                    "",
                ] {
                    ui.strong(h);
                }
                ui.end_row();
                for sh in &self.desk.shareholders {
                    let pct = if total == 0 {
                        0.0
                    } else {
                        sh.shares as f64 * 100.0 / total as f64
                    };
                    ui.label(&sh.name);
                    ui.label(&sh.role);
                    ui.label(sh.shares.to_string());
                    ui.label(format!("{pct:.2}"));
                    ui.label(format!(
                        "{}m / {}m ({})",
                        sh.vesting_months, sh.cliff_months, sh.start_date
                    ));
                    ui.label(sh.vested_shares(today).to_string());
                    ui.label(money(sh.paid_in_cents, cur));
                    let mut b = sh.eighty_three_b_filed;
                    if ui.checkbox(&mut b, "").changed() {
                        toggle = Some(sh.id.clone());
                    }
                    if ui.small_button(f.t("Entfernen", "Remove")).clicked() {
                        remove = Some(sh.id.clone());
                    }
                    ui.end_row();
                }
            });
        if let Some(id) = toggle {
            self.desk.toggle_83b(&id);
            self.save();
        }
        if let Some(id) = remove {
            self.desk.remove_grant(&id);
            self.save();
        }
        ui.add_space(8.0);
        ui.group(|ui| {
            ui.label(RichText::new(f.t("Neue Beteiligung", "New grant")).strong());
            let g = &mut self.new_grant;
            ui.horizontal_wrapped(|ui| {
                ui.label(f.t("Name", "Name"));
                ui.add(egui::TextEdit::singleline(&mut g.name).desired_width(160.0));
                ui.label(f.t("Rolle", "Role"));
                ui.add(egui::TextEdit::singleline(&mut g.role).desired_width(120.0));
                ui.label(f.t("Anteile", "Shares"));
                ui.add(
                    egui::DragValue::new(&mut g.shares)
                        .speed(10.0)
                        .range(1..=u64::MAX),
                );
            });
            ui.horizontal_wrapped(|ui| {
                ui.label("Vesting");
                ui.add(
                    egui::DragValue::new(&mut g.vesting_months)
                        .range(0..=240)
                        .suffix(" m"),
                );
                ui.label("Cliff");
                ui.add(
                    egui::DragValue::new(&mut g.cliff_months)
                        .range(0..=240)
                        .suffix(" m"),
                );
                ui.label(f.t("Start", "Start"));
                ui.add(egui::TextEdit::singleline(&mut g.start_date).desired_width(90.0));
            });
            cents_field(ui, f.t("Einlage", "Paid in"), &mut g.paid_in_cents, cur);
            if ui.button(f.t("Hinzufügen", "Add")).clicked() {
                match self.desk.add_grant(self.new_grant.clone()) {
                    Ok(_) => {
                        self.new_grant = blank_grant();
                        self.note.clear();
                        self.save();
                    }
                    Err(e) => self.note = e,
                }
            }
        });
        ui.add_space(6.0);
        if ui
            .button(f.t("Cap Table als CSV", "Cap table as CSV"))
            .clicked()
        {
            self.export("cap_table.csv", self.desk.cap_table_csv());
        }
    }

    fn funding_view(&mut self, ui: &mut Ui, f: &Frame) {
        let cur = self.desk.currency;
        let mut changed = false;
        ui.columns(2, |cols| {
            let ui = &mut cols[0];
            ui.label(RichText::new(f.t("Runway", "Runway")).strong().size(16.0));
            let s = &mut self.desk.sim;
            changed |= cents_field(
                ui,
                f.t("Eigenmittel", "Founder cash"),
                &mut s.founder_cash_cents,
                cur,
            );
            changed |= cents_field(
                ui,
                f.t("Business Angel", "Angel money"),
                &mut s.angel_cents,
                cur,
            );
            changed |= cents_field(ui, f.t("Förderungen", "Grants"), &mut s.grant_cents, cur);
            changed |= cents_field(
                ui,
                f.t("Hardware (CapEx)", "Hardware (CapEx)"),
                &mut s.hw_capex_cents,
                cur,
            );
            changed |= cents_field(
                ui,
                f.t("Fixkosten / Monat", "Fixed costs / month"),
                &mut s.opex_monthly_cents,
                cur,
            );
            changed |= cents_field(
                ui,
                f.t("Brutto / Monat je Person", "Gross / month per hire"),
                &mut s.hire_gross_monthly_cents,
                cur,
            );
            ui.horizontal(|ui| {
                ui.label(f.t("Personen", "Headcount"));
                changed |= ui
                    .add(egui::DragValue::new(&mut s.hire_count).range(0..=500))
                    .changed();
            });
            if self.desk.country == Jurisdiction::Austria {
                changed |= ui
                    .checkbox(
                        &mut self.desk.sim.geringfuegig,
                        f.t("Geringfügig", "Marginal employment"),
                    )
                    .changed();
            }
            let r = self.desk.runway();
            ui.add_space(4.0);
            egui::Grid::new("desk_runway")
                .num_columns(2)
                .show(ui, |ui| {
                    ui.label(f.t("Kassa nach CapEx", "Cash after CapEx"));
                    ui.strong(money(r.net_start_cash_cents, cur));
                    ui.end_row();
                    ui.label(format!(
                        "{} ({}x)",
                        f.t("Echte Kosten je Person / Jahr", "True cost per hire / year"),
                        r.employer.payments_per_year
                    ));
                    ui.strong(format!(
                        "{} (+{}%)",
                        money(r.employer.annual_total_cents, cur),
                        r.employer.hidden_uplift_pct
                    ));
                    ui.end_row();
                    ui.label(f.t("Burn / Monat", "Burn / month"));
                    ui.strong(money(r.monthly_burn_cents, cur));
                    ui.end_row();
                    ui.label("Runway");
                    ui.strong(format!("{:.1} {}", r.months, f.t("Monate", "months")));
                    ui.end_row();
                });

            let ui = &mut cols[1];
            ui.label(
                RichText::new(f.t("Wandeldarlehen / SAFE", "Convertible note / SAFE"))
                    .strong()
                    .size(16.0),
            );
            let s = &mut self.desk.sim;
            changed |= cents_field(
                ui,
                f.t("Betrag", "Principal"),
                &mut s.note_principal_cents,
                cur,
            );
            changed |= cents_field(
                ui,
                f.t("Bewertungsdeckel", "Valuation cap"),
                &mut s.note_cap_cents,
                cur,
            );
            changed |= cents_field(
                ui,
                f.t("Pre-Money der Runde", "Priced pre-money"),
                &mut s.note_pre_money_cents,
                cur,
            );
            ui.horizontal(|ui| {
                ui.label(f.t("Rabatt", "Discount"));
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut s.note_discount_pct)
                            .range(0.0..=90.0)
                            .suffix(" %"),
                    )
                    .changed();
            });
            let d = self.desk.dilution();
            ui.label(d.conversion_mechanism);
            ui.label(format!(
                "{} {} | Angel {:.2}% | {} {:.2}%",
                f.t("Effektive Bewertung", "Effective valuation"),
                money(d.effective_valuation_cents, cur),
                d.angel_ownership_pct,
                f.t("Gründer", "Founders"),
                d.founders_retained_pct
            ));
        });
        if changed {
            self.save();
        }
        ui.add_space(8.0);
        ui.label(
            RichText::new(format!(
                "{} ({})",
                f.t("Förderungen ohne Verwässerung", "Non-dilutive grants"),
                self.desk.country.label()
            ))
            .strong(),
        );
        let mut queue = None;
        for g in grants_for(self.desk.country) {
            ui.group(|ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(g.name).strong());
                    ui.label(format!("{} | {}", g.agency, g.funding_range));
                    if self.desk.queued_grants.iter().any(|q| q == g.id) {
                        ui.label(RichText::new(f.t("vorgemerkt", "queued")).strong());
                    } else if ui.small_button(f.t("Vormerken", "Queue")).clicked() {
                        queue = Some(g.id);
                    }
                });
                ui.label(g.focus);
            });
        }
        if let Some(id) = queue {
            let _ = self.desk.queue_grant(id);
            self.save();
        }
        ui.add_space(6.0);
        if ui
            .button(f.t("Startup-Paket (HTML)", "Startup pack (HTML)"))
            .clicked()
        {
            self.export("startup_pack.html", self.desk.startup_pack_html());
        }
    }

    fn export(&mut self, file: &str, body: String) {
        let dir = export_dir();
        let path = dir.join(file);
        self.note = match std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(&path, body)) {
            Ok(()) => path.to_string_lossy().into_owned(),
            Err(e) => format!("export failed: {e}"),
        };
    }
}
