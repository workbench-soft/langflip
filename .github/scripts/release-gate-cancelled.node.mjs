import assert from "node:assert/strict";
import { join } from "node:path";
import { test } from "node:test";
import { invalidCancelled } from "./release-gate-cancelled-cases.mjs";
import { cancelled } from "./release-gate-cancelled-fixture.mjs";

const gate = join(import.meta.dirname, "release-gate.sh").replaceAll("\\", "/");
await test("callback recovers only a publisher cancelled before a runner was assigned", (t) => {
  const f = cancelled(t);
  const result = f.run("sh", [gate, "build"]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.output, "run=8\n");
  assert.equal(result.trace.filter((x) => x === "checks").length, 2);
  assert.ok(!result.trace.includes("sleep"));
});

for (const { name, mutate } of invalidCancelled) {
  await test(`cancelled publisher stays blocked with ${name}`, (t) => {
    const f = cancelled(t, mutate);
    const result = f.run("sh", [gate, "build"]);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.output, "");
    assert.ok(!result.trace.some((x) => x.startsWith("publish:")));
  });
}

await test("a newer Checks retry still blocks a proven unstarted publisher", (t) => {
  const f = cancelled(t, undefined, { next: "pending" });
  const result = f.run("sh", [gate, "build"]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.output, "");
  assert.equal(result.trace.filter((x) => x === "checks").length, 2);
});

for (const apiFail of ["producer", "publisher"]) {
  await test(`cancelled publisher metadata API failure stays red: ${apiFail}`, (t) => {
    const f = cancelled(t, undefined, { apiFail });
    const result = f.run("sh", [gate, "build"]);
    assert.equal(result.status, 1, result.stderr);
    assert.equal(result.output, "");
  });
}
