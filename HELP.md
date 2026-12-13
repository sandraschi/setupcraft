# SetupCraft Help

SetupCraft is the founding wizard for one small Austrian GmbH or FlexKapG on one PC. It walks you
through the Gruendung guide, the company, the founder and the current team, checks the entries,
and writes a handover folder for your notary and Steuerberater plus a starting workspace for
SMBCraft. It files nothing with any authority.

## Get Started

### First steps

1. **Start the wizard** with `start.bat` (or `.\start.ps1`).
2. **Read the guide** (Beratung) one section at a time.
3. **Enter the company** (Firma), then the founder (Leitung), then each current employee (Team).
4. **Check everything** on the review page (Pruefen).
5. **Finish**: the package is written and the other crafts are told about the new company.

## Functions

- **Gruendung guide** for GmbH and FlexKapG (both EUR 10,000 / 5,000 since 2024).
- **Wizard of Crafts**: Welcome, Beratung, Firma, Leitung, Team, Pruefen.
- **Dossier check**: validation, fingerprint, and a dry run.
- **Package writer**: `dossier.json`, `fingerprint.txt` and seed files for the back-office
  crafts.
- **Bus publish**: eight events, among them `company.onboarded` for SMBCraft.
- **Demo** (Alex Berger and Sam Hofer), written only with `--accept-demo`.

## Usage (GUI, CLI & MCP)

### In the window

The wizard pages run in order; the bookend menu bar (File, Edit, View, Window, Help), Ctrl+K,
Ctrl+wheel zoom and a dark/light switch are always there. The page text is German only so far.

### CLI

```powershell
.\start.ps1 -Cli prepare
setupcraft template --out company.json
setupcraft acknowledge --dossier company.json
setupcraft apply --dossier company.json --out out/
```

Also `dry-run`, `fingerprint`, `publish` and `demo-write --accept-demo`.

### MCP

No MCP server yet (as of 2026-12-13); it is part of the next tier.

## Tips & Tricks

- Fill in `template` once and keep the `company.json` with your founding papers.
- Run `dry-run` before `apply` to see what would be written.
- Compare the `fingerprint` with the one in the handover folder to prove nothing changed.
- Use `--no-bus` when you only want the folder, not the events.
- Take the handover folder to the first appointment with the notary.

## Common Pitfalls & Safety

- **Not legal or tax advice**, and no filing: nothing goes to FinanzOnline, ELDA or the
  Firmenbuch. A notary and a Steuerberater are still needed.
- **Austria only today.** Einzelunternehmen, UK and US foundings belong in SMBCraft (Executive >
  SetupCraft).
- **Personal data** of founders and staff (birth date, SV number, address, IBAN) goes into the
  package; keep the folder private.
- **No craft database is updated directly**; the other apps import through the bus, and only the
  SMBCraft import is verified.
- **The demo is written only with `--accept-demo`.**

## Planned Extensions

From the README and `docs/PRD.md` (as of 2026-12-13):

- Tier 2: the craft floor green, a workspace split, the full menu bar standard, a chat dock and
  an MCP server.
- Tier 3: a Country Gate page and the advisor personas.
- Tier 4: the German track and speech input; later EMEA and US company forms.
- Payroll stays out; a later LohnCraft will read the employee card.

## Other Crafts

- **SMBCraft** imports `company.onboarded` and gets a ready workspace.
- **BuchCraft, TeamCraft, BillCraft, ContractCraft, TaskCraft, AssetCraft, WikiCraft, DeskCraft,
  GainCraft, FormCraft, SpendCraft and HelmCraft** get seed files in the package.
- **TeamCraft** holds the employee card (`teamcraft/employees.json`); **HireCraft** takes over
  for people hired after go-live.
