# SetupCraft v0.3.1

## What is new

- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app. The window is now its own program, `setupcraft-app.exe`; `setupcraft.exe` stays for the command line and MCP.
- Fixed: Copy and paste work with other programs, and web links open in the browser. Before, neither did.
- Shared window library updated to craft-biz v0.3.13: clickable groups in the side bar, warning and error text that is readable on every skin, and AI keys kept in the system credential store instead of a plain text file.

## New in 0.3.0

- Founding desk: legal form and checklist, craft apps by stage, cap table and vesting, and funding.
- Founding rules: GmbH capital EUR 10,000 with EUR 5,000 paid in; the abolished privileged founding is gone.
- MCP server (`setupcraft mcp`) with 9 core tools and 14 founding desk tools.
- Full craft window: menu bar, skins, Help Center, command palette and chat dock.
- Can be embedded in SMBCraft.
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `setupcraft-0.3.1-setup.exe`: installer for your user account, no admin rights needed.
- `setupcraft-app.exe`: the desktop window.
- `setupcraft.exe`: command line and MCP server.
- `setupcraft-0.3.1-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.
