import assert from "node:assert/strict";
import { join } from "node:path";
import { test } from "node:test";
import { fixture, job } from "./release-gate-fixture.mjs";

const gate = join(import.meta.dirname, "release-gate.sh").replaceAll("\\", "/");
for (const name of ["build", "ready"]) {
  for (const state of ["success", "failure", "skipped", "cancelled", "pending"]) {
    await test(`producer identity ${name} must succeed, received ${state}`, (t) => {
      const jobs = [
        job(name, state, state === "pending" ? "queued" : "completed"),
        job("publish", "skipped"),
      ];
      if (name === "ready") jobs.unshift(job("build"));
      const f = fixture(t, { checks: "success", jobs });
      f.env.RELEASE_GATE_JOB = name;
      const result = f.run("sh", [gate, "build"]);
      assert.equal(result.status, 0, result.stderr);
      assert.equal(result.output, state === "success" ? "run=8\n" : "");
      assert.ok(!result.trace.includes("sleep"));
    });
  }
}

for (const state of ["skipped", "success", "failure", "timed_out", "pending"]) {
  await test(`publisher ${state} preserves ownership and clean-deferral recovery`, (t) => {
    const f = fixture(t, {
      checks: "success",
      jobs: [job("build"), job("publish", state, state === "pending" ? "queued" : "completed")],
    });
    const result = f.run("sh", [gate, "build"]);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.output, ["skipped", "success"].includes(state) ? "run=8\n" : "");
    assert.ok(!result.trace.includes("sleep"));
  });
}

await test("missing producer emits no cache identity", (t) => {
  const f = fixture(t, { checks: "success", empty: true });
  const result = f.run("sh", [gate, "build"]);
  assert.equal(result.status, 0, result.stderr);
  assert.equal(result.output, "");
});

await test("failed producer metadata cannot be used as successful build evidence", (t) => {
  const f = fixture(t, { checks: "success", apiFail: "jobs" });
  const result = f.run("sh", [gate, "build"]);
  assert.equal(result.status, 1, result.stderr);
  assert.equal(result.output, "");
});
