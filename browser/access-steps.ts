import type { Page } from "playwright";
import type { Access } from "./access-page.ts";
import { form, reloadDraft, type Settings } from "./page.ts";

const permission = (page: Page, text: string) =>
  page.locator("#permission-state").filter({ hasText: text }).waitFor();

const checkAgain = (page: Page) =>
  page.getByRole("button", { name: "Check access again", exact: true }).click();

// Each state builds on the one before it, on a page of its own.
export async function denyAccess(page: Page, settings: Settings) {
  await page.goto(settings.url);
  await permission(page, "Allow Langflip in Accessibility");
}

export async function grantAccessibility(page: Page, settings: Settings, access: Access) {
  await denyAccess(page, settings);
  await form(page).keep.fill("keep this draft");
  access.accessibility = true;
  await checkAgain(page);
  await permission(page, "Allow Langflip in Input Monitoring");
}

export async function grantMonitoring(page: Page, settings: Settings, access: Access) {
  await grantAccessibility(page, settings, access);
  access.monitoring = true;
  await checkAgain(page);
  await permission(page, "retrying keyboard access");
}

export async function becomeReady(page: Page, settings: Settings, access: Access) {
  await grantMonitoring(page, settings, access);
  access.ready = true;
  await checkAgain(page);
  await permission(page, "Keyboard access is ready");
}

export async function reloadWithAccess(page: Page, settings: Settings, access: Access) {
  await becomeReady(page, settings, access);
  await reloadDraft(page);
}
