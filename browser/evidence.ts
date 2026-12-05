import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import type { Page } from "playwright";

/** Screens and browser timings come from the real Rust server with disposable settings. */
export async function recordEvidence(page: Page, state: string, axeVersion: string) {
  const theme = await page.evaluate(() =>
    matchMedia("(prefers-color-scheme: dark)").matches ? "dark" : "light",
  );
  const width = page.viewportSize()?.width;
  const directory = join("output", "settings-browser", `${theme}-${width}`);
  await mkdir(directory, { recursive: true });
  const name = state
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/-$/, "");
  await page.screenshot({ path: join(directory, `${name}.png`), fullPage: true });
  const timing = await page.evaluate(() => ({
    navigation: performance.getEntriesByType("navigation").map((entry) => entry.toJSON()),
    paint: performance.getEntriesByType("paint").map((entry) => entry.toJSON()),
    resources: performance.getEntriesByType("resource").length,
  }));
  await writeFile(
    join(directory, `${name}.json`),
    JSON.stringify(
      { state, theme, width, axeVersion, timing, environment: "local Rust preview server" },
      null,
      2,
    ),
  );
}
