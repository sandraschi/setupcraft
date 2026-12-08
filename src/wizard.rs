//! The Wizard of Crafts: read the Gruendung guide, then enter one company.

use craft_biz::at::parse_date;
use craft_biz::company::{
    self, Capital, CapitalMode, Company, Dossier, EmploymentKind, Person, PersonSource, Portrait,
    Preparation, Role, Vendor,
};
use craft_biz_ui::bookend::{self, Bar, Spec};
use craft_biz_ui::menu::Item;
use craft_biz_ui::{shell, theme, widgets};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FormChoice {
    Full,
    Privileged,
    Flex,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Draft {
    pub example: bool,
    pub form: FormChoice,
    pub name: String,
    pub street: String,
    pub plz: String,
    pub city: String,
    pub court: String,
    pub fnr: String,
    pub uid: String,
    pub oenace: String,
    pub finanzamt: String,
    pub wko: String,
    pub email: String,
    pub phone: String,
    pub founding: String,
    pub subscribed_eur: String,
    pub paid_eur: String,
    pub bank: String,
    pub iban: String,
    pub ceo_name: String,
    pub ceo_email: String,
    pub ceo_phone: String,
    pub ceo_birth: String,
    pub ceo_svnr: String,
    pub ceo_address: String,
    pub ceo_photo: String,
    pub ceo_position: String,
    pub ceo_work: String,
    pub ceo_gross_eur: String,
    pub hours: String,
    pub staff: Vec<StaffCard>,
    pub out_dir: String,
}

/// One current employee, entered at onboarding. Later hires stay in HireCraft.
#[derive(Clone, PartialEq, Eq)]
pub struct StaffCard {
    pub code: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub birth: String,
    pub svnr: String,
    pub address: String,
    pub photo: String,
    pub hire: String,
    pub position: String,
    pub department: String,
    pub work: String,
    pub gross_eur: String,
    pub hours: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Welcome,
    Advice,
    Company,
    Person,
    Team,
    Review,
}

pub struct Wizard {
    page: Page,
    advice_at: usize,
    seen: Vec<bool>,
    acknowledged: bool,
    draft: Draft,
    staff_at: usize,
    notice: String,
    fingerprint: String,
    booted: bool,
    dark: bool,
    /// Craft chrome: File / Edit / View / Window / Help bar, Ctrl+K palette, Help dialogs.
    bar: Bar,
    zoom: f32,
    lang_de: bool,
}

impl Default for Wizard {
    fn default() -> Self {
        let n = craft_biz::advice::sections().len();
        Self {
            page: Page::Welcome,
            advice_at: 0,
            seen: vec![false; n],
            acknowledged: false,
            draft: template_draft(),
            staff_at: 0,
            notice: String::new(),
            fingerprint: String::new(),
            booted: false,
            dark: false,
            bar: Bar::new(),
            zoom: 1.1,
            lang_de: true,
        }
    }
}

const DESCRIPTION: &str =
    "Founding wizard: one Austrian GmbH or FlexKapG dossier, Beraterpaket and SMBCraft seed.";

pub fn run() -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1080.0, 740.0])
            .with_min_inner_size([860.0, 560.0])
            .with_title("Wizard of Crafts"),
        ..Default::default()
    };
    eframe::run_native(
        "Wizard of Crafts",
        options,
        Box::new(|_cc| Ok(Box::new(Wizard::default()))),
    )
    .map_err(|err| err.to_string())
}

/// Headless check: the sandrasteve draft still builds a valid demo dossier.
pub fn smoke() -> Result<String, String> {
    let draft = demo_draft();
    let dossier = dossier_from_draft(&draft, true)?;
    let fp = company::fingerprint(&dossier).map_err(|e| e.to_string())?;
    if !fp.contains("employees=2") || !fp.contains("cards_complete=2") {
        return Err(fp);
    }
    if !fp.contains("vendor=demo") {
        return Err(fp);
    }
    bookend::smoke("SetupCraft", env!("CARGO_PKG_VERSION"), DESCRIPTION)?;
    Ok(fp)
}

pub fn template_draft() -> Draft {
    Draft {
        example: false,
        form: FormChoice::Privileged,
        name: "Meine GmbH".into(),
        street: "Straße 1".into(),
        plz: "8010".into(),
        city: "Graz".into(),
        court: "Landesgericht für ZRS Graz".into(),
        fnr: "1a".into(),
        uid: String::new(),
        oenace: "62.01".into(),
        finanzamt: "Finanzamt Österreich".into(),
        wko: String::new(),
        email: "office@example.com".into(),
        phone: "+43 316 000000".into(),
        founding: "16.11.2026".into(),
        subscribed_eur: "10000".into(),
        paid_eur: "5000".into(),
        bank: String::new(),
        iban: String::new(),
        ceo_name: String::new(),
        ceo_email: "ceo@example.com".into(),
        ceo_phone: "+43 316 000001".into(),
        ceo_birth: String::new(),
        ceo_svnr: String::new(),
        ceo_address: String::new(),
        ceo_photo: "portrait.png".into(),
        ceo_position: "Geschäftsführung".into(),
        ceo_work: String::new(),
        ceo_gross_eur: "4500".into(),
        hours: "38,5".into(),
        staff: Vec::new(),
        out_dir: std::env::temp_dir()
            .join("setupcraft-wizard")
            .to_string_lossy()
            .into_owned(),
    }
}

pub fn demo_draft() -> Draft {
    Draft {
        example: true,
        form: FormChoice::Privileged,
        name: "sandrasteve GmbH".into(),
        street: "Mariahilfer Straße 1".into(),
        plz: "1060".into(),
        city: "Wien".into(),
        court: "Handelsgericht Wien".into(),
        fnr: "123456a".into(),
        uid: "ATU13585627".into(),
        oenace: "62.01".into(),
        finanzamt: "Finanzamt Österreich".into(),
        wko: "UBIT Informationstechnologie".into(),
        email: "office@sandrasteve.example".into(),
        phone: "+43 1 0000000".into(),
        founding: "16.11.2026".into(),
        subscribed_eur: "10000".into(),
        paid_eur: "5000".into(),
        bank: "Demo Bank".into(),
        iban: "AT611904300234573201".into(),
        ceo_name: "Alex Berger".into(),
        ceo_email: "alex.berger@sandrasteve.example".into(),
        ceo_phone: "+43 1 0000001".into(),
        ceo_birth: "12.04.1985".into(),
        ceo_svnr: "1231120485".into(),
        ceo_address: "Neubaugasse 1, 1070 Wien".into(),
        ceo_photo: "ceo.png".into(),
        ceo_position: "Geschäftsführung".into(),
        ceo_work: "Führt sandrasteve GmbH.".into(),
        ceo_gross_eur: "4500".into(),
        hours: "38,5".into(),
        staff: vec![sam_hofer()],
        out_dir: std::env::temp_dir()
            .join("setupcraft-wizard")
            .to_string_lossy()
            .into_owned(),
    }
}

pub fn dossier_from_draft(draft: &Draft, acknowledged: bool) -> Result<Dossier, String> {
    let base = if draft.example {
        company::sandrasteve_demo()
    } else {
        company::startup_template()
    };
    let (legal_form, mode) = match draft.form {
        FormChoice::Full => ("GmbH", CapitalMode::Full),
        FormChoice::Privileged => ("GmbH", CapitalMode::Privileged),
        FormChoice::Flex => ("FlexKapG", CapitalMode::Flex),
    };
    let mut people = base.people;
    let founder = people.first_mut().ok_or("the dossier has no founder")?;
    founder.code = "CEO".into();
    founder.roles = vec![Role::Shareholder, Role::ManagingDirector];
    founder.source = PersonSource::Onboarding;
    founder.asvg_wage = true;
    founder.legal_name = draft.ceo_name.trim().to_string();
    founder.birth_date = parse_date(&draft.ceo_birth).map_err(|e| e.to_string())?;
    founder.svnr = Some(draft.ceo_svnr.trim().to_string());
    founder.address = draft.ceo_address.trim().to_string();
    founder.email = draft.ceo_email.trim().to_string();
    founder.phone = draft.ceo_phone.trim().to_string();
    founder.photo_file = Some(draft.ceo_photo.trim().to_string());
    founder.hire_date = Some(parse_date(&draft.founding).map_err(|e| e.to_string())?);
    founder.position = Some(draft.ceo_position.trim().to_string());
    founder.department = Some("Leitung".into());
    founder.work_text = Some(draft.ceo_work.trim().to_string());
    founder.weekly_minutes = Some(parse_hours(&draft.hours)?);
    founder.employment_kind = Some(EmploymentKind::DirectorWage);
    founder.monthly_gross_cents = Some(parse_eur(&draft.ceo_gross_eur)?);
    founder.shares = Some(100);
    founder.drawing_rights = Some("selbstaendig".into());
    people.truncate(1);
    for card in &draft.staff {
        people.push(person_from_staff(card, &draft.founding)?);
    }
    let mut photos = base.photos;
    for card in &draft.staff {
        let code = card.code.trim().to_ascii_uppercase();
        let file = card.photo.trim();
        if file.is_empty() || code.is_empty() {
            continue;
        }
        if !photos
            .portraits
            .iter()
            .any(|p| p.person_code.eq_ignore_ascii_case(&code))
        {
            photos.portraits.push(Portrait {
                person_code: code,
                file: file.to_string(),
            });
        }
    }

    Ok(Dossier {
        schema_version: company::SCHEMA_VERSION,
        vendor: if draft.example {
            Vendor::Demo
        } else {
            Vendor::Live
        },
        preparation: Preparation { acknowledged },
        company: Company {
            name: draft.name.trim().to_string(),
            legal_form: legal_form.into(),
            street: draft.street.trim().to_string(),
            plz: draft.plz.trim().to_string(),
            city: draft.city.trim().to_string(),
            court: draft.court.trim().to_string(),
            fnr: draft.fnr.trim().to_string(),
            uid: draft.uid.trim().to_string(),
            oenace: draft.oenace.trim().to_string(),
            finanzamt: draft.finanzamt.trim().to_string(),
            fiscal_year_start: parse_date("01.01.2026").map_err(|e| e.to_string())?,
            founding_date: parse_date(&draft.founding).map_err(|e| e.to_string())?,
            wko_fachgruppe: draft.wko.trim().to_string(),
            email: draft.email.trim().to_string(),
            phone: draft.phone.trim().to_string(),
        },
        capital: Capital {
            mode,
            subscribed_cents: parse_eur(&draft.subscribed_eur)?,
            paid_in_cents: parse_eur(&draft.paid_eur)?,
        },
        bank: craft_biz::company::Bank {
            iban: draft.iban.trim().to_string(),
            name: draft.bank.trim().to_string(),
            george_csv: None,
        },
        people,
        externals: if draft.example {
            base.externals
        } else {
            Vec::new()
        },
        photos,
        machine: base.machine,
    })
}

fn sam_hofer() -> StaffCard {
    StaffCard {
        code: "DEV1".into(),
        name: "Sam Hofer".into(),
        email: "sam.hofer@sandrasteve.example".into(),
        phone: "+43 1 0000002".into(),
        birth: "03.09.1992".into(),
        svnr: "4578030992".into(),
        address: "Lindengasse 2, 1070 Wien".into(),
        photo: "sam.png".into(),
        hire: "16.11.2026".into(),
        position: "Entwickler".into(),
        department: "Produkt".into(),
        work: "Baut die Craft-Apps der Firma.".into(),
        gross_eur: "3200".into(),
        hours: "38,5".into(),
    }
}

fn blank_staff(index: usize) -> StaffCard {
    StaffCard {
        code: format!("EMP{index}"),
        name: String::new(),
        email: String::new(),
        phone: "+43 ".into(),
        birth: String::new(),
        svnr: String::new(),
        address: String::new(),
        photo: format!("emp{index}.png"),
        hire: String::new(),
        position: String::new(),
        department: String::new(),
        work: String::new(),
        gross_eur: String::new(),
        hours: "38,5".into(),
    }
}

fn person_from_staff(card: &StaffCard, founding: &str) -> Result<Person, String> {
    let code = card.code.trim();
    if card.birth.trim().is_empty() {
        return Err(format!("{code} Geburt fehlt"));
    }
    let hire = if card.hire.trim().is_empty() {
        founding
    } else {
        card.hire.as_str()
    };
    let department = {
        let text = card.department.trim();
        if text.is_empty() {
            None
        } else {
            Some(text.to_string())
        }
    };
    Ok(Person {
        code: card.code.trim().to_string(),
        roles: vec![Role::Employee],
        source: PersonSource::Onboarding,
        asvg_wage: true,
        legal_name: card.name.trim().to_string(),
        birth_date: parse_date(&card.birth).map_err(|e| e.to_string())?,
        svnr: Some(card.svnr.trim().to_string()),
        address: card.address.trim().to_string(),
        email: card.email.trim().to_string(),
        phone: card.phone.trim().to_string(),
        photo_file: Some(card.photo.trim().to_string()),
        hire_date: Some(parse_date(hire).map_err(|e| e.to_string())?),
        position: Some(card.position.trim().to_string()),
        department,
        work_text: Some(card.work.trim().to_string()),
        weekly_minutes: Some(parse_hours(&card.hours)?),
        kv_name: None,
        kv_group: None,
        employment_kind: Some(EmploymentKind::Angestellt),
        monthly_gross_cents: Some(parse_eur(&card.gross_eur)?),
        iban: None,
        sonderzahlungen: true,
        shares: None,
        drawing_rights: None,
        candidate_id: None,
        probation_end: None,
    })
}

fn parse_eur(input: &str) -> Result<i64, String> {
    let digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return Err("Betrag fehlt".into());
    }
    let euros: i64 = digits
        .parse()
        .map_err(|_| "Betrag ist keine ganze Euro-Zahl".to_string())?;
    euros
        .checked_mul(100)
        .ok_or_else(|| "Betrag ist zu gross".to_string())
}

fn parse_hours(input: &str) -> Result<i64, String> {
    let text = input.trim().replace(',', ".");
    let hours: f64 = text
        .parse()
        .map_err(|_| "Wochenstunden sind keine Zahl".to_string())?;
    let minutes = (hours * 60.0).round();
    if !minutes.is_finite() || !(1.0..=3600.0).contains(&minutes) {
        return Err("Wochenstunden muessen zwischen 0 und 60 liegen".into());
    }
    Ok(minutes as i64)
}

fn apply_floor(draft: &mut Draft) {
    match draft.form {
        FormChoice::Full => {
            draft.subscribed_eur = "35000".into();
            draft.paid_eur = "17500".into();
        }
        FormChoice::Privileged | FormChoice::Flex => {
            draft.subscribed_eur = "10000".into();
            draft.paid_eur = "5000".into();
        }
    }
}

impl eframe::App for Wizard {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.boot(ui.ctx());
        self.paint_menu(ui);
        let t = theme::current(ui.ctx());
        let bar = egui::Frame::new()
            .fill(t.surface)
            .inner_margin(egui::Margin::symmetric(16, 10));
        egui::Panel::top("wizard_top").frame(bar).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Wizard of Crafts")
                        .family(theme::semibold())
                        .size(20.0),
                );
                ui.label(
                    egui::RichText::new("Lesen, dann die eigene Firma eintragen.")
                        .color(t.text_weak),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let lbl = if self.dark { "Light" } else { "Dark" };
                    if ui.button(lbl).clicked() {
                        self.dark = !self.dark;
                        theme::apply(ui.ctx(), self.dark);
                    }
                });
            });
        });
        egui::Panel::bottom("wizard_nav")
            .frame(
                egui::Frame::new()
                    .fill(t.surface)
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ui, |ui| self.buttons(ui));
        egui::Panel::left("wizard_rail")
            .exact_size(232.0)
            .frame(
                egui::Frame::new()
                    .fill(t.surface)
                    .inner_margin(egui::Margin::same(12)),
            )
            .show(ui, |ui| self.rail(ui));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(t.canvas)
                    .inner_margin(egui::Margin::same(24)),
            )
            .show(ui, |ui| {
                if !self.notice.is_empty() {
                    let (fg, bg) = theme::tone_colors(theme::Tone::Info, t.dark);
                    egui::Frame::new()
                        .fill(bg)
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(&self.notice).color(fg).size(15.0));
                        });
                    ui.add_space(12.0);
                }
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let width = ui.available_width().min(720.0);
                        ui.set_min_width(width);
                        ui.set_max_width(width);
                        self.body(ui);
                    });
            });
    }
}

impl Wizard {
    fn advice_done(&self) -> bool {
        !self.seen.is_empty() && self.seen.iter().all(|seen| *seen)
    }

    fn boot(&mut self, ctx: &egui::Context) {
        if self.booted {
            return;
        }
        theme::install_fonts(ctx);
        theme::apply(ctx, self.dark);
        ctx.set_zoom_factor(self.zoom);
        self.booted = true;
    }

    /// The standard Craft bookend bar. Zoom (Ctrl+wheel, Ctrl+plus/minus), theme,
    /// language, Ctrl+K palette and the five Help dialogs come from `craft-biz-ui`.
    fn paint_menu(&mut self, ui: &mut egui::Ui) {
        let de = self.lang_de;
        let docs = bookend::repo_docs(env!("CARGO_MANIFEST_DIR"));
        let pages = [
            (Page::Welcome, "view.welcome", "Willkommen", "Welcome"),
            (Page::Advice, "view.advice", "Beratung", "Guide"),
            (Page::Company, "view.company", "Firma", "Company"),
            (Page::Person, "view.person", "Leitung", "Management"),
            (Page::Team, "view.team", "Team", "Team"),
            (Page::Review, "view.review", "Pruefen", "Review"),
        ];
        let view = pages
            .iter()
            .map(|(page, id, g, e)| {
                Item::action(bookend::t(de, g, e), id).checked(self.page == *page)
            })
            .collect();
        let spec = Spec {
            name: "SetupCraft",
            version: env!("CARGO_PKG_VERSION"),
            description: DESCRIPTION,
            repository: "https://github.com/sandraschi/setupcraft",
            docs: &docs,
            dark: self.dark,
            zoom: self.zoom,
            lang_de: de,
            file: vec![
                Item::action(
                    bookend::t(de, "Leere Firma beginnen", "New blank company"),
                    "app.template",
                ),
                Item::action(
                    bookend::t(de, "Beispiel sandrasteve oeffnen", "Open sandrasteve demo"),
                    "app.demo",
                ),
            ],
            view,
            middle: Vec::new(),
        };
        let change = self.bar.show(ui, &spec);
        if let Some(dark) = change.dark {
            self.dark = dark;
        }
        if let Some(zoom) = change.zoom {
            self.zoom = zoom;
        }
        if let Some(lang_de) = change.lang_de {
            self.lang_de = lang_de;
        }
        let Some(action) = change.action else {
            return;
        };
        match action.as_str() {
            "app.template" => {
                self.draft = template_draft();
                self.page = Page::Advice;
                self.notice.clear();
            }
            "app.demo" => {
                self.draft = demo_draft();
                self.page = Page::Advice;
                self.notice.clear();
            }
            id => {
                if let Some((page, ..)) = pages.iter().find(|(_, pid, ..)| *pid == id) {
                    if self.page_allowed(*page) {
                        self.page = *page;
                        self.notice.clear();
                    } else {
                        self.notice =
                            "Bitte zuerst alle acht Abschnitte der Beratung lesen.".into();
                    }
                }
            }
        }
    }

    fn rail(&mut self, ui: &mut egui::Ui) {
        shell::nav_caption(ui, "Ablauf");
        let pages = [
            (Page::Welcome, "1", "Willkommen"),
            (Page::Advice, "2", "Beratung"),
            (Page::Company, "3", "Firma"),
            (Page::Person, "4", "Leitung"),
            (Page::Team, "5", "Team"),
            (Page::Review, "6", "Prüfen"),
        ];
        let read = self.seen.iter().filter(|seen| **seen).count();
        for (page, icon, label) in pages {
            let badge = if page == Page::Advice && read > 0 {
                Some((read, theme::Tone::Ok))
            } else {
                None
            };
            let resp = shell::nav_item(ui, icon, label, self.page == page, badge);
            if resp.clicked() {
                if self.page_allowed(page) {
                    self.page = page;
                    self.notice.clear();
                } else {
                    self.notice = "Bitte zuerst alle acht Abschnitte der Beratung lesen.".into();
                }
            }
        }
        ui.add_space(16.0);
        let weak = theme::current(ui.ctx()).text_weak;
        let note = if self.draft.example {
            "Beispiel sandrasteve. Keine eingetragene Firma."
        } else {
            "Eigene Firma. Die Vorlage sitzt in Graz."
        };
        ui.label(egui::RichText::new(note).color(weak).size(13.0));
    }

    fn page_allowed(&self, page: Page) -> bool {
        match page {
            Page::Welcome | Page::Advice => true,
            Page::Company | Page::Person | Page::Team | Page::Review => self.advice_done(),
        }
    }

    fn body(&mut self, ui: &mut egui::Ui) {
        match self.page {
            Page::Welcome => self.welcome(ui),
            Page::Advice => self.advice(ui),
            Page::Company => self.company(ui),
            Page::Person => self.person(ui),
            Page::Team => self.team(ui),
            Page::Review => self.review(ui),
        }
    }

    fn welcome(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(
            ui,
            "Gründung, dann Ihre Daten",
            "Acht kurze Abschnitte. Danach tragen Sie die eigene Gesellschaft ein.",
            |_| {},
        );
        prose(
            ui,
            "Notar und Steuerberatung entscheiden. Dieses Fenster meldet nichts an das Firmenbuch, an FinanzOnline oder an ELDA.",
        );
        ui.add_space(16.0);
        widgets::card(ui, |ui| {
            ui.label(
                egui::RichText::new("Eigene Firma")
                    .family(theme::semibold())
                    .size(18.0),
            );
            ui.add_space(4.0);
            prose(ui, "Leere Vorlage mit Sitz Graz. Sie ersetzen jeden Wert.");
            ui.add_space(8.0);
            if widgets::primary(ui, "Leere Firma beginnen").clicked() {
                self.draft = template_draft();
                self.page = Page::Advice;
            }
        });
        ui.add_space(12.0);
        widgets::card(ui, |ui| {
            ui.label(
                egui::RichText::new("Beispiel ansehen")
                    .family(theme::semibold())
                    .size(18.0),
            );
            ui.add_space(4.0);
            prose(
                ui,
                "sandrasteve GmbH ist eine beschriftete Demo mit Prüfziffern, keine eingetragene Gesellschaft.",
            );
            ui.add_space(8.0);
            if ui.button("Beispiel sandrasteve öffnen").clicked() {
                self.draft = demo_draft();
                self.page = Page::Advice;
            }
        });
        ui.add_space(12.0);
        widgets::card(ui, |ui| {
            ui.label(
                egui::RichText::new("Einzelunternehmen (AT) oder Gründung in UK / US?")
                    .family(theme::semibold())
                    .size(16.0),
            );
            ui.add_space(4.0);
            prose(
                ui,
                "Dieses Standalone-Dossier erzeugt österreichische Kapitalgesellschaften (GmbH, gründungsprivilegierte GmbH, FlexKapG / FlexCo).\n\nFür AT Einzelunternehmen (EPU / WKO / SVS / EAR), UK (Sole Trader, UK Ltd) und US (Single/Multi-Member LLC, Delaware C-Corp + 83(b) + Cap Table) verwenden Sie in SMBCraft den Bereich Executive > SetupCraft (Founding).",
            );
        });
    }

    fn advice(&mut self, ui: &mut egui::Ui) {
        let sections = craft_biz::advice::sections();
        let Some(section) = sections.get(self.advice_at) else {
            ui.label("Kein Abschnitt.");
            return;
        };
        widgets::page_header(
            ui,
            section.title,
            &format!("Abschnitt {} von {}", self.advice_at + 1, sections.len()),
            |_| {},
        );
        prose(ui, section.body);
        if let Some(flag) = self.seen.get_mut(self.advice_at) {
            *flag = true;
        }
        if self.advice_done() && !self.acknowledged {
            self.acknowledged = true;
            self.notice = "Gelesen. Die Firma kann jetzt eingetragen werden.".into();
        }
    }

    fn company(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(
            ui,
            "Die Firma",
            "Ein Klick auf die Rechtsform setzt die gesetzlichen Mindestbeträge. Höher ist erlaubt.",
            |_| {},
        );
        widgets::card(ui, |ui| {
            ui.label(
                egui::RichText::new("Rechtsform")
                    .family(theme::semibold())
                    .size(16.0),
            );
            ui.add_space(8.0);
            self.form_choice(
                ui,
                FormChoice::Full,
                "GmbH",
                "Stammkapital ab 35.000 Euro, einbezahlt ab 17.500.",
            );
            self.form_choice(
                ui,
                FormChoice::Privileged,
                "GmbH, privilegiert",
                "10.000 Euro für zehn Jahre, danach aufstocken.",
            );
            self.form_choice(
                ui,
                FormChoice::Flex,
                "FlexKapG",
                "10.000 Euro dauerhaft, seit Jänner 2024.",
            );
        });
        ui.add_space(12.0);
        widgets::card(ui, |ui| {
            field(
                ui,
                "Firma",
                "Mit Rechtsformzusatz, zum Beispiel GmbH.",
                &mut self.draft.name,
            );
            field(ui, "Straße", "", &mut self.draft.street);
            field(
                ui,
                "PLZ",
                "Vier Stellen. Wien: 1010 bis 1230.",
                &mut self.draft.plz,
            );
            field(ui, "Ort", "", &mut self.draft.city);
            field(
                ui,
                "Gericht",
                "Wien: Handelsgericht Wien. Sonst das Landesgericht am Sitz.",
                &mut self.draft.court,
            );
        });
        ui.add_space(12.0);
        widgets::card(ui, |ui| {
            field(
                ui,
                "Firmenbuchnummer",
                "Sobald vorhanden.",
                &mut self.draft.fnr,
            );
            field(ui, "UID", "ATU und acht Ziffern.", &mut self.draft.uid);
            field(
                ui,
                "ÖNACE",
                "So, wie die Kammer sie führt.",
                &mut self.draft.oenace,
            );
            field(ui, "Finanzamt", "", &mut self.draft.finanzamt);
            field(ui, "WKO-Fachgruppe", "", &mut self.draft.wko);
        });
        ui.add_space(12.0);
        widgets::card(ui, |ui| {
            field(ui, "E-Mail", "", &mut self.draft.email);
            field(ui, "Telefon", "", &mut self.draft.phone);
            field(ui, "Gründung", "TT.MM.JJJJ", &mut self.draft.founding);
            field(
                ui,
                "Gezeichnet, Euro",
                "Ganze Euro.",
                &mut self.draft.subscribed_eur,
            );
            field(
                ui,
                "Einbezahlt, Euro",
                "Ganze Euro.",
                &mut self.draft.paid_eur,
            );
            field(ui, "Bank", "", &mut self.draft.bank);
            field(ui, "IBAN", "", &mut self.draft.iban);
        });
    }

    fn form_choice(&mut self, ui: &mut egui::Ui, choice: FormChoice, title: &str, line: &str) {
        let on = self.draft.form == choice;
        ui.horizontal(|ui| {
            let resp = if on {
                widgets::primary(ui, title)
            } else {
                ui.button(title)
            };
            if resp.clicked() {
                self.draft.form = choice;
                apply_floor(&mut self.draft);
            }
        });
        let weak = theme::current(ui.ctx()).text_weak;
        ui.label(egui::RichText::new(line).color(weak).size(13.5));
        ui.add_space(8.0);
    }

    fn person(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(
            ui,
            "Geschäftsführung",
            "Diese Person ist Gesellschafter und bezieht einen ASVG-Lohn. Das Team kommt auf der nächsten Seite. Externe kommen später dazu.",
            |_| {},
        );
        widgets::card(ui, |ui| {
            field(ui, "Name", "", &mut self.draft.ceo_name);
            field(ui, "E-Mail", "", &mut self.draft.ceo_email);
            field(ui, "Telefon", "", &mut self.draft.ceo_phone);
            field(ui, "Geburt", "TT.MM.JJJJ", &mut self.draft.ceo_birth);
            field(ui, "SVNR", "Zehn Stellen.", &mut self.draft.ceo_svnr);
            field(ui, "Adresse", "", &mut self.draft.ceo_address);
            field(
                ui,
                "Foto-Datei",
                "Dateiname, keine Gesichtserkennung.",
                &mut self.draft.ceo_photo,
            );
        });
        ui.add_space(12.0);
        widgets::card(ui, |ui| {
            field(ui, "Funktion", "", &mut self.draft.ceo_position);
            field(
                ui,
                "Aktuelle Arbeit",
                "Was diese Person jetzt tut.",
                &mut self.draft.ceo_work,
            );
            field(
                ui,
                "Brutto im Monat, Euro",
                "Ohne Steuerrechnung.",
                &mut self.draft.ceo_gross_eur,
            );
            field(
                ui,
                "Wochenstunden",
                "Zum Beispiel 38,5.",
                &mut self.draft.hours,
            );
        });
    }

    fn team(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(
            ui,
            "Aktuelle Mitarbeiter",
            "Erste Mannschaft, Quelle Onboarding. Spätere Personen kommen über HireCraft.",
            |_| {},
        );
        widgets::card(ui, |ui| {
            prose(
                ui,
                "Die Geschäftsführung steht auf der vorigen Seite. Hier nur weitere Arbeitnehmer. Jede Karte braucht Foto, SVNR, Adresse, Eintritt, Funktion und die aktuelle Arbeit.",
            );
            ui.add_space(8.0);
            if ui.button("Person hinzufügen").clicked() {
                let n = self.draft.staff.len() + 1;
                self.draft.staff.push(blank_staff(n));
                self.staff_at = self.draft.staff.len() - 1;
            }
        });
        if self.draft.staff.is_empty() {
            ui.add_space(12.0);
            widgets::card(ui, |ui| {
                prose(
                    ui,
                    "Noch niemand ausser der Geschäftsführung. Eine Firma kann so bleiben.",
                );
            });
            return;
        }
        if self.staff_at >= self.draft.staff.len() {
            self.staff_at = 0;
        }
        let selected = self.staff_at;
        let labels: Vec<(usize, String)> = self
            .draft
            .staff
            .iter()
            .enumerate()
            .map(|(index, card)| {
                let label = if card.name.trim().is_empty() {
                    card.code.clone()
                } else {
                    format!("{}  {}", card.code, card.name)
                };
                (index, label)
            })
            .collect();
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            for (index, label) in &labels {
                let resp = if *index == selected {
                    widgets::primary(ui, label)
                } else {
                    ui.button(label)
                };
                if resp.clicked() {
                    self.staff_at = *index;
                }
            }
        });
        let index = self.staff_at.min(self.draft.staff.len() - 1);
        self.staff_at = index;
        ui.add_space(12.0);
        widgets::card(ui, |ui| {
            let card = &mut self.draft.staff[index];
            field(
                ui,
                "Kürzel",
                "1 bis 8 Buchstaben oder Ziffern.",
                &mut card.code,
            );
            field(ui, "Name", "", &mut card.name);
            field(ui, "E-Mail", "", &mut card.email);
            field(ui, "Telefon", "", &mut card.phone);
            field(ui, "Geburt", "TT.MM.JJJJ", &mut card.birth);
            field(
                ui,
                "SVNR",
                "Zehn Stellen, passend zum Geburtsdatum.",
                &mut card.svnr,
            );
            field(ui, "Adresse", "", &mut card.address);
            field(
                ui,
                "Foto-Datei",
                "Dateiname, keine Gesichtserkennung.",
                &mut card.photo,
            );
            field(
                ui,
                "Eintritt",
                "Leer heisst Gründungsdatum.",
                &mut card.hire,
            );
            field(ui, "Funktion", "", &mut card.position);
            field(ui, "Abteilung", "", &mut card.department);
            field(
                ui,
                "Aktuelle Arbeit",
                "Was diese Person jetzt tut.",
                &mut card.work,
            );
            field(
                ui,
                "Brutto im Monat, Euro",
                "Ohne Steuerrechnung.",
                &mut card.gross_eur,
            );
            field(ui, "Wochenstunden", "Zum Beispiel 38,5.", &mut card.hours);
        });
        ui.add_space(8.0);
        if ui.button("Diese Person entfernen").clicked() {
            self.draft.staff.remove(index);
            if self.staff_at > 0 {
                self.staff_at -= 1;
            }
        }
    }

    fn review(&mut self, ui: &mut egui::Ui) {
        widgets::page_header(
            ui,
            "Prüfen und schreiben",
            "Stimmt der Fingerabdruck, liegt das Paket im Ausgabeordner.",
            |_| {},
        );
        widgets::card(ui, |ui| {
            match dossier_from_draft(&self.draft, self.acknowledged) {
                Ok(dossier) => match company::fingerprint(&dossier) {
                    Ok(fp) => {
                        ui.label(
                            egui::RichText::new("Das Dossier ist vollständig.")
                                .family(theme::semibold())
                                .size(16.0),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(&fp)
                                .family(egui::FontFamily::Monospace)
                                .size(14.0),
                        );
                        self.fingerprint = fp;
                    }
                    Err(err) => {
                        show_error(ui, &err.to_string());
                        self.fingerprint.clear();
                    }
                },
                Err(err) => {
                    show_error(ui, &err);
                    self.fingerprint.clear();
                }
            }
        });
        ui.add_space(12.0);
        widgets::card(ui, |ui| {
            field(ui, "Ausgabeordner", "", &mut self.draft.out_dir);
            if widgets::primary(ui, "Paket schreiben").clicked() {
                self.write();
            }
        });
    }

    fn write(&mut self) {
        let dossier = match dossier_from_draft(&self.draft, self.acknowledged) {
            Ok(d) => d,
            Err(err) => {
                self.notice = err;
                return;
            }
        };
        let dir = PathBuf::from(&self.draft.out_dir);
        match company::write_package(&dir, &dossier, self.draft.example) {
            Ok(report) => {
                let bus = craft_biz::bus::Bus::new(craft_biz::bus::Bus::default_root());
                let bus_note = match crate::publish_to_bus(&bus, &dossier, &dir) {
                    Ok(ev) => format!(" Bus: {} Events gesendet.", ev.len()),
                    Err(e) => format!(" Bus-Fehler: {e}."),
                };
                self.notice = format!(
                    "Geschrieben. {} Dateien neu, {} unveraendert.{bus_note}",
                    report.changed.len(),
                    report.unchanged.len()
                );
                self.fingerprint = report.fingerprint;
            }
            Err(err) => self.notice = err.to_string(),
        }
    }

    fn buttons(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let back = match self.page {
                Page::Welcome => false,
                Page::Advice => true,
                Page::Company => true,
                Page::Person => true,
                Page::Team => true,
                Page::Review => true,
            };
            if ui.add_enabled(back, egui::Button::new("Zurück")).clicked() {
                self.go_back();
            }
            let next_label = if self.page == Page::Review {
                "Fertig"
            } else {
                "Weiter"
            };
            if widgets::primary(ui, next_label).clicked() {
                self.go_next();
            }
        });
    }

    fn go_back(&mut self) {
        self.notice.clear();
        self.page = match self.page {
            Page::Welcome => Page::Welcome,
            Page::Advice if self.advice_at > 0 => {
                self.advice_at -= 1;
                Page::Advice
            }
            Page::Advice => Page::Welcome,
            Page::Company => Page::Advice,
            Page::Person => Page::Company,
            Page::Team => Page::Person,
            Page::Review => Page::Team,
        };
    }

    fn go_next(&mut self) {
        self.notice.clear();
        match self.page {
            Page::Welcome => self.page = Page::Advice,
            Page::Advice => {
                let last = craft_biz::advice::sections().len().saturating_sub(1);
                if self.advice_at < last {
                    self.advice_at += 1;
                } else if self.advice_done() {
                    self.acknowledged = true;
                    self.page = Page::Company;
                }
            }
            Page::Company => self.page = Page::Person,
            Page::Person => self.page = Page::Team,
            Page::Team => self.page = Page::Review,
            Page::Review => self.write(),
        }
    }
}

fn show_error(ui: &mut egui::Ui, text: &str) {
    let (fg, _) = theme::tone_colors(theme::Tone::Danger, theme::current(ui.ctx()).dark);
    ui.label(egui::RichText::new(text).color(fg).size(15.0));
}

fn field(ui: &mut egui::Ui, label: &str, hint: &str, value: &mut String) {
    let weak = theme::current(ui.ctx()).text_weak;
    ui.label(
        egui::RichText::new(label)
            .family(theme::semibold())
            .size(14.5),
    );
    if !hint.is_empty() {
        ui.label(egui::RichText::new(hint).color(weak).size(13.0));
    }
    ui.add(
        egui::TextEdit::singleline(value)
            .desired_width(f32::INFINITY)
            .min_size(egui::vec2(160.0, 32.0)),
    );
    ui.add_space(10.0);
}

fn prose(ui: &mut egui::Ui, text: &str) {
    let color = theme::current(ui.ctx()).text;
    for (index, para) in text.split("\n\n").enumerate() {
        let para = para.trim();
        if para.is_empty() {
            continue;
        }
        if index > 0 {
            ui.add_space(12.0);
        }
        ui.add(egui::Label::new(egui::RichText::new(para).size(16.5).color(color)).wrap());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_demo_draft_is_a_valid_company() {
        let fp = smoke().unwrap();
        assert!(fp.contains("ATU13585627"));
        assert!(fp.contains("vendor=demo"));
        assert!(fp.contains("employees=2"));
        assert!(fp.contains("cards_complete=2"));
    }

    #[test]
    fn the_founding_batch_is_onboarding_not_hirecraft() {
        let dossier = dossier_from_draft(&demo_draft(), true).unwrap();
        assert_eq!(dossier.people.len(), 2);
        let sam = dossier.people.iter().find(|p| p.code == "DEV1").unwrap();
        assert_eq!(sam.source, PersonSource::Onboarding);
        assert_eq!(sam.legal_name, "Sam Hofer");
        assert_eq!(
            sam.work_text.as_deref(),
            Some("Baut die Craft-Apps der Firma.")
        );
        assert_eq!(sam.position.as_deref(), Some("Entwickler"));
        assert!(sam.candidate_id.is_none());
        assert!(company::validate(&dossier).is_ok());
    }

    #[test]
    fn an_incomplete_staff_card_is_rejected() {
        let mut draft = demo_draft();
        draft.staff.push(blank_staff(2));
        let err = dossier_from_draft(&draft, true).unwrap_err();
        assert!(err.contains("EMP2"));
        assert!(err.contains("Geburt"));
    }

    #[test]
    fn a_blank_template_does_not_validate() {
        let built = dossier_from_draft(&template_draft(), true);
        if let Ok(dossier) = built {
            assert!(company::validate(&dossier).is_err());
        }
    }
}
