export const MOCK_INVOKE = `
  (() => {
    const now = new Date().toISOString();
    const settings = {
      monitoringEnabled: true,
      notificationsEnabled: true,
      notificationMinSeverity: "high",
      retentionDays: 30,
      processIntervalSeconds: 20,
      networkIntervalSeconds: 20,
      serviceIntervalSeconds: 300,
      persistenceIntervalSeconds: 300,
      defenderIntervalSeconds: 300,
      eventPollSeconds: 10,
      reportsEnabled: true,
      launchAtLogin: false
    };
    const system = {
      osName: "Windows 11 Pro",
      displayVersion: "24H2",
      build: "26300",
      architecture: "x86_64",
      uptimeSeconds: 3600,
      user: "TEST\\\\local",
      isAdmin: false,
      secureBoot: true,
      uacEnabled: true,
      sysmonPresent: false,
      securityLogReadable: false,
      timezone: "UTC",
      collectedAt: now
    };
    const defender = {
      available: true,
      runningMode: "Normal",
      antivirusEnabled: true,
      realTimeProtectionEnabled: true,
      behaviorMonitoringEnabled: true,
      tamperProtected: true,
      signatureVersion: "1.0.0.0",
      signatureAgeDays: 0,
      quickScanAgeDays: 1,
      lastQuickScan: now,
      lastFullScan: null,
      cloudBlockLevel: 2,
      mapsReporting: 2,
      puaProtection: 1,
      controlledFolderAccess: 0,
      asrRuleCount: 0,
      exclusionPathCount: 0,
      exclusionExtensionCount: 0,
      exclusionProcessCount: 0,
      threats: [],
      detectionsCount: 0,
      collectedAt: now,
      error: null
    };
    const source = {
      source: "processes",
      state: "healthy",
      lastAttempt: now,
      lastSuccess: now,
      lastError: null,
      consecutiveFailures: 0,
      coverageNote: "Snapshot coverage",
      droppedEvents: 0
    };
    const paged = { items: [], total: 0, offset: 0, limit: 100 };
    const alert = {
      id: 42,
      dedupKey: "test-alert",
      ruleId: "SL-0001",
      ruleVersion: 1,
      ruleName: "Unsigned process in a user-writable path",
      title: "Unsigned process in a user-writable path",
      severity: "high",
      confidence: "medium",
      score: 72,
      status: "new",
      summary: "A harmless fixture process matched this rule.",
      whyFlagged: "The image path is user-writable and the signature is not valid.",
      falsePositiveNotes: "Portable tools can be unsigned.",
      investigationSteps: ["Confirm the file origin", "Check parent process"],
      mitreAttack: ["T1204"],
      entityKey: "test-entity",
      firstSeen: now,
      lastSeen: now,
      evidenceCount: 1,
      notes: "",
      scoreContributions: [{ label: "base score", points: 60 }],
      evidence: [{
        evidenceKey: "evidence-1",
        kind: "process",
        summary: "Process observed",
        observedAt: now,
        refId: null,
        details: {}
      }],
      createdAt: now,
      updatedAt: now
    };
    const responses = {
      get_bootstrap: {
        appVersion: "0.1.0",
        dataDir: "C:\\\\Users\\\\Test\\\\AppData\\\\Local\\\\local.sentinel.monitor",
        databasePath: "C:\\\\Users\\\\Test\\\\AppData\\\\Local\\\\local.sentinel.monitor\\\\sentinel.db",
        reportsDir: "C:\\\\Users\\\\Test\\\\AppData\\\\Local\\\\local.sentinel.monitor\\\\reports",
        exportsDir: "C:\\\\Users\\\\Test\\\\AppData\\\\Local\\\\local.sentinel.monitor\\\\exports",
        logsDir: "C:\\\\Users\\\\Test\\\\AppData\\\\Local\\\\local.sentinel.monitor\\\\logs",
        settings,
        monitoringEnabled: true,
        sysmonPresent: false,
        securityLogReadable: false,
        ruleCount: 12,
        baseline: {
          id: 1,
          version: 1,
          label: "Initial",
          status: "Unreviewed",
          createdAt: now,
          itemCount: 12,
          unreviewedCount: 12,
          trustedCount: 0
        },
        osName: "Windows 11 Pro",
        isAdmin: false
      },
      get_overview: {
        monitoringEnabled: true,
        collectedAt: now,
        system,
        defender,
        firewalls: [{ name: "Domain", enabled: true, defaultInboundAction: "Block", defaultOutboundAction: "Allow" }],
        health: [source],
        processCount: 276,
        connectionCount: 111,
        listeningCount: 27,
        serviceCount: 309,
        startupCount: 19,
        taskCount: 14,
        driverCount: 192,
        newServices: 0,
        newStartupEntries: 0,
        newTasks: 0,
        newDrivers: 0,
        alerts: { informational: 0, low: 0, medium: 0, high: 1, critical: 0 },
        baseline: null,
        recentEvents: [],
        sysmonPresent: false,
        eventGapCount: 0,
        droppedEvents: 0
      },
      get_health: {
        sources: [source],
        checkpoints: [],
        eventGapCount: 0,
        droppedEvents: 0,
        sysmonPresent: false,
        securityLogReadable: false,
        rulesLoaded: 12,
        system,
        databasePath: "C:\\\\Users\\\\Test\\\\local.sentinel.monitor\\\\sentinel.db",
        databaseIntegrity: "ok"
      },
      get_settings: settings,
      get_alert: alert,
      list_alerts: { ...paged, items: [alert], total: 1 },
      list_investigations: [alert],
      list_reports: [{
        kind: "daily",
        period: "2026-11-24",
        path: "C:\\\\Users\\\\Test\\\\AppData\\\\Local\\\\local.sentinel.monitor\\\\reports\\\\daily-2026-11-24.md",
        title: "Daily report",
        generatedAt: now,
        sizeBytes: 1024
      }],
      read_report: {
        path: "C:\\\\Users\\\\Test\\\\AppData\\\\Local\\\\local.sentinel.monitor\\\\reports\\\\daily-2026-11-24.md",
        period: "2026-11-24",
        content: "# Daily report\\n\\n| Item | Count |\\n|---|---|\\n| Alerts | 1 |\\n\\n- Reviewed baseline\\n- No response actions"
      },
      list_event_kinds: [],
      list_trusted_items: [],
      get_rules: [{
        id: "SL-0001",
        name: "New executable from a user-writable path",
        severity: "medium",
        enabled: "true",
        path: "C:\\\\Users\\\\Test\\\\AppData\\\\Local\\\\local.sentinel.monitor\\\\rules\\\\SL-0001-user-writable-process.toml",
        description: "Fixture rule"
      }],
      get_audit_log: [],
      get_baseline: paged,
      list_coverage_actions: [],
      list_backups: [],
      export_diagnostics: { path: "C:\\\\Users\\\\Test\\diag.json", sizeBytes: 512 },
      restore_backup: null,
      get_coverage_status: [],
      list_coverage_history: [],
      set_rule_enabled: 12,
      restart_as_admin: null,
      apply_coverage_action: {
        action: "task_scheduler",
        enabled: true,
        appliedAt: now,
        detail: null
      }
    };
    window.__TAURI_INTERNALS__ = {
      invoke: async (command) => responses[command] ?? paged
    };
  })();
`;
