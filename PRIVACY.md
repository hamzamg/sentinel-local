# Privacy Policy

**Effective:** 2026-12-25

**Last updated:** 2026-11-25

**Scope:** Sentinel Local desktop application, its local audit scripts and the local data it creates.

## Summary

Sentinel Local is a local-only Windows security monitoring application. It does not send telemetry, process names, paths, event records, IP addresses, reports, diagnostics or crash data to any server. There is no account, cloud backend, analytics SDK, advertising identifier, LLM call, GeoIP lookup or IP reputation query.

The person or organization that installs and operates Sentinel Local decides what is monitored, who can access the device and how long data is kept. The project does not operate a hosted service and does not receive the endpoint data.

## Who is responsible

Sentinel Local is an open-source project maintained by its contributors. The operator of each installation is responsible for:

- having a lawful basis to monitor the device and its users;
- informing users where notice or consent is required by applicable law;
- protecting the Windows account, device and local application folder;
- deciding whether to export, share or retain investigation records.

Questions about this policy can be raised through the project repository's issue tracker. Do not include production telemetry, credentials or personal data in a public issue.

## Data processed and stored

| Data | Purpose | Location |
|---|---|---|
| Process name, PID, parent PID, path, user, session and creation time | Inventory and correlation | Local SQLite |
| Redacted command lines | Context for detection rules | Local SQLite |
| File SHA-256 on request or for new user-writable candidates | Evidence | Local SQLite |
| Authenticode status and publisher name | Context, not a trust verdict | Local SQLite |
| Startup shortcut target path | Persistence inventory | Local SQLite |
| TCP/UDP endpoints and owning process | Network inventory | Local SQLite |
| Service, startup, task and driver metadata | Persistence inventory | Local SQLite |
| Defender status and historical threat counts/names | Posture context | Local SQLite |
| Readable Windows event fields | Timeline and rules | Local SQLite |
| Alert evidence, notes and baseline approvals | Investigation record | Local SQLite and audit log |
| Coverage action records and `auditpol` backups | Admin change history and rollback | Local SQLite and application data backups |
| Diagnostics bundles | Support inventory: versions, source states, settings and recent action names | Local `exports/`; no command lines or secrets |
| Daily/weekly reports | Local reporting | Local files |

Some event fields can contain personal data such as a user name, computer name, IP address or file path. Sentinel Local stores those fields only as part of the local investigation record. It does not build user profiles, advertise, sell data or make automated decisions about people.

## Data deliberately not collected

- File contents, except hashing reads performed on demand.
- Memory, keystrokes, clipboard, screen, camera or microphone.
- Browser history, cookies, tokens or password stores.
- Packet payloads or TLS plaintext.
- Defender exclusion values; only counts are stored.
- WMI consumer commands or script bodies.
- Full raw Security event logs or arbitrary event dumps.
- Cloud account identifiers, advertising identifiers or precise location.

## Purposes and legal basis

Sentinel Local processes data only to provide local security inventory, detection, investigation and reporting. Depending on the operator's jurisdiction, the legal basis may be the operator's legitimate interest in securing its systems, consent obtained by the operator, or another lawful basis. The project does not determine that basis for the operator.

Do not use Sentinel Local to monitor people or systems without lawful authority. The operator must comply with applicable workplace, privacy, computer-misuse and data-protection rules.

## Storage, transfers and sharing

All application data is stored on the endpoint. The application has no network client and does not transfer data to the project, a cloud service or a third party. Windows itself may perform its own network activity; that activity is outside this application.

Reports, evidence exports and database backups are plain local files created only when the operator requests them. Anyone with access to those files or the local database can read them. The project does not receive, sell, rent or share them.

## Retention and deletion

- Default retention is 30 days, configurable from 1 to 365 days.
- Open alert evidence is preserved so an investigation is not silently lost.
- Baselines and the local audit log are retained until the operator removes them.
- Pruning is recorded in the local audit log.
- Backups and exports remain until the operator deletes them.
- Deleting `%LOCALAPPDATA%\local.sentinel.monitor` removes all application data for that Windows account. Uninstalling the program does not automatically delete that folder.
- Restoring a backup replaces the live database; the application creates a safety copy first.

## Security

The application is designed for a single-user Windows endpoint and relies on the operating system for account security. The SQLite database is not encrypted by the application and is not a tamper-evident evidence vault. An administrator or anyone with access to the Windows account or disk can read or alter the files.

Operators should:

- use a dedicated, password-protected Windows account;
- enable full-disk encryption on portable devices;
- restrict access to `%LOCALAPPDATA%\local.sentinel.monitor`;
- store exports and backups in an access-controlled location;
- review the local audit log and database integrity check.

Redaction reduces the risk of storing credentials in command lines, but it is best-effort and not a guarantee. Do not place secrets in command lines.

## Your rights and choices

Because the data is local, access, correction, export and deletion are performed through the application and Windows rather than through a server-side account request:

- use the Data tab to create or restore backups, export diagnostics or review the database location;
- use the Timeline and Reports pages to review stored records;
- use the retention setting or delete the local data folder to remove data;
- pause monitoring or stop using the application at any time.

Where applicable law grants additional rights, the operator is responsible for providing them to its users. The project cannot access an installation's local database.

## Children

Sentinel Local is not directed at children and does not knowingly collect children's personal data. It is an endpoint administration tool, not a consumer service.

## Changes

Material changes are documented in `CHANGELOG.md` and reflected in the effective date on this page and in the application. If a future version introduces network functionality, this policy must be updated before that version is released.

## Contact

Use the project repository's issue tracker for privacy questions about the code and documentation. Do not post logs, database files, credentials or personal data in a public issue.
