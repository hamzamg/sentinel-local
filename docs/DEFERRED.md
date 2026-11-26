# Deferred register

These items are intentionally deferred. Use the ID in commits, issues and test
reports. An item stays open until the owner explicitly approves execution.

| ID | Item | Why deferred | Required to unblock |
|---|---|---|---|
| **DEF-UAC-001** | Execute the elevated coverage acceptance matrix: restart as administrator, Task Scheduler enable/rollback and all three audit-policy enable/rollback cases | Requires UAC consent, an elevated session and a disposable Windows VM; no Windows security setting may be changed automatically | Owner approval, disposable VM snapshot, exact confirmation phrases, evidence capture and rollback verification |
| **DEF-SOAK-003** | Run a 24–72 hour soak with retention and database-growth measurements | The current soak is only 15 minutes and cannot represent multi-day growth | Dedicated VM, 24–72 hours of runtime and an agreed storage budget |
| **DEF-LEGAL-005** | Review the expanded privacy policy and terms of use before their prospective effective date | The text was expanded on 2026-11-25 and given a prospective effective date of 2026-12-25; it still needs owner/legal review and may need jurisdictional edits | Owner or legal review, any required edits, and confirmation of the 2026-12-25 effective date |
| **DEF-CI-007** | Run the committed GitHub Actions workflow on a remote repository | No remote push or PR was performed; the workflow has not executed on GitHub | Remote repository, Actions enabled, push/PR and artifact verification |
| **DEF-SIGN-008** | Complete the public open-source signing identity and run a trusted signed release | The local pipeline and SignPath OSS workflow are ready, but SignPath Foundation acceptance, repository publication and account ownership are external; SmartScreen reputation cannot be manufactured locally | Publish the repository, obtain SignPath Foundation (or Certum OSS) acceptance, configure the workflow secrets/variables, run `release-sign.yml`, verify `Status = Valid`, and observe reputation over signed releases |

## Closed

| ID | Closed | Evidence |
|---|---|---|
| **DEF-SPLIT-004** | 2026-11-25 (`0f92556`) | All remaining soft-limit files split; 246 tracked source files, 0 soft warnings, 0 hard failures. |
| **DEF-NOTIFY-006** | 2026-11-25 | Owner verified live Windows toast delivery; click/focus handoff remains E2E-tested. |
| **DEF-COVERAGE-002** | 2026-11-25 | Elevated read-only verification: Sysmon 32,112 records (100 new stored), Security 25,798 records, Task Scheduler 1,316 records; all eventlog sources `Healthy`. Standard-user Sysmon/Security remain unauthorized, as documented. |

## Rules

- Do not execute a deferred item as part of unrelated work.
- Do not silently remove an ID. Mark it `done` with the commit and evidence when
  the owner authorizes it.
- Deferred items that involve Windows security settings remain outside the
  default read-only behavior.
