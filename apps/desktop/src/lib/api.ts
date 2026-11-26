import { invoke } from "@tauri-apps/api/core";

export class ApiError extends Error {
  readonly code: string;

  constructor(message: string, code = "error") {
    super(message);
    this.name = "ApiError";
    this.code = code;
  }
}

export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    if (error && typeof error === "object" && "message" in error) {
      const payload = error as { message?: unknown; code?: unknown };
      throw new ApiError(String(payload.message ?? error), String(payload.code ?? "error"));
    }
    if (typeof error === "string") {
      throw new ApiError(error);
    }
    throw new ApiError(
      "The Tauri backend is unavailable. Start the application with `bun run tauri dev`.",
      "tauri_unavailable",
    );
  }
}

export function errorMessage(error: unknown): string {
  if (error instanceof ApiError) {
    return error.message;
  }
  if (error instanceof Error) {
    return error.message;
  }
  return String(error);
}
