# SetupCraft

*Sprache: [Deutsch](README.de.md) | [English](README.md)*

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust stable](https://img.shields.io/badge/rust-stable-orange?logo=rust)
![egui 0.37](https://img.shields.io/badge/egui-0.37-green)
![Windows x64](https://img.shields.io/badge/platform-Windows%20x64-lightgrey?logo=windows)
![Version 0.2.0](https://img.shields.io/badge/version-0.2.0-blue)

**Worum geht es?** SetupCraft ist der Gruendungswizard fuer eine kleine oesterreichische **GmbH oder FlexKapG** auf einem PC. Ideal fuer die Kaffeehausphase: Melange bestellen, in Ruhe die Gruendungsberatung lesen, dann erst Firma, Geschaeftsfuehrung und aktuelles Team eintragen. SetupCraft prueft das Dossier, schreibt das Onboarding-Paket (je eine Startdatei pro Backoffice-Craft plus Beraterpaket) und veroeffentlicht `company.onboarded`-Bus-Events, die SMBCraft in SQLite importiert. Jede kleine oesterreichische GmbH oder FlexKapG passt; **sandrasteve GmbH ist nur die beschriftete Demo** - keine eingetragene Gesellschaft, versprochen.

> Wer einen generischen Firmengenerator erwartet: Hier gibt es Oesterreich pur (GmbH / gruendungsprivilegierte GmbH / FlexKapG, UID, Firmenbuch, PLZ). Deutschland-, EMEA- und US-Spuren sind hinter einem Country Gate geplant - siehe `docs/JURISDICTION_PLAN.md`.

## Fuer wen

- Gruenderinnen und Gruender einer oesterreichischen GmbH / FlexKapG, die mit einer sauberen Mappe zu Notar und Steuerberatung gehen und am ersten Tag einen fertigen SMBCraft-Arbeitsplatz haben wollen.
- Nichts fuer: AT Einzelunternehmen, UK- oder US-Gruendungen - die wohnen in SMBCraft unter Executive > SetupCraft. Kein Lohnverrechner (eine spaetere `lohncraft` liest die komplette Karte). Kein Einreichungsamt.

## So laeuft die Gruendung: erst Kaffeehaus, dann Firma

Der Clou ist die **Beratung am Anfang**. Das Fenster fuehrt durch den Gruendungsleitfaden - acht kurze Abschnitte, einer nach dem anderen - und erst danach duerfen Firma, Leitung, Team und Pruefung betreten werden. Wer die Beratung ungelesen ueberspringen will, wird freundlich, aber bestimmt zurueck auf den Stuhl gebeten. Der Notar dankt, die Steuerberatung auch.

1. **Willkommen:** Leere Firma (Sitz Graz, du ersetzt jeden Wert) oder Beispiel sandrasteve ansehen. Dazu der ehrliche Hinweis fuer Einzelunternehmen (AT) und UK/US-Gruendungen.
2. **Beratung:** Acht Abschnitte lesen - Kapitalfloors (GmbH ab 35.000 Euro, privilegiert und FlexKapG ab 10.000), Notar, Firmenbuch, Bankbestaetigung, GSVG/ASVG-Frage bei Geschaeftsfuehrer-Gesellschaftern, Mitarbeiter vs. Berater, und was dieses Programm alles *nicht* einreicht. Erst wenn alle acht gelesen sind, geht es weiter.
3. **Firma:** Rechtsform anklicken (setzt die gesetzlichen Mindestbetraege, hoeher ist erlaubt), Name, Sitz, Gericht, FN, UID, OeNACE, Finanzamt, WKO, Kontakt, Gruendungsdatum, Kapital, Bank, IBAN.
4. **Leitung:** Die Geschaeftsfuehrung - Gesellschafter mit ASVG-Lohn. Name, SVNR, Adresse, Foto-Dateiname (nur der Name, keine Gesichtserkennung), Funktion und aktuelle Arbeit.
5. **Team:** Die erste Mannschaft, Quelle `onboarding`. Jede Karte braucht Foto, SVNR, Adresse, Eintritt, Funktion und aktuelle Arbeit. Eine leere Extra-Karte wird vor dem Schreiben abgewiesen. Wer nach dem Go-live kommt, gehoert nach HireCraft.
6. **Pruefen:** Fingerabdruck kontrollieren, Ausgabeordner waehlen, Paket schreiben. `wizard --smoke` prueft den sandrasteve-Entwurf (zwei komplette Karten) ganz ohne Fenster.

- **Wizard of Crafts** (`wizard`, oder ohne Befehl): Beratung scheibchenweise, dann Firma, Gruender, Paket. `--smoke` prueft den Demo-Entwurf ohne Fenster.
- **Paketschreiber:** `dossier.json` + `fingerprint.txt` + Startdateien fuer BuchCraft, TeamCraft, BillCraft, ContractCraft, TaskCraft, AssetCraft, WikiCraft, DeskCraft, GainCraft, FormCraft, SpendCraft, HelmCraft, dazu Impressum, Beraterpaket und `advice/prepare.md`.
- **Bus-Publish:** `publish` plus automatisches Senden bei `apply`, `demo-write` und Wizard-Abschluss - 8 atomare Events (`smbcraft/company.onboarded` plus gezielte Seeds fuer buchcraft, teamcraft, billcraft, contractcraft, taskcraft, assetcraft, wikicraft). SMBCraft importiert `company.onboarded` in seine SQLite-Datenbank.
- `demo-write --accept-demo` schreibt dieselben zwei Personen aus der beschrifteten Demo (Alex Berger und Sam Hofer), plus Berater und Foto-Namen. Ohne `--accept-demo` wird keine Demo geschrieben; der zweite Schreibvorgang ist ein No-op. Im Wizard erfasste Mitarbeiter haben Quelle `onboarding`.
- HireCraft behaelt die Kandidatenansicht fuer Personen, die nach dem Go-live eingestellt werden. Die Mitarbeiterkarte liegt in `teamcraft/employees.json`. TeamCraft zeigt diese Seite noch nicht. Die Lohnverrechnung ist eine spaetere `lohncraft`, die eine komplette Karte und einen gesperrten Monat liest.
- Gemeinsame Typen leben in `craft-biz::company`. Der Leitfaden lebt in `craft-biz::advice`. Spezifikation: `docs/PRD.md`.
- Fensterdeko: die Standard-Craft-Buchstuetze (File, Edit, View, Window, Help), Ctrl+K-Palette, Hilfe-Dialoge, Ctrl+Mausrad-Zoom und Hell/Dunkel-Schalter. Feature-Matrix und naechste Stufe: `docs/PRD.md`, Teil 2, "Status and tiers".

## Was es absichtlich nicht tut

- Keine Einreichung bei FinanzOnline, ELDA oder Firmenbuch aus diesem Crate. Kein Schreiben in die Datenbanken der anderen Apps (Import laeuft ueber den Bus; SMBCraft-Import verifiziert, Import je Craft hier nicht verifiziert). Keine Lohnverrechnung.
- Demo-Schreibvorgaenge brauchen `--accept-demo`.

## Schnellstart

```powershell
.\start.ps1            # Wizard bauen und oeffnen (oder start.bat doppelklicken)
.\start.ps1 -Smoke     # headless: wizard --smoke und prepare
.\start.ps1 -Cli prepare
cargo run --manifest-path D:\Dev\repos\setupcraft\Cargo.toml -- wizard
```

CLI: `prepare`, `template`, `acknowledge`, `apply`, `demo-write --accept-demo`, `dry-run`, `fingerprint`, `publish`.

```powershell
cargo run -- -- prepare --json
cargo run -- -- template --out firma.json
cargo run -- -- acknowledge --dossier firma.json
cargo run -- -- apply --dossier firma.json --out out/
cargo run -- -- demo-write --out out/ --accept-demo
cargo run -- -- dry-run --dossier out/dossier.json
cargo run -- -- fingerprint --dossier out/dossier.json
cargo run -- -- wizard --smoke
```

## Status

**Version:** 0.2.0 (2026-12-12)
**Status:** Der Wizard of Crafts schreibt Gruender und aktuelles Personal. `demo-write` und die Wizard-Demo behalten beide Alex Berger und Sam Hofer. Noch keine Craft-Datenbank wird beschrieben. Keine Lohnverrechnung.

| Bereich | Stand |
|---|---|
| Gruendungsleitfaden (`prepare`), `template`, `acknowledge` | Implementiert |
| Dossier-Pruefung, Fingerabdruck, Paketschreiber (`apply`, `demo-write`, `dry-run`, `fingerprint`) | Implementiert |
| Bus-Publish (`publish`, `--bus DIR`, `--no-bus`, Wizard-Abschluss) | Implementiert (8 Events, SMBCraft importiert `company.onboarded`) |
| Wizard of Crafts: Willkommen, Beratung, Firma, Leitung, Team, Pruefen | Implementiert (nur deutsche Texte) |
| Hell/Dunkel-Theme | Implementiert |
| AT Einzelunternehmen / UK / US-Hinweiskarte | Teilweise (Textkarte mit Verweis auf SMBCraft) |
| Craft-Deko (Buchstuetze File/Edit/View/Window/Help, Ctrl+K, Zoom, DE/EN-Schalter) | Teilweise (Seitentexte bleiben deutsch, wenn EN gewaehlt ist) |
| `start.ps1`, `start.bat`, `scripts/craft.config.psd1`, `release.ps1`, NSIS-Skript | Teilweise (vendored; Installer gebaut, noch nicht released) |
| Craft floor (`scripts/craft-floor.ps1`) | Geplant (25 Luecken, Single-Crate-Layout; `Floor = $false` bis Tier 2) |
| Country Gate (Seite 0), DE-Spur, `JurisdictionProfile` | Geplant (`docs/JURISDICTION_PLAN.md`) |
| Berater-Personas, LLM-Chat-Dock, Sprache | Geplant (Vision in `docs/PRD.md`) |
| Tests | 6 Unit-Tests (`cargo test`) |

## Fahrplan

> **Fahrplan (2026-12-08):** Derzeit Oesterreich-spezifisch (GmbH / FlexKapG, UID, Firmenbuch, PLZ). Naechster Meilenstein weitet die Jurisdiktionsprofile ueber EMEA aus (DE GmbH/UG, CH GmbH/AG, UK Ltd, NL B.V., FR SAS/SARL usw.) und die USA (Delaware C-Corp, LLC, EIN, State-Registrierungen).

Tier 2 (als naechstes): Craft floor gruen - Workspace-Split (L1/L2/L3), vollstaendige Craft Menu Bar, Fenster-Floor, Chat-Dock, `HELP.md` + App-Marken-SVG. Tier 3: Country Gate Seite 0 + Berater-Personas. Tier 4: DE-Spur, Sprache STT/TTS, Installer released. Vollstaendige Spezifikation: `docs/PRD.md` Teil 2.

## Docs

- `docs/PRD.md` - vollstaendige Produktspezifikation (Teil 1: Gruenderstory, Teil 2: Status und Stufen)
- `docs/JURISDICTION_PLAN.md` - Country Gate, `JurisdictionProfile`, DE/EMEA/US-Spuren
- `HANDOVER.md` - aktueller Stand, bewusste Auslassungen, naechste Schritte
- `llms.txt` - LLM-Agenten-Index
- `CHANGELOG.md` - Release-Historie
