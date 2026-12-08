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
- Capital is a statutory floor, not a fixed sum. GmbH, gruendungsprivilegierte GmbH (ten years), and FlexKapG. Any Austrian seat. Wien keeps PLZ 1010-1230.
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

## 2026-12-08 - Public repo & EMEA/US jurisdiction widening

- **Published:** Created public GitHub remote `https://github.com/sandraschi/setupcraft` and pushed `master` with this WIP (`CHANGELOG.md`, `HANDOVER.md`, `README.md`, `docs/PRD.md`).
- **Direction (Sandra, 2026-12-08):** SetupCraft is currently very Austria-specific (AT GmbH / gruendungsprivilegierte GmbH / FlexKapG, AT UID, Wien PLZ, Gruendung guide). Next priority is to abstract the jurisdiction layer in `craft-biz::company` + `craft-biz::advice` so it supports:
  1. **EMEA legal situations** (e.g. DE GmbH/UG, CH GmbH/AG, UK Ltd, NL B.V., FR SAS/SARL, EU VAT/EORI/commercial register formats, local statutory capital floors & onboarding checklists).
  2. **US legal situations** (e.g. Delaware/state C-Corp & LLC, EIN, registered agent, state qualification, W-4/I-9 onboarding cards).

## Prove

```powershell
cargo test -p craft-biz --lib company --manifest-path D:\Dev\repos\craft-biz\Cargo.toml
cargo test --manifest-path D:\Dev\repos\setupcraft\Cargo.toml
cargo run --manifest-path D:\Dev\repos\setupcraft\Cargo.toml -- wizard --smoke
```
