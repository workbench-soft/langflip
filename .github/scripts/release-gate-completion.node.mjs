import assert from "node:assert/strict";
import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import {
  completionContext,
  completionSteps,
  needsArtifacts,
} from "./release-gate-completion-fixture.mjs";
import { workflows } from "./release-gate-workflows.mjs";

const gate = join(import.meta.dirname, "release-gate.sh").replaceAll("\\", "/");
for (const workflow of workflows) {
  const { body, guarded } = completionSteps(workflow);
  await test(`${workflow.name} duplicate success recognizes publication before missing artifacts`, (t) => {
    const f = completionContext(t, workflow);
    f.published();
    const selected = f.run("sh", [gate, "build"]);
    assert.equal(selected.status, 0, selected.stderr);
    assert.equal(selected.output, "run=8\n");
    writeFileSync(join(f.root, "output"), "");
    const result = f.run("bash", ["-e", "-o", "pipefail", "-c", body]);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.output, "");
    assert.ok(!existsSync(join(f.root, "release-tag")));
    for (const bundle of ["true", "false"]) {
      assert.ok(guarded.every((step) => !needsArtifacts(step, "", "8", bundle)));
    }
    assert.ok(!result.trace.some((event) => event.startsWith("publish:")));
  });
  await test(`${workflow.name} an unpublished producer still requires its artifacts`, (t) => {
    const f = completionContext(t, workflow);
    const result = f.run("bash", ["-e", "-o", "pipefail", "-c", body]);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.output, "needed=true\n");
    assert.ok(guarded.slice(0, -1).some((step) => needsArtifacts(step, "true")));
    assert.ok(needsArtifacts(guarded.at(-1), "true"));
    assert.ok(guarded.every((step) => !needsArtifacts(step, "true", "")));
  });
  // Run 47816181745 pushed its tag, then the release create got HTTP 403.
  await test(`${workflow.name} a tag without its public release still needs publication`, (t) => {
    const f = completionContext(t, workflow);
    const tag = f.tagged();
    const result = f.run("bash", ["-e", "-o", "pipefail", "-c", body]);
    assert.equal(result.status, 0, result.stderr);
    assert.equal(result.output, "needed=true\n");
    // The step env reaches the script, so the read names the langflip- release.
    assert.deepEqual(result.trace, [`shipped:langflip-${tag}`]);
  });
  if (workflow.publish.includes("actions/play-upload@")) {
    await test(`${workflow.name} an APK release cannot suppress a Play bundle`, (t) => {
      const f = completionContext(t, workflow);
      f.published();
      f.env.BUNDLE = "true";
      const result = f.run("bash", ["-e", "-o", "pipefail", "-c", body]);
      assert.equal(result.status, 0, result.stderr);
      assert.equal(result.output, "needed=true\n");
      assert.ok(guarded.slice(0, -1).some((step) => needsArtifacts(step, "true", "8", "true")));
      assert.ok(needsArtifacts(guarded.at(-1), "true", "8", "true"));
    });
  }
}
