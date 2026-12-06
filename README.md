<div align="center">

<img src=".github/media/AxionBanner.png" alt="Axion Client banner" />

# Axion Client

**A black-and-red Minecraft Java launcher fork based on Polyfrost OneLauncher.**

</div>

Axion Client keeps the upstream launcher engine and features while applying Axion product branding, iconography, and built-in dark/light palettes. Internal Rust crate names remain upstream-compatible to reduce unnecessary changes to the codebase.

## Windows installer

The supported release target in this fork is Windows x64. GitHub Actions builds the installer on a hosted Windows runner; a powerful local PC is not required.

1. Create a GitHub repository for this source and push the project to its default branch.
2. Open **Actions** and select **Axion Client - Windows Installer**.
3. Select **Run workflow** for a test build.
4. When the workflow succeeds, open the run and download **Axion-Client-Windows-x64** from Artifacts.
5. The installer inside is named `Axion-Client-Setup.exe`.

To publish a GitHub Release automatically, push a version tag beginning with `axion-v`, for example `axion-v2.14.1`. The workflow attaches the installer and SHA-256 checksum to that release.

## Build locally on Windows

Requirements: Rust stable (the workspace declares Rust 1.97 or later), Visual Studio C++ Build Tools, Python 3, and Git.

```powershell
git config --global core.longpaths true
cargo build --locked --release --bin oneclient_app
python distribution/windows/bundle-crt.py --arch x64
cargo install cargo-packager --version 0.11.8 --locked
cargo packager --release -p oneclient_app --formats nsis --verbose
```

The NSIS installer is emitted under `target/release`. The cloud workflow renames it to `Axion-Client-Setup.exe`, installs it in a temporary directory as a smoke test, and creates a SHA-256 checksum.

## Updating and signing

Axion self-updates are deliberately disabled until the fork has its own signed update feed and public key. This prevents an Axion installation from accidentally updating itself with an upstream OneClient release. Minecraft loader/mod metadata integrations remain part of the launcher.

The cloud workflow currently produces an **unsigned** Windows installer. Windows may display an unknown-publisher or SmartScreen warning. Code signing requires an appropriate signing certificate and a separate, carefully protected signing setup; no signing secrets are needed for ordinary test builds.

## Upstream project and license

Axion Client is derived from the open-source Polyfrost OneLauncher project. Original attribution, license notices, and third-party notices are retained. Review `LICENSE` and `ATTRIBUTION.md` before redistributing modified builds.
