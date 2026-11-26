import type { PathScope } from "./common";

export interface NetworkConnection {
  identity: string;
  pid: number;
  processName: string | null;
  imagePath: string | null;
  protocol: "tcp" | "udp";
  localAddress: string;
  localPort: number;
  remoteAddress: string | null;
  remotePort: number | null;
  state: string;
  firstSeen: string;
  lastSeen: string;
  sessionCount: number;
  pathScope: PathScope;
  isExternal: boolean;
}
