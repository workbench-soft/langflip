import { readFile } from "node:fs/promises";
import { expect } from "vitest";
import { conflictWithOutsideEdit, reloadAfterConflict, saveAfterReload } from "./form-steps.ts";
import { test } from "./page.ts";

test.describe("Settings changed outside during a draft", () => {
  test.beforeEach(async ({ page, settings }) => {
    await conflictWithOutsideEdit(page, settings);
  });
  test("keeps the draft and the outside edit", async ({ page, settings }) => {
    expect(await page.getByLabel("Words to keep as typed", { exact: true }).inputValue()).toBe(
      "mydraft",
    );
    expect(await readFile(settings.file, "utf8")).toMatch(/external/);
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Reloaded after a conflict", () => {
  test.beforeEach(async ({ page, settings }) => {
    await reloadAfterConflict(page, settings);
  });
  test("shows the outside edit", async ({ page }) => {
    expect(await page.getByLabel("Words to keep as typed", { exact: true }).inputValue()).toBe(
      "external",
    );
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Saved after a reload", () => {
  test.beforeEach(async ({ page, settings }) => {
    await saveAfterReload(page, settings);
  });
  test("writes the new words", async ({ settings }) => {
    expect(await readFile(settings.file, "utf8")).toMatch(/recovered/);
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});
