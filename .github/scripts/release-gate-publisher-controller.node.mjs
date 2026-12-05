import assert from "node:assert/strict";
import { copyFileSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { test } from "node:test";
import { fixture } from "./release-gate-fixture.mjs";
import { workflows } from "./release-gate-workflows.mjs";

for (const workflow of workflows) {
  await test(`${workflow.name} old source uses current publisher code and original Checks SHA`, (t) => {
    const body = workflow.bodies.find((code) => code.includes('archive "$CONTROLLER_SHA"'));
    assert.ok(body, "The publisher must load its trusted controller.");
    assert.match(workflow.text, /^ {2}CONTROLLER_SHA: \$\{\{ github\.workflow_sha \}\}/m);
    const f = fixture(t, { checks: "pending" });
    const scripts = join(f.root, ".github/scripts");
    mkdirSync(scripts, { recursive: true });
    const temp = join(f.root, "runner temp with spaces");
    mkdirSync(temp);
    f.env.RUNNER_TEMP = temp.replaceAll("\\", "/");
    const old = "#!/bin/sh\necho obsolete >&2\nexit 99\n";
    writeFileSync(join(scripts, "release-gate.sh"), old);
    writeFileSync(join(scripts, "source-only.txt"), "not controller code");
    const git = (...args) => {
      const result = f.run("git", args);
      assert.equal(result.status, 0, result.stderr);
      return result.stdout.trim();
    };
    git("init", "--quiet", "--initial-branch=main");
    git("config", "core.autocrlf", "false");
    git("config", "commit.gpgsign", "false");
    git("config", "user.name", "Fixture");
    git("config", "user.email", "fixture@example.invalid");
    git("add", ".github");
    git("commit", "--quiet", "-m", "old source");
    const source = git("rev-parse", "HEAD");
    for (const name of ["release-gate.sh", "release-queries.sh"]) {
      copyFileSync(join(import.meta.dirname, name), join(scripts, name));
    }
    git("add", ".github");
    git("commit", "--quiet", "-m", "trusted controller");
    const controller = git("rev-parse", "HEAD");
    git("checkout", "--quiet", source);
    f.env.SHA = source;
    f.env.CONTROLLER_SHA = controller;
    const cwd = workflow.name === "shuttrix-release.yml" ? join(f.root, "apps/shuttrix") : f.root;
    mkdirSync(cwd, { recursive: true });
    const selected = f.run("bash", ["-e", "-o", "pipefail", "-c", body], cwd);
    assert.equal(selected.status, 0, selected.stderr);
    assert.ok(!selected.output.includes("run="));
    const path = selected.output.match(/^controller=(.+)$/m)?.[1];
    assert.ok(path);
    assert.equal(
      readFileSync(join(path, "release-gate.sh"), "utf8"),
      readFileSync(join(import.meta.dirname, "release-gate.sh"), "utf8"),
    );
    assert.equal(readFileSync(join(scripts, "release-gate.sh"), "utf8"), old);
    assert.deepEqual(readdirSync(path).toSorted(), ["release-gate.sh", "release-queries.sh"]);
    assert.equal(git("rev-parse", "HEAD"), source);
    assert.deepEqual(selected.trace, ["checks"]);
    assert.ok(selected.queries.includes(`head_sha=${source}&branch=main`));
    assert.ok(!selected.queries.includes(controller));
  });
}
