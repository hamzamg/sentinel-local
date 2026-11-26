pub(super) struct CoverageSpec {
    pub(super) action: &'static str,
    pub(super) approve: &'static str,
    pub(super) rollback: &'static str,
    pub(super) tool: &'static str,
    pub(super) query_args: &'static [&'static str],
    pub(super) enable_args: &'static [&'static str],
    pub(super) disable_args: &'static [&'static str],
    pub(super) audit_backup: bool,
}

pub(super) const COVERAGE_SPECS: &[CoverageSpec] = &[
    CoverageSpec {
        action: "task_scheduler",
        approve: "APPROVE TASK SCHEDULER CHANNEL",
        rollback: "ROLLBACK TASK SCHEDULER CHANNEL",
        tool: "wevtutil.exe",
        query_args: &["gl", "Microsoft-Windows-TaskScheduler/Operational"],
        enable_args: &[
            "sl",
            "Microsoft-Windows-TaskScheduler/Operational",
            "/e:true",
        ],
        disable_args: &[
            "sl",
            "Microsoft-Windows-TaskScheduler/Operational",
            "/e:false",
        ],
        audit_backup: false,
    },
    CoverageSpec {
        action: "audit_logon",
        approve: "APPROVE AUDIT LOGON",
        rollback: "ROLLBACK AUDIT LOGON",
        tool: "auditpol.exe",
        query_args: &["/get", "/subcategory:Logon"],
        enable_args: &[
            "/set",
            "/subcategory:Logon",
            "/success:enable",
            "/failure:enable",
        ],
        disable_args: &[
            "/set",
            "/subcategory:Logon",
            "/success:disable",
            "/failure:disable",
        ],
        audit_backup: true,
    },
    CoverageSpec {
        action: "audit_policy_change",
        approve: "APPROVE AUDIT POLICY CHANGE",
        rollback: "ROLLBACK AUDIT POLICY CHANGE",
        tool: "auditpol.exe",
        query_args: &["/get", "/subcategory:Audit Policy Change"],
        enable_args: &[
            "/set",
            "/subcategory:Audit Policy Change",
            "/success:enable",
            "/failure:enable",
        ],
        disable_args: &[
            "/set",
            "/subcategory:Audit Policy Change",
            "/success:disable",
            "/failure:disable",
        ],
        audit_backup: true,
    },
    CoverageSpec {
        action: "audit_privilege_use",
        approve: "APPROVE AUDIT PRIVILEGE USE",
        rollback: "ROLLBACK AUDIT PRIVILEGE USE",
        tool: "auditpol.exe",
        query_args: &["/get", "/subcategory:Sensitive Privilege Use"],
        enable_args: &[
            "/set",
            "/subcategory:Sensitive Privilege Use",
            "/success:enable",
        ],
        disable_args: &[
            "/set",
            "/subcategory:Sensitive Privilege Use",
            "/success:disable",
            "/failure:disable",
        ],
        audit_backup: true,
    },
];

pub(super) fn coverage_spec(action: &str) -> Option<&'static CoverageSpec> {
    COVERAGE_SPECS.iter().find(|spec| spec.action == action)
}
