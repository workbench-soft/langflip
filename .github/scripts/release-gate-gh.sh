#!/bin/sh
set -eu
case "$*" in
  'run cancel '*)
    echo "cancel:$3" >>"$TEST_CALLS"
    exit 0
    ;;
  'release create '*)
    [ -z "${TEST_EXPECT_WRITE_TOKEN:-}" ] || [ "$GH_TOKEN" = "$TEST_EXPECT_WRITE_TOKEN" ] || exit 88
    echo "publish:$3" >>"$TEST_CALLS"
    exit 0
    ;;
esac
[ -z "${TEST_EXPECT_QUERY_TOKEN:-}" ] || [ "$GH_TOKEN" = "$TEST_EXPECT_QUERY_TOKEN" ] || exit 88
printf '%s\n' "$2" >>"$TEST_QUERIES"
case $2 in
  repos/test/repo/contents/.github/scripts/*)
    file=${2#repos/test/repo/contents/.github/scripts/}
    [ "${file#*?ref=}" = "$CONTROLLER_SHA" ] || exit 9
    file=${file%%\?*}
    case $file in release-gate.sh | release-queries.sh) ;; *) exit 9 ;; esac
    echo "controller:$file" >>"$TEST_CALLS"
    cat "$TEST_CONTROLLER/$file"
    ;;
  "repos/test/repo/actions/workflows/$CHECKS_WORKFLOW/runs?head_sha=$SHA&branch=main&per_page=20")
    echo checks >>"$TEST_CALLS"
    if [ "$TEST_API_FAIL" = checks ]; then
      printf 'failure\r\n'
      exit 7
    fi
    if [ "$TEST_API_FAIL" = once ] && [ ! -f "$TEST_ROOT/retried" ]; then
      : >"$TEST_ROOT/retried"
      printf 'failed response body\r\n'
      exit 7
    fi
    result=$TEST_CHECKS
    [ ! -f "$TEST_ROOT/seen" ] || result=$TEST_NEXT
    : >"$TEST_ROOT/seen"
    if [ -f "$TEST_ROOT/runs" ]; then result=$(jq -r "$4" "$TEST_ROOT/runs"); fi
    printf '%s\r\n' "$result"
    ;;
  "repos/test/repo/actions/workflows/$RELEASE_WORKFLOW/runs?head_sha=$SHA&branch=main&per_page=20")
    echo releases >>"$TEST_CALLS"
    if [ "$TEST_API_FAIL" = releases ]; then
      printf '999\r\n'
      exit 7
    fi
    [ "$TEST_EMPTY" = 1 ] && exit 0
    jq -r "$4" "$TEST_ROOT/releases"
    ;;
  repos/test/repo/actions/runs/*/jobs)
    echo jobs >>"$TEST_CALLS"
    if [ "$TEST_API_FAIL" = jobs ]; then
      printf 'completed/success\r\n'
      exit 7
    fi
    id=${2#repos/test/repo/actions/runs/}
    id=${id%/jobs}
    file=$TEST_ROOT/jobs
    [ ! -f "$TEST_ROOT/jobs-$id" ] || file=$TEST_ROOT/jobs-$id
    jq -r "$4" "$file"
    ;;
  repos/test/repo/actions/runs/*/jobs\?per_page=100)
    echo publisher >>"$TEST_CALLS"
    if [ "$TEST_API_FAIL" = publisher ]; then
      printf 'true\r\n'
      exit 7
    fi
    jq -r "$4" "$TEST_ROOT/cancel-jobs"
    ;;
  repos/test/repo/actions/runs/*)
    echo producer >>"$TEST_CALLS"
    if [ "$TEST_API_FAIL" = producer ]; then
      printf 'true\r\n'
      exit 7
    fi
    jq -r "$4" "$TEST_ROOT/producer"
    ;;
  repos/test/public/releases/tags/*)
    echo "shipped:${2##*/}" >>"$TEST_CALLS"
    [ -f "$TEST_ROOT/public-${2##*/}" ] || {
      echo "HTTP 404: Not Found" >&2
      exit 1
    }
    jq -r "$4" "$TEST_ROOT/public-${2##*/}"
    ;;
  *)
    echo "Unexpected request: $2" >&2
    exit 9
    ;;
esac
