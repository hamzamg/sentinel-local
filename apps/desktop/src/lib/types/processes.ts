import type { Alert } from "./alerts";
import type { PathScope } from "./common";
import type { NetworkConnection } from "./network";
import type { SignatureInfo } from "./system";

export interface ProcessInfo {
  identity: string;
  pid: number;
  parentPid: number | null;
  name: string;
  imagePath: string | null;
  user: string | null;
  sessionId: number | null;
  creationTime: string | null;
  commandLine: string | null;
  signature: SignatureInfo;
  sha256: string | null;
  firstSeen: string;
  lastSeen: string;
  pathScope: PathScope;
  isNew: boolean;
}

export interface ProcessDetail {
  process: ProcessInfo;
  network: NetworkConnection[];
  alerts: Alert[];
}
