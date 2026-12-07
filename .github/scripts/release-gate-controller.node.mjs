import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { test } from "node:test";
import { runGate } from "./release-gate-fixture.mjs";

const folder = new URL("../workflows/", import.meta.url);
const files = readdirSync(folder).filter((name) => /release\.ya?ml$/.test(name));
assert.ok(files.length > 0, "Release controller workflows must be included in this check.");

for (const name of files) {
  await test(`${name} loads controller code while querying the triggering source commit`, (t) => {
    const workflow = readFileSync(new URL(name, folder), "utf8");
    const cancel = workflow.split(/^ {2}cancel:\s*$/m)[1]?.split(/^ {2}[\w-]+:/m)[0];
    assert.ok(cancel, "The cancellation job must exist.");
    const checkout = cancel.match(/ref:\s*(\$\{\{[^}]+\}\})/)?.[1];
    const source = "a".repeat(40);
    const controller = "b".repeat(40);
    const context = {
      "${{ github.workflow_sha }}": controller,
      "${{ env.SHA }}": source,
      "${{ env.RELEASE_SHA }}": source,
    };
    assert.equal(
      context[checkout],
      controller,
      "A delayed callback must load the controller's helper.",
    );
    assert.match(
      workflow,
      /^ {2}SHA: \$\{\{ github\.event\.workflow_run\.head_sha \|\| github\.sha \}\}/m,
    );
    assert.doesNotMatch(cancel, /^\s+SHA:.*workflow_sha/m);
    const result = runGate(t, { checks: "pending", sha: source });
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.ok(result.trace.every((call) => !call.startsWith("cancel:")));
    const queries = result.queries.trim().split("\n");
    assert.equal(queries.length, 3);
    assert.ok(queries.every((query) => query.includes(`head_sha=${source}&branch=main`)));
    assert.ok(queries.every((query) => !query.includes(controller)));
  });
}
