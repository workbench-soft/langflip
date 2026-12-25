import { readFile } from "node:fs/promises";
import { expect } from "vitest";
import { openSettings, pickJapanese, saveWithKeyboard } from "./form-steps.ts";
import { test } from "./page.ts";

// The empty value follows the system language.
const languages = ["", "en", "ru", "de", "fr", "es", "zh", "ja", "ko", "nb"];

test.describe("Loaded settings", () => {
  test.beforeEach(async ({ page, settings }) => {
    await openSettings(page, settings);
  });
  test("offers each language in its own language", async ({ page }) => {
    const options = page.locator("#language option");
    expect(await options.count()).toBe(languages.length);
    for (const [index, code] of languages.entries()) {
      expect(await options.nth(index).getAttribute("value")).toBe(code);
      expect(await options.nth(index).getAttribute("lang")).toBe(code || null);
    }
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Japanese picked", () => {
  test.beforeEach(async ({ page, settings }) => {
    await pickJapanese(page, settings);
  });
  test("shows the picked language", async ({ page }) => {
    expect(await page.getByLabel("Language", { exact: true }).inputValue()).toBe("ja");
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Saved with the keyboard", () => {
  test.beforeEach(async ({ page, settings }) => {
    await saveWithKeyboard(page, settings);
  });
  test("keeps the focus on Save and writes the file", async ({ page, settings }) => {
    expect(await page.locator("#save:focus").count()).toBe(1);
    expect(await readFile(settings.file, "utf8")).toMatch(/keptword/);
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});
