import type { Page } from "playwright";
import { test as base, type Settings } from "./page.ts";

export type Mode = "load-error" | "save-error" | "hold" | "lost" | "ok";

/** Answers the settings API of one page in the mode a state needs. */
async function interceptSettings(page: Page, settings: Settings) {
  const held = Promise.withResolvers<void>();
  const release = Promise.withResolvers<void>();
  const network = {
    mode: "ok" as Mode,
    writes: 0,
    held: held.promise,
    release: () => release.resolve(),
  };
  await page.route(`${settings.url}api`, async (route) => {
    if (network.mode === "load-error")
      return route.fulfill({ status: 503, json: { error: "request" } });
    if (route.request().method() !== "POST") return route.continue();
    network.writes++;
    if (network.mode === "save-error")
      return route.fulfill({ status: 503, json: { error: "saveFailed" } });
    const response = await route.fetch();
    if (network.mode === "lost") return route.abort();
    if (network.mode === "hold") {
      held.resolve();
      await release.promise;
    }
    return route.fulfill({ response });
  });
  return network;
}

export type Network = Awaited<ReturnType<typeof interceptSettings>>;

export const test = base.extend<{ network: Network }>({
  network: async ({ page, settings }, provide) => {
    const network = await interceptSettings(page, settings);
    try {
      await provide(network);
    } finally {
      network.release();
      // A held answer finishes before the page closes.
      await page.unrouteAll({ behavior: "wait" });
    }
  },
});
