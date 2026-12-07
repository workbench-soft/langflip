import assert from "node:assert/strict";
import AxeBuilder from "@axe-core/playwright";
import type { Page } from "playwright";
import { recordEvidence } from "./evidence.ts";

export async function audit(page: Page, state: string) {
  const result = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21aa", "wcag22aa"])
    .analyze();
  assert.deepEqual(result.violations, [], `${state}: WCAG violations`);
  assert.deepEqual(
    result.incomplete.filter((rule) => rule.id === "color-contrast"),
    [],
    `${state}: contrast needs review`,
  );
  assert.equal(
    await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth),
    true,
    `${state}: horizontal overflow`,
  );
  await recordEvidence(page, state, result.testEngine.version);
}
