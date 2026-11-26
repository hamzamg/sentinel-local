import type { AlertStatus, Confidence, Severity } from "./common";

export interface ScoreContribution {
  label: string;
  points: number;
}

export interface AlertEvidence {
  evidenceKey: string;
  kind: string;
  summary: string;
  observedAt: string;
  refId: string | null;
  details: unknown;
}

export interface Alert {
  id: number;
  dedupKey: string;
  ruleId: string;
  ruleVersion: number;
  ruleName: string;
  title: string;
  severity: Severity;
  confidence: Confidence;
  score: number;
  status: AlertStatus;
  summary: string;
  whyFlagged: string;
  falsePositiveNotes: string;
  investigationSteps: string[];
  mitreAttack: string[];
  entityKey: string | null;
  firstSeen: string;
  lastSeen: string;
  evidenceCount: number;
  notes: string;
  scoreContributions: ScoreContribution[];
  evidence: AlertEvidence[];
  createdAt: string;
  updatedAt: string;
}

export interface AlertFilter {
  severity?: string | null;
  status?: string | null;
  ruleId?: string | null;
  search?: string | null;
  since?: string | null;
  limit?: number;
  offset?: number;
}
