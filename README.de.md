# SetupCraft

*Sprache: Deutsch | [English](README.md)*

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust stable](https://img.shields.io/badge/rust-stable-orange?logo=rust)
![egui 0.37](https://img.shields.io/badge/egui-0.37-green)
![Windows x64](https://img.shields.io/badge/platform-Windows%20x64-lightgrey?logo=windows)
![Version 0.2.0](https://img.shields.io/badge/version-0.2.0-blue)

**Worum geht es?** SetupCraft ist Gruendungswizard und Gruendungstisch (Founding desk) fuer eine kleine oesterreichische **GmbH oder FlexKapG** auf einem PC - gemacht fuer die Kaffeehausphase. Erst in Ruhe die Gruendungsberatung lesen, dann Firma, Geschaeftsfuehrung und aktuelles Team eintragen: SetupCraft prueft das Dossier, schreibt das Onboarding-Paket (je eine Startdatei pro Backoffice-Craft plus Beraterpaket) und veroeffentlicht `company.onboarded`-Bus-Events, die SMBCraft in SQLite importiert. Der Gruendungstisch deckt danach Oesterreich, UK und USA ab: Rechtsformvergleich, Cap Table mit Vesting, Finanzierung und Foerderungen, echte Arbeitgeberkosten. Jede kleine oesterreichische GmbH oder FlexKapG passt; **sandrasteve GmbH ist nur die beschriftete Demo** - keine eingetragene Gesellschaft, versprochen.

> Wer einen generischen Firmengenerator erwartet: Das Wizard-Dossier ist heute Oesterreich pur (GmbH / FlexKapG, UID, Firmenbuch, PLZ). Deutschland-, EMEA- und US-Spuren sind hinter einem Country Gate geplant - siehe `docs/JURISDICTION_PLAN.md`. Der Gruendungstisch vergleicht AT / UK / US-Rechtsformen und Foerderungen schon jetzt.

## Fuer wen

- Gruenderinnen und Gruender einer oesterreichischen GmbH / FlexKapG, die mit einer sauberen Mappe zu Notar und Steuerberatung gehen und am ersten Tag einen fertigen SMBCraft-Arbeitsplatz haben wollen.
- Die Kaffeehausrunde, die auf der Serviette Rechtsformen, Kapital, Foerderungen, Runway und Verwaesserung durchrechnet, bevor sie sich festlegt (Founding desk, AT / UK / US).
- Nichts fuer: AT Einzelunternehmen, UK- oder US-Dossiers (der Wizard schreibt nur AT-GmbH/FlexKapG-Dossiers; der Tisch liefert fuer diese Formen nur Orientierung). Kein Lohnverrechner (eine spaetere `lohncraft` liest die komplette Karte). Kein Einreichungsamt.

## So laeuft die Gruendung: erst Kaffeehaus, dann Firma

Der Clou ist die **Beratung am Anfang**. Das Fenster laeuft auf der Standard-craft-biz-ui-Suite-Shell; die sechs Wizard-Schritte stehen links im Rail: Willkommen, Beratung, Firma, Leitung, Team, Pruefen. Wer die acht Beratungsabschnitte nicht gelesen hat, kommt nicht weiter - Firma, Leitung, Team und Pruefen oeffnen erst danach; ein Klick zu frueh fuehrt zurueck in den Leitfaden mit einem Hinweis. Der Notar dankt, die Steuerberatung auch.

1. **Willkommen:** Leere Firma (Sitz Graz, du ersetzt jeden Wert) oder Beispiel sandrasteve ansehen. Dazu der ehrliche Hinweis fuer Einzelunternehmen (AT) und UK/US-Gruendungen.
2. **Beratung:** Acht Abschnitte lesen - GmbH und FlexKapG brauchen beide seit 2024 EUR 10.000 gezeichnet / 5.000 einbezahlt; eine neue gruendungsprivilegierte GmbH gibt es nicht mehr. Dazu Notar, Firmenbuch, Bankbestaetigung, die GSVG/ASVG-Frage bei Geschaeftsfuehrer-Gesellschaftern, Mitarbeiter vs. Berater, und was dieses Programm alles *nicht* einreicht.
3. **Firma:** Rechtsform anklicken (setzt die gesetzlichen Mindestbetraege, hoeher ist erlaubt), Name, Sitz, Gericht, FN, UID, OeNACE, Finanzamt, WKO, Kontakt, Gruendungsdatum, Kapital, Bank, IBAN.
4. **Leitung:** Die Geschaeftsfuehrung - Gesellschafter mit ASVG-Lohn. Name, SVNR, Adresse, Foto-Dateiname (nur der Name, keine Gesichtserkennung), Funktion und aktuelle Arbeit.
5. **Team:** Die erste Mannschaft, Quelle `onboarding`. Jede Karte braucht Foto, SVNR, Adresse, Eintritt, Funktion und aktuelle Arbeit. Eine leere Extra-Karte wird vor dem Schreiben abgewiesen. Wer nach dem Go-live kommt, gehoert nach HireCraft.
6. **Pruefen:** Fingerabdruck kontrollieren, Ausgabeordner waehlen, Paket schreiben. `wizard --smoke` prueft den sandrasteve-Entwurf (zwei komplette Karten) ganz ohne Fenster.

**Der Gruendungstisch (Founding desk, Ansichten 7-10)** arbeitet neben dem Wizard und ist genau fuer die Kaffeehausplanung da:

- **Rechtsform:** Firmenname, Land (AT/UK/US), Waehrung, Gruendermodus (allein oder mit Freunden), Vergleich der Rechtsformen (Kapital, Haftung, Steuer, Buchhaltung, Stolperfallen) und die Einreichungs-Checkliste zum Abhaken.
- **Craft-Apps:** welche Craft-App du in welcher Phase brauchst.
- **Cap Table:** Gruender-Grants mit Vesting und Cliff, wie viel heute vested ist, einbezahltes Kapital, US-83(b)-Haken; CSV-Export.
- **Finanzierung:** Runway mit echten Arbeitgeberkosten (AT: 14 Gehaelter plus Lohnnebenkosten), wie ein Wandeldarlehen oder SAFE umwandelt, welche Foerderungen in die Warteschlange gehoeren; Export des Startup Packs als HTML nach `Documents\SetupCraft`.

**An SMBCraft uebergeben** (Rechtsform-Ansicht oder Founding > Hand over) schickt ein `company.founding`-Event: SMBCraft setzt Jurisdiktion und Waehrung, uebernimmt die Checkliste, importiert den Cap Table und macht aus vorgemerkten Foerderungen Aufgaben. Der Tisch liegt in `%LOCALAPPDATA%\setupcraft\desk.json`. Alles Orientierung, keine Rechts- oder Steuerberatung.

- **Wizard of Crafts** (`wizard`, oder ohne Befehl): Beratung scheibchenweise, dann Firma, Gruender, Paket. `--smoke` prueft den Demo-Entwurf ohne Fenster.
- **Paketschreiber:** `dossier.json` + `fingerprint.txt` + Startdateien fuer BuchCraft, TeamCraft, BillCraft, ContractCraft, TaskCraft, AssetCraft, WikiCraft, DeskCraft, GainCraft, FormCraft, SpendCraft, HelmCraft, dazu Impressum, Beraterpaket und `advice/prepare.md`.
- **Bus-Publish:** `publish` plus automatisches Senden bei `apply`, `demo-write` und Wizard-Abschluss - 8 atomare Events (`smbcraft/company.onboarded` plus gezielte Seeds fuer buchcraft, teamcraft, billcraft, contractcraft, taskcraft, assetcraft, wikicraft). SMBCraft importiert `company.onboarded` in seine SQLite-Datenbank.
- **Chat-Dock** (Window > Chat, Ctrl+J): weiss, an welchem Schritt du stehst, kann den Leitfaden und die Dossier-Tools lesen; Paket schreiben oder Bus-Events senden wartet auf dein Allow. Das Modell wird in Window > LLM & Chat Settings gewaehlt (standardmaessig lokal). Es erklaert, es ersetzt nicht Notar oder Steuerberatung.
- **MCP-Server:** `setupcraft mcp` bedient dieselben Befehle ueber stdio (MCP 2026-07-28) - 9 Tools (`setup_status`, `setup_prepare`, `setup_template`, `setup_acknowledge`, `setup_dry_run`, `setup_fingerprint`, `setup_apply`, `setup_publish`, `setup_demo_write`) plus 14 Tisch-Tools (`setup_desk_*`, `setup_grant_*`, `setup_sim_set`, `setup_legal_forms`, `setup_employer_cost`, `setup_dilution`, `setup_grants`). Lesende Tools tragen `readOnlyHint`.
- `demo-write --accept-demo` schreibt dieselben zwei Personen aus der beschrifteten Demo (Alex Berger und Sam Hofer), plus Berater und Foto-Namen. Ohne `--accept-demo` wird keine Demo geschrieben; der zweite Schreibvorgang ist ein No-op. Im Wizard erfasste Mitarbeiter haben Quelle `onboarding`.
- HireCraft behaelt die Kandidatenansicht fuer Personen, die nach dem Go-live eingestellt werden. Die Mitarbeiterkarte liegt in `teamcraft/employees.json`. TeamCraft zeigt diese Seite noch nicht. Die Lohnverrechnung ist eine spaetere `lohncraft`, die eine komplette Karte und einen gesperrten Monat liest.
- Gemeinsame Typen leben in `craft-biz::company`. Der Leitfaden lebt in `craft-biz::advice`. Die Wissens-Tabellen des Tischs kommen aus `craft_biz::founding` (craft-biz v0.3.7), geteilt mit SMBCraft. Spezifikation: `docs/PRD.md`.
- Fensterdeko: volle Craft-Suite-Shell - Menueleiste (File, Edit, View, Founding, Window, Help), Ctrl+K-Palette, Help Center aus `HELP.md`, Project Files & Docs, Skins unter View > Interface Theme (Standard Dark, Standard Light und elf Skins), Signals-Dock, Ctrl+Mausrad-Zoom, View > Language (EN/DE; Seitentexte bleiben vorerst deutsch), Fensteroptionen `--lang`, `--dark`/`--light`, `--skin`, `--view`, `--zoom`, `--size`, `--screenshot`, `--smoke`. Feature-Matrix und naechste Stufe: `docs/PRD.md`, Teil 2.

## Was es absichtlich nicht tut

- Keine Einreichung bei FinanzOnline, ELDA oder Firmenbuch aus diesem Crate. Kein Schreiben in die Datenbanken der anderen Apps (Import laeuft ueber den Bus; SMBCraft-Import verifiziert, Import je Craft hier nicht verifiziert). Keine Lohnverrechnung.
- Der Gruendungstisch ist Orientierung - keine Rechts- oder Steuerberatung.
- Demo-Schreibvorgaenge brauchen `--accept-demo`.

## Schnellstart

```powershell
.\start.ps1            # Wizard bauen und oeffnen (oder start.bat doppelklicken)
.\start.ps1 -Smoke     # headless: wizard --smoke und prepare
.\start.ps1 -Cli prepare
.\start.ps1 -Mcp       # MCP-stdio-Server
cargo run --manifest-path D:\Dev\repos\setupcraft\Cargo.toml -- wizard
```

CLI: `prepare`, `template`, `acknowledge`, `apply`, `demo-write --accept-demo`, `dry-run`, `fingerprint`, `publish`, `mcp`.

```powershell
cargo run -- -- prepare --json
cargo run -- -- template --out firma.json
cargo run -- -- acknowledge --dossier firma.json
cargo run -- -- apply --dossier firma.json --out out/
cargo run -- -- demo-write --out out/ --accept-demo
cargo run -- -- dry-run --dossier out/dossier.json
cargo run -- -- fingerprint --dossier out/dossier.json
cargo run -- -- wizard --smoke
cargo run -- -- mcp
```

## Status

**Version:** 0.2.0 released (2026-12-12); seitdem auf master unveroeffentlicht: Gruendungstisch, Suite-Shell, Chat-Dock, MCP-Server (2026-12-16)
**Status:** Der Wizard of Crafts schreibt Gruender und aktuelles Personal. `demo-write` und die Wizard-Demo behalten beide Alex Berger und Sam Hofer. Keine Craft-Datenbank wird direkt beschrieben; die anderen Crafts werden ueber den Bus informiert. Keine Lohnverrechnung.

| Bereich | Stand |
|---|---|
| Gruendungsleitfaden (`prepare`), `template`, `acknowledge` | Implementiert (GmbH und FlexKapG: EUR 10.000 / 5.000 seit 2024, kein privilegiertes Gruenden mehr) |
| Dossier-Pruefung, Fingerabdruck, Paketschreiber (`apply`, `demo-write`, `dry-run`, `fingerprint`) | Implementiert |
| Bus-Publish (`publish`, `--bus DIR`, `--no-bus`, Wizard-Abschluss) | Implementiert (8 Events, SMBCraft importiert `company.onboarded`) |
| Wizard of Crafts: Willkommen, Beratung, Firma, Leitung, Team, Pruefen | Implementiert (nur deutsche Texte, Beratungs-Gate bleibt) |
| Gruendungstisch: Rechtsform & Checkliste, Craft-Apps, Cap Table & Vesting, Finanzierung | Implementiert (AT / UK / US; `desk.json`; CSV + HTML-Export; `company.founding`-Uebergabe) |
| Suite-Shell: Menueleiste (File, Edit, View, Founding, Window, Help), Skins, Help Center aus `HELP.md`, Ctrl+K, Signals-Dock | Implementiert |
| Chat-Dock (Ctrl+J, Schritt-Kontext, Allow-Gate fuer Schreibvorgaenge, LLM-Einstellungen) | Implementiert (standardmaessig lokal) |
| MCP-Server (`setupcraft mcp`) | Implementiert (9 Kern-Tools + 14 Tisch-Tools) |
| Hell/Dunkel-Theme und Skins | Implementiert |
| AT Einzelunternehmen / UK / US-Wizard-Dossier | Teilweise (der Gruendungstisch deckt diese Formen zur Orientierung ab; der Wizard schreibt nur AT-GmbH/FlexKapG-Dossiers) |
| `start.ps1`, `start.bat`, `scripts/craft.config.psd1`, `release.ps1`, NSIS-Skript | Teilweise (vendored; v0.2.0-Assets auf GitHub; noch kein neues Release seit Tisch und MCP) |
| Craft floor (`scripts/craft-floor.ps1`) | Geplant (Single-Crate-Layout; `Floor = $false` bis Tier 2) |
| Country Gate (Seite 0), DE-Spur, `JurisdictionProfile` | Geplant (`docs/JURISDICTION_PLAN.md`) |
| Berater-Personas, Sprache | Geplant (Vision in `docs/PRD.md`) |
| CI | Implementiert (`.github/workflows/ci.yml`: Windows, Linux, macOS - fmt, clippy, test) |
| Tests | 20 Unit-/Fenster-Tests (`cargo test`) |

## Fahrplan

> **Fahrplan (2026-12-08):** Das Wizard-Dossier ist derzeit Oesterreich-spezifisch (GmbH / FlexKapG, UID, Firmenbuch, PLZ). Naechster Meilenstein weitet die Jurisdiktionsprofile ueber EMEA aus (DE GmbH/UG, CH GmbH/AG, UK Ltd, NL B.V., FR SAS/SARL usw.) und die USA (Delaware C-Corp, LLC, EIN, State-Registrierungen). Der Gruendungstisch vergleicht AT / UK / US-Formen schon jetzt.

Tier 2 offen: Craft floor gruen - Workspace-Split (L1/L2/L3), App-Marken-SVG, Release der neuen Tisch-/MCP-Arbeit (Suite-Shell, Chat-Dock, MCP-Server erledigt 2026-12-16). Tier 3: Country Gate Seite 0 + Berater-Personas. Tier 4: DE-Spur, Sprache STT/TTS, Installer released. Vollstaendige Spezifikation: `docs/PRD.md` Teil 2.

## Docs

- `HELP.md` - Bedienhilfe: Fenster, Gruendungstisch, CLI, MCP, Stolperfallen
- `docs/PRD.md` - vollstaendige Produktspezifikation (Teil 1: Gruenderstory, Teil 2: Status und Stufen)
- `docs/JURISDICTION_PLAN.md` - Country Gate, `JurisdictionProfile`, DE/EMEA/US-Spuren
- `HANDOVER.md` - aktueller Stand, bewusste Auslassungen, naechste Schritte
- `llms.txt` - LLM-Agenten-Index
- `CHANGELOG.md` - Release-Historie
