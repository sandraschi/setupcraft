# Changelog (0.2.0 only)

## 0.2.0 - 2026-12-12

- Bus publish: `publish_to_bus()` emits 8 atomic events (`smbcraft/company.onboarded` plus targeted seeds for buchcraft, teamcraft, billcraft, contractcraft, taskcraft, assetcraft, wikicraft) on `apply`, `demo-write`, `publish`, and wizard finish. SMBCraft imports `company.onboarded` into SQLite.
- Craft chrome: standard Craft bookend bar (File, Edit, View, Window, Help), Ctrl+K palette, Help dialogs, Ctrl+wheel zoom, Dark/Light switch, DE/EN chrome toggle. Page copy stays German when EN is picked.
- Docs: Two-Part PRD (Kaffeehaus founder story + status/tier spec), multi-jurisdiction plan (Country Gate incl. LT 2029 note, DE/EMEA/US tracks), `llms.txt` agent index.
- README rewritten: what the app is for, who should use it, what it deliberately does not do, status table, roadmap.
- Still AT-only (GmbH / gruendungsprivilegierte GmbH / FlexKapG). No installer released yet; no write into the other apps' databases from this crate; no Lohnverrechnung.

Full history: `CHANGELOG.md`.
