import { describe, expect, it } from "vitest";

import { ar } from "./ar";
import { en } from "./en";

describe("translations", () => {
  it("keeps English and Arabic key sets identical", () => {
    expect(Object.keys(ar).sort()).toEqual(Object.keys(en).sort());
  });

  it("does not contain empty values", () => {
    for (const dictionary of [en, ar]) {
      for (const [key, value] of Object.entries(dictionary)) {
        expect(value.trim(), key).not.toBe("");
      }
    }
  });
});
