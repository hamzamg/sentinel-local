export const about = {
  "about.title": "About Sentinel Local",
  "about.subtitle": "Product, privacy, terms and a practical administrator guide.",
  "about.tab.app": "About",
  "about.tab.privacy": "Privacy",
  "about.tab.terms": "Terms",
  "about.tab.admin": "Admin guide",
  "about.openAdminGuide": "Open the admin guide",
  "about.openPrivacy": "Read the privacy policy",
  "about.openTerms": "Read the terms",
  "about.openCoverage": "Open coverage settings",
  "about.openDataSettings": "Open data and backup",
  "about.versionLine": "Version {version} · {os}",
  "about.product": "What this application is",
  "about.productBody":
    "Sentinel Local is a local, read-only-by-default Windows security monitor. It collects endpoint evidence, explains alerts and keeps reports on this device. It complements Microsoft Defender and Windows Firewall; it does not replace them.",
  "about.productIntro":
    "A single-endpoint investigation aid: observe, explain and keep evidence local.",
  "about.safety": "Safety boundaries",
  "about.safetyBody":
    "Default behavior is read-only. The only Windows changes are explicit, elevated, fixed approval actions.",
  "about.safetyItem1": "No process termination, file deletion, quarantine or remediation.",
  "about.safetyItem2": "No Defender, Firewall, UAC, Secure Boot or tamper-protection changes.",
  "about.safetyItem3": "No network listener, cloud backend, reputation lookup or telemetry upload.",
  "about.safetyItem4": "No arbitrary command, script or path can be sent from the WebView.",
  "about.safetyItem5":
    "No coverage change runs without an elevated session and the exact confirmation phrase.",
  "about.disclaimer":
    "Observational monitoring. This is not proof that the endpoint is compromised or clean.",
  "about.dataFolder": "Local data folder",
  "about.status": "Current session",
  "about.statusHint": "Live values from the local service.",
  "about.privacyTitle": "Privacy policy",
  "about.privacyIntro": "Sentinel Local is designed to keep evidence on the endpoint.",
  "about.privacyLocalTitle": "Local by design",
  "about.privacyLocalBody":
    "The application does not send telemetry, host names, process data, event logs or usage statistics to any server. There is no cloud account and no automatic update channel in this version.",
  "about.privacyStoredTitle": "What is stored",
  "about.privacyStoredBody": "The local SQLite database and application folders can contain:",
  "about.privacyStoredItem1":
    "Process, network, service, startup, task and driver snapshots with signature and publisher metadata.",
  "about.privacyStoredItem2":
    "Readable Windows event log records, normalized facts and alert evidence.",
  "about.privacyStoredItem3":
    "Baseline approvals, investigation notes, settings, checkpoints and the local audit log.",
  "about.privacyStoredItem4": "Reports, manual evidence exports and database backups.",
  "about.privacyStoredItem5":
    "Coverage action history and an auditpol backup when a policy action is approved.",
  "about.privacyRedactionTitle": "Redaction",
  "about.privacyRedactionBody":
    "Command lines and arguments are redacted before persistence. Credential-like values are masked. Defender exclusion values and WMI consumer bodies are not stored. Redaction reduces risk; it is not a guarantee that every sensitive string is removed.",
  "about.privacyRetentionTitle": "Retention",
  "about.privacyRetentionBody":
    "Expired telemetry is pruned according to the retention setting. Open alerts and their evidence are preserved even when raw telemetry ages out.",
  "about.privacyBackupsTitle": "Backups and exports",
  "about.privacyBackupsBody":
    "Database backups and evidence exports are written only where you choose inside the local application folders. Treat them as sensitive investigation records.",
  "about.privacyNoNetworkTitle": "No network egress",
  "about.privacyNoNetworkBody":
    "The app does not listen on a port and does not contact external reputation or GeoIP services. Windows itself may have its own network activity; that is outside this application.",
  "about.privacyControlTitle": "Your control",
  "about.privacyControlBody":
    "You can pause monitoring, change retention, delete local application data through Windows, or stop using the application at any time. Uninstalling removes the program but may leave the local data folder for you to review.",
  "about.privacyShort":
    "All telemetry stays on this device. There is no cloud account, external reputation lookup or telemetry upload.",
  "about.privacyActions": "Privacy controls",
  "about.privacyContactTitle": "Questions",
  "about.privacyContactBody":
    "This is an open-source local project without a hosted service. Use the repository issue tracker for questions; do not post logs, databases or personal data in a public issue.",
  "about.termsTitle": "Terms of service",
  "about.termsIntro": "Plain-language terms for using this local application.",
  "about.termsNotice":
    "By using Sentinel Local you accept these terms. If you do not agree, do not use the application.",
  "about.termsAsIsTitle": "Provided as is",
  "about.termsAsIsBody":
    "The application, rules and documentation are provided as-is and without a service-level commitment.",
  "about.termsNoWarrantyTitle": "No warranty",
  "about.termsNoWarrantyBody":
    "There is no warranty that the application will detect every malicious or unwanted action, run without interruption, or be free of defects. You are responsible for validating it in your environment.",
  "about.termsNotProofTitle": "Not proof of compromise",
  "about.termsNotProofBody":
    "Alerts and evidence are investigative signals. A clean result does not prove an endpoint is clean, and an alert does not prove compromise without review.",
  "about.termsResponsibilityTitle": "Your responsibility",
  "about.termsResponsibilityBody":
    "You decide whether to act on findings. Any response action is outside this application. Use it only on systems you own or are authorized to monitor.",
  "about.termsAcceptableTitle": "Acceptable use",
  "about.termsAcceptableBody":
    "Do not use the application to monitor people or systems without lawful authority. Do not rely on it as a substitute for Microsoft Defender, Windows Firewall or professional incident response.",
  "about.termsChangesTitle": "Changes",
  "about.termsChangesBody":
    "The project may change the application and these terms. The version and effective date are shown on this page.",
  "about.termsPrivacyTitle": "Privacy",
  "about.termsPrivacyBody":
    "Data handling is described in the privacy policy. The short version: everything stays local unless you export it.",
  "about.termsEffective": "Effective date",
  "about.termsEffectiveBody":
    "25 December 2026. This is a local project document, not a hosted service contract.",
  "about.privacyScopeTitle": "Scope and responsibility",
  "about.privacyScopeBody":
    "This policy covers the desktop application and local scripts. The project has no hosted account or backend. The operator who installs Sentinel Local decides what is monitored, who can access the device and how long data is kept.",
  "about.privacyRightsTitle": "Access, export and deletion",
  "about.privacyRightsBody":
    "Because data is local, you exercise access and deletion through the application and Windows. Use the Data tab to export or delete backups, or remove the local data folder. There is no server-side account to contact.",
  "about.privacySecurityTitle": "Security limits",
  "about.privacySecurityBody":
    "The database is not encrypted by the application and is not a tamper-evident evidence vault. Protect the Windows account, use full-disk encryption on portable devices and treat exports and backups as sensitive.",
  "about.privacyEffective": "Effective date",
  "about.privacyEffectiveBody": "25 December 2026.",
  "about.termsLicenseTitle": "Open-source license",
  "about.termsLicenseBody":
    "Sentinel Local is released under the MIT License. The source code and license are the authoritative terms for copying, modifying and redistributing the software. Third-party components keep their own licenses.",
  "about.termsLiabilityTitle": "Limitation of liability",
  "about.termsLiabilityBody":
    "To the maximum extent permitted by law, the contributors are not liable for indirect, incidental, special or consequential damages, or for loss of data, profits or business arising from use of the application. Nothing excludes liability that cannot be excluded by law.",
  "about.adminTitle": "Administrator guide",
  "about.adminIntro":
    "A short library for every part that needs elevation. Nothing below runs until you press the button and confirm.",
  "about.adminRestartTitle": "Restart as administrator",
  "about.adminRestartSummary": "Needed for Security/Sysmon channel reads and coverage changes.",
  "about.admin.restartTitle": "Restart as administrator",
  "about.admin.restartSummary": "Relaunch the current executable through the Windows UAC prompt.",
  "about.admin.restartStep1": "Press Restart as administrator here or in Settings.",
  "about.admin.restartStep2": "Approve the Windows UAC prompt.",
  "about.admin.restartStep3": "Return to this page and confirm the badge shows Elevated.",
  "about.admin.restartNote":
    "The app relaunches only its own executable. It does not accept a path, script or command from the WebView.",
  "about.admin.needsElevation": "Needs elevation",
  "about.admin.auditActive": "{count} active through Sentinel",
  "about.admin.securityTitle": "Security log read access",
  "about.admin.securitySummary": "Logon and audit events are hidden from standard users.",
  "about.admin.securityBody":
    "The Security channel is protected by Windows. Reading it needs an elevated session or membership in Event Log Readers.",
  "about.admin.securityStep1": "Restart Sentinel Local as administrator.",
  "about.admin.securityStep2":
    "Open Data sources & health and confirm eventlog:Security is Healthy.",
  "about.admin.securityStep3":
    "If it stays Unauthorized, ask an administrator to add your account to Event Log Readers.",
  "about.admin.securityNote":
    "This guide does not change audit policy. It only explains read access.",
  "about.admin.sysmonTitle": "Sysmon channel",
  "about.admin.sysmonSummary": "The service may be running while its channel is unreadable.",
  "about.admin.sysmonBody":
    "Sysmon is managed separately from Sentinel. Do not install a second copy. The app only reads the Operational channel when Windows permits it.",
  "about.admin.sysmonStep1":
    "Confirm the Sysmon service and driver are already running (outside this app).",
  "about.admin.sysmonStep2":
    "Restart Sentinel Local as administrator so the channel can be opened.",
  "about.admin.sysmonStep3":
    "Open Health and confirm the Sysmon source is Healthy, then check Timeline.",
  "about.admin.sysmonNote":
    "Installing or reconfiguring Sysmon is a separate approval package and is not performed by the app.",
  "about.admin.taskTitle": "Task Scheduler Operational channel",
  "about.admin.taskSummary": "A small, reversible event-channel change.",
  "about.admin.taskBody":
    "This channel is often disabled by default. Enabling it lets Sentinel read scheduled-task operational events. It does not change Defender or Firewall.",
  "about.admin.taskStep1": "Open Settings → Coverage & approvals.",
  "about.admin.taskStep2": "Turn on Task Scheduler Operational channel.",
  "about.admin.taskStep3": "Type the exact phrase and confirm; verify in Health and Timeline.",
  "about.admin.rollbackHint": "Roll back with the matching phrase:",
  "about.admin.auditTitle": "Audit policy subcategories",
  "about.admin.auditSummary": "Enable only the minimum you need and watch volume.",
  "about.admin.auditBody":
    "These are the three optional subcategories exposed by the app. Each is separate, writes an auditpol backup first and is recorded locally. Process Creation and command-line capture are not exposed.",
  "about.admin.auditStep1": "Enable Logon first; it supports failed-logon detections.",
  "about.admin.auditStep2": "Enable Policy Change if you need audit-policy tampering evidence.",
  "about.admin.auditStep3":
    "Enable Sensitive Privilege Use only after reviewing volume and privacy.",
  "about.admin.auditStep4": "Verify in Health/Timeline and roll back each subcategory separately.",
  "about.admin.safety":
    "Sentinel never changes Defender, Firewall, UAC, Secure Boot or tamper protection. It does not install Sysmon or create services, tasks or startup entries.",
} as const;
