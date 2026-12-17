# SetupCraft

*Language: [Deutsch](README.de.md) | English*

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust stable](https://img.shields.io/badge/rust-stable-orange?logo=rust)
![egui 0.37](https://img.shields.io/badge/egui-0.37-green)
![Windows x64](https://img.shields.io/badge/platform-Windows%20x64-lightgrey?logo=windows)
![Version 0.2.0](https://img.shields.io/badge/version-0.2.0-blue)

**What is this for?** SetupCraft is the founding wizard and founding desk for one small Austrian **GmbH or FlexKapG** on one PC, built for the Kaffeehaus planning stage. Read the Gruendung guide first, then enter the company, the founder, and the current team - it validates the dossier, writes the onboarding package (one seed file per back-office craft plus Beraterpaket), and publishes `company.onboarded` bus events that SMBCraft imports into SQLite. The founding desk then covers Austria, the UK and the US: legal-form comparison, cap table with vesting, funding and grants, and employer cost. Any small Austrian GmbH or FlexKapG works; **sandrasteve GmbH is only the labelled demo**.

> If you expected a generic company generator: the wizard dossier is Austria-specific today (GmbH / FlexKapG, UID, Firmenbuch, PLZ). Germany, EMEA, and US tracks are planned behind a Country Gate - see `docs/JURISDICTION_PLAN.md`. The founding desk already covers AT / UK / US legal forms and funding.

## Who should use it

- Founders starting an Austrian GmbH / FlexKapG who want a clean handover folder for their notary and Steuerberater, plus a ready SMBCraft workspace on day one.
- Founders at the napkin stage comparing legal forms, capital, grants, runway and dilution before committing (founding desk, AT / UK / US).
- Not for: AT Einzelunternehmen, UK, or US dossiers (the wizard writes AT GmbH/FlexKapG dossiers only; the desk covers orientation for those forms). Not for payroll (a later `lohncraft` will read the complete card). Not a filing tool.

## What it does

The window runs on the standard craft-biz-ui suite shell. The six wizard steps sit in the left rail: Welcome, Beratung, Firma, Leitung, Team, Pruefen. All eight Beratung sections must be read before Firma/Leitung/Team/Pruefen open (the gate is kept; skipping ahead opens the guide with a notice). The wizard then writes the package. `wizard --smoke` checks the sandrasteve draft (two complete cards) without opening a window.

- **Wizard of Crafts** (`wizard`, or no command): guide one section at a time, then company, founder, team, review. Guide sections cover GmbH and FlexKapG - both EUR 10,000 subscribed / 5,000 paid-in since 2024; there is no new gruendungsprivilegierte GmbH - notary, Firmenbuch, bank confirmation, GSVG/ASVG, employees vs. advisors, and what the program does not file.
- **Founding desk** (views 7-10, works alongside the wizard): **Legal form** (company name, country AT/UK/US, currency, founder mode solo or with mates, legal-form comparison, filing checklist), **Craft apps** (which craft app you need at each stage), **Cap table** (founder grants with vesting and cliff, vested today, paid-in capital, US 83(b) mark, CSV export), **Funding** (runway with true employer cost - AT 14 salaries plus Lohnnebenkosten, Wandeldarlehen / SAFE conversion, grant programs, HTML startup pack export to `Documents\SetupCraft`). Saved in `%LOCALAPPDATA%\setupcraft\desk.json`. **Hand over to SMBCraft** sends one `company.founding` event (jurisdiction, currency, checklist, cap table, queued grants as tasks). Orientation only, not legal or tax advice.
- **Package writer**: `dossier.json` + `fingerprint.txt` + seed files for BuchCraft, TeamCraft, BillCraft, ContractCraft, TaskCraft, AssetCraft, WikiCraft, DeskCraft, GainCraft, FormCraft, SpendCraft, HelmCraft, plus impressum, Beraterpaket, and `advice/prepare.md`.
- **Bus publish**: `publish`, plus automatic publish on `apply`, `demo-write`, and wizard finish - 8 atomic events (`smbcraft/company.onboarded` + targeted seeds for buchcraft, teamcraft, billcraft, contractcraft, taskcraft, assetcraft, wikicraft). SMBCraft imports `company.onboarded` into its SQLite database.
- **Chat dock** (Window > Chat, Ctrl+J): knows which step you are on, can read the guide and the dossier tools; writing the package or sending bus events waits for your Allow. Model set in Window > LLM & Chat Settings (local by default). It explains, it does not replace the notary or the Steuerberater.
- **MCP server**: `setupcraft mcp` serves the same commands over stdio (MCP 2026-07-28) - 9 tools (`setup_status`, `setup_prepare`, `setup_template`, `setup_acknowledge`, `setup_dry_run`, `setup_fingerprint`, `setup_apply`, `setup_publish`, `setup_demo_write`) plus 14 desk tools (`setup_desk_*`, `setup_grant_*`, `setup_sim_set`, `setup_legal_forms`, `setup_employer_cost`, `setup_dilution`, `setup_grants`). Readers carry `readOnlyHint`.
- `demo-write --accept-demo` writes the same two people from the labelled demo (Alex Berger and Sam Hofer), plus the advisors and the photo names. A demo is never written unless `--accept-demo` is passed; the second write is a no-op. Staff entered in the wizard have source `onboarding`.
- HireCraft keeps the candidate pane for people hired after go-live. The Mitarbeiterkarte file is `teamcraft/employees.json`. TeamCraft does not show that page yet. Lohnverrechnung is a later `lohncraft`, which will read a complete card and a locked month.
- Shared types live in `craft-biz::company`. The guide lives in `craft-biz::advice`. The desk knowledge tables come from `craft_biz::founding` (craft-biz v0.3.7), shared with SMBCraft. Spec: `docs/PRD.md`.
- Window chrome: full craft suite shell - menu bar (File, Edit, View, Founding, Window, Help), Ctrl+K command palette, Help Center filled from `HELP.md`, Project Files & Docs, skins under View > Interface Theme (Standard Dark, Standard Light and eleven skins), signals dock, Ctrl+wheel zoom, View > Language (EN/DE; page text stays German so far), window options `--lang`, `--dark`/`--light`, `--skin`, `--view`, `--zoom`, `--size`, `--screenshot`, `--smoke`. Feature matrix and next tier: `docs/PRD.md`, Part 2.

## What it deliberately does not do

- No filing with FinanzOnline, ELDA, or the Firmenbuch from this crate. No write into the other apps' databases (per-craft import is via the bus; SMBCraft import verified, per-craft import not verified here). No Lohnverrechnung.
- The founding desk is orientation only - not legal or tax advice.
- Demo writes need `--accept-demo`.

## Quickstart

```powershell
.\start.ps1            # build and open the wizard (or double-click start.bat)
.\start.ps1 -Smoke     # headless: wizard --smoke and prepare
.\start.ps1 -Cli prepare
.\start.ps1 -Mcp       # MCP stdio server
cargo run --manifest-path D:\Dev\repos\setupcraft\Cargo.toml -- wizard
```

CLI: `prepare`, `template`, `acknowledge`, `apply`, `demo-write --accept-demo`, `dry-run`, `fingerprint`, `publish`, `mcp`.

```powershell
cargo run -- -- prepare --json
cargo run -- -- template --out company.json
cargo run -- -- acknowledge --dossier company.json
cargo run -- -- apply --dossier company.json --out out/
cargo run -- -- demo-write --out out/ --accept-demo
cargo run -- -- dry-run --dossier out/dossier.json
cargo run -- -- fingerprint --dossier out/dossier.json
cargo run -- -- wizard --smoke
cargo run -- -- mcp
```

## Status

**Version:** 0.2.0 released (2026-12-12); unreleased on master since: founding desk, suite shell, chat dock, MCP server (2026-12-16)
**Status:** Wizard of Crafts writes the founder and the current staff. `demo-write` and the wizard demo both keep Alex Berger and Sam Hofer. No craft database is written directly; the other crafts are told over the bus. No Lohnverrechnung.

| Area | State |
|---|---|
| Gruendung guide (`prepare`), `template`, `acknowledge` | Implemented (GmbH and FlexKapG: EUR 10,000 / 5,000 since 2024, no privileged founding) |
| Dossier validation, fingerprint, package writer (`apply`, `demo-write`, `dry-run`, `fingerprint`) | Implemented |
| Bus publish (`publish`, `--bus DIR`, `--no-bus`, wizard finish) | Implemented (8 events, SMBCraft imports `company.onboarded`) |
| Wizard of Crafts: Welcome, Beratung, Firma, Leitung, Team, Pruefen | Implemented (German copy only, guide gate kept) |
| Founding desk: Legal form & checklist, Craft apps, Cap table & vesting, Funding | Implemented (AT / UK / US; `desk.json`; CSV + HTML export; `company.founding` hand-over) |
| Suite shell: menu bar (File, Edit, View, Founding, Window, Help), skins, Help Center from `HELP.md`, Ctrl+K, signals dock | Implemented |
| Chat dock (Ctrl+J, step context, Allow gate for writes, LLM settings) | Implemented (local by default) |
| MCP server (`setupcraft mcp`) | Implemented (9 core tools + 14 desk tools) |
| Dark/Light theme and skins | Implemented |
| AT Einzelunternehmen / UK / US wizard dossier | Partial (founding desk covers these forms for orientation; wizard writes AT GmbH/FlexKapG dossiers only) |
| `start.ps1`, `start.bat`, `scripts/craft.config.psd1`, `release.ps1`, NSIS script | Partial (vendored; v0.2.0 assets on GitHub; no new release since the desk and MCP) |
| Craft floor (`scripts/craft-floor.ps1`) | Planned (single-crate layout; `Floor = $false` until Tier 2) |
| Country gate (Page 0), DE track, `JurisdictionProfile` | Planned (`docs/JURISDICTION_PLAN.md`) |
| Advisor personas, speech | Planned (vision in `docs/PRD.md`) |
| CI | Implemented (`.github/workflows/ci.yml`: Windows, Linux, macOS - fmt, clippy, test) |
| Tests | 20 unit/window tests (`cargo test`) |

## Roadmap

> **Roadmap (2026-12-08):** Currently Austria-specific for the wizard dossier (GmbH / FlexKapG, UID, Firmenbuch, PLZ). Next milestone widens jurisdiction profiles across EMEA (DE GmbH/UG, CH GmbH/AG, UK Ltd, NL B.V., FR SAS/SARL, etc.) and US (Delaware C-Corp, LLC, EIN, state registrations). The founding desk already compares AT / UK / US forms.

Tier 2 remaining: craft floor green - workspace split (L1/L2/L3), app mark SVG, release of the new desk/MCP work (suite shell, chat dock, MCP server done 2026-12-16). Tier 3: Country Gate Page 0 + advisor personas. Tier 4: DE track, speech STT/TTS, installer released. Full spec: `docs/PRD.md` Part 2.

## Docs

- `HELP.md` - operator help: window, founding desk, CLI, MCP, pitfalls
- `docs/PRD.md` - full product spec (Part 1: founder story, Part 2: status and tiers)
- `docs/JURISDICTION_PLAN.md` - Country Gate, `JurisdictionProfile`, DE/EMEA/US tracks
- `HANDOVER.md` - current state, deliberate omissions, next steps
- `llms.txt` - LLM agent index
- `CHANGELOG.md` - release history
