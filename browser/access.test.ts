import { expect } from "vitest";
import {
  denyAccess,
  grantAccessibility,
  grantMonitoring,
  becomeReady,
  reloadWithAccess,
} from "./access-steps.ts";
import { test } from "./access-page.ts";

const draft = "keep this draft";

test.describe("Missing Accessibility access", () => {
  test.beforeEach(async ({ page, settings, access }) => {
    await denyAccess(page, settings);
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Missing Input Monitoring access", () => {
  test.beforeEach(async ({ page, settings, access }) => {
    await grantAccessibility(page, settings, access);
  });
  test("keeps the draft", async ({ page }) => {
    expect(await page.getByLabel("Words to keep as typed", { exact: true }).inputValue()).toBe(
      draft,
    );
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Access granted while the keyboard hook retries", () => {
  test.beforeEach(async ({ page, settings, access }) => {
    await grantMonitoring(page, settings, access);
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Keyboard access ready", () => {
  test.beforeEach(async ({ page, settings, access }) => {
    await becomeReady(page, settings, access);
  });
  test("keeps the draft", async ({ page }) => {
    expect(await page.getByLabel("Words to keep as typed", { exact: true }).inputValue()).toBe(
      draft,
    );
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Reloaded with keyboard access", () => {
  test.beforeEach(async ({ page, settings, access }) => {
    await reloadWithAccess(page, settings, access);
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});
