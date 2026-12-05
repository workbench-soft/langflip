import assert from "node:assert/strict";
import { join } from "node:path";
import { test } from "node:test";
import { fixture } from "./release-gate-fixture.mjs";
import { workflows, writeGuards } from "./release-gate-workflows.mjs";

const gate = join(import.meta.dirname, "release-gate.sh").replaceAll("\\", "/");
function writeContext(t, options) {
  const f = fixture(t, options);
  Object.assign(f.env, {
    RELEASE_GATE: gate,
    RELEASE_CHECKS_TOKEN: "fixture-private",
    TEST_EXPECT_QUERY_TOKEN: "fixture-private",
    TEST_EXPECT_WRITE_TOKEN: f.env.GH_TOKEN,
  });
  return f;
}
for (const workflow of workflows) {
  const guards = writeGuards(workflow.bodies);
  assert.ok(guards.length, `${workflow.name} must guard external writes.`);
  for (const guard of guards) {
    for (const checks of ["pending", "failure", "timed_out", "none", "skipped", "cancelled"]) {
      await test(`${workflow.name} ${checks} stops before any write or later command`, (t) => {
        const f = writeContext(t, { checks });
        const result = f.run("bash", [
          "-e",
          "-c",
          `${guard}\nrelease_write gh release create first\necho unsafe`,
        ]);
        assert.equal(result.status, 0, result.stderr);
        assert.deepEqual(result.trace, ["checks"]);
        assert.equal(result.output, "");
        assert.ok(!result.stdout.includes("unsafe"));
      });
    }
    await test(`${workflow.name} a retry after the first write remains red for recovery`, (t) => {
      const f = writeContext(t, { checks: "success", next: "pending" });
      const script = `${guard}\nrelease_write gh release create first\nrelease_write gh release create second`;
      const result = f.run("bash", ["-e", "-c", script]);
      assert.equal(result.status, 3, result.stderr);
      assert.deepEqual(result.trace, ["checks", "publish:first", "checks"]);
      assert.equal(result.output, "started=true\n");
    });
    await test(`${workflow.name} an API error is not a clean deferral`, (t) => {
      const f = writeContext(t, { apiFail: "checks" });
      const result = f.run("bash", ["-e", "-c", `${guard}\nrelease_write gh release create first`]);
      assert.equal(result.status, 1, result.stderr);
      assert.ok(!result.trace.some((call) => call.startsWith("publish:")));
      assert.equal(result.output, "");
    });
    await test(`${workflow.name} an earlier publication step forbids clean deferral`, (t) => {
      const f = writeContext(t, { checks: "pending" });
      f.env.RELEASE_PUBLICATION_STARTED = "true";
      const result = f.run("bash", ["-e", "-c", `${guard}\nrelease_write gh release create first`]);
      assert.equal(result.status, 3);
      assert.deepEqual(result.trace, ["checks"]);
    });
    for (const form of ["if", "or"]) {
      for (const status of [3, 17]) {
        await test(`${workflow.name} mutation exit ${status} survives ${form} retry context`, (t) => {
          const f = writeContext(t, { checks: "success" });
          const command = `release_write sh -c 'exit ${status}'`;
          const call =
            form === "if"
              ? `if ${command}; then exit 99; else exit "$?"; fi`
              : `${command} || exit "$?"`;
          const result = f.run("bash", ["-e", "-c", `${guard}\n${call}`]);
          assert.equal(result.status, status);
          assert.equal(result.output, "started=true\n");
        });
      }
    }
  }
}
