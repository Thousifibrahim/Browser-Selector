<p align="center">
  <img src="src-tauri/icons/128x128@2x.png" alt="Portway" width="80">
</p>

<h1 align="center">Portway</h1>

<p align="center">
  A lightweight, offline browser launcher for Windows.<br>
  Click a link — pick your browser.
</p>

<p align="center">
  Keywords: Windows browser switcher, URL opener for Windows, browser picker, per-domain browser rules, privacy-first launcher.
</p>

<p align="center">
  <a href="https://github.com/Thousifibrahim/portway/releases"><img src="https://img.shields.io/github/v/release/Thousifibrahim/portway?style=flat-square&color=blue&label=Release" alt="Release"></a>
  <a href="https://github.com/Thousifibrahim/portway/blob/main/LICENSE"><img src="https://img.shields.io/github/license/Thousifibrahim/portway?style=flat-square&color=green" alt="License"></a>
  <a href="https://github.com/Thousifibrahim/portway/issues"><img src="https://img.shields.io/github/issues/Thousifibrahim/portway?style=flat-square" alt="Issues"></a>
  <a href="https://github.com/Thousifibrahim/portway/pulls"><img src="https://img.shields.io/github/issues-pr/Thousifibrahim/portway?style=flat-square" alt="Pull Requests"></a>
  <a href="https://github.com/Thousifibrahim/portway/stargazers"><img src="https://img.shields.io/github/stars/Thousifibrahim/portway?style=flat-square" alt="Stars"></a>
  <img src="https://img.shields.io/badge/platform-Windows%2010%2F11-0078D6?style=flat-square&logo=windows" alt="Platform">
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri-orange?style=flat-square&logo=rust" alt="Built with Rust">
  <img src="https://img.shields.io/badge/frontend-Vanilla%20JS-F7DF1E?style=flat-square&logo=javascript&logoColor=black" alt="Frontend">
  <img src="https://img.shields.io/badge/telemetry-none-brightgreen?style=flat-square" alt="No Telemetry">
</p>

---

## What is Portway?

Portway is a small desktop utility that intercepts link clicks on Windows and lets you choose which browser opens them. Set it as your default browser and every link triggers a compact picker window — select Chrome, Firefox, Brave, Edge, or any installed browser in one click.

No accounts. No cloud. No telemetry. No Electron. Just Rust + WebView2.

<p align="center">
  <img src="docs/screenshot.png" alt="Portway screenshot" width="600">
</p>

---

## Features

| Feature | Description |
|---|---|
| **Instant Launch** | Set as default handler — every link opens the picker |
| **URL Rules** | Route domains to specific browsers automatically |
| **Privacy Mode** | One-click incognito across any browser |
| **100% Offline** | No network calls, no telemetry, no accounts |
| **Lightweight** | ~5 MB portable EXE, starts in milliseconds |
| **CLI Support** | `portway --browser chrome https://example.com` |
| **DPAPI Encryption** | Config encrypted with Windows DPAPI by default |
| **URL Masking** | URLs hidden in the UI by default |
| **Plugin System** | Extensible routing via Rust trait plugins |
| **Drag & Drop** | Drop URLs directly onto the window |

---

## Download

All binary artifacts are published via <a href="https://github.com/Thousifibrahim/portway/releases">GitHub Releases</a> to keep repository history clean.

<p align="center">
  <a href="https://github.com/Thousifibrahim/portway/releases">
    <img src="https://img.shields.io/badge/Download-Portway%20v0.1-blue?style=for-the-badge&logo=windows" alt="Download">
  </a>
</p>

| Package | Size | Description |
|---|---|---|
| `portway.exe` + `WebView2Loader.dll` | ~5 MB | Portable — no install needed |
| `Portway_0.1.0_x64-setup.exe` | ~1.6 MB | NSIS installer |
| `Portway_0.1.0_x64_en-US.msi` | ~7 MB | MSI installer |

> **Requires:** Windows 10 (1803+) or Windows 11 with WebView2 runtime (pre-installed on modern Windows).

### Verify Download Integrity (SHA256)

```powershell
Get-FileHash .\portway.exe -Algorithm SHA256
Get-FileHash .\Portway_0.1.0_x64-setup.exe -Algorithm SHA256
Get-FileHash .\Portway_0.1.0_x64_en-US.msi -Algorithm SHA256
```

Compare these values with the checksums provided in the release notes.

---

## Quick Start

### Option 1: Portable

1. Download `portway.exe` and `WebView2Loader.dll` from [Releases](https://github.com/Thousifibrahim/portway/releases)
2. Place both files in the same folder
3. Run `portway.exe`

### Option 2: Installer

1. Download the NSIS or MSI installer from [Releases](https://github.com/Thousifibrahim/portway/releases)
2. Run the installer
3. Launch Portway from the Start Menu

### Register as Default Browser

```powershell
# Run PowerShell as Administrator
powershell -ExecutionPolicy Bypass -File register-browser.ps1
```

Then go to **Settings → Apps → Default Apps** and select Portway for web links.

---

## CLI Usage

```powershell
# Open URL in a specific browser
portway --browser firefox https://github.com

# Open in private/incognito mode
portway --browser edge --private https://work.com

# Open browser without a URL
portway --browser chrome

# No flags = open the picker UI
portway https://example.com
```

---

## URL Rules

Route known domains to specific browsers without being asked every time:

```
github.com       → Firefox
work.company.com → Edge
*.internal.net   → Chrome
everything else  → Ask
```

Manage rules in **Settings → Rules** or they're auto-saved when you enable "remember per domain."

---

## What Portway Never Does

- Makes network requests of any kind
- Collects usage data or telemetry
- Modifies browser settings or profiles
- Runs background processes or services
- Stores anything outside its own config file
- Requires accounts, sign-in, or cloud sync

---

## Architecture

```
portway/
├── src/                          # Frontend (vanilla HTML/CSS/JS)
│   ├── index.html                # Window layout, controls, settings
│   ├── main.js                   # IPC, routing, drag/drop, keyboard nav
│   ├── style.css                 # Classic utility UI styling
│   └── animations.css            # Minimal transitions
├── src-tauri/
│   ├── src/
│   │   ├── browser_detect/       # OS browser discovery (registry)
│   │   ├── browser_launch.rs     # URL/path validation, process spawn
│   │   ├── commands.rs           # Tauri IPC commands
│   │   ├── config.rs             # Config, DPAPI encryption, URL rules
│   │   ├── plugins.rs            # Routing plugin extension point
│   │   ├── lib.rs                # Startup, CLI mode, Tauri builder
│   │   └── main.rs               # Native entry point
│   ├── tauri.conf.json           # Window, bundle, metadata
│   └── WebView2Loader.dll        # Required for portable EXE
├── docs/                         # GitHub Pages website
├── register-browser.ps1          # Windows browser registration script
├── CONTRIBUTING.md               # Contribution guidelines
└── LICENSE                       # MIT License
```

---

## Build from Source

### Prerequisites

- Windows 10/11
- [Rust](https://rustup.rs/) (stable)
- [Node.js](https://nodejs.org/) 18+
- WebView2 Runtime (ships with Windows 10/11)

### Build

```powershell
git clone https://github.com/Thousifibrahim/portway.git
cd portway
npm install
npx tauri build --target x86_64-pc-windows-gnu
```

### Test

```powershell
cd src-tauri
cargo test --release --target x86_64-pc-windows-gnu
```

### Output

```
src-tauri/target/x86_64-pc-windows-gnu/release/portway.exe
src-tauri/target/x86_64-pc-windows-gnu/release/bundle/nsis/Portway_0.1.0_x64-setup.exe
src-tauri/target/x86_64-pc-windows-gnu/release/bundle/msi/Portway_0.1.0_x64_en-US.msi
```

---

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before submitting a PR.

**TL;DR:**
1. Pull the latest `main` branch
2. Create a feature/fix branch
3. Make your changes
4. Open a Pull Request targeting `main`
5. PRs are reviewed and accepted based on quality and project alignment

For bugs, feature requests, or suggestions — [open an issue](https://github.com/Thousifibrahim/portway/issues).

---

## Search & Discoverability

If you are publishing Portway publicly, set these in GitHub repository settings for better discoverability:

- Description: `Privacy-first Windows browser launcher and URL opener with per-domain browser rules. No telemetry.`
- Homepage: `https://thousifibrahim.github.io/portway/`
- Suggested topics:
  - `windows`
  - `tauri`
  - `rust`
  - `browser`
  - `url-handler`
  - `protocol-handler`
  - `default-browser`
  - `browser-launcher`
  - `privacy`
  - `open-source`

For release note structure, use [.github/RELEASE_TEMPLATE.md](.github/RELEASE_TEMPLATE.md).

---

## License

[MIT License](LICENSE) — free and open source.

Made by [Thousif Ibrahim](https://github.com/Thousifibrahim)
