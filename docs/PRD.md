# SetupCraft - Product Requirements Document

## Part 1: What SetupCraft Is (For Founders & Friends)

Imagine two or three friends sitting in a Viennese Kaffeehaus (or a café in Berlin, Zurich, London, or Austin) sketching a startup idea on napkins. Someone says: *"Great, let's actually start this company - where do we even begin with the paperwork, the notary, the bank account, the tax office, and setting up our first laptops and team records?"*

**SetupCraft** is the friendly desktop app their friend recommended for that exact moment.

Instead of throwing a blank legal form at you, SetupCraft opens with one simple question: **which country is your startup intended to be in?** (Austria is ready today, Germany is next, and more European and US tracks follow - and if you pick a country we haven't built yet, like Lithuania, SetupCraft tells you honestly with a smile instead of letting you type the wrong numbers.)

Once you pick your country, SetupCraft walks you through starting your company step by step, backed by a **voice-capable panel of slightly humorous specialist advisors** (you can type or simply talk to them at the café table):

- **Aloysius Pfennigfuchser (your accountant scout):** dry, meticulous, and deeply suspicious of unreceipted coffee bills. He helps you understand how much starting capital you legally need, checks your rough burn rate and runway, and prepares a clean folder of documents to hand straight to your real tax advisor.
- **Dr. Rechtsverdreh (your corporate lawyer scout):** a bit theatrical, razor-sharp on common founding traps. He explains the difference between local company types (for example, a classic limited liability company versus Austria's Flexible Company or Germany's starter company), warns you about commercial register and transparency register deadlines, and always reminds you with a wink that he is not a licensed lawyer.
- **Mia Bürofinder (your starter office & local ecosystem scout):** upbeat and practical. She helps you explore local coworking spaces, starter offices, startup incubators, and public grants in your city (such as Vienna's startup agencies and incubators, with local equivalents as new countries are added).

As you talk through your plans and answer the wizard's plain-language questions - company name, founders, first team members, bank details, and starter equipment - SetupCraft checks your entries for typos and common mistakes. When you are ready, one click creates:

1. **A neat handover folder for your real accountant and notary** (so you walk into your first appointment prepared instead of overwhelmed).
2. **A ready-to-use starting workspace in SMBCraft** (your everyday small-business backoffice app): your company name, founder and team cards, opening capital account, first-30-days compliance checklist, starter workstation, and company handbook are automatically imported so you can start running your business immediately.

**What SetupCraft deliberately does not do:** It never files anything with a government office, commercial register, or tax authority behind your back, and it does not replace a licensed notary, lawyer, or tax advisor. It gets you organized, informed, and ready for day one - nothing more, nothing hidden.

---

## Part 2: Engineering & Acceptance Specification

### Status and tiers (2026-12-08, measured on Goliath)

Original status line, kept: *Status 17 November 2026 (updated 2026-12-08 with SMB bus publishing & SQLite import). The preparation guide, the package writer, and the Wizard of Crafts are in code. The wizard records the founder and the current staff.*

Layout today: one crate `setupcraft` (lib + bin), no workspace, path deps on `craft-biz` and `craft-biz-ui`. The binary is both the CLI and the window (`setupcraft` or `setupcraft wizard`). No MCP server.

| Area | State | Notes |
|---|---|---|
| Gruendung guide (`prepare`), `template`, `acknowledge` | Implemented | Text lives in `craft-biz::advice` |
| Dossier validation, fingerprint, package writer (`apply`, `demo-write`, `dry-run`, `fingerprint`) | Implemented | Rules in `craft-biz::company` |
| Bus publish (`publish`, `--bus DIR`, `--no-bus`, wizard finish) | Implemented | 8 events, `f901ded`; SMBCraft import in `smbcraft-core` `e60ecf6` |
| Wizard of Crafts: Welcome, Beratung, Firma, Leitung, Team, Pruefen | Implemented | German copy only |
| Dark/Light theme | Implemented | Top-bar button plus View/Preferences (`8f77fb9`, bookend) |
| AT Einzelunternehmen / UK / US handoff card | Partial | Text card on Welcome that points to SMBCraft Executive > SetupCraft; no dossier for these forms |
| Craft chrome via `craft_biz_ui::bookend` (File/Edit/View/Window/Help, Ctrl+K palette, 5 Help dialogs, Ctrl+wheel and Ctrl+plus/minus zoom, DE/EN chrome toggle) | Partial | Added 2026-12-08. Page copy stays German when EN is picked. No Insert/Modify/Commands menus |
| `start.ps1`, `start.bat`, `scripts\craft.config.psd1`, `release.ps1`, NSIS script | Partial | Vendored 2026-12-08 by `sync-craft-scaffold.ps1`. `start.ps1 -Smoke` passes. No installer has been built or released |
| Craft floor (`scripts\craft-floor.ps1`) | Planned | Fails with 25 gaps; `Floor = $false` in the config until Tier 2 |
| Country gate (Page 0), DE track, `JurisdictionProfile` | Planned | `docs/JURISDICTION_PLAN.md` |
| Advisor personas, LLM chat dock, speech | Planned | Vision section below |
| Tests | 6 unit tests in `setupcraft` (`cargo test`, 2026-12-08); company rules tested in `craft-biz` | |

### Tier 2 (next): craft floor green

Tier 2 is done when `scripts\craft-floor.ps1 -RepoRoot .` passes and `Floor = $true` is back in `scripts\craft.config.psd1`. The 25 gaps it reports today, grouped:

1. **Workspace split (L1/L2/L3).** `crates/setupcraft-core` (Draft, dossier building, CLI commands behind one `Command` enum and `fn dispatch`, `#![forbid(unsafe_code)]`), `crates/setupcraft-cli` (binary `setupcraft`: today's CLI plus `mcp` stdio with `--automation-read-root` / `--automation-write-root`), `crates/setupcraft-app` (the wizard window, calls `dispatch` for every write). Today's `setupcraft` CLI arguments keep working unchanged.
2. **Menu bar to the full Craft Menu Bar Standard.** File, Edit, View, Insert, Modify, Commands, Window, Help. Insert: add employee card, add advisor. Modify: switch draft (demo / blank), capital mode. Commands: write package, publish to bus, dry-run, fingerprint. Help: Command Palette, Keyboard Shortcuts, Licenses, About. Either extend `bookend` in `craft-biz-ui` (helps every back-office craft) or use the `app::Shell` path.
3. **Window floor.** Left sidebar stays (`egui::Panel::left`); Dark and Light labels on the switch; English/Deutsch switch that also covers page copy (`craft_biz_ui::i18n`); `override_text_color` from theme tokens.
4. **Chat dock.** A Chat panel on `craft_ai_core` / `LlmConfig`. With no model configured it shows an explicit no-model error, never canned text. Persona prompts and `Draft` binding are Tier 3.
5. **Files.** `HELP.md` with the sections the floor checks, `assets\MANIFEST.txt` with at least one domain asset (app mark SVG).

Acceptance: floor green, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` count not lower than today, `start.ps1 -Smoke` green, MCP stdio probe (`initialize`, `tools/list`, `tools/call dry-run`) answers with pure JSON-RPC on stdout.

### Tier 3 and later

- Tier 3: Country gate Page 0 and `JurisdictionProfile` extraction (Phase 1 of `docs/JURISDICTION_PLAN.md`), advisor personas in the chat dock with `Draft` binding and founder confirmation.
- Tier 4: DE track (Phase 2), speech STT/TTS, installer built and released as plain exe plus NSIS setup.

---

The sections below are the earlier v0.1.0 specification. They stay as written; where the table above disagrees, the table is newer.

## Read, then type your own company

The founder reads `setupcraft prepare`. That text is the same for every small company. It covers:

- GmbH: at least 10,000 euro subscribed, at least half and at least 5,000 euro paid in cash (since 1 January 2024, GesRAEG 2023; before that 35,000 / 17,500). More is allowed.
- Gruendungsprivilegierung: abolished for new foundings on 1 January 2024, so the wizard does not offer it. craft-biz still validates an existing privileged GmbH founded before 2024 (at least 10,000 and below 35,000, at least half and 5,000 paid in, ten years from founding).
- FlexKapG: at least 10,000 euro subscribed and at least 5,000 paid in, as a permanent minimum.
- There is no Austrian UG.
- Notar, Firmenbuch, bank confirmation, the GSVG/ASVG question for a shareholder-director, employees versus advisors, and the filings this program does not send.

`setupcraft template` writes a live skeleton (Graz, placeholder UID, acknowledgement false). `setupcraft acknowledge` records that the guide was read. `apply` still refuses the skeleton until the UID and the other fields are the founder's own. sandrasteve GmbH stays a demo and still needs `--accept-demo`.

Any Austrian seat is accepted. A Wien seat keeps PLZ 1010-1230. The court is whatever the founder types, because it follows the seat.

## What it is

One dossier for one small Austrian GmbH or FlexKapG on one PC. `%LOCALAPPDATA%\craft-biz\company\dossier.json` is the intended live path. v0.1.0 writes whatever directory the CLI is given.

`craft-biz::company` validates the dossier, builds a fingerprint, and renders one file per craft. SetupCraft's CLI is the writer. A demo dossier (`vendor: demo`) is refused unless the caller passes `--accept-demo`.

Fingerprint shape:

```text
fn=123456a|uid=ATU13585627|employees=2|iban_tail=3201|cards_complete=2|vendor=demo
```

`employees` counts Arbeitnehmer and a Geschaeftsfuehrer who draws an ASVG wage. Shareholders without a wage, and advisors, are not in that count.

## What v0.1.0 writes

- `dossier.json` and `fingerprint.txt`
- `buchcraft\opening.json`: debit 2800 Bank, credit 9000 Kapital, for the paid-in amount. Unpaid capital is a number on the file and is not posted. The EKR seed has no Ausstehende Einlagen account. A George CSV path suppresses the lines.
- `teamcraft\employees.json`: Mitarbeiterkarte per team member. Complete when photo, SVNR, address, hire date, position, and current-work text are present. Founding cards must be complete. A `source: hirecraft` card may list gaps. Monthly gross is stored. No tax is calculated.
- `billcraft\seller.json`: Firma, FN, court, UID, address, IBAN, logo.
- `contractcraft\drafts.json`: one employment draft per team member, one mandate per advisor. A missing Auftragsverarbeitungsvertrag is `missing_avv: true`.
- `taskcraft\tasks.json`: SV-Anmeldung, first UVA (day 15, two months after founding), send the Beraterpaket. Nothing is submitted.
- `assetcraft\machine.json`: this PC.
- `wikicraft\handbook.md`, `impressum.txt`, `advisors.json`
- `deskcraft\profile.json` with SMTP off
- `gaincraft\vendor.json` with no customers
- `formcraft\contact.json` with `serve: false`
- `spendcraft\policy.json`
- `helmcraft\cockpit.json`: paid-in capital, headcount, complete cards, open tasks
- `beraterpaket\index.txt`

Wien uses PLZ 1010-1230. Any other Austrian seat uses a 4-digit PLZ and the court the founder enters. UID and IBAN use the checksums in `craft-biz`. SVNR uses the 10-digit check and must match the birth date. Firmenbuchnummer is a shape check (digits plus one letter), not a court lookup. Legal form is `GmbH` or `FlexKapG`.

Capital is a floor, not a fixed sum. GmbH: subscribed at least 1,000,000 cents, paid at least half and at least 500,000 cents. Privileged GmbH (only founded before 2024): subscribed at least 1,000,000 and below 3,500,000 cents, paid at least half and at least 500,000 cents, privilege end date ten years after founding. FlexKapG: subscribed at least 1,000,000 cents, paid at least 500,000 cents. The sandrasteve demo uses the GmbH minimum.

## People

Four kinds. An advisor never becomes an employee.

- Gesellschafter, with a share count
- Geschaeftsfuehrer, with or without an ASVG wage. Without a wage there is no TeamCraft card and no later payroll
- Arbeitnehmer, the Mitarbeiterkarte
- Externe: bookkeeping, advisor, notary, lawyer, bank, insurance

Founding people have `source: onboarding`. Later hires have `source: hirecraft` and a candidate id. HireCraft still shows candidates, not employee cards. TeamCraft does not yet read `employees.json`.

## Where people are entered

- The dossier, `demo-write`, and the wizard demo hold the founding batch. sandrasteve has two complete cards: Alex Berger (Geschaeftsfuehrung) and Sam Hofer (Entwickler). Each card has personal data, a photo file name, hire date, position, department, and a current-work description. Monthly gross is stored. No tax is calculated.
- The wizard page Team edits those same fields for every current employee and stores source `onboarding`. The founder stays on the previous page. An empty extra card is refused before the package is written.
- A Geschaeftsfuehrer without an ASVG wage is not a TeamCraft card (`is_team_member`).
- After go-live, a new person starts in HireCraft. The hire event still lacks start date, position, and work text, and TeamCraft still drops the wage. When that path is built, TeamCraft opens an incomplete card until photo, SVNR, and address are filled.
- The detail page for every card is a TeamCraft view that reads `employees.json`. It is not built. SetupCraft does not become the HR file after onboarding.
- Lohnverrechnung is a later `lohncraft`. It reads a complete card and a locked TeamCraft month. ELDA and FinanzOnline stay with the Buchhaltungsfirma.

## Not built

- Wizard steps beyond the card fields already collected (KV group, probation end, employee IBAN)
- Installer and pinned craft binaries (2026-12-08: NSIS script and `release.ps1` vendored, nothing built yet)
- `company.apply` inside BuchCraft, TeamCraft, BillCraft, and the other databases (2026-12-08: events are published on the bus and SMBCraft imports `company.onboarded`; per-craft import not verified here)
- Face boxes stored as image crops. The dossier names the portrait file. The CEO still assigns the file. There is no face recognition
- A second PC
- Lohnverrechnung. A later `lohncraft` reads a complete card and a locked TeamCraft month. ELDA and FinanzOnline stay with the Buchhaltungsfirma
- Filing with the Firmenbuch
- Shareholder data for the Verrechnungskonto watch (planned 2026-12-14, Austrian § 8 Abs. 2a KStG): direct or indirect holding with percent, "natural person" flag, and a list of nahestehende Personen confirmed by a person, on the Leitung and Team pages; the review page shows the company's first in-scope Bilanzstichtag (fiscal years ending in 2027; a year ending 31.1. means 31.1.2027); a short "Verrechnungskonto ab 2027" section in the Gruendung guide; buchcraft seed with one shareholder account per shareholder or related person. Suite design: `mcp-central-docs/projects/craft-fleet-expansion/specs/2026-12-14-gesellschafter-verrechnungskonto-design.md`, section 4.4

## Acceptance already covered

- sandrasteve validates, the opening entry balances, advisors are absent from the employee file, a photo-less founding card is rejected, a UID change moves the fingerprint, a second write changes nothing, a silent demo write fails.
- Tests: `cargo test -p craft-biz --lib company` and `cargo test --manifest-path D:\Dev\repos\setupcraft\Cargo.toml`.


---

## v0.2+ Vision: The Kaffeehaus Founding Experience (2026-12-08)

**Core user story:** A few friends sit down in a Kaffeehaus brainstorming a startup, open SetupCraft (recommended by their friend sandraschi), talk through their idea with a panel of humorous, jurisdiction-grounded AI advisors, and walk out with a validated founding dossier, a `Beraterpaket`, and their live `smbcraft` workspace already scaffolded on disk.

### 1. Country Gate & Multi-Jurisdiction Tracks
- **Page 0:** *"Which country is your startup intended to be in?"* (see `docs/JURISDICTION_PLAN.md`).
- Supported first: **Austria (`AT`)**, then **Germany (`DE`)**, then **EMEA + US** behind `JurisdictionProfile`.
- Unbuilt countries show an honest `not_implemented` screen (Lithuania `LT` gets an extra Lithuanian line: *"Atsiprašome, Lietuva dar neįgyvendinta - suplanuota 2029 metams :)"*).

### 2. Standard Craft Chrome & Enhanced LLM Setup
- Full Craft workstation chrome: menu bar, Command Palette (`Ctrl+K`), light/dark high-contrast theme, `Ctrl + wheel` zoom, Help/About/Shortcuts dialogs, bundled `SKILL.md`, and NSIS installer.
- Enhanced LLM chat dock (`craft-ai-ui` / multi-provider setup): local Ollama / LM Studio + cloud providers, streaming responses, and **live `Draft` binding** so the advisor panel can pre-fill wizard fields directly from conversation (with founder confirmation before overwriting).

### 3. Speech-Enabled Advisor Panel (like OrganCraft / SpeechCraft)
- Voice-first optional mode: **STT** microphone input (push-to-talk / VAD) + **TTS** spoken replies with distinct voice profiles per persona, so founders at a café table can literally talk through their founding questions.

### 4. The Advisor Personas (Specific, Practical, Slightly Humorous)
Every persona is grounded in the active jurisdiction's `craft-biz::advice` rules, statutory floors, and live `Draft` numbers - humorous in delivery, strictly accurate in substance, and explicit about what still requires a licensed *Steuerberater* / *Notar* / *Rechtsanwalt*:

- **Aloysius Pfennigfuchser (Accountant / Steuerberater-Scout):** Dry, meticulous, allergic to unreceipted Kaffeehaus Melange expenses. Covers statutory capital floors, opening balance sheets (AT EKR / DE SKR03), UVA/USt deadlines, burn-rate & runway sanity checks, and assembling the `Beraterpaket`.
- **Dr. Rechtsverdreh (Corporate Lawyer):** Slightly theatrical, razor-sharp on liability traps. Covers entity forms (`GmbH` vs `FlexKapG` vs `UG` vs `Delaware C-Corp`/`LLC`), shareholder agreements, `Firmenbuch`/`HRB`, `Transparenzregister`, `Impressum` (§ 5 ECG / § 5 DDG), IP assignment, and GSVG/ASVG director-shareholder pitfalls. Always opens or closes with a wry *"dies ist keine Rechtsberatung, aber..."*.
- **Mia Bürofinder (Starter Office & Ecosystem Scout):** Upbeat, pragmatic local scout. Helps founders find starter offices, coworking spaces, and startup incubators/grants for their chosen city (in Vienna: e.g. INiTS, weXelerate, Wirtschaftsagentur Wien, aws Preseed/Seedfinancing; localized equivalents for Berlin/Munich/Zurich/London/US as tracks land).
- **Additional specialist personas (extensible):** e.g. HR/first-hire guide (handing off cleanly to `hirecraft` / `teamcraft`) and banking/treasury scout (business account + Stammkapital deposit proof).

### 5. Live Handoff to `smbcraft` (Shipped 2026-12-08)
- `setupcraft` (`f901ded`) publishes 8 atomic events to `craft-biz::bus::Bus` (`smbcraft/company.onboarded` plus targeted seed events for `buchcraft`, `teamcraft`, `billcraft`, `contractcraft`, `taskcraft`, `assetcraft`, `wikicraft`).
- `smbcraft-core` (`e60ecf6`, `onboarding.rs`) drains `smbcraft/inbox/` (`company.onboarded`) and idempotently imports company title, team members, first-30-days tasks, workstation asset, opening capital account, and handbook into the SMBCraft SQLite database.
