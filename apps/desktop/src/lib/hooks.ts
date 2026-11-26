import { useCallback, useEffect, useRef, useState } from "react";

import { ApiError, call } from "./api";

export interface PollState<T> {
  data: T | null;
  error: ApiError | null;
  loading: boolean;
  refresh: () => void;
}

export function usePoll<T>(
  command: string,
  args: Record<string, unknown> | undefined,
  intervalMs = 10_000,
  enabled = true,
): PollState<T> {
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<ApiError | null>(null);
  const [loading, setLoading] = useState(enabled);
  const [revision, setRevision] = useState(0);
  const argsRef = useRef(args);
  argsRef.current = args;
  const argsKey = JSON.stringify(args ?? {});

  const refresh = useCallback(() => setRevision((value) => value + 1), []);

  useEffect(() => {
    // These values are render triggers even though they are not read in the
    // effect body: args changes must start a new request, and refresh increments
    // revision to force a manual reload.
    void argsKey;
    void revision;
    if (!enabled) {
      setLoading(false);
      return;
    }
    let active = true;
    let timer: ReturnType<typeof setInterval> | undefined;

    const load = async () => {
      try {
        const result = await call<T>(command, argsRef.current);
        if (active) {
          setData(result);
          setError(null);
        }
      } catch (caught) {
        if (active) {
          setError(
            caught instanceof ApiError
              ? caught
              : new ApiError(caught instanceof Error ? caught.message : String(caught)),
          );
        }
      } finally {
        if (active) {
          setLoading(false);
        }
      }
    };

    void load();
    if (intervalMs > 0) {
      timer = setInterval(load, intervalMs);
    }
    return () => {
      active = false;
      if (timer) {
        clearInterval(timer);
      }
    };
  }, [command, argsKey, intervalMs, revision, enabled]);

  return { data, error, loading, refresh };
}

export function useDebouncedValue<T>(value: T, delayMs = 250): T {
  const [debounced, setDebounced] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => setDebounced(value), delayMs);
    return () => clearTimeout(timer);
  }, [value, delayMs]);
  return debounced;
}

/** Shared pagination state with the page-size choices used by every table. */
export function usePagedState(initialLimit = 20) {
  const [limit, setLimit] = useState(initialLimit);
  const [offset, setOffset] = useState(0);
  const changeLimit = useCallback((value: number) => {
    setLimit(value);
    setOffset(0);
  }, []);
  return { limit, offset, setOffset, changeLimit };
}
