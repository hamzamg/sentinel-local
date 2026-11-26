export type Severity = "informational" | "low" | "medium" | "high" | "critical";

export type Confidence = "low" | "medium" | "high";

export type HealthState =
  | "starting"
  | "healthy"
  | "degraded"
  | "unauthorized"
  | "disabled"
  | "unavailable"
  | "error";

export type SignatureStatus = "valid" | "unsigned" | "invalid" | "unknown";

export type PathScope =
  | "windows"
  | "program_files"
  | "driver_store"
  | "user_profile"
  | "temp"
  | "appdata"
  | "downloads"
  | "public"
  | "programdata"
  | "other";

export type AlertStatus = "new" | "acknowledged" | "investigating" | "resolved" | "false_positive";

export type Page =
  | "overview"
  | "processes"
  | "network"
  | "services"
  | "startup"
  | "tasks"
  | "drivers"
  | "timeline"
  | "alerts"
  | "investigations"
  | "reports"
  | "health"
  | "settings"
  | "about";

export interface Paged<T> {
  items: T[];
  total: number;
  offset: number;
  limit: number;
}
