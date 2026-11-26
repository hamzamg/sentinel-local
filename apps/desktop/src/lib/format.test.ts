import { describe, expect, it } from "vitest";

import {
  basename,
  formatBytes,
  formatDuration,
  formatPort,
  levelKey,
  percent,
  severityKey,
  severityRank,
  shorten,
} from "./format";

describe("format helpers", () => {
  it("formats byte sizes without negative values", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(1024)).toBe("1.0 KiB");
    expect(formatBytes(1024 * 1024)).toBe("1.0 MiB");
    expect(formatBytes(-10)).toBe("0 B");
  });

  it("formats durations", () => {
    expect(formatDuration(60)).toBe("1m");
    expect(formatDuration(3_900)).toBe("1h 5m");
    expect(formatDuration(90_000)).toBe("1d 1h");
    expect(formatDuration(-1)).toBe("—");
  });

  it("computes bounded percentages", () => {
    expect(percent(5, 10)).toBe(50);
    expect(percent(0, 0)).toBe(0);
    expect(percent(20, 10)).toBe(100);
  });

  it("maps levels to translation keys", () => {
    expect(levelKey("Warning")).toBe("level.warning");
    expect(levelKey("unknown")).toBe("level.information");
    expect(levelKey("critical")).toBe("level.critical");
  });

  it("maps severity and ranks", () => {
    expect(severityKey("high")).toBe("severity.high");
    expect(severityRank("critical")).toBe(4);
    expect(severityRank("informational")).toBe(0);
  });

  it("shortens and basenames paths", () => {
    expect(basename("C:\\Users\\a\\AppData\\Local\\Temp\\x.exe")).toBe("x.exe");
    expect(basename(null)).toBe("—");
    expect(shorten("abcdef", 4)).toBe("abc…");
    expect(shorten("abc", 4)).toBe("abc");
  });

  it("formats ports", () => {
    expect(formatPort(443)).toBe("443");
    expect(formatPort(0)).toBe("—");
    expect(formatPort(null)).toBe("—");
  });
});
