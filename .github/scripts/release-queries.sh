#!/bin/sh
# Trusted source queries; preserve this repository's producer identity.
repo=$GITHUB_REPOSITORY

api() {
  wait=10
  for try in 1 2 3 4; do
    # gh prints an error body to stdout, so only a good answer goes out.
    if out=$(gh api "$@"); then
      printf '%s\n' "$out" | tr -d '\015'
      return 0
    fi
    [ "$try" = 4 ] && return 1
    echo "GitHub API call failed, try $((try + 1)) of 4 in ${wait}s." >&2
    sleep "$wait"
    wait=$((wait * 2))
  done
}

runs() { # workflow filter
  api "repos/$repo/actions/workflows/$1/runs?head_sha=$SHA&branch=main&per_page=20" \
    --jq "[.workflow_runs[] | select(.event == \"push\" or .event == \"workflow_dispatch\")] | sort_by(-.id) | $2"
}

job() { # run name: status/conclusion of the job with that name, or of its first matrix leg
  api "repos/$repo/actions/runs/$1/jobs" \
    --jq "[.jobs[] | select(.name == \"$2\" or (.name | startswith(\"$2 (\")))][0] | .status + \"/\" + (.conclusion // \"-\")"
}

current_checks() {
  runs "$CHECKS_WORKFLOW" '.[0] | if . == null then "none" elif .status != "completed" then "pending" else .conclusion end'
}

unstarted_publisher() { # Recover only a first-attempt publisher that never received a runner.
  first=$(api "repos/$repo/actions/runs/$1" --jq \
    ".id == $1 and .head_sha == \"$SHA\" and .run_attempt == 1") || return $?
  if [ "$first" != true ]; then
    echo false
    return
  fi
  api "repos/$repo/actions/runs/$1/jobs?per_page=100" --jq \
    "if (.total_count | type) != \"number\" or (.jobs | type) != \"array\" then false
    elif .total_count != (.jobs | length) then false
    else [.jobs[] | select(if (.name | type) != \"string\" then false else
      .name == \"publish\" or .name == \"publish / publish\" or
      (.name | startswith(\"publish (\")) or (.name | startswith(\"publish / publish (\")) end)] |
      if length != 1 then false else .[0] |
        .run_id == $1 and .head_sha == \"$SHA\" and .run_attempt == 1 and
        .status == \"completed\" and .conclusion == \"cancelled\" and
        .runner_id == 0 and .runner_name == \"\" and .steps == [] end end"
}

find_build() {
  candidate=$(runs "$RELEASE_WORKFLOW" '.[0].id // empty') || return $?
  [ -n "$candidate" ] || return 0
  state=$(job "$candidate" "${RELEASE_GATE_JOB:-build}") || return $?
  if [ "$state" = completed/success ]; then
    echo "$candidate"
  else
    echo "The build of $SHA is $state; publication stays blocked." >&2
  fi
}
