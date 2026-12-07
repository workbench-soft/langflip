import assert from "node:assert/strict";
import type { Page } from "playwright";
import { audit } from "./audit.ts";

export async function permissionStates(page: Page, url: string) {
  const access = { accessibility: false, monitoring: false, ready: false };
  await page.route(`${url}api`, async (route) => {
    const response = await route.fetch();
    const data: Record<string, unknown> = await response.json();
    await route.fulfill({ response, json: { ...data, permissions: access } });
  });
  try {
    await page.goto(url);
    const status = page.locator("#permission-state");
    await status.filter({ hasText: "Allow Langflip in Accessibility" }).waitFor();
    await audit(page, "Missing native Accessibility access (synthetic OS state)");
    const keep = page.getByLabel("Words to keep as typed", { exact: true });
    await keep.fill("keep this draft");
    access.accessibility = true;
    await page.getByRole("button", { name: "Check access again", exact: true }).click();
    await status.filter({ hasText: "Allow Langflip in Input Monitoring" }).waitFor();
    assert.equal(await keep.inputValue(), "keep this draft");
    access.monitoring = true;
    await page.getByRole("button", { name: "Check access again", exact: true }).click();
    await status.filter({ hasText: "retrying keyboard access" }).waitFor();
    await audit(page, "Granted permissions while native event tap retries (synthetic OS state)");
    access.ready = true;
    await page.getByRole("button", { name: "Check access again", exact: true }).click();
    await status.filter({ hasText: "Keyboard access is ready" }).waitFor();
    assert.equal(await keep.inputValue(), "keep this draft");
    await audit(page, "Native access ready without dropping draft (synthetic OS state)");
    page.once("dialog", (dialog) => void dialog.accept());
    await page.getByRole("button", { name: "Reload settings", exact: true }).click();
    await page.locator("#status").filter({ hasText: "Settings loaded" }).waitFor();
  } finally {
    await page.unroute(`${url}api`);
  }
}
