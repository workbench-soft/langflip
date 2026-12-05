import { writeFileSync } from "node:fs";
import { join } from "node:path";
import { fixture, job } from "./release-gate-fixture.mjs";

export function cancelled(t, mutate = () => {}, options = {}) {
  const f = fixture(t, {
    checks: "success",
    jobs: [job("build"), job("publish", "cancelled")],
    ...options,
  });
  const producer = { id: 8, head_sha: f.env.SHA, run_attempt: 1 };
  const publisher = {
    ...job("publish", "cancelled"),
    run_id: 8,
    head_sha: f.env.SHA,
    run_attempt: 1,
    runner_id: 0,
    runner_name: "",
    steps: [],
  };
  const page = { total_count: 2, jobs: [job("build"), publisher] };
  mutate(producer, publisher, page);
  writeFileSync(join(f.root, "producer"), JSON.stringify(producer));
  writeFileSync(join(f.root, "cancel-jobs"), JSON.stringify(page));
  return f;
}
