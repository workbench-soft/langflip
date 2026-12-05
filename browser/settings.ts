import assert from "node:assert/strict";
import { chromium } from "playwright";
import { networkRecovery } from "./network.ts";
import { permissionStates } from "./access.ts";
import { settingsFixture } from "./fixture.ts";
import { editAndRecover, repairInvalid } from "./journeys.ts";

const browser = await chromium.launch();
try {
  for (const colorScheme of ["light", "dark"] as const) {
    for (const width of [1280, 390]) {
      const fixture = await settingsFixture();
      const context = await browser.newContext({ colorScheme, viewport: { width, height: 900 } });
      const page = await context.newPage();
      const errors: string[] = [];
      page.on("pageerror", (error) => errors.push(error.message));
      try {
        await editAndRecover(page, fixture);
        await networkRecovery(page, fixture);
        await repairInvalid(page, fixture);
        await permissionStates(page, fixture.url);
        assert.deepEqual(errors, []);
      } finally {
        await context.close();
        await fixture.close();
      }
    }
  }
  console.log(`Langflip real settings server recovery passed in ${browser.version()}`);
} finally {
  await browser.close();
}
