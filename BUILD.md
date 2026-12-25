# Building Stride Browser

## Prerequisites

See [DEPENDENCIES.md](DEPENDENCIES.md) for required tool versions.

## Common Commands

### Run unit tests
```powershell
cargo test -p stride-browser
```

### Build release executable, installer, and portable zip
```powershell
.\build.ps1 -Test
```

### Regenerate icon & logo assets from the supplied artwork
```powershell
powershell -ExecutionPolicy Bypass -File .\assets\make-stride-assets.ps1
```

### Build Microsoft Store MSIX package
1. Fill real Partner Center values in `store\identity.json` (`Name`, `Publisher`, `PublisherDisplayName`, `DisplayName`).
2. Run:
```powershell
.\build-msix.ps1
```
For an unsigned local test package:
```powershell
.\build-msix.ps1 -SkipBuild -Test
```
