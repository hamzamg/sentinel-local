export interface ReportEntry {
  kind: string;
  period: string;
  path: string;
  title: string;
  generatedAt: string;
  sizeBytes: number;
}

export interface ReportContent {
  path: string;
  period: string;
  content: string;
}

export interface ExportPreview {
  filename: string;
  content: string;
}

export interface BackupResult {
  path: string;
  sizeBytes: number;
}

export interface AuditEntry {
  timestamp: string;
  actor: string;
  action: string;
  detail: string;
}

export interface RefreshSummary {
  eventRecords: number;
  completedAt: string;
}

export interface RuleSummary {
  id: string;
  name: string;
  severity: string;
  enabled: string;
  path: string;
  description: string;
}

export interface CoverageAction {
  action: string;
  enabled: boolean;
  appliedAt: string;
  detail: string | null;
}

export interface CoverageActionHistory {
  id: number;
  action: string;
  enabled: boolean;
  appliedAt: string;
  beforeState: string | null;
  afterState: string | null;
  backupPath: string | null;
  backupSha256: string | null;
  detail: string | null;
}

export interface CoverageStatus {
  action: string;
  enabled: boolean | null;
  detail: string;
}
