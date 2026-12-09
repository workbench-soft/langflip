import assert from "node:assert/strict";
import { copyFileSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { runInNewContext } from "node:vm";
import { fixture, job } from "./release-gate-fixture.mjs";

export function completionSteps(workflow) {
  const steps = workflow.publish
    .replaceAll("\r\n", "\n")
    .split(/^ {6}- /m)
    .slice(1);
  const index = steps.findIndex((step) => /^ {8}id: completion$/m.test(step));
  assert.ok(index >= 0, "Completion must be checked before artifact retrieval.");
  const artifacts = steps.flatMap((step, position) =>
    /actions\/cache\/restore@|name: Take the files the build left on the PC/.test(step)
      ? [{ step, position }]
      : [],
  );
  const version = steps.findIndex((step) => /^ {8}id: version$/m.test(step));
  assert.ok(artifacts.length && artifacts.every((step) => index < step.position));
  assert.ok(version > index);
  // The step env names the public repo and prefix; tests point the repo at the gh stub.
  const env = Object.fromEntries(
    [...steps[index].matchAll(/^ {10}(RELEASE_\w+): (.+)$/gm)].map((m) => [m[1], m[2]]),
  );
  const raw = steps[index].match(/^ {8}run: \|\n((?: {10}.*\n|\n)+)/m)?.[1];
  assert.ok(raw);
  return {
    body: raw.replace(/^ {10}/gm, ""),
    env,
    guarded: [...artifacts.map(({ step }) => step), steps[version]],
  };
}

export function needsArtifacts(step, needed, run = "8", bundle = "false") {
  const match = step.match(/^(?: {8})?if: (.+)\n((?: {10}.*\n)*)/m);
  assert.ok(match);
  const expression = match[1] === ">-" ? match[2].trim() : match[1];
  return Boolean(
    runInNewContext(expression, {
      steps: { gate: { outputs: { run } }, completion: { outputs: { needed } } },
      env: { BUNDLE: bundle },
    }),
  );
}

export function completionContext(t, workflow) {
  const f = fixture(t, { checks: "success", jobs: [job("build"), job("ready"), job("publish")] });
  const git = (...args) => {
    const result = f.run("git", args);
    assert.equal(result.status, 0, result.stderr);
    return result.stdout.trim();
  };
  writeFileSync(join(f.root, "source.txt"), "source fixture");
  git("init", "--quiet", "--initial-branch=main");
  git("config", "core.autocrlf", "false");
  git("config", "commit.gpgsign", "false");
  git("config", "user.name", "Fixture");
  git("config", "user.email", "fixture@example.invalid");
  git("add", "source.txt");
  git("commit", "--quiet", "-m", "source");
  const origin = join(f.root, "origin.git");
  git("init", "--quiet", "--bare", origin);
  git("remote", "add", "origin", origin);
  const scripts = join(f.root, ".github", "scripts");
  mkdirSync(scripts, { recursive: true });
  copyFileSync(
    new URL("./release-shipped.sh", import.meta.url),
    join(scripts, "release-shipped.sh"),
  );
  Object.assign(f.env, completionSteps(workflow).env, { RELEASE_REPO: "test/public" });
  f.env.SHA = git("rev-parse", "HEAD");
  f.env.RELEASE_SHA = f.env.SHA;
  f.env.BUNDLE = "false";
  f.env.RELEASE_GATE_JOB = workflow.text.match(/^ {2}RELEASE_GATE_JOB: (.+)$/m)?.[1] ?? "build";
  const prefix =
    workflow.name === "shuttrix-release.yml"
      ? "shuttrix-"
      : workflow.name === "desktop-release.yml"
        ? "desktop-"
        : "";
  return {
    ...f,
    git,
    tagged() {
      const tag = `${prefix}v2099.1.1.1`;
      git("tag", tag);
      git("push", "--quiet", "origin", tag);
      git("tag", "--delete", tag);
      return tag;
    },
    published() {
      const tag = this.tagged();
      writeFileSync(join(f.root, `public-${f.env.RELEASE_PREFIX ?? ""}${tag}`), '{"draft":false}');
    },
  };
}
