import { writeFile } from "node:fs/promises";
import type { Page } from "playwright";
import { alert, form, reloadDraft, status, type Settings } from "./page.ts";

// Each state builds on the one before it, on a page of its own.
export async function openSettings(page: Page, settings: Settings) {
  await page.goto(settings.url);
  await form(page).keep.waitFor();
  await status(page, "Settings loaded");
}

export async function pickJapanese(page: Page, settings: Settings) {
  await openSettings(page, settings);
  const { language } = form(page);
  await language.focus();
  await language.selectOption("ja");
}

export async function saveWithKeyboard(page: Page, settings: Settings) {
  await openSettings(page, settings);
  const { keep, language, save } = form(page);
  const first = await language.inputValue();
  await language.selectOption("ja");
  await language.selectOption(first);
  await keep.fill("keptword");
  await save.focus();
  await page.keyboard.press("Enter");
  await status(page, "Changes saved");
}

export async function conflictWithOutsideEdit(page: Page, settings: Settings) {
  await saveWithKeyboard(page, settings);
  const { keep, save } = form(page);
  await keep.fill("mydraft");
  await writeFile(settings.file, 'enabled = false\nkeep_words = ["external"]\n');
  await save.click();
  await alert(page, "Settings changed elsewhere");
}

export async function reloadAfterConflict(page: Page, settings: Settings) {
  await conflictWithOutsideEdit(page, settings);
  await reloadDraft(page);
}

export async function saveAfterReload(page: Page, settings: Settings) {
  await reloadAfterConflict(page, settings);
  const { keep, save } = form(page);
  await keep.fill("recovered");
  await save.click();
  await status(page, "Changes saved");
}

export async function openInvalidFile(page: Page, settings: Settings) {
  await writeFile(settings.file, "enabled = [");
  await page.goto(settings.url);
  await alert(page, "Repair the original file");
}

export async function repairFile(page: Page, settings: Settings) {
  await openInvalidFile(page, settings);
  await writeFile(settings.file, "enabled = false\n");
  await form(page).reload.click();
  await status(page, "Settings loaded");
}
