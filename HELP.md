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

The wizard pages run in order in the craft suite window: the steps sit in the left rail, Back and
Next under each page. Company, Management, Team and Review open once all eight guide sections
are read. The menu bar (File, Edit, View, Founding, Window, Help), Ctrl+K, Ctrl+wheel zoom,
View > Interface Theme (Standard Dark, Standard Light and eleven skins) and View > Language are
always there. The page text is German only so far.

File > New blank company and File > Open sandrasteve demo start over; Founding > Status shows
how far you are.

Window > Chat (Ctrl+J) opens the chat dock. It knows which step you are on and can read the guide
and the dossier tools; writing the package or sending bus events waits for your Allow. It explains,
it does not replace the notary or the Steuerberater. The model is set in Window > LLM & Chat
Settings (local by default).

### Founding desk (views 7-10)

The founding desk works alongside the wizard and covers Austria, the UK and the US. **Legal form** sets the company name, country, currency and founder mode (solo or with mates), compares the legal forms (capital, liability, tax, accounting, pitfalls) and ticks off the filing checklist. **Craft apps** shows which craft app you need at each stage. **Cap table** lists the founder grants with vesting and cliff, how much has vested today, the paid-in capital and the US 83(b) mark; it exports to CSV. **Funding** covers runway with the true employer cost (Austria: 14 salaries plus Lohnnebenkosten), how a Wandeldarlehen or SAFE converts, and the grant programs to queue; it exports a startup pack as HTML for investors, grant offices and the Steuerberater. Exports go to `Documents\SetupCraft`.

**Hand over to SMBCraft** (Legal form view, or Founding > Hand over) sends one `company.founding` event. SMBCraft then sets jurisdiction and currency, carries over the checklist, imports the cap table and turns queued grants into tasks. The desk is saved in `%LOCALAPPDATA%\setupcraft\desk.json`. MCP: `setup_desk_*`, `setup_grant_*`, `setup_sim_set`, `setup_legal_forms`, `setup_employer_cost`, `setup_dilution`, `setup_grants`.

All of this is orientation, not legal or tax advice.
### CLI

```powershell
.\start.ps1 -Cli prepare
setupcraft template --out company.json
setupcraft acknowledge --dossier company.json
setupcraft apply --dossier company.json --out out/
```

Also `dry-run`, `fingerprint`, `publish` and `demo-write --accept-demo`.

### MCP

`setupcraft mcp` serves the same commands over stdio (MCP 2026-07-28): `setup_status`,
`setup_prepare`, `setup_template`, `setup_acknowledge`, `setup_dry_run`, `setup_fingerprint`,
`setup_apply`, `setup_publish` and `setup_demo_write`. Status, prepare, dry-run and fingerprint
only read; the others write files or bus events.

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

- Tier 2: the craft floor green, a workspace split and a chat dock. (Done 2026-12-16: the full
  menu bar standard on the suite shell, skins, and the MCP server.)
- Tier 3: a Country Gate page and the advisor personas.
- Tier 4: the German track and speech input; later EMEA and US company forms.
- Payroll stays out; a later LohnCraft will read the employee card.

## Other Crafts

- **SMBCraft** imports `company.onboarded` and gets a ready workspace.
- **BuchCraft, TeamCraft, BillCraft, ContractCraft, TaskCraft, AssetCraft, WikiCraft, DeskCraft,
  GainCraft, FormCraft, SpendCraft and HelmCraft** get seed files in the package.
- **TeamCraft** holds the employee card (`teamcraft/employees.json`); **HireCraft** takes over
  for people hired after go-live.
