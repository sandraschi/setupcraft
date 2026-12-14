# SetupCraft Multi-Jurisdiction Plan (Country Gate + DE Track + EMEA/US)

**Date:** 2026-12-08
**Owner:** Sandra Schipal (ready for Claude Max / Grok Build execution)
**Repos touched:** `craft-biz` (`crates/craft-biz/src/company.rs`, `advice.rs`), `setupcraft` (`src/wizard.rs`, `src/main.rs`)

---

## Goal

Widen SetupCraft from an Austria-only wizard into a multi-jurisdiction company founding & onboarding wizard:

1. **First question in the wizard (and CLI `--country`):** *"Which country is your startup intended to be in?"*
2. **Honest `not_implemented` gate:** Selecting an unbuilt jurisdiction (e.g., Lithuania `LT`) shows a clean *"Sorry, Lithuania is not implemented yet"* screen in the wizard (blocking advance) and returns an explicit `not_implemented` error in CLI/JSON mode.
3. **Germany (`DE`) as the second implemented track:** Legally close to Austria (GmbH/UG, Handelsregister, Finanzamt, IHK, Impressum), but requires verified legal/accounting research before coding validators and templates.
4. **Extensible trait for EMEA + US:** Switzerland (`CH`), UK (`GB`), Netherlands (`NL`), France (`FR`), US (`US`), etc. plug into the same `JurisdictionProfile` trait later.

---

## Phase 1: Country Gate & `JurisdictionProfile` Refactor (AT unchanged)

### 1.1 Data Model (`craft-biz`)
- Add `Country` enum (`At`, `De`, `Ch`, `Gb`, `Us`, `Other(String)` - or ISO 3166-1 alpha-2 table with display names including EU/EMEA countries such as `LT` Lithuania).
- Add `SupportStatus`: `Implemented`, `Planned` (plus short reason/ETA).
- Add `#[serde(default = "Country::at")] pub country: Country` to `Dossier` so existing AT dossiers stay 100% backward-compatible.
- Introduce `crates/craft-biz/src/jurisdictions/mod.rs` with a `JurisdictionProfile` trait:
  - `country() -> Country`
  - `status() -> SupportStatus`
  - `currency() -> &'static str` (`"EUR"`, `"CHF"`, `"GBP"`, `"USD"`)
  - `entity_forms() -> &'static [EntityFormSpec]` (code, label, min subscribed capital, min paid-in floor, rules)
  - `validate_company(&Company) -> Result<()>` (register ID, VAT/tax ID, postal code, chamber/tax office)
  - `validate_person(&Person) -> Result<()>` (social security / tax ID format)
  - `advice_markdown() -> String` (founding checklist)
  - `opening_lines(&Dossier) -> Result<Vec<OpeningLine>>` (jurisdiction chart of accounts: AT EKR, DE SKR03/SKR04, US GAAP)
  - `render_imprint(&Dossier) -> Result<String>` (AT Impressum / DE § 5 DDG + § 35a GmbHG / US corporate notice)
  - `demo_dossier() -> Dossier` + `startup_template() -> Dossier`
  - `shareholder_account_rule() -> Option<GvkRule>` (added 2026-12-14): the jurisdiction's rule for shareholder current accounts. AT returns the § 8 Abs. 2a KStG rule (EUR 50,000 threshold at the Bilanzstichtag, 27.5 % KESt, fiscal years ending from 2027); DE and all others return `None`, and the suite hides the feature. Design: `mcp-central-docs/projects/craft-fleet-expansion/specs/2026-12-14-gesellschafter-verrechnungskonto-design.md`
- Move current Austria logic cleanly into `jurisdictions/at.rs` with zero behavioral changes.

### 1.2 Wizard & CLI (`setupcraft`)
- Add `Page::Country` as the **new Page 0** in `src/wizard.rs` (before `Welcome` / `Advice`):
  - Country selector showing implemented tracks first (`Austria (AT)` - Implemented; `Germany (DE)` - In progress / Planned until Phase 2), followed by searchable/listed EMEA + US countries (`Switzerland`, `United Kingdom`, `United States`, `Lithuania`, `Netherlands`, `France`, etc.).
  - Selecting a `Planned` country (e.g. `Lithuania`) displays:
    - *"Sorry, Lithuania is not implemented yet."*
    - For Lithuania (`LT`) specifically, add an extra line in Lithuanian for levity: *"Atsiprašome, Lietuva dar neįgyvendinta - suplanuota 2029 metams :)"* (planned for 2029 + smiley).
    - List of currently supported jurisdictions + note on what a jurisdiction pack needs (entity forms, register/tax validators, chart of accounts, founding checklist).
    - Disables **Next** so the user cannot enter bogus AT fields for an unsupported country.
- CLI: add `--country <ISO2>` to `prepare`, `template`, `wizard`, `demo-write`. Unsupported codes return explicit `not_implemented` exit/message.

### 1.3 Phase 1 Verification Gate
- `cargo test -p craft-biz --lib company` - all existing AT tests pass unchanged.
- `cargo test --manifest-path D:\Dev\repos\setupcraft\Cargo.toml` - add tests for `Country::At` (allowed) and `Country::Other("LT")` (`not_implemented`).
- `cargo run -- wizard --smoke` passes for AT; `wizard --country LT` exits cleanly with `not_implemented`.

---

## Phase 2: Germany (`DE`) Track - Research First, Then Implement

### 2.1 Required Legal & Accounting Research (verify against current 2026 German law before coding)
1. **Entity forms & capital rules (GmbHG):**
   - **GmbH:** EUR 25,000 Stammkapital floor; min EUR 12,500 paid-in at founding (at least 1/4 per share, total >= 12,500).
   - **UG (haftungsbeschraenkt):** EUR 1 to EUR 24,999 Stammkapital; 100% cash paid-in required (no Sachgruendung); mandatory 25% annual profit retention (`gesetzliche Ruecklage`) until EUR 25,000 reached.
   - Confirm whether **Musterprotokoll** constraints (max 3 shareholders, 1 Geschaeftsfuehrer) should be surfaced in the advice guide.
2. **Identifiers & validators:**
   - **Handelsregister:** `HRB <digits>` + Registergericht (`Amtsgericht <Stadt>`).
   - **USt-IdNr:** `DE` + 9 digits (verify ISO 7064 Mod 11,10 check digit rule).
   - **Steuernummer:** Bundesland-specific 10-11 digit format (ELSTER standardized 13-digit format).
   - **PLZ:** 5 digits (`01001`–`99998`, reject `00000`).
   - **Employee IDs:** Rentenversicherungsnummer / SV-Nummer (12 chars: area + DOB + surname initial + serial + check digit), Steuer-ID (11 digits, Mod 11,10 check digit), Betriebsnummer (8 digits, Bundesagentur fuer Arbeit).
3. **Mandatory founding steps (`advice/prepare.md` for DE):**
   - Gesellschaftervertrag / Musterprotokoll + **Notar** (Beurkundung)
   - Geschaeftskonto + Stammeinlage einzahlen -> Einzahlungsbeleg an Notar
   - Handelsregister-Eintragung (Amtsgericht)
   - **Transparenzregister** (wirtschaftlich Berechtigte - mandatory for GmbH/UG, fines if missed)
   - **Gewerbeanmeldung** (Gewerbeamt) + **IHK** membership
   - **Fragebogen zur steuerlichen Erfassung** (ELSTER / Finanzamt) -> Steuernummer + USt-IdNr
   - **Betriebsnummer** (Arbeitsagentur) + Krankenkassen-Meldung + Berufsgenossenschaft (for staff)
4. **Accounting & Legal outputs:**
   - Opening journal lines (`buchcraft/opening.json`) using **SKR03** (or configurable SKR03/SKR04: e.g. Bank `1200`, Gezeichnetes Kapital `0800`, Ausstehende Einlagen `0820` in SKR03 - verify exact current DATEV SKR03/SKR04 account numbers during research).
   - Legal imprint (`impressum.txt`): **§ 5 DDG** (Digitale-Dienste-Gesetz, replaced TMG) + **§ 35a GmbHG** (Rechtsform, Sitz, Registergericht, HRB-Nummer, Geschaeftsfuehrer).
   - Advisor pack (`beraterpaket/index.txt`): Notar + Steuerberater checklist.

### 2.2 Implementation (`jurisdictions/de.rs`)
- Implement `DeProfile` for `JurisdictionProfile` with unit tests for every validator, capital floor, SKR03 opening balance, and DDG/GmbHG Impressum.
- Wire DE form labels & fields in `setupcraft/src/wizard.rs` (hide AT-only `WKO` / `OENACE` / `Firmenbuch`, show `IHK` / `Registergericht` / `HRB` / `Transparenzregister`).
- Add a labelled DE demo dossier (`demo-write --country de --accept-demo`).

### 2.3 Phase 2 Verification Gate
- `cargo test -p craft-biz --lib company` - AT + DE validator & package tests green.
- `cargo run -- wizard --smoke --country de` green.
- `cargo clippy --all-targets -- -D warnings` clean in both `craft-biz` and `setupcraft`.

---

## Phase 3: US & Further EMEA Tracks (After DE)

Once `JurisdictionProfile` is proven on AT + DE, add tracks in priority order:
1. **United States (`US`):** Delaware / home-state **C-Corp** & **LLC**, `EIN` (`XX-XXXXXXX`), Registered Agent, state qualification, USD currency, US GAAP opening entries, `W-4` / `I-9` staff onboarding cards, federal/state tax registration checklist.
2. **Switzerland (`CH`):** GmbH (CHF 20,000) / AG (CHF 100,000), UID (`CHE-XXX.XXX.XXX`), Handelsregister, AHV/AVS, KMU Kontenrahmen.
3. **United Kingdom (`GB`):** Private Ltd, Companies House CRN (8 chars), UTR, VAT (`GB`), PAYE, GBP.
4. **Other EU (`NL`, `FR`, `LT`, etc.):** plug into the same trait with country-specific research packs.
