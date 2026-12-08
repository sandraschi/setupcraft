---
created: 2026-12-08T15:10:00+01:00
agent: claude (Claude Opus 5.5, claude.ai chat via Goliath winops/fileops)
status: tier1-closed-tier2-specified
tags: [setupcraft, craft-chrome, start-scripts, prd, craft-floor]
pinned_head: a888203
pinned_dirty: true
---

# Handover - SetupCraft chrome, start scripts, PRD Tier 2

## Done

- 17 timestamped `*.bak` files deleted (untracked, gitignored, 2026-11-16/17).
- `start.ps1`, `start.bat`, `scripts\craft-common.ps1`, `scripts\release.ps1`, `scripts\craft-floor.ps1`,
  `installer\craft-installer.nsi`, `xtask\`, `deny.toml`, `rust-toolchain.toml`, `NOTICE`, `ATTRIBUTION.md`,
  `CLAUDE.md` and the craft-agents block in `AGENTS.md` vendored by
  `mcp-central-docs\scripts\sync-craft-scaffold.ps1 -Repo setupcraft`. Existing AGENTS.md text kept below the block.
- `scripts\craft.config.psd1` fixed by hand: `AppArgs wizard`, `AppSmoke wizard --smoke`, `CliSmoke prepare`.
  `Floor = $false` because `craft-floor.ps1` reports 25 gaps (list in `docs/PRD.md` Tier 2).
- Wizard window now draws `craft_biz_ui::bookend` (File/Edit/View/Window/Help, Ctrl+K, Help dialogs, zoom, DE/EN chrome).
  File: blank company, sandrasteve demo. View: the six pages, gated like the rail. `wizard --smoke` also runs `bookend::smoke`.
- `docs/PRD.md` Part 2: status table and Tier 2 / Tier 3+ spec added on top; old v0.1.0 text kept.
- Em dashes replaced by hyphens in PRD, JURISDICTION_PLAN, HANDOVER.md, llms.txt.
- `.gitignore`: `*.exe`, `*.zip`, `*.mcpb`, `*.pdb`.

## Measured

- `cargo clippy --all-targets -- -D warnings`: clean.
- `cargo test`: 6 passed (same as before).
- `cargo fmt --check`: clean (fmt reformatted `src/lib.rs`, no logic change).
- `.\start.ps1 -Smoke`: smoke ok.
- Window not opened by hand: menu bar look and Help dialogs are unverified by eye.

## Next

Tier 2 in `docs/PRD.md`: workspace split, full menu set (Insert/Modify/Commands), chat dock, HELP.md,
assets manifest, then `Floor = $true`.
