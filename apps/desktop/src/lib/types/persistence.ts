import type { SignatureInfo } from "./system";

export interface ServiceInfo {
  name: string;
  displayName: string;
  state: string;
  startMode: string;
  account: string;
  imagePath: string | null;
  commandLine: string | null;
  signature: SignatureInfo;
  firstSeen: string;
  lastSeen: string;
  isNew: boolean;
}

export interface ScheduledTaskInfo {
  taskKey: string;
  taskPath: string;
  taskName: string;
  state: string;
  author: string | null;
  principal: string | null;
  runLevel: string | null;
  actionPaths: string[];
  actionSummaries: string[];
  triggers: string[];
  lastRun: string | null;
  nextRun: string | null;
  lastResult: number | null;
  signature: SignatureInfo;
  firstSeen: string;
  lastSeen: string;
  isNew: boolean;
}

export interface StartupEntry {
  entryKey: string;
  name: string;
  location: string;
  source: string;
  targetPath: string | null;
  commandLine: string | null;
  signature: SignatureInfo;
  firstSeen: string;
  lastSeen: string;
  isNew: boolean;
}

export interface DriverInfo {
  name: string;
  displayName: string;
  state: string;
  startMode: string;
  imagePath: string | null;
  signature: SignatureInfo;
  firstSeen: string;
  lastSeen: string;
  isNew: boolean;
}
