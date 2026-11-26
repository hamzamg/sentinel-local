# Initial audit reports

This directory contains the output of the read-only audit performed on 2026-11-24.

- `audit-summary.json` — sanitized, machine-readable summary (safe to review in the repository).
- `raw/` — full local output. **Git-ignored** because it contains local paths, account names and network endpoints.

Regenerate with:

```powershell
pwsh -NoProfile -ExecutionPolicy Bypass -File scripts/audit/Invoke-ReadOnlyAudit.ps1
```

The audit scripts only call read-only cmdlets and registry/file reads. They do not install, start, stop, configure or delete anything.

Narrative findings:

- `docs/audit/ENVIRONMENT-AUDIT.md`
- `docs/audit/SECURITY-BASELINE.md`
- `docs/audit/TOOLS-STATUS.md`
