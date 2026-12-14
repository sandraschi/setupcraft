# SetupCraft

*Language: [Deutsch](README.de.md) | English*

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust stable](https://img.shields.io/badge/rust-stable-orange?logo=rust)
![egui 0.37](https://img.shields.io/badge/egui-0.37-green)
![Windows x64](https://img.shields.io/badge/platform-Windows%20x64-lightgrey?logo=windows)
![Version 0.2.0](https://img.shields.io/badge/version-0.2.0-blue)

**What is this for?** SetupCraft is the founding wizard for one small Austrian **GmbH or FlexKapG** on one PC. You answer the Gruendung guide, enter the company, the founder, and the current team - it validates the dossier, writes the onboarding package (one seed file per back-office craft plus Beraterpaket), and publishes `company.onboarded` bus events that SMBCraft imports into SQLite. Any small Austrian GmbH or FlexKapG works; **sandrasteve GmbH is only the labelled demo**.

> If you expected a generic company generator: this is Austria-specific today (GmbH / FlexKapG, UID, Firmenbuch, PLZ). Germany, EMEA, and US tracks are planned behind a Country Gate - see `docs/JURISDICTION_PLAN.md`.

## Who should use it

- Founders starting an Austrian GmbH / FlexKapG who want a clean handover folder for their notary and Steuerberater, plus a ready SMBCraft workspace on day one.
- Not for: AT Einzelunternehmen, UK, or US foundings - those live in SMBCraft under Executive > SetupCraft. Not for payroll (a later `lohncraft` will read the complete card). Not a filing tool.

## What it does

The window walks the Gruendung guide, then the company, then the founder card, then each current employee: photo, personal data, hire date, position, and current work. It then writes the package. `wizard --smoke` checks the sandrasteve draft (two complete cards) without opening a window.

- **Wizard of Crafts** (`wizard`, or no command): guide one section at a time, then company, founder, team, review. `--smoke` checks the demo draft without a window.
- **Package writer**: `dossier.json` + `fingerprint.txt` + seed files for BuchCraft, TeamCraft, BillCraft, ContractCraft, TaskCraft, AssetCraft, WikiCraft, DeskCraft, GainCraft, FormCraft, SpendCraft, HelmCraft, plus impressum, Beraterpaket, and `advice/prepare.md`.
- **Bus publish**: `publish`, plus automatic publish on `apply`, `demo-write`, and wizard finish - 8 atomic events (`smbcraft/company.onboarded` + targeted seeds for buchcraft, teamcraft, billcraft, contractcraft, taskcraft, assetcraft, wikicraft). SMBCraft imports `company.onboarded` into its SQLite database.
- `demo-write --accept-demo` writes the same two people from the labelled demo (Alex Berger and Sam Hofer), plus the advisors and the photo names. A demo is never written unless `--accept-demo` is passed; the second write is a no-op. Staff entered in the wizard have source `onboarding`.
- HireCraft keeps the candidate pane for people hired after go-live. The Mitarbeiterkarte file is `teamcraft/employees.json`. TeamCraft does not show that page yet. Lohnverrechnung is a later `lohncraft`, which will read a complete card and a locked month.
- Shared types live in `craft-biz::company`. The guide lives in `craft-biz::advice`. Spec: `docs/PRD.md`.
- Window chrome: the standard Craft bookend bar (File, Edit, View, Window, Help), Ctrl+K command palette, Help dialogs, Ctrl+wheel zoom and a Dark/Light switch. Feature matrix and the next tier: `docs/PRD.md`, Part 2, "Status and tiers".

## What it deliberately does not do

- No filing with FinanzOnline, ELDA, or the Firmenbuch from this crate. No write into the other apps' databases (per-craft import is via the bus; SMBCraft import verified, per-craft import not verified here). No Lohnverrechnung.
- Demo writes need `--accept-demo`.

## Quickstart

```powershell
.\start.ps1            # build and open the wizard (or double-click start.bat)
.\start.ps1 -Smoke     # headless: wizard --smoke and prepare
.\start.ps1 -Cli prepare
cargo run --manifest-path D:\Dev\repos\setupcraft\Cargo.toml -- wizard
```

CLI: `prepare`, `template`, `acknowledge`, `apply`, `demo-write --accept-demo`, `dry-run`, `fingerprint`, `publish`.

```powershell
cargo run -- -- prepare --json
cargo run -- -- template --out company.json
cargo run -- -- acknowledge --dossier company.json
cargo run -- -- apply --dossier company.json --out out/
cargo run -- -- demo-write --out out/ --accept-demo
cargo run -- -- dry-run --dossier out/dossier.json
cargo run -- -- fingerprint --dossier out/dossier.json
cargo run -- -- wizard --smoke
```

## Status

**Version:** 0.2.0 (2026-12-12)
**Status:** Wizard of Crafts writes the founder and the current staff. `demo-write` and the wizard demo both keep Alex Berger and Sam Hofer. No craft database is updated yet. No Lohnverrechnung.

| Area | State |
|---|---|
| Gruendung guide (`prepare`), `template`, `acknowledge` | Implemented |
| Dossier validation, fingerprint, package writer (`apply`, `demo-write`, `dry-run`, `fingerprint`) | Implemented |
| Bus publish (`publish`, `--bus DIR`, `--no-bus`, wizard finish) | Implemented (8 events, SMBCraft imports `company.onboarded`) |
| Wizard of Crafts: Welcome, Beratung, Firma, Leitung, Team, Pruefen | Implemented (German copy only) |
| Dark/Light theme | Implemented |
| AT Einzelunternehmen / UK / US handoff card | Partial (text card pointing at SMBCraft) |
| Craft chrome (bookend File/Edit/View/Window/Help, Ctrl+K, zoom, DE/EN toggle) | Partial (page copy stays German when EN is picked) |
| `start.ps1`, `start.bat`, `scripts/craft.config.psd1`, `release.ps1`, NSIS script | Partial (vendored; installer built, not yet released) |
| Craft floor (`scripts/craft-floor.ps1`) | Planned (25 gaps, single-crate layout; `Floor = $false` until Tier 2) |
| Country gate (Page 0), DE track, `JurisdictionProfile` | Planned (`docs/JURISDICTION_PLAN.md`) |
| Advisor personas, LLM chat dock, speech | Planned (vision in `docs/PRD.md`) |
| Shareholder holdings, related persons and first Verrechnungskonto Stichtag (Austrian § 8 Abs. 2a KStG, from fiscal years ending in 2027) | Planned 2026-12-14 (`docs/PRD.md`, Not built; suite design in mcp-central-docs `specs/2026-12-14-gesellschafter-verrechnungskonto-design.md`) |
| Tests | 6 unit tests (`cargo test`) |

## Roadmap

> **Roadmap (2026-12-08):** Currently Austria-specific (GmbH / FlexKapG, UID, Firmenbuch, PLZ). Next milestone widens jurisdiction profiles across EMEA (DE GmbH/UG, CH GmbH/AG, UK Ltd, NL B.V., FR SAS/SARL, etc.) and US (Delaware C-Corp, LLC, EIN, state registrations).

Tier 2 (next): craft floor green - workspace split (L1/L2/L3), full Craft Menu Bar Standard, window floor, chat dock, `HELP.md` + app-mark SVG. Tier 3: Country Gate Page 0 + advisor personas. Tier 4: DE track, speech STT/TTS, installer released. Full spec: `docs/PRD.md` Part 2.

## Docs

- `docs/PRD.md` - full product spec (Part 1: founder story, Part 2: status and tiers)
- `docs/JURISDICTION_PLAN.md` - Country Gate, `JurisdictionProfile`, DE/EMEA/US tracks
- `HANDOVER.md` - current state, deliberate omissions, next steps
- `llms.txt` - LLM agent index
- `CHANGELOG.md` - release history
