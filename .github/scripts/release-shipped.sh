#!/bin/sh
# A tag alone is no proof of a release: its push can succeed and the release
# create fail after it, so a rerun reads the release itself.
#   release-shipped.sh <sha>        prints the first tag at <sha> with a published release
#   release-shipped.sh --tag <tag>  prints published or missing
# RELEASE_REPO holds the releases, this repo by default. RELEASE_PREFIX goes
# before the tag in the release name, such as langflip-. TAG_PATTERN picks the
# tags, v* by default. An API error other than 404 fails after 3 tries.
set -eu
repo=${RELEASE_REPO:-$GITHUB_REPOSITORY}
prefix=${RELEASE_PREFIX:-}

state() {
  err=$(mktemp)
  for attempt in 1 2 3; do
    # The tags endpoint skips drafts, and gh publishes a draft only after its uploads.
    if out=$(gh api "repos/$repo/releases/tags/$prefix$1" \
      --jq 'if .draft then "missing" else "published" end' 2>"$err"); then
      rm -f "$err"
      printf '%s\n' "$out" | tr -d '\015'
      return 0
    fi
    if grep -q 'HTTP 404' "$err"; then
      rm -f "$err"
      echo missing
      return 0
    fi
    [ "$attempt" = 3 ] || sleep $((attempt * 10))
  done
  cat "$err" >&2
  rm -f "$err"
  echo "::error::Could not read release $prefix$1 in $repo." >&2
  return 1
}

if [ "$1" = --tag ]; then
  state "$2"
  exit 0
fi
git fetch --quiet --force --tags origin
for tag in $(git tag --points-at "$1" --list "${TAG_PATTERN:-v*}"); do
  result=$(state "$tag")
  if [ "$result" = published ]; then
    echo "$tag"
    exit 0
  fi
  echo "$tag is at $1 but release $prefix$tag in $repo is missing." >&2
done
