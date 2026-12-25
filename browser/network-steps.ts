import type { Page } from "playwright";
import type { Network } from "./network-page.ts";
import { alert, form, reloadDraft, status, type Settings } from "./page.ts";

// Each state builds on the one before it, on a page of its own.
export async function failLoad(page: Page, settings: Settings, network: Network) {
  network.mode = "load-error";
  await page.goto(settings.url);
  await alert(page, "Could not load settings");
}

export async function loadAgain(page: Page, settings: Settings, network: Network) {
  await failLoad(page, settings, network);
  network.mode = "ok";
  await form(page).reload.click();
  await status(page, "Settings loaded");
}

export async function failSave(page: Page, settings: Settings, network: Network) {
  await loadAgain(page, settings, network);
  await form(page).keep.fill("recoverable");
  network.mode = "save-error";
  await form(page).save.click();
  await alert(page, "Could not save");
}

/** Holds the answer of a retried save and submits the form two more times. */
export async function holdSave(page: Page, settings: Settings, network: Network) {
  await failSave(page, settings, network);
  network.mode = "hold";
  network.writes = 0;
  await form(page).save.click();
  await network.held;
  await page.locator("#settings").evaluate((element) => {
    if (element instanceof HTMLFormElement) {
      element.requestSubmit();
      element.requestSubmit();
    }
  });
}

export async function loseAnswer(page: Page, settings: Settings, network: Network) {
  await holdSave(page, settings, network);
  network.release();
  await status(page, "Changes saved");
  await form(page).keep.fill("committed-but-unconfirmed");
  network.mode = "lost";
  await form(page).save.click();
  await alert(page, "Could not confirm");
}

export async function reloadAfterLoss(page: Page, settings: Settings, network: Network) {
  await loseAnswer(page, settings, network);
  network.mode = "ok";
  await reloadDraft(page);
}
