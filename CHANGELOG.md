# Changelog

## 0.3.1 - 2026-12-31

- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app. The window is now its own program, `setupcraft-app.exe`; `setupcraft.exe` stays for the command line and MCP.
- Fixed: Copy and paste work with other programs, and web links open in the browser. Before, neither did.
- Shared window library updated to craft-biz v0.3.13: clickable groups in the side bar, warning and error text that is readable on every skin, and AI keys kept in the system credential store instead of a plain text file.

## 0.3.0 - 2026-12-22

- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

- Founding desk folded in from SMBCraft (2026-12-16): four views after the wizard steps (Legal form & checklist, Craft apps by stage, Cap table & vesting, Funding with 14x employer cost, convertible note dilution and grants). It keeps its own state in `%LOCALAPPDATA%\setupcraft\desk.json`, exports the cap table as CSV and the startup pack as HTML, and has 14 new MCP tools (readers marked `readOnlyHint`). `setup_desk_publish` / Hand over to SMBCraft sends `company.founding` to SMBCraft. Knowledge tables come from `craft_biz::founding` (craft-biz v0.3.7), shared with SMBCraft. SMBCraft's own copy of the desk goes away in its next commit.
- Window on the craft-biz-ui suite shell (2026-12-16): the six wizard steps are the views of the standard craft window, replacing the old bookend bar. New with it: the full menu bar (File, Edit, View, Founding, Window, Help), skins under View > Interface Theme, the tabbed Help Center filled from HELP.md, Project Files & Docs, the command palette and the signals dock. The guide gate is kept: Company, Management, Team and Review open after all eight sections are read; navigating there earlier opens the guide with a notice. Window options as in every craft: `--lang`, `--dark`/`--light`, `--skin`, `--view`, `--zoom`, `--size`, `--screenshot`, `--smoke`.
- MCP server: `setupcraft mcp` (stdio, craft-biz MCP loop) with nine tools that run the CLI code path: `setup_status`, `setup_prepare`, `setup_template`, `setup_acknowledge`, `setup_dry_run`, `setup_fingerprint`, `setup_apply`, `setup_publish`, `setup_demo_write`. Readers carry `readOnlyHint`.

- Docs (2026-12-14): planned shareholder data for the Verrechnungskonto watch (Austrian § 8 Abs. 2a KStG): PRD "Not built" entry, README status row, `shareholder_account_rule()` in the `JurisdictionProfile` plan. Design only; no code changed.

## 0.2.0 - 2026-12-12

- Bus publish: `publish_to_bus()` emits 8 atomic events (`smbcraft/company.onboarded` plus targeted seeds for buchcraft, teamcraft, billcraft, contractcraft, taskcraft, assetcraft, wikicraft) on `apply`, `demo-write`, `publish`, and wizard finish. SMBCraft imports `company.onboarded` into SQLite.
- Craft chrome: standard Craft bookend bar (File, Edit, View, Window, Help), Ctrl+K palette, Help dialogs, Ctrl+wheel zoom, Dark/Light switch, DE/EN chrome toggle. Page copy stays German when EN is picked.
- Docs: Two-Part PRD (Kaffeehaus founder story + status/tier spec), multi-jurisdiction plan (Country Gate incl. LT 2029 note, `JurisdictionProfile`, DE/EMEA/US tracks), `llms.txt` agent index.
- README rewritten: what the app is for, who should use it, what it deliberately does not do, status table, roadmap.
- No installer released yet; no write into the other apps' databases from this crate; no Lohnverrechnung.

## Unreleased - 2026-11-17

- Wizard page Team records the founding batch. Each card has photo, personal data, hire date, position, and current work, source `onboarding`. The sandrasteve draft keeps Sam Hofer. An empty extra card is refused. Later hires stay in HireCraft.

## 0.1.0 - 2026-11-16

- Wizard of Crafts (`wizard`, or no command): the guide, one section at a time, then the company, the founder, and the package. `--smoke` checks the demo draft without a window.
- `template` starts a Graz skeleton the founder replaces. Capital may be above the statutory floor. Seats outside Wien are accepted.
- CLI: `demo-write`, `apply`, `dry-run`, `fingerprint`. JSON on stdout for the machine commands. `prepare` prints the guide.
- sandrasteve GmbH remains the labelled demo. A demo is not written unless `--accept-demo` is passed. The second write is a no-op.
- Package for BuchCraft, TeamCraft, BillCraft, ContractCraft, TaskCraft, AssetCraft, WikiCraft, DeskCraft, GainCraft, FormCraft, SpendCraft, HelmCraft, plus impressum, Beraterpaket, and `advice\prepare.md`.
- No installer, no write into the other apps' databases, no Lohnverrechnung. A later `lohncraft` will read the card. HireCraft still owns candidates hired after go-live.
