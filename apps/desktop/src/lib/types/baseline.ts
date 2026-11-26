export interface BaselineSummary {
  id: number;
  version: number;
  label: string;
  status: string;
  createdAt: string;
  itemCount: number;
  unreviewedCount: number;
  trustedCount: number;
}

export interface BaselineItem {
  id: number;
  baselineId: number;
  itemType: string;
  itemKey: string;
  displayName: string;
  details: unknown;
  state: string;
  firstSeen: string;
  lastSeen: string;
}

export interface TrustedItem {
  id: number;
  itemType: string;
  itemKey: string;
  reason: string;
  trustedAt: string;
  expiresAt: string | null;
}
