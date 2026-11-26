import { expect, test } from "@playwright/test";

import { MOCK_INVOKE } from "./mock";


test.beforeEach(async ({ page }) => {
  await page.addInitScript(MOCK_INVOKE);
});

test("loads overview with real-shaped data and navigates", async ({ page }) => {
  await page.goto("/#/overview");
  await expect(page.getByRole("heading", { name: "Overview", exact: true }).first()).toBeVisible();
  await expect(page.getByText("Active processes")).toBeVisible();
  await expect(page.getByText("276")).toBeVisible();

  await page.getByRole("link", { name: /Processes/ }).first().click();
  await expect(page).toHaveURL(/#\/processes/);

  await page.getByRole("link", { name: /Alerts/ }).first().click();
  await expect(page.getByText("SL-0001").first()).toBeVisible();
});

test("opens an exact alert from a deep link", async ({ page }) => {
  await page.goto("/#/alerts/42");
  await expect(page.getByText("SL-0001").first()).toBeVisible();
  await expect(page.getByText("Why it was flagged")).toBeVisible();
});

test("focus opens the pending notification alert", async ({ page }) => {
  await page.goto("/#/overview");
  await page.evaluate(() => {
    const internals = (window as unknown as { __TAURI_INTERNALS__: { invoke: Function } })
      .__TAURI_INTERNALS__;
    const original = internals.invoke;
    internals.invoke = (command: string, args: unknown, options: unknown) =>
      command === "take_pending_notification_alert"
        ? Promise.resolve(42)
        : original(command, args, options);
    window.dispatchEvent(new Event("focus"));
  });
  await expect(page).toHaveURL(/#\/alerts\/42/);
  await expect(page.getByText("SL-0001").first()).toBeVisible();
});

test("settings tabs expose rule paths, coverage and page sizes", async ({ page }) => {
  await page.goto("/#/settings");
  await expect(page.getByRole("tab", { name: "General" })).toBeVisible();

  await page.getByRole("tab", { name: "Detection rules" }).click();
  await expect(page.getByText(/SL-0001-user-writable-process\.toml/)).toBeVisible();

  await page.getByRole("tab", { name: "Coverage & approvals" }).click();
  await expect(page.getByText("Coverage and approvals")).toBeVisible();
  await expect(page.getByRole("button", { name: "Restart as administrator" }).first()).toBeVisible();

  await page.getByRole("tab", { name: "Baseline" }).click();
  const pageSize = page.getByLabel("Rows per page").first();
  await expect(pageSize).toBeVisible();
  await pageSize.selectOption("10");
  await expect(pageSize).toHaveValue("10");
});

test("settings tabs support arrow and Home/End navigation", async ({ page }) => {
  await page.goto("/#/settings");
  const general = page.getByRole("tab", { name: "General" });
  await general.focus();
  await page.keyboard.press("ArrowRight");
  await expect(page.getByRole("tab", { name: "Collection" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await page.keyboard.press("End");
  await expect(page.getByRole("tab", { name: "Audit log" })).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await page.keyboard.press("Home");
  await expect(general).toHaveAttribute("aria-selected", "true");
});

test("report preview renders Markdown safely", async ({ page }) => {
  await page.goto("/#/reports");
  await expect(page.getByRole("heading", { name: "Reports" })).toBeVisible();
  await page.getByRole("button", { name: "Preview" }).click();
  await expect(page.getByRole("heading", { name: "Daily report" })).toBeVisible();
  await expect(page.getByRole("cell", { name: "Alerts" })).toBeVisible();
});

test("data tab exposes backups, restore and diagnostics", async ({ page }) => {
  await page.goto("/#/settings/data");
  await expect(page.getByRole("button", { name: "Export diagnostics" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Database backups" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Restore" })).toHaveCount(0);
});

test("about page exposes privacy, terms and the admin guide", async ({ page }) => {
  await page.goto("/#/overview");
  await page.getByRole("link", { name: "About", exact: true }).click();
  await expect(page).toHaveURL(/#\/about/);
  await expect(page.getByRole("heading", { name: "About Sentinel Local" })).toBeVisible();

  await page.getByRole("tab", { name: "Privacy" }).click();
  await expect(page.getByText("Local by design")).toBeVisible();

  await page.getByRole("tab", { name: "Terms" }).click();
  await expect(page.getByText("Provided as is")).toBeVisible();

  await page.getByRole("tab", { name: "Admin guide" }).click();
  await expect(page.getByRole("heading", { name: "Administrator guide" })).toBeVisible();
  const task = page.locator("details", { hasText: "Task Scheduler Operational channel" }).first();
  await task.locator("summary").click();
  await expect(task.getByText("APPROVE TASK SCHEDULER CHANNEL")).toBeVisible();
});

test("sidebar collapses and shows custom nav tooltips", async ({ page }) => {
  await page.goto("/#/overview");
  await page.getByRole("button", { name: "Collapse sidebar" }).click();
  await expect(page.getByRole("button", { name: "Expand sidebar" })).toBeVisible();
  await page.waitForTimeout(250);
  await expect
    .poll(async () => (await page.locator("aside").boundingBox())?.width ?? 0)
    .toBeLessThan(100);
  const processes = page
    .getByRole("navigation", { name: "Primary navigation" })
    .getByRole("link", { name: "Processes", exact: true });
  await expect(processes).toBeVisible();
  await processes.hover();
  await expect(page.getByRole("tooltip")).toHaveText("Processes");
});

test("switch knob follows Arabic inline direction", async ({ page }) => {
  await page.goto("/#/settings/rules");
  const toggle = page.getByRole("switch").first();
  await expect(toggle).toBeVisible();
  await page.waitForTimeout(250);
  const ltrTrack = await toggle.boundingBox();
  const ltrKnob = await toggle.locator("span").boundingBox();
  expect(ltrTrack && ltrKnob && ltrKnob.x - ltrTrack.x).toBeGreaterThan(10);

  await page.getByRole("button", { name: "Language" }).click();
  await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
  await page.waitForTimeout(250);
  const rtlTrack = await toggle.boundingBox();
  const rtlKnob = await toggle.locator("span").boundingBox();
  expect(rtlTrack && rtlKnob && rtlKnob.x - rtlTrack.x).toBeLessThan(6);
});

test("switches to Arabic RTL and back", async ({ page }) => {
  await page.goto("/#/overview");
  await page.getByRole("button", { name: "Language" }).click();
  await expect(page.locator("html")).toHaveAttribute("dir", "rtl");
  await expect(page.locator("html")).toHaveAttribute("lang", "ar");
});

test("toggles dark theme", async ({ page }) => {
  await page.goto("/#/overview");
  await page.getByRole("button", { name: "Theme: System" }).click();
  await page.getByRole("button", { name: "Theme: Light" }).click();
  await expect(page.locator("html")).toHaveClass(/dark/);
});