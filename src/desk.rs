//! The founding desk: AT / UK / US legal form and filing checklist, cap table
//! with vesting, runway with true employer cost, convertible note dilution and
//! grants. Folded in from SMBCraft's built-in desk on 2026-12-16 (Sandra:
//! "fold"); the knowledge tables live in `craft_biz::founding`, shared with
//! SMBCraft.
//!
//! The desk keeps its own state in `%LOCALAPPDATA%\setupcraft\desk.json` and
//! hands the result to SMBCraft as one `company.founding` bus event
//! ([`Desk::publish`]): SMBCraft sets its jurisdiction and currency, seeds the
//! checklist, imports the cap table and queues the grant applications.
//!
//! Orientation only -- not legal, tax or accounting advice.

use craft_biz::bus::Bus;
use craft_biz::founding::{
    estimate_employer_cost, find_form, forms_for, grants_for, simulate_convertible_dilution,
    CurrencyCode, DilutionEstimate, EmployerCostEstimate, FounderMode, Jurisdiction,
    LegalFormGuide,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// One founder or shareholder grant. Same fields and serde names as
/// SMBCraft's `ShareholderGrant`, so the published cap table imports 1:1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareholderGrant {
    pub id: String,
    pub name: String,
    pub role: String,
    pub shares: u64,
    pub vesting_months: u32,
    pub cliff_months: u32,
    pub start_date: String,
    pub paid_in_cents: i64,
    #[serde(default)]
    pub eighty_three_b_filed: bool,
}

impl ShareholderGrant {
    /// Whole completed months between `start_date` (`YYYY-MM-DD`) and `as_of`.
    pub fn months_elapsed(&self, as_of: chrono::NaiveDate) -> u32 {
        let Ok(start) = chrono::NaiveDate::parse_from_str(self.start_date.trim(), "%Y-%m-%d")
        else {
            return 0;
        };
        if as_of <= start {
            return 0;
        }
        use chrono::Datelike;
        let mut months =
            (as_of.year() - start.year()) * 12 + (as_of.month() as i32 - start.month() as i32);
        if as_of.day() < start.day() {
            months -= 1;
        }
        months.max(0) as u32
    }

    /// Vested shares at `as_of` respecting the cliff and monthly schedule.
    pub fn vested_shares(&self, as_of: chrono::NaiveDate) -> u64 {
        if self.vesting_months == 0 {
            return self.shares;
        }
        let elapsed = self.months_elapsed(as_of);
        if elapsed < self.cliff_months {
            return 0;
        }
        if elapsed >= self.vesting_months {
            return self.shares;
        }
        self.shares.saturating_mul(elapsed as u64) / (self.vesting_months as u64)
    }
}

/// Runway and note simulator inputs, in cents.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SimInputs {
    pub founder_cash_cents: i64,
    pub angel_cents: i64,
    pub grant_cents: i64,
    pub hw_capex_cents: i64,
    pub opex_monthly_cents: i64,
    pub hire_gross_monthly_cents: i64,
    pub hire_count: i64,
    pub geringfuegig: bool,
    pub note_principal_cents: i64,
    pub note_cap_cents: i64,
    pub note_discount_pct: f64,
    pub note_pre_money_cents: i64,
}

impl Default for SimInputs {
    /// The figures SMBCraft's desk started with.
    fn default() -> Self {
        SimInputs {
            founder_cash_cents: 1_500_000,
            angel_cents: 10_000_000,
            grant_cents: 5_000_000,
            hw_capex_cents: 2_500_000,
            opex_monthly_cents: 180_000,
            hire_gross_monthly_cents: 200_000,
            hire_count: 1,
            geringfuegig: false,
            note_principal_cents: 10_000_000,
            note_cap_cents: 100_000_000,
            note_discount_pct: 20.0,
            note_pre_money_cents: 200_000_000,
        }
    }
}

/// What the runway card shows.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Runway {
    pub employer: EmployerCostEstimate,
    pub monthly_payroll_cents: i64,
    pub monthly_burn_cents: i64,
    pub net_start_cash_cents: i64,
    pub months: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Desk {
    pub company_name: String,
    pub country: Jurisdiction,
    pub currency: CurrencyCode,
    pub mode: FounderMode,
    pub form_id: String,
    /// Ticked step ids of the filing checklist.
    pub checklist_done: Vec<String>,
    pub shareholders: Vec<ShareholderGrant>,
    pub sim: SimInputs,
    /// Grant programs queued as applications (`GrantProgram::id`).
    pub queued_grants: Vec<String>,
    /// When the desk was last sent to SMBCraft (RFC 3339), if ever.
    pub published_at: Option<String>,
}

impl Default for Desk {
    fn default() -> Self {
        Desk {
            company_name: String::new(),
            country: Jurisdiction::Austria,
            currency: CurrencyCode::Eur,
            mode: FounderMode::Solo,
            form_id: "at_epu".into(),
            checklist_done: Vec::new(),
            shareholders: Vec::new(),
            sim: SimInputs::default(),
            queued_grants: Vec::new(),
            published_at: None,
        }
    }
}

/// `EUR 1,234.56`: currency code, thousands separators, two decimals.
pub fn money(cents: i64, cur: CurrencyCode) -> String {
    let neg = cents < 0;
    let abs = cents.unsigned_abs();
    let whole = (abs / 100).to_string();
    let mut grouped = String::new();
    for (i, ch) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    format!(
        "{}{} {grouped}.{:02}",
        if neg { "-" } else { "" },
        cur.code(),
        abs % 100
    )
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

impl Desk {
    /// `%LOCALAPPDATA%\setupcraft\desk.json` (or `~/.local/share/setupcraft`).
    pub fn default_path() -> PathBuf {
        let base = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("setupcraft").join("desk.json")
    }

    /// Load from `path`; a missing or unreadable file is a fresh desk.
    pub fn load(path: &Path) -> Desk {
        let mut d: Desk = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        d.ensure_valid_form();
        d
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())
    }

    /// Keep `form_id` one of the forms for the chosen country and mode.
    pub fn ensure_valid_form(&mut self) {
        let forms = forms_for(self.country, self.mode);
        if !forms.iter().any(|f| f.id == self.form_id) {
            if let Some(first) = forms.first() {
                self.form_id = first.id.to_string();
            }
        }
    }

    pub fn set_country(&mut self, c: Jurisdiction) {
        if self.country != c {
            self.country = c;
            self.currency = c.default_currency();
            self.ensure_valid_form();
        }
    }

    pub fn set_mode(&mut self, m: FounderMode) {
        self.mode = m;
        self.ensure_valid_form();
    }

    pub fn form(&self) -> Option<&'static LegalFormGuide> {
        find_form(&self.form_id).or_else(|| forms_for(self.country, self.mode).first().copied())
    }

    /// (ticked, total) for the chosen form's checklist.
    pub fn checklist_progress(&self) -> (usize, usize) {
        let Some(form) = self.form() else {
            return (0, 0);
        };
        let done = form
            .steps
            .iter()
            .filter(|s| self.checklist_done.iter().any(|d| d == s.id))
            .count();
        (done, form.steps.len())
    }

    pub fn set_step(&mut self, step_id: &str, done: bool) -> Result<(), String> {
        let form = self.form().ok_or("no legal form chosen")?;
        if !form.steps.iter().any(|s| s.id == step_id) {
            return Err(format!("{step_id} is not a step of {}", form.id));
        }
        self.checklist_done.retain(|d| d != step_id);
        if done {
            self.checklist_done.push(step_id.to_string());
        }
        Ok(())
    }

    /// Add a grant; the id is `sh-<n>` (next free number).
    pub fn add_grant(&mut self, mut g: ShareholderGrant) -> Result<String, String> {
        if g.name.trim().is_empty() {
            return Err("a shareholder needs a name".into());
        }
        if g.shares == 0 {
            return Err("a grant needs at least one share".into());
        }
        if g.id.trim().is_empty() {
            let n = (1..)
                .find(|n| !self.shareholders.iter().any(|s| s.id == format!("sh-{n}")))
                .unwrap_or(1);
            g.id = format!("sh-{n}");
        }
        if g.start_date.trim().is_empty() {
            g.start_date = chrono::Local::now().format("%Y-%m-%d").to_string();
        }
        let id = g.id.clone();
        self.shareholders.push(g);
        Ok(id)
    }

    pub fn remove_grant(&mut self, id: &str) -> bool {
        let before = self.shareholders.len();
        self.shareholders.retain(|s| s.id != id);
        before != self.shareholders.len()
    }

    pub fn toggle_83b(&mut self, id: &str) -> Option<bool> {
        let s = self.shareholders.iter_mut().find(|s| s.id == id)?;
        s.eighty_three_b_filed = !s.eighty_three_b_filed;
        Some(s.eighty_three_b_filed)
    }

    pub fn total_shares(&self) -> u64 {
        self.shareholders.iter().map(|s| s.shares).sum()
    }

    pub fn vested_today(&self) -> u64 {
        let today = chrono::Local::now().date_naive();
        self.shareholders
            .iter()
            .map(|s| s.vested_shares(today))
            .sum()
    }

    pub fn runway(&self) -> Runway {
        let s = &self.sim;
        let employer =
            estimate_employer_cost(self.country, s.hire_gross_monthly_cents, s.geringfuegig);
        let monthly_payroll_cents = employer
            .monthly_true_burn_cents
            .saturating_mul(s.hire_count.max(0));
        let monthly_burn_cents = monthly_payroll_cents.saturating_add(s.opex_monthly_cents);
        let net_start_cash_cents = s
            .founder_cash_cents
            .saturating_add(s.angel_cents)
            .saturating_add(s.grant_cents)
            .saturating_sub(s.hw_capex_cents);
        let months = if monthly_burn_cents > 0 && net_start_cash_cents > 0 {
            net_start_cash_cents as f64 / monthly_burn_cents as f64
        } else {
            0.0
        };
        Runway {
            employer,
            monthly_payroll_cents,
            monthly_burn_cents,
            net_start_cash_cents,
            months,
        }
    }

    pub fn dilution(&self) -> DilutionEstimate {
        let s = &self.sim;
        simulate_convertible_dilution(
            s.note_principal_cents,
            s.note_cap_cents,
            s.note_discount_pct,
            s.note_pre_money_cents,
        )
    }

    pub fn queue_grant(&mut self, grant_id: &str) -> Result<(), String> {
        if !grants_for(self.country).iter().any(|g| g.id == grant_id) {
            return Err(format!(
                "{grant_id} is not a grant program for {}",
                self.country.label()
            ));
        }
        if !self.queued_grants.iter().any(|g| g == grant_id) {
            self.queued_grants.push(grant_id.to_string());
        }
        Ok(())
    }

    /// Status for the chat, the status bar and `setup_desk_status`.
    pub fn status(&self) -> Value {
        let (done, total) = self.checklist_progress();
        let r = self.runway();
        json!({
            "company_name": self.company_name,
            "country": self.country.code(),
            "currency": self.currency.code(),
            "mode": self.mode,
            "form": self.form().map(|f| f.short_name),
            "checklist": format!("{done}/{total}"),
            "shareholders": self.shareholders.len(),
            "total_shares": self.total_shares(),
            "vested_today": self.vested_today(),
            "runway_months": (r.months * 10.0).round() / 10.0,
            "monthly_burn": money(r.monthly_burn_cents, self.currency),
            "queued_grants": self.queued_grants,
            "published_at": self.published_at,
        })
    }

    /// The `company.founding` payload SMBCraft imports.
    pub fn founding_payload(&self) -> Result<Value, String> {
        let name = self.company_name.trim();
        if name.is_empty() {
            return Err("enter the company name first".into());
        }
        let form = self.form().ok_or("no legal form chosen")?;
        let grants: Vec<Value> = self
            .queued_grants
            .iter()
            .filter_map(|id| grants_for(self.country).into_iter().find(|g| g.id == id))
            .map(|g| json!({"id": g.id, "name": g.name, "agency": g.agency}))
            .collect();
        Ok(json!({
            "company_name": name,
            "country": self.country.code(),
            "currency": self.currency.code(),
            "mode": match self.mode { FounderMode::Solo => "solo", FounderMode::StartupWithMates => "mates" },
            "form_id": form.id,
            "checklist_done": self.checklist_done,
            "shareholders": self.shareholders,
            "grant_applications": grants,
        }))
    }

    /// Send the desk to SMBCraft (`company.founding`). Returns the event id.
    pub fn publish(&mut self, bus: &Bus) -> Result<String, String> {
        let payload = self.founding_payload()?;
        let ev = bus
            .emit("setupcraft", "smbcraft", "company.founding", payload)
            .map_err(|e| format!("bus: {e}"))?;
        self.published_at = Some(chrono::Local::now().to_rfc3339());
        Ok(ev.id)
    }

    /// RFC 4180 cap table, same columns as SMBCraft's export.
    pub fn cap_table_csv(&self) -> String {
        use std::fmt::Write as _;
        let total = self.total_shares();
        let mut out = String::from(
            "id,name,role,shares,ownership_pct,vesting_months,cliff_months,start_date,paid_in_cents,eighty_three_b_filed\n",
        );
        for sh in &self.shareholders {
            let pct = if total == 0 {
                0.0
            } else {
                (sh.shares as f64 / total as f64) * 100.0
            };
            let _ = writeln!(
                out,
                "{},\"{}\",\"{}\",{},{:.4},{},{},{},{},{}",
                sh.id,
                sh.name.replace('"', "\"\""),
                sh.role.replace('"', "\"\""),
                sh.shares,
                pct,
                sh.vesting_months,
                sh.cliff_months,
                sh.start_date,
                sh.paid_in_cents,
                sh.eighty_three_b_filed
            );
        }
        out
    }

    /// Printable briefing pack for investors, grant offices and the
    /// Steuerberater (runway, dilution, cap table, grants).
    pub fn startup_pack_html(&self) -> String {
        use std::fmt::Write as _;
        let cur = self.currency;
        let jur = self.country;
        let r = self.runway();
        let dil = self.dilution();
        let total = self.total_shares();
        let title = if self.company_name.trim().is_empty() {
            "New company".to_string()
        } else {
            self.company_name.trim().to_string()
        };
        let mut out = String::with_capacity(4096);
        let _ = writeln!(
            out,
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
             <title>{t} -- Startup Briefing Pack</title>\
             <style>body{{font-family:system-ui,sans-serif;max-width:900px;margin:24px auto;color:#111;line-height:1.45}}\
             h1,h2{{border-bottom:1px solid #ddd;padding-bottom:4px}}table{{width:100%;border-collapse:collapse;margin:10px 0 20px}}\
             th,td{{border:1px solid #ccc;padding:6px 8px;text-align:left;font-size:14px}}th{{background:#f5f5f5}}\
             .kpi{{display:inline-block;padding:8px 12px;margin:4px 8px 4px 0;border:1px solid #ccc;border-radius:6px}}</style></head><body>\
             <h1>{t} -- Investor, Grant &amp; Steuerberater Pack</h1><p>Jurisdiction: <strong>{j}</strong> | Currency: <strong>{c}</strong> | Legal form: <strong>{f}</strong></p>\
             <p><em>Orientation only, not legal or tax advice.</em></p>",
            t = html_escape(&title),
            j = jur.label(),
            c = cur.code(),
            f = self.form().map(|f| f.short_name).unwrap_or("-"),
        );
        let _ = writeln!(
            out,
            "<h2>1. Runway &amp; True Employer Cost ({}x)</h2>\
             <div class=\"kpi\">Net Cash after HW CapEx: <strong>{}</strong></div>\
             <div class=\"kpi\">True Burn / mo: <strong>{}</strong></div>\
             <div class=\"kpi\">Runway: <strong>{:.1} months</strong></div>\
             <div class=\"kpi\">True Cost / Hire: <strong>{} / yr</strong> (+{}% vs 12x)</div>",
            r.employer.payments_per_year,
            money(r.net_start_cash_cents, cur),
            money(r.monthly_burn_cents, cur),
            r.months,
            money(r.employer.annual_total_cents, cur),
            r.employer.hidden_uplift_pct
        );
        let _ = writeln!(
            out,
            "<h2>2. Wandeldarlehen / SAFE Dilution</h2>\
             <p>{} | Effective Val: <strong>{}</strong> | Angel Post-Money: <strong>{:.2}%</strong> | Founders Retain: <strong>{:.2}%</strong></p>",
            dil.conversion_mechanism,
            money(dil.effective_valuation_cents, cur),
            dil.angel_ownership_pct,
            dil.founders_retained_pct
        );
        let _ = writeln!(
            out,
            "<h2>3. Cap Table ({} shareholders, {} total shares)</h2>\
             <table><tr><th>Name</th><th>Role</th><th>Shares</th><th>Ownership</th><th>Vesting / Cliff</th><th>Paid-in</th></tr>",
            self.shareholders.len(),
            total
        );
        for sh in &self.shareholders {
            let pct = if total == 0 {
                0.0
            } else {
                (sh.shares as f64 / total as f64) * 100.0
            };
            let _ = writeln!(
                out,
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{:.2}%</td><td>{}m / {}m</td><td>{}</td></tr>",
                html_escape(&sh.name),
                html_escape(&sh.role),
                sh.shares,
                pct,
                sh.vesting_months,
                sh.cliff_months,
                money(sh.paid_in_cents, cur)
            );
        }
        let _ = writeln!(
            out,
            "</table><h2>4. Non-Dilutive Grants ({})</h2><ul>",
            jur.label()
        );
        for g in grants_for(jur) {
            let _ = writeln!(
                out,
                "<li><strong>{}</strong> ({}) -- {}: {}</li>",
                html_escape(g.name),
                html_escape(g.agency),
                html_escape(g.funding_range),
                html_escape(g.focus)
            );
        }
        let _ = writeln!(out, "</ul></body></html>");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grant(name: &str, shares: u64, start: &str) -> ShareholderGrant {
        ShareholderGrant {
            id: String::new(),
            name: name.into(),
            role: "Co-Founder".into(),
            shares,
            vesting_months: 48,
            cliff_months: 12,
            start_date: start.into(),
            paid_in_cents: 125_000,
            eighty_three_b_filed: false,
        }
    }

    #[test]
    fn vesting_respects_cliff_and_schedule() {
        let g = grant("A", 4_800, "2025-01-15");
        let d = |s: &str| chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap_or_default();
        assert_eq!(g.vested_shares(d("2025-12-31")), 0, "before the cliff");
        assert_eq!(g.vested_shares(d("2026-01-15")), 1_200, "12 of 48 months");
        assert_eq!(g.vested_shares(d("2030-01-01")), 4_800);
    }

    #[test]
    fn country_switch_follows_currency_and_keeps_a_valid_form() {
        let mut d = Desk::default();
        d.set_mode(FounderMode::StartupWithMates);
        assert!(d.form_id.starts_with("at_"));
        d.set_country(Jurisdiction::UnitedStates);
        assert_eq!(d.currency, CurrencyCode::Usd);
        assert!(d.form_id.starts_with("us_"), "{}", d.form_id);
        let step = d.form().map(|f| f.steps[0].id).unwrap_or_default();
        d.set_step(step, true).unwrap_or_default();
        assert_eq!(d.checklist_progress().0, 1);
        assert!(
            d.set_step("at_epu_wko", true).is_err(),
            "step of another form"
        );
    }

    #[test]
    fn grants_cap_table_and_exports() {
        let mut d = Desk::default();
        assert!(d.add_grant(grant("", 10, "")).is_err());
        let a = d
            .add_grant(grant("Anna \"A\" Mockova", 6_000, "2026-01-01"))
            .unwrap_or_default();
        let b = d
            .add_grant(grant("Ben Mockinger", 4_000, "2026-01-01"))
            .unwrap_or_default();
        assert_eq!((a.as_str(), b.as_str()), ("sh-1", "sh-2"));
        assert_eq!(d.toggle_83b("sh-2"), Some(true));
        let csv = d.cap_table_csv();
        assert!(csv.contains("\"Anna \"\"A\"\" Mockova\""), "{csv}");
        assert!(csv.contains(",60.0000,"));
        let html = d.startup_pack_html();
        assert!(html.contains("Cap Table (2 shareholders, 10000 total shares)"));
        assert!(html.contains("Anna &quot;A&quot; Mockova"));
        assert!(d.remove_grant("sh-1"));
        assert_eq!(d.total_shares(), 4_000);
    }

    #[test]
    fn runway_and_money_format() {
        let d = Desk::default();
        let r = d.runway();
        assert_eq!(r.employer.payments_per_year, 14);
        assert!(r.months > 0.0);
        assert_eq!(money(123_456_789, CurrencyCode::Eur), "EUR 1,234,567.89");
        assert_eq!(money(-5, CurrencyCode::Gbp), "-GBP 0.05");
    }

    #[test]
    fn publish_needs_a_name_and_sends_one_event() {
        let dir = std::env::temp_dir().join(format!("setupcraft-desk-bus-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let bus = Bus::new(&dir);
        let mut d = Desk::default();
        assert!(d.publish(&bus).is_err());
        d.company_name = "Mockinger Labs GmbH".into();
        d.set_mode(FounderMode::StartupWithMates);
        d.add_grant(grant("Anna Mockova", 1, "2026-01-01"))
            .unwrap_or_default();
        let grant_id = grants_for(Jurisdiction::Austria)[0].id;
        d.queue_grant(grant_id).unwrap_or_default();
        assert!(d.queue_grant("us_sbir_sttr").is_err());
        d.publish(&bus).unwrap_or_default();
        let pending = bus.pending("smbcraft").unwrap_or_default();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].kind, "company.founding");
        assert_eq!(pending[0].payload["mode"], "mates");
        assert_eq!(
            pending[0].payload["shareholders"][0]["name"],
            "Anna Mockova"
        );
        assert_eq!(pending[0].payload["grant_applications"][0]["id"], grant_id);
        assert!(d.published_at.is_some());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn desk_round_trips_through_its_file() {
        let p = std::env::temp_dir().join(format!("setupcraft-desk-{}.json", std::process::id()));
        let mut d = Desk {
            company_name: "Joe Mocky e.U.".into(),
            ..Desk::default()
        };
        d.set_country(Jurisdiction::UnitedKingdom);
        d.save(&p).unwrap_or_default();
        assert_eq!(Desk::load(&p), d);
        let _ = std::fs::remove_file(&p);
        assert_eq!(
            Desk::load(&p).country,
            Jurisdiction::Austria,
            "missing file = fresh desk"
        );
    }
}
