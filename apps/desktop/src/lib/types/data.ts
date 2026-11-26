export interface BackupEntry {
  name: string;
  path: string;
  sizeBytes: number;
  modifiedAt: string;
}

export interface DiagnosticResult {
  path: string;
  sizeBytes: number;
}
