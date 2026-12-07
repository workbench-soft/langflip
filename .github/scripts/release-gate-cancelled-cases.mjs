const changes = {
  "second producer attempt": ["producer", "run_attempt", 2],
  "string producer attempt": ["producer", "run_attempt", "1"],
  "wrong producer identity": ["producer", "id", 9],
  "wrong producer source": ["producer", "head_sha", "wrong"],
  "second publisher attempt": ["publisher", "run_attempt", 2],
  "wrong publisher run": ["publisher", "run_id", 9],
  "wrong publisher source": ["publisher", "head_sha", "wrong"],
  "assigned runner": ["publisher", "runner_id", 23],
  "null runner": ["publisher", "runner_id", null],
  "string zero runner": ["publisher", "runner_id", "0"],
  "named runner": ["publisher", "runner_name", "runner"],
  "executed steps": ["publisher", "steps", [{ name: "Publish", conclusion: "success" }]],
  "null steps": ["publisher", "steps", null],
  "active job": ["publisher", "status", "in_progress"],
  "non-cancelled job": ["publisher", "conclusion", "failure"],
  "incomplete page": ["page", "total_count", 3],
  "null jobs": ["page", "jobs", null],
  "string count": ["page", "total_count", "2"],
};
const missing = {
  producer: ["id", "head_sha", "run_attempt"],
  publisher: [
    "name",
    "run_id",
    "head_sha",
    "run_attempt",
    "status",
    "conclusion",
    "runner_id",
    "runner_name",
    "steps",
  ],
  page: ["total_count", "jobs"],
};
export const invalidCancelled = [
  ...Object.entries(changes).map(([name, [target, field, value]]) => ({
    name,
    mutate: (producer, publisher, page) => {
      ({ producer, publisher, page })[target][field] = value;
    },
  })),
  ...Object.entries(missing).flatMap(([target, fields]) =>
    fields.map((field) => ({
      name: `missing ${target} ${field}`,
      mutate: (producer, publisher, page) => {
        delete { producer, publisher, page }[target][field];
      },
    })),
  ),
  {
    name: "duplicate publisher",
    mutate: (_, job, page) => {
      page.jobs.push({ ...job });
      page.total_count = 3;
    },
  },
  {
    name: "extra matrix publisher",
    mutate: (_, job, page) => {
      page.jobs.push({ ...job, name: "publish (other)" });
      page.total_count = 3;
    },
  },
];
