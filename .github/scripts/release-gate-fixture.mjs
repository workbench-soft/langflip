import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { delimiter, join } from "node:path";

const read = (path) => (existsSync(path) ? readFileSync(path, "utf8") : "");
const unix = (path) => path.replaceAll("\\", "/");
export const job = (name, conclusion = "success", status = "completed") => ({
  name,
  conclusion,
  status,
});

export function fixture(t, options = {}) {
  const root = mkdtempSync(join(tmpdir(), "release-gate-"));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  const save = (name, value) => writeFileSync(join(root, name), JSON.stringify(value));
  for (const [name, body] of [
    ["gh", readFileSync(new URL("./release-gate-gh.sh", import.meta.url), "utf8")],
    ["sleep", '#!/bin/sh\necho sleep >> "$TEST_CALLS"\n'],
  ]) {
    writeFileSync(join(root, name), body);
    chmodSync(join(root, name), 0o755);
  }
  save("jobs", { jobs: options.jobs ?? [] });
  save("releases", {
    workflow_runs:
      options.releaseRuns ??
      [8, 7].map((id) => ({
        id,
        event: "push",
        status: "in_progress",
        display_title: "Release APK",
      })),
  });
  for (const [id, jobs] of Object.entries(options.jobsByRun ?? {})) save(`jobs-${id}`, { jobs });
  if (options.runs) save("runs", { workflow_runs: options.runs });
  const path = `${root}${delimiter}${process.env.PATH ?? process.env.Path ?? ""}`;
  const env = {
    ...process.env,
    PATH: path,
    Path: path,
    GITHUB_REPOSITORY: "test/repo",
    GH_TOKEN: "fixture-only",
    GITHUB_OUTPUT: unix(join(root, "output")),
    GITHUB_RUN_ID: "15",
    GITHUB_EVENT_NAME: options.event ?? "workflow_run",
    SHA: options.sha ?? "a".repeat(40),
    CHECKS_WORKFLOW: options.workflow ?? "checks.yml",
    RELEASE_WORKFLOW: options.releaseWorkflow ?? "release.yml",
    RUNNER_TEMP: unix(root),
    TEST_ROOT: unix(root),
    GITHUB_WORKSPACE: unix(root),
    TEST_CALLS: unix(join(root, "calls")),
    TEST_QUERIES: unix(join(root, "queries")),
    TEST_CHECKS: options.checks ?? "failure",
    TEST_NEXT: options.next ?? options.checks ?? "failure",
    TEST_API_FAIL: options.apiFail ?? "",
    TEST_EMPTY: options.empty ? "1" : "0",
  };
  return {
    root,
    env,
    run(command, args, cwd = root) {
      const result = spawnSync(command, args, {
        cwd,
        env,
        encoding: "utf8",
        timeout: 10_000,
      });
      return {
        ...result,
        output: read(join(root, "output")),
        queries: read(join(root, "queries")),
        trace: read(join(root, "calls")).trim().split("\n").filter(Boolean),
      };
    },
  };
}

export function runGate(t, options = {}) {
  const f = fixture(t, options);
  const result = f.run("sh", [
    unix(join(import.meta.dirname, "release-gate.sh")),
    options.mode ?? "cancel",
  ]);
  return { ...result, trace: result.trace.filter((call) => call !== "sleep") };
}
