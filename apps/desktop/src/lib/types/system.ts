import type { SignatureStatus } from "./common";

export interface SignatureInfo {
  status: SignatureStatus;
  signer: string | null;
  checkedAt: string | null;
  error: string | null;
}

export interface SystemStatus {
  osName: string;
  displayVersion: string;
  build: string;
  architecture: string;
  uptimeSeconds: number;
  user: string;
  isAdmin: boolean;
  secureBoot: boolean | null;
  uacEnabled: boolean | null;
  sysmonPresent: boolean;
  securityLogReadable: boolean;
  timezone: string;
  collectedAt: string;
}

export interface DefenderThreat {
  name: string;
  severityId: number | null;
  isActive: boolean;
  didExecute: boolean;
  lastDetection: string | null;
}

export interface DefenderStatus {
  available: boolean;
  runningMode: string;
  antivirusEnabled: boolean;
  realTimeProtectionEnabled: boolean;
  behaviorMonitoringEnabled: boolean;
  tamperProtected: boolean;
  signatureVersion: string;
  signatureAgeDays: number;
  quickScanAgeDays: number;
  lastQuickScan: string | null;
  lastFullScan: string | null;
  cloudBlockLevel: number;
  mapsReporting: number;
  puaProtection: number;
  controlledFolderAccess: number;
  asrRuleCount: number;
  exclusionPathCount: number;
  exclusionExtensionCount: number;
  exclusionProcessCount: number;
  threats: DefenderThreat[];
  detectionsCount: number;
  collectedAt: string;
  error: string | null;
}

export interface FirewallProfile {
  name: string;
  enabled: boolean;
  defaultInboundAction: string;
  defaultOutboundAction: string;
}
