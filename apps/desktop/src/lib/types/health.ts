import type { HealthState } from "./common";
import type { DefenderStatus, FirewallProfile, SystemStatus } from "./system";

export interface SourceHealth {
  source: string;
  state: HealthState;
  lastAttempt: string | null;
  lastSuccess: string | null;
  lastError: string | null;
  consecutiveFailures: number;
  coverageNote: string;
  droppedEvents: number;
}

export interface SeverityCounts {
  informational: number;
  low: number;
  medium: number;
  high: number;
  critical: number;
}

export interface CheckpointView {
  source: string;
  checkpoint: string | null;
  gapCount: number;
  lastGapDetail: string | null;
}

export interface HealthView {
  sources: SourceHealth[];
  checkpoints: CheckpointView[];
  eventGapCount: number;
  droppedEvents: number;
  sysmonPresent: boolean;
  securityLogReadable: boolean;
  rulesLoaded: number;
  system: SystemStatus | null;
  databasePath: string;
  databaseIntegrity: string | null;
}

export interface SystemView {
  system: SystemStatus | null;
  defender: DefenderStatus | null;
  firewalls: FirewallProfile[];
}
