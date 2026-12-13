---
updated: 2026-11-17T15:27:00+01:00
agent: cursor
status: package-writer
tags: [setupcraft, craft-biz, sandrasteve, dossier]
---

# Handover - SetupCraft

## What is real

- `d:\Dev\repos\craft-biz\crates\craft-biz\src\company.rs` validates a Wien GmbH dossier, fingerprints it, and renders the onboarding package. Nine unit tests.
- The window is the Wizard of Crafts (`wizard`). `prepare` still prints the same guide.
- `d:\Dev\repos\craft-biz\crates\craft-biz\src\advice.rs` is the Gruendung guide. `prepare` prints it. A live company is written only after `acknowledge`. `template` is a Graz skeleton with a placeholder UID.
- Capital is a statutory floor, not a fixed sum. GmbH (10,000 / 5,000 since 2024) and FlexKapG; no new gruendungsprivilegierte GmbH since 2024. Any Austrian seat. Wien keeps PLZ 1010-1230.
- The wizard writes the founder card and a Team page for every current employee (photo, personal data, hire date, position, current work), source `onboarding`.
- The sandrasteve draft in the wizard and `demo-write --accept-demo` both keep Alex Berger and Sam Hofer. An empty extra card is refused.
- Clippy `-D warnings` is clean on setupcraft after the team page.

## What was deliberately not done

- No installer, no NSIS.
- No craft database is updated. BuchCraft, TeamCraft, and BillCraft do not import the package yet. TeamCraft has no Mitarbeiterkarte page.
- HireCraft's `candidate.hired` payload is unchanged. It still omits position, start date, and work text, and TeamCraft still drops the wage. HireCraft has candidate panes, not employee cards.
- No Lohnverrechnung, no ELDA, no FinanzOnline, no Firmenbuch lookup. Payroll waits on a later `lohncraft`.
- The repo is not committed and not pushed.
- `mcp-central-docs\projects\craft-fleet-expansion\BACKOFFICE_CRAFT_SUITE.md` was not edited. Its 12 November note that TeamCraft and AssetCraft ignore `candidate.hired` is stale: both drain that event. This package does not go through that bus.

## Next step

1. A TeamCraft detail page that reads `teamcraft\employees.json` (photo, personal data, hire date, position, current work).
2. `company.apply` in BuchCraft for the opening lines (Storno if a second apply would post them again) and in BillCraft for the seller block.
3. A richer `candidate.hired` for people hired after go-live. `lohncraft` stays after the cards are on screen.

## 2026-12-08 - Public repo, SMB bus publish, Kaffeehaus PRD & EMEA/US plan

- **Published:** Public GitHub remote `https://github.com/sandraschi/setupcraft` (`master`).
- **Shipped today:**
  - `f901ded` - `publish_to_bus()` in `src/lib.rs` + `src/wizard.rs` emits 8 atomic events onto `craft_biz::bus::Bus` (`smbcraft/company.onboarded` plus targeted seed events for `buchcraft`, `teamcraft`, `billcraft`, `contractcraft`, `taskcraft`, `assetcraft`, `wikicraft`) on `apply`, `demo-write`, `publish`, and wizard finish (`--bus DIR` / `--no-bus`). `cargo test` + `cargo clippy --all-targets -- -D warnings` green.
  - `7395fa0` - `docs/JURISDICTION_PLAN.md`: 3-phase plan for Country Gate (Page 0 + Lithuanian 2029 smiley Easter egg), `JurisdictionProfile` refactor (`craft-biz`), Germany (`DE`) research & track, and US/EMEA tracks.
  - `f899e57` & `2f51fd0` - `docs/PRD.md` upgraded to Two-Part PRD Standard: warm Kaffeehaus founder story (Part 1), speech-enabled advisor personas (**Aloysius Pfennigfuchser**, **Dr. Rechtsverdreh**, **Mia Bürofinder**), standard Craft chrome + enhanced LLM setup + live `Draft` binding.
  - `ee17217` - `llms.txt` LLM agent index at repo root.
- **Next steps for Claude Max / Grok Build:**
  1. Execute Phase 1 of `docs/JURISDICTION_PLAN.md` (Page 0 Country Gate + `LT` 2029 Easter egg + `JurisdictionProfile` trait extraction in `craft-biz`).
  2. Research & implement Phase 2 (`DE` GmbH/UG track, SKR03, § 5 DDG + § 35a GmbHG Impressum).
  3. Add standard Craft chrome (`Ctrl+K`, menu bar, Help dialogs), enhanced LLM chat dock with the 3 advisor personas, and speech STT/TTS (matching `organcraft`/`speechcraft`).

## Prove

```powershell
cargo test -p craft-biz --lib company --manifest-path D:\Dev\repos\craft-biz\Cargo.toml
cargo test --manifest-path D:\Dev\repos\setupcraft\Cargo.toml
cargo run --manifest-path D:\Dev\repos\setupcraft\Cargo.toml -- wizard --smoke
```
