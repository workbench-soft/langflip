import { expect } from "vitest";
import { test } from "./network-page.ts";
import { failLoad, loadAgain, failSave, holdSave } from "./network-steps.ts";

test.describe("Settings that did not load", () => {
  test.beforeEach(async ({ page, settings, network }) => {
    await failLoad(page, settings, network);
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Settings loaded on the second try", () => {
  test.beforeEach(async ({ page, settings, network }) => {
    await loadAgain(page, settings, network);
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Failed save", () => {
  test.beforeEach(async ({ page, settings, network }) => {
    await failSave(page, settings, network);
  });
  test("keeps the draft", async ({ page }) => {
    expect(await page.getByLabel("Words to keep as typed", { exact: true }).inputValue()).toBe(
      "recoverable",
    );
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});

test.describe("Pending save", () => {
  test.beforeEach(async ({ page, settings, network }) => {
    await holdSave(page, settings, network);
  });
  test("closes Save and sends one write", async ({ page, network }) => {
    expect(await page.getByRole("button", { name: "Save changes", exact: true }).isDisabled()).toBe(
      true,
    );
    expect(network.writes).toBe(1);
  });
  test("is accessible", async ({ page }) => {
    await expect(page).toBeAccessible();
  });
});
