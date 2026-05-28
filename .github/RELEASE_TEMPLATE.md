# Portway Release Notes Template

## Portway vX.Y.Z

One-line summary:
Privacy-first Windows browser launcher and URL opener with per-domain browser rules.

## What's New

- 
- 
- 

## Files in This Release

- `portway.exe` + `WebView2Loader.dll` (Portable)
- `Portway_X.Y.Z_x64-setup.exe` (NSIS installer)
- `Portway_X.Y.Z_x64_en-US.msi` (MSI installer)
- `checksums.txt` (SHA256)

## Installation

1. Portable: Download `portway.exe` and `WebView2Loader.dll`, keep them in the same folder, run `portway.exe`.
2. Installer: Run the setup EXE.
3. Enterprise: Use the MSI package.

## Verify Integrity (PowerShell)

```powershell
Get-FileHash .\portway.exe -Algorithm SHA256
Get-FileHash .\Portway_X.Y.Z_x64-setup.exe -Algorithm SHA256
Get-FileHash .\Portway_X.Y.Z_x64_en-US.msi -Algorithm SHA256
```

Compare results with `checksums.txt`.

## Upgrade Notes

- 

## Known Issues

- 

## Contribution / Feedback

Raise an issue: https://github.com/Thousifibrahim/portway/issues
