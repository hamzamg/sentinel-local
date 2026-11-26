import { describe, expect, it } from "vitest";

import { ar } from "../i18n/ar";
import { en } from "../i18n/en";
import { parseHash } from "./router";

describe("hash router", () => {
  it("falls back to overview for empty or unknown routes", () => {
    expect(parseHash("")).toEqual({ page: "overview" });
    expect(parseHash("#/unknown")).toEqual({ page: "overview" });
  });

  it("parses page and detail routes", () => {
    expect(parseHash("#/alerts/42")).toEqual({ page: "alerts", id: "42" });
    expect(parseHash("#/processes")).toEqual({ page: "processes", id: undefined });
  });
});

describe("translation dictionaries", () => {
  it("have the same keys", () => {
    expect(Object.keys(ar).sort()).toEqual(Object.keys(en).sort());
  });

  it("do not contain empty English values", () => {
    for (const [key, value] of Object.entries(en)) {
      expect(value.trim(), key).not.toBe("");
    }
  });
});
