import { chromium, type Browser, type Page } from "playwright";
import { afterAll, beforeAll, expect, inject, test as base } from "vitest";
import { settingsFixture } from "./fixture.ts";

export type Settings = Awaited<ReturnType<typeof settingsFixture>>;
let browser: Browser;

beforeAll(async () => {
  browser = await chromium.launch();
});
afterAll(async () => {
  await browser?.close();
});

/** Each test gets its own real settings server, settings file and page. */
export const test = base.extend<{ settings: Settings; page: Page }>({
  settings: async ({}, provide) => {
    const settings = await settingsFixture();
    try {
      await provide(settings);
    } finally {
      await settings.close();
    }
  },
  page: async ({}, provide) => {
    const { theme, width } = inject("view");
    const context = await browser.newContext({
      colorScheme: theme,
      viewport: { width, height: 900 },
    });
    const errors: string[] = [];
    try {
      const page = await context.newPage();
      page.on("pageerror", (error) => errors.push(error.message));
      // The page asks before it drops a draft. Each journey says yes.
      page.on("dialog", (dialog) => void dialog.accept());
      await provide(page);
    } finally {
      await context.close();
    }
    expect(errors, "page errors").toEqual([]);
  },
});

/** The parts of the form that the suites read. */
export const form = (page: Page) => ({
  keep: page.getByLabel("Words to keep as typed", { exact: true }),
  language: page.getByLabel("Language", { exact: true }),
  save: page.getByRole("button", { name: "Save changes", exact: true }),
  reload: page.getByRole("button", { name: "Reload settings", exact: true }),
});

export const status = (page: Page, text: string) =>
  page.locator("#status").filter({ hasText: text }).waitFor();

export const alert = (page: Page, text: string) =>
  page.getByRole("alert").filter({ hasText: text }).waitFor();

/** Reloads the settings over the unsaved draft. */
export async function reloadDraft(page: Page) {
  await form(page).reload.click();
  await status(page, "Settings loaded");
}
