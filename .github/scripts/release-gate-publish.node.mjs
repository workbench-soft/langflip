import assert from "node:assert/strict";
import { join } from "node:path";
import { test } from "node:test";
import { fixture, job } from "./release-gate-fixture.mjs";

const gate = join(import.meta.dirname, "release-gate.sh").replaceAll("\\", "/");
for (const event of ["push", "workflow_dispatch", "workflow_run"]) {
  for (const checks of [
    "success",
    "pending",
    "failure",
    "timed_out",
    "none",
    "cancelled",
    "skipped",
  ]) {
    await test(`${event} publication uses current ${checks} Checks`, (t) => {
      const f = fixture(t, {
        event,
        checks,
        jobs: [job("build"), job("publish", "skipped")],
      });
      const result = f.run("sh", [gate, "publish"]);
      assert.equal(result.status, 0, result.stderr);
      const run = event === "workflow_run" ? "8" : "15";
      assert.equal(result.output, checks === "success" ? `run=${run}\n` : "");
      assert.ok(!result.trace.includes("sleep"));
    });
  }
}

for (const checks of [
  "success",
  "pending",
  "failure",
  "timed_out",
  "none",
  "cancelled",
  "skipped",
]) {
  await test(`final barrier distinguishes current ${checks} from errors`, (t) => {
    const f = fixture(t, { checks });
    const result = f.run("sh", [gate, "ready"]);
    assert.equal(result.status, checks === "success" ? 0 : 3, result.stderr);
    assert.equal(result.output, "");
    assert.deepEqual(result.trace, ["checks"]);
  });
}

await test("Checks API error remains red and cannot reuse its response body", (t) => {
  const f = fixture(t, { apiFail: "checks" });
  const result = f.run("sh", [gate, "ready"]);
  assert.equal(result.status, 1, result.stderr);
  assert.equal(result.output, "");
  assert.equal(result.trace.filter((x) => x === "checks").length, 4);
});

await test("a newer trusted retry beats older success and newer PR results", (t) => {
  const runs = [
    { id: 8, event: "push", status: "completed", conclusion: "success" },
    { id: 9, event: "workflow_dispatch", status: "queued", conclusion: null },
    {
      id: 10,
      event: "pull_request",
      status: "completed",
      conclusion: "success",
    },
  ];
  const f = fixture(t, { runs });
  assert.equal(f.run("sh", [gate, "checks"]).output, "checks=pending\n");
});

await test("a retry beginning during producer lookup blocks the selected payload", (t) => {
  const f = fixture(t, {
    checks: "success",
    next: "pending",
    jobs: [job("build"), job("publish")],
  });
  const result = f.run("sh", [gate, "build"]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.output, "");
  assert.equal(result.trace.filter((x) => x === "checks").length, 2);
});
