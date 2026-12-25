import { expect } from "vitest";
import { openInvalidFile, repairFile } from "./form-steps.ts";
import { test } from "./page.ts";

test.describe("Invalid settings file", () => {
  test.beforeEach(async ({ page, settings }) => {
    await openInvalidFile(page, settings);
  });
  test("closes Save", async ({ page }) => {
    expect(await page.getByRole("button", { name: "Save changes", exact: true }).isDisabled()).toBe(
      true,
    );
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Repaired settings file", () => {
  test.beforeEach(async ({ page, settings }) => {
    await repairFile(page, settings);
  });
  test("opens Save and keeps the value of the file", async ({ page }) => {
    const enabled = page.getByLabel("Automatically fix keyboard layout", { exact: true });
    expect(await page.getByRole("button", { name: "Save changes", exact: true }).isEnabled()).toBe(
      true,
    );
    expect(await enabled.isChecked()).toBe(false);
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});
