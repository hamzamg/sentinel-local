import type { BaselineSummary } from "./baseline";
import type { EventRecord } from "./events";
import type { SeverityCounts, SourceHealth } from "./health";
import type { DefenderStatus, FirewallProfile, SystemStatus } from "./system";

export interface Overview {
  monitoringEnabled: boolean;
  collectedAt: string;
  system: SystemStatus | null;
  defender: DefenderStatus | null;
  firewalls: FirewallProfile[];
  health: SourceHealth[];
  processCount: number;
  connectionCount: number;
  listeningCount: number;
  serviceCount: number;
  startupCount: number;
  taskCount: number;
  driverCount: number;
  newServices: number;
  newStartupEntries: number;
  newTasks: number;
  newDrivers: number;
  alerts: SeverityCounts;
  baseline: BaselineSummary | null;
  recentEvents: EventRecord[];
  sysmonPresent: boolean;
  eventGapCount: number;
  droppedEvents: number;
}
