# Axion Client Windows Cloud Build

## What the workflow does

`.github/workflows/axion_windows_installer.yml` is the only active release workflow. It:

1. Checks out the fork on a GitHub-hosted Windows runner.
2. Installs the stable Rust toolchain and restores the project cache.
3. Compiles `oneclient_app` in release mode with the committed lockfile.
4. Stages the Microsoft Visual C++ runtime DLLs beside the application package.
5. Installs `cargo-packager` 0.11.8 and creates an NSIS installer.
6. Installs the generated installer silently into a temporary directory and verifies that the launcher executable exists.
7. Produces `Axion-Client-Setup.exe` and a SHA-256 checksum, then uploads both as a workflow artifact.
8. When a tag matching `axion-v*` is pushed, publishes those files as a GitHub Release.

## First-time GitHub setup

1. Create an empty repository under your own GitHub account.
2. Upload/push the contents of this folder to the repository root (the `.github` directory must be included).
3. In repository Settings → Actions → General, allow GitHub Actions to create releases if the organization/repository policy requires it. The workflow requests `contents: write`.
4. Open Actions → Axion Client - Windows Installer → Run workflow.
5. Download the `Axion-Client-Windows-x64` artifact from the completed run.

No GitHub secrets are required for an unsigned build.

## Publish a release

After a successful test build, push a tag matching the current Cargo workspace version, e.g. `axion-v2.14.1`. The workflow builds again and attaches the installer and checksum to the release. Use a new version in the root `Cargo.toml` for later releases.

## Self-updater configuration

The upstream update endpoint and upstream public key were removed from the Axion build path. The app will not query Polyfrost for launcher updates. Self-updates stay disabled until you own an Axion release feed, generate a matching updater signing keypair, publish the updater manifest (`latest.json`) and configure the corresponding compile-time values:

- `AXION_RELEASES_URL`
- `AXION_UPDATER_ENDPOINT`
- `AXION_UPDATER_PUBKEY`

The public key must match the private key used to sign release manifests/installers. Do not put the private signing key in source control or in a public GitHub Actions variable. The basic workflow intentionally does not create a signed update feed.

## Notes

- This is a Windows x64 workflow; ARM64 and other operating systems are not included.
- The installer is unsigned, so Windows SmartScreen may warn users.
- The build has not been executed in this environment. A successful GitHub Actions run is required before calling the installer tested.
- The project retains upstream crate names and historical identifiers internally. This is intentional compatibility work, not a claim that every internal string has been renamed.
