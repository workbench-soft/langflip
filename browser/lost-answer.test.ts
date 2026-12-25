import { readFile } from "node:fs/promises";
import { expect } from "vitest";
import { test } from "./network-page.ts";
import { loseAnswer, reloadAfterLoss } from "./network-steps.ts";

const words = "committed-but-unconfirmed";

test.describe("Lost answer to a save", () => {
  test.beforeEach(async ({ page, settings, network }) => {
    await loseAnswer(page, settings, network);
  });
  test("keeps the draft that the file already holds", async ({ page, settings }) => {
    expect(await page.getByLabel("Words to keep as typed", { exact: true }).inputValue()).toBe(
      words,
    );
    expect(await readFile(settings.file, "utf8")).toMatch(/committed-but-unconfirmed/);
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Reloaded after a lost answer", () => {
  test.beforeEach(async ({ page, settings, network }) => {
    await reloadAfterLoss(page, settings, network);
  });
  test("shows the saved words", async ({ page }) => {
    expect(await page.getByLabel("Words to keep as typed", { exact: true }).inputValue()).toBe(
      words,
    );
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});
