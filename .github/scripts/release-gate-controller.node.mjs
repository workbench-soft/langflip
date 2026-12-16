import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const workflow = readFileSync(new URL("../workflows/release.yml", import.meta.url), "utf8");

test("release publishes only its own successful build without diagnostics callbacks", () => {
  assert.match(workflow, /^  push:\n    branches: \[main\]/m);
  assert.match(workflow, /^  workflow_dispatch:/m);
  assert.doesNotMatch(workflow, /workflow_run|release-gate\.sh|^  cancel:/m);
  const publish = workflow.split(/^  publish:\n/m)[1];
  assert.match(publish, /needs\.build\.result == 'success'/);
  assert.match(publish, /key: release-\$\{\{ github.run_id \}\}/);
  assert.match(publish, /fail-on-cache-miss: true/);
  assert.match(publish, /test -s/);
  assert.match(publish, /git\/ref\/heads\/main/);
});
