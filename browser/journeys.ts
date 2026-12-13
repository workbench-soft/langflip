import assert from "node:assert/strict";
import { readFile, writeFile } from "node:fs/promises";
import type { Page } from "playwright";
import { audit } from "./audit.ts";
import type { settingsFixture } from "./fixture.ts";

type Fixture = Awaited<ReturnType<typeof settingsFixture>>;
export async function editAndRecover(page: Page, fixture: Fixture) {
  await page.goto(fixture.url);
  const keep = page.getByLabel("Words to keep as typed", { exact: true });
  await keep.waitFor();
  await page
    .getByRole("status", { exact: true })
    .first()
    .filter({ hasText: "Settings loaded" })
    .waitFor();
  await audit(page, "Loaded native settings form");
  const language = page.getByLabel("Language", { exact: true });
  const optionElements = language.locator("option");
  const options = await optionElements.evaluateAll((nodes) => {
    return nodes.map((node) => [node.getAttribute("value"), node.getAttribute("lang")]);
  });
  assert.deepEqual(options, [
    ["", null],
    ...["en", "ru", "de", "fr", "es", "zh", "ja", "ko", "nb"].map((code) => [code, code]),
  ]);
  const originalLanguage = await language.inputValue();
  await language.focus();
  await language.selectOption("ja");
  assert.equal(await language.inputValue(), "ja");
  await language.selectOption(originalLanguage);
  await keep.fill("keptword");
  const save = page.getByRole("button", { name: "Save changes", exact: true });
  await save.focus();
  await page.keyboard.press("Enter");
  await page.locator("#status").filter({ hasText: "Changes saved" }).waitFor();
  assert.equal(await save.evaluate((element) => document.activeElement === element), true);
  assert.match(await readFile(fixture.file, "utf8"), /keptword/);
  await keep.fill("mydraft");
  await writeFile(fixture.file, 'enabled = false\nkeep_words = ["external"]\n');
  await save.click();
  await page.getByRole("alert").filter({ hasText: "Settings changed elsewhere" }).waitFor();
  assert.equal(await keep.inputValue(), "mydraft");
  assert.match(await readFile(fixture.file, "utf8"), /external/);
  await audit(page, "External edit conflict preserves draft");
  page.once("dialog", (dialog) => void dialog.accept());
  await page.getByRole("button", { name: "Reload settings", exact: true }).click();
  await page.locator("#status").filter({ hasText: "Settings loaded" }).waitFor();
  assert.equal(await keep.inputValue(), "external");
  await keep.fill("recovered");
  await save.click();
  await page.locator("#status").filter({ hasText: "Changes saved" }).waitFor();
  assert.match(await readFile(fixture.file, "utf8"), /recovered/);
  await audit(page, "Saved after reload");
}
export async function repairInvalid(page: Page, fixture: Fixture) {
  await writeFile(fixture.file, "enabled = [");
  await page.goto(fixture.url);
  await page.getByRole("alert").filter({ hasText: "Repair the original file" }).waitFor();
  assert.equal(
    await page.getByRole("button", { name: "Save changes", exact: true }).isDisabled(),
    true,
  );
  await audit(page, "Invalid file with explicit advanced repair");
  await writeFile(fixture.file, "enabled = false\n");
  await page.getByRole("button", { name: "Reload settings", exact: true }).click();
  await page.locator("#status").filter({ hasText: "Settings loaded" }).waitFor();
  assert.equal(
    await page.getByRole("button", { name: "Save changes", exact: true }).isEnabled(),
    true,
  );
  assert.equal(
    await page.getByLabel("Automatically fix keyboard layout", { exact: true }).isChecked(),
    false,
  );
  await audit(page, "Original file repaired without forced defaults");
}
