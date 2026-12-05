import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import type { Page } from "playwright";
import { audit } from "./audit.ts";
import type { settingsFixture } from "./fixture.ts";

export async function networkRecovery(
  page: Page,
  fixture: Awaited<ReturnType<typeof settingsFixture>>,
) {
  let mode: "load-error" | "save-error" | "hold" | "lost" | "ok" = "load-error";
  let writes = 0;
  const held = Promise.withResolvers<void>();
  const release = Promise.withResolvers<void>();
  await page.route(`${fixture.url}api`, async (route) => {
    if (mode === "load-error") return route.fulfill({ status: 503, json: { error: "request" } });
    if (route.request().method() === "POST") {
      writes++;
      if (mode === "save-error")
        return route.fulfill({ status: 503, json: { error: "saveFailed" } });
      const response = await route.fetch();
      if (mode === "lost") return route.abort();
      if (mode === "hold") {
        held.resolve();
        await release.promise;
      }
      return route.fulfill({ response });
    }
    return route.continue();
  });
  try {
    await page.goto(fixture.url);
    await page.getByRole("alert").filter({ hasText: "Could not load settings" }).waitFor();
    await audit(page, "Initial request failure with Reload");
    mode = "ok";
    await page.getByRole("button", { name: "Reload settings", exact: true }).click();
    await page.locator("#status").filter({ hasText: "Settings loaded" }).waitFor();
    const keep = page.getByLabel("Words to keep as typed", { exact: true });
    const save = page.getByRole("button", { name: "Save changes", exact: true });
    await keep.fill("recoverable");
    mode = "save-error";
    await save.click();
    await page.getByRole("alert").filter({ hasText: "Could not save" }).waitFor();
    assert.equal(await keep.inputValue(), "recoverable");
    await audit(page, "Save error retains draft and retry");
    mode = "hold";
    const before = writes;
    await save.click();
    await held.promise;
    await page.locator("#settings").evaluate((form) => {
      if (form instanceof HTMLFormElement) {
        form.requestSubmit();
        form.requestSubmit();
      }
    });
    assert.equal(await save.isDisabled(), true);
    await audit(page, "Pending save with one in-flight write");
    assert.equal(writes, before + 1);
    release.resolve();
    await page.locator("#status").filter({ hasText: "Changes saved" }).waitFor();
    await keep.fill("committed-but-unconfirmed");
    mode = "lost";
    await save.click();
    await page.getByRole("alert").filter({ hasText: "Could not confirm" }).waitFor();
    assert.equal(await keep.inputValue(), "committed-but-unconfirmed");
    assert.match(await readFile(fixture.file, "utf8"), /committed-but-unconfirmed/);
    await audit(page, "Lost response preserves draft and offers read-only reload");
    mode = "ok";
    page.once("dialog", (dialog) => void dialog.accept());
    await page.getByRole("button", { name: "Reload settings", exact: true }).click();
    await page.locator("#status").filter({ hasText: "Settings loaded" }).waitFor();
    assert.equal(await keep.inputValue(), "committed-but-unconfirmed");
  } finally {
    release.resolve();
    await page.unroute(`${fixture.url}api`);
  }
}
