# Release checklist

## Current signing status

A **self-signed development certificate** is stored outside the repository at
`%USERPROFILE%\Sentinel-local-sig` (PFX, CER, password file and README). The
Tauri bundle hook signs the patched application EXE, the NSIS plugins, the
generated uninstaller and the final installer through
`scripts/validation/Invoke-TauriSignCommand.ps1`, which delegates verification to
`Invoke-ReleaseSign.ps1`. The installed EXE was checked after a clean install and
reports the development signer with a valid RFC3161 timestamp. The certificate is
not trusted by Windows, so verification reports an untrusted root and SmartScreen
is not reputation-signed. The public open-source route is the SignPath Foundation
workflow in `docs/SIGNING-OSS.md`; a CA-issued certificate remains an alternative.

## Build

The reproducible release command builds, signs, verifies, checksums and
inventories in one pass:

```powershell
cd apps/desktop
bun install --frozen-lockfile
powershell -File ../../scripts/validation/Invoke-ReleaseBuild.ps1
```

Use `-SkipBuild` to re-sign and re-verify the existing artifacts, or the
individual `tauri build`, `Invoke-ReleaseSign.ps1` and `Get-ArtifactChecksums.ps1`
commands when debugging. Expected artifacts:

- `sentinel-desktop.exe`
- `Sentinel Local_0.1.0_x64-setup.exe`

`tauri build` patches the application EXE before bundling, so signing it manually
before `tauri build` is not enough: the hook must sign the patched binary. Tauri
then restores the source EXE after packaging, so `Invoke-ReleaseBuild.ps1` runs a
final signing pass over the standalone EXE and the installer. If no identity is
configured the hook prints a warning and leaves the build unsigned; CI without a
certificate therefore still builds.

## Checksums

Record a SHA-256 manifest before publishing:

```powershell
powershell -File scripts/validation/Get-ArtifactChecksums.ps1 `
  -Output reports/validation/release-checksums.json
```

Publish the manifest next to the installer. Recompute it after any rebuild.
Generate the SBOM with:

```powershell
bun scripts/validation/generate-sbom.mjs
```


## Signing

Signing is automatic during `tauri build` when an identity is configured:

```powershell
cd apps/desktop
bun run tauri build
```

`bundle.windows.signCommand` calls `scripts/validation/Invoke-TauriSignCommand.ps1`
for every binary Tauri bundles. The hook uses the development PFX by default, or
a certificate-store identity when `SENTINEL_SIGN_THUMBPRINT` is set. It signs with
SHA-256 and an RFC3161 timestamp, verifies the signer thumbprint and timestamp,
and fails the build if a configured identity stops working.

To re-sign a built artifact or verify it separately:

```powershell
powershell -File scripts/validation/Invoke-ReleaseSign.ps1
```

For a public open-source release, use the SignPath Foundation route in
`docs/SIGNING-OSS.md` and run `.github/workflows/release-sign.yml` after the
repository and SignPath project are approved. It signs on GitHub-hosted runners
with a trusted certificate and verifies the result. The local certificate remains
untrusted and is only for development.

A locally available CA certificate (or Azure Trusted Signing) can also be used
with the same hook:

```powershell
$env:SENTINEL_SIGN_THUMBPRINT = "CA_ISSUED_CERT_THUMBPRINT"
$env:SENTINEL_SIGN_REQUIRE_TRUSTED = "1"
cd apps/desktop
bun run tauri build
```

The hook passes `-RequireTrusted` to every signed binary, so an untrusted chain
fails the build instead of silently publishing an untrusted installer. A PFX can
be supplied with `SENTINEL_SIGN_PFX` and `SENTINEL_SIGN_PFX_PASSWORD` (or
`SENTINEL_SIGN_PFX_PASSWORD_FILE`). Never commit a PFX, password or private key.
For a development-only signature without a timestamp, run the standalone script
with `-AllowNoTimestamp`; the automatic hook keeps timestamps mandatory.

SmartScreen reputation is not a file property and this script cannot create it.
It accrues to a consistent publisher identity over signed downloads and clean
reputation; a newly issued certificate starts without it. SignPath Foundation
acceptance is external and tracked as `DEF-SIGN-008`.

## CI

`.github/workflows/ci.yml` runs formatting, Clippy, Rust tests, the file-size
policy, Biome, Vitest, Playwright, dependency audits and the NSIS build. A
release job should additionally sign artifacts, publish checksums and attach the
SBOM once the signing secret is provisioned.

## Evidence to keep

- Test and soak reports under `reports/validation/`.
- Installer install/uninstall result, including the installed EXE signature status.
- SHA-256 manifest.
- Any UAC/coverage test evidence from a disposable VM.
- The signing result for each artifact (status, signer thumbprint, timestamp, SHA-256).
