# SetupCraft

**Version:** 0.1.0 (2026-11-16)
**Status:** Wizard of Crafts writes the founder and the current staff. `demo-write` and the wizard demo both keep Alex Berger and Sam Hofer. No craft database is updated yet. No Lohnverrechnung.

Any small Austrian GmbH or FlexKapG. sandrasteve GmbH is only the labelled demo.

```powershell
.\start.ps1            # build and open the wizard (or double-click start.bat)
.\start.ps1 -Smoke     # headless: wizard --smoke and prepare
.\start.ps1 -Cli prepare
cargo run --manifest-path D:\Dev\repos\setupcraft\Cargo.toml -- wizard
```

The window has the standard Craft bookend bar (File, Edit, View, Window, Help), Ctrl+K command palette, Help dialogs, Ctrl+wheel zoom and a Dark/Light switch. Feature matrix and the next tier: `docs/PRD.md`, Part 2, "Status and tiers".

The window walks the Gruendung guide, then the company, then the founder card, then each current employee: photo, personal data, hire date, position, and current work. It then writes the package. `wizard --smoke` checks the sandrasteve draft (two complete cards) without opening a window.

`demo-write --accept-demo` writes the same two people from the labelled demo, plus the advisors and the photo names. Staff entered in the wizard have source `onboarding`.

HireCraft keeps the candidate pane for people hired after go-live. The Mitarbeiterkarte file is `teamcraft\employees.json`. TeamCraft does not show that page yet. Lohnverrechnung is a later `lohncraft`, which will read a complete card and a locked month.

CLI: `prepare`, `template`, `acknowledge`, `apply`, `demo-write --accept-demo`, `dry-run`, `fingerprint`.

Shared types live in `craft-biz::company`. The guide lives in `craft-biz::advice`. Spec: `docs/PRD.md`.

> **Roadmap (2026-12-08):** Currently Austria-specific (GmbH / FlexKapG, UID, Firmenbuch, PLZ). Next milestone widens jurisdiction profiles across EMEA (DE GmbH/UG, CH GmbH/AG, UK Ltd, NL B.V., FR SAS/SARL, etc.) and US (Delaware C-Corp, LLC, EIN, state registrations).
