import type { BaselineSummary } from "./baseline";
import type { Severity } from "./common";

export interface AppSettings {
  monitoringEnabled: boolean;
  notificationsEnabled: boolean;
  notificationMinSeverity: Severity;
  retentionDays: number;
  processIntervalSeconds: number;
  networkIntervalSeconds: number;
  serviceIntervalSeconds: number;
  persistenceIntervalSeconds: number;
  defenderIntervalSeconds: number;
  eventPollSeconds: number;
  reportsEnabled: boolean;
  launchAtLogin: boolean;
}

export interface Bootstrap {
  appVersion: string;
  dataDir: string;
  databasePath: string;
  reportsDir: string;
  exportsDir: string;
  logsDir: string;
  settings: AppSettings;
  monitoringEnabled: boolean;
  sysmonPresent: boolean;
  securityLogReadable: boolean;
  ruleCount: number;
  baseline: BaselineSummary | null;
  osName: string | null;
  isAdmin: boolean;
}
