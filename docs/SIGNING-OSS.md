# Open-source code signing

Sentinel Local is MIT-licensed. The public release should be signed with a
certificate issued to an open-source signing service rather than the local
self-signed development certificate.

## Recommended route: SignPath Foundation

[SignPath Foundation](https://signpath.org/) provides free code signing for
open-source projects. The private key stays in SignPath's HSM, and SignPath
verifies that the artifact was built by the project's GitHub Actions workflow.
This is a better fit for a public repository than buying an individual
certificate and storing a PFX in GitHub secrets.

The integration is committed in `.github/workflows/release-sign.yml`. It is
manual (`workflow_dispatch`) because signing is an approval-backed release step,
not a CI check.

### Prerequisites

1. Publish the repository publicly with the MIT `LICENSE` and this documentation.
2. Apply at <https://signpath.org/apply>. Describe the project as a local Windows
   security monitoring application and link the repository.
3. After acceptance, install the [SignPath GitHub App](https://github.com/apps/signpath)
   for the repository and add the GitHub.com trusted build system to the SignPath
   organization.
4. Create a SignPath project with:
   - a signing policy for releases (manual approval is recommended);
   - an artifact configuration that signs both PE files in the uploaded ZIP.

### Artifact configuration

The workflow uploads a ZIP containing:

- `Sentinel Local_0.1.0_x64-setup.exe`
- `sentinel-desktop.exe`

Create an artifact configuration with a ZIP root and a PE-file entry for each
path. The exact XML is managed in SignPath; the important points are:

- the root element is `<zip-file>`;
- both `.exe` files are declared as `<pe-file>`;
- the installer is signed after the application binary;
- the configuration does not accept extra unsigned executables.

### Repository configuration

Create a GitHub environment named `release-signing` and require reviewers.
Add these repository variables:

| Variable | Purpose |
|---|---|
| `SIGNPATH_ORGANIZATION_ID` | SignPath organization ID |
| `SIGNPATH_PROJECT_SLUG` | Project slug |
| `SIGNPATH_SIGNING_POLICY_SLUG` | Release signing policy |
| `SIGNPATH_ARTIFACT_CONFIGURATION_SLUG` | Artifact configuration |

Add the `SIGNPATH_API_TOKEN` secret with submitter permission. Do not commit the
token.

### Run

```text
Actions → Signed release (SignPath OSS) → Run workflow
```

The workflow builds the NSIS installer and standalone EXE, submits them to
SignPath, downloads the signed files, verifies `Status = Valid` and a timestamp,
then uploads the signed installer, EXE, SHA-256 manifest and SBOM. It does not
create a GitHub Release; publishing remains a separate owner decision.

## Alternative: Certum open-source certificate

Certum offers an open-source code-signing certificate. It requires an application,
identity/project verification and a private-key container. If that route is used:

1. Export the issued certificate as a PFX or import it into `Cert:\CurrentUser\My`.
2. Set `SENTINEL_SIGN_PFX` and `SENTINEL_SIGN_PFX_PASSWORD`, or
   `SENTINEL_SIGN_THUMBPRINT`.
3. Run `scripts/validation/Invoke-ReleaseBuild.ps1` from `apps/desktop`.
4. Verify `Get-AuthenticodeSignature` reports `Valid` on both artifacts.

A CA-issued OSS certificate can be used with the existing local pipeline; the
SignPath route is preferred because the key is not stored on the build machine.

## What this does not solve

- Acceptance into SignPath Foundation is an external review; it cannot be
  automated from this repository.
- SmartScreen reputation accrues to the publisher identity over time and clean
  signed downloads. A new certificate starts without reputation.
- The local development certificate in `%USERPROFILE%\Sentinel-local-sig` remains
  untrusted and must never be presented as a public release signature.

This is tracked as `DEF-SIGN-008` until a public OSS certificate is issued and a
signed workflow run succeeds.
