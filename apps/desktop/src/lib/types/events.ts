export interface EventRecord {
  eventKey: string;
  timestamp: string;
  channel: string;
  provider: string;
  eventId: number;
  level: string;
  kind: string;
  summary: string;
  source: string;
  entityKey: string | null;
  processId: number | null;
  processGuid: string | null;
  imagePath: string | null;
  user: string | null;
  remoteAddress: string | null;
  remotePort: number | null;
  account: string | null;
  fields: Record<string, string>;
  confidenceNote: string | null;
}

export interface EventFilter {
  search?: string | null;
  kind?: string | null;
  channel?: string | null;
  level?: string | null;
  since?: string | null;
  until?: string | null;
  limit?: number;
  offset?: number;
}
