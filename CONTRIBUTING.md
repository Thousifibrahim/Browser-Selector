# Contributing to Portway

Thank you for your interest in contributing to Portway! This document outlines the process for contributing to this project.

---

## Development Workflow

### 1. Get the Latest Code

Always start from the latest `main` branch:

```bash
git clone https://github.com/Thousifibrahim/portway.git
cd portway
git checkout main
git pull origin main
```

### 2. Create a Branch

Create a descriptive branch for your work:

```bash
git checkout -b feature/your-feature-name
# or
git checkout -b fix/issue-description
```

### 3. Make Your Changes

- Keep changes focused and minimal
- Follow the existing code style
- Test your changes before submitting

### 4. Submit a Pull Request

Open a Pull Request targeting the `main` branch:

- Provide a clear title and description
- Reference any related issues (e.g., "Fixes #12")
- Include screenshots for UI changes

### 5. Review Process

PRs are reviewed and accepted based on:

- Code quality and correctness
- Alignment with the project's goals
- Consistency with existing architecture
- Test coverage where applicable

---

## Reporting Bugs & Suggestions

Use [GitHub Issues](https://github.com/Thousifibrahim/portway/issues) for:

- Bug reports
- Feature requests
- General suggestions
- Questions about the codebase

When reporting a bug, include:

- Windows version (e.g., Windows 11 23H2)
- Portway version (shown in the status bar)
- Steps to reproduce
- Expected vs. actual behavior

---

## Project Guidelines

- **No telemetry or network calls** — Portway is 100% offline
- **No external UI frameworks** — Frontend is vanilla HTML/CSS/JS
- **No CDN dependencies** — Everything runs locally
- **Keep it lightweight** — Every dependency must justify its existence
- **Rust backend, JS frontend** — Respect the Tauri architecture
- **Original work only** — Do not copy proprietary UI, brand artwork, or closed-source code

---

## Build & Test

```powershell
# Install dependencies
npm install

# Run JS syntax check
npm run check:js

# Run Rust tests
cd src-tauri
cargo test --release --target x86_64-pc-windows-gnu

# Build all packages
cd ..
npx tauri build --target x86_64-pc-windows-gnu
```

---

## License

By contributing, you agree that your contributions will be licensed under the [MIT License](LICENSE).
