#!/usr/bin/env bash
# Release only what main already tested:
#
#   dist/release-gate.sh REF            (a tag, branch or commit)
#
# Passes when REF's commit is on main and every check main's ruleset requires
# finished on that commit with success. A required check that GitHub skipped
# there also passes (a PR-only check is skipped on main's own runs). A
# check missing, still running or failed fails the gate.
#
# release.yml runs it before building, in place of running `just all`
# again: main only takes PRs whose required checks passed, and its pushes run
# them all again on the merged commit, so this asks for that result instead of
# repeating it. `just release-gate v0.3.0` runs it locally (gh,
# signed in, and jq).
set -euo pipefail

ref=${1:?usage: release-gate.sh REF}
repo=${GITHUB_REPOSITORY:-$(gh repo view --json nameWithOwner --jq .nameWithOwner)}

# The default branch (main), asked for rather than assumed.
branch=$(gh api "repos/$repo" --jq .default_branch)
sha=$(gh api "repos/$repo/commits/$ref" --jq .sha)
echo "release-gate: $ref is $sha"

# On main: main is the same commit or ahead of it.
status=$(gh api "repos/$repo/compare/$branch...$sha" --jq .status)
case "$status" in
identical | behind) echo "  ok  on $branch" ;;
*)
    echo "release-gate: $sha isn't on $branch ($status); release only what $branch tested" >&2
    exit 1
    ;;
esac

required=$(gh api "repos/$repo/rules/branches/$branch" \
    --jq '.[] | select(.type == "required_status_checks") | .parameters.required_status_checks[].context')
if [[ -z "$required" ]]; then
    echo "release-gate: $branch's ruleset requires no checks; nothing to go on" >&2
    exit 1
fi

# The latest run of each check on the commit.
runs=$(gh api --paginate "repos/$repo/commits/$sha/check-runs?filter=latest&per_page=100" \
    --jq '.check_runs[] | [.name, .status, (.conclusion // "")] | @tsv')

failed=0
while IFS= read -r check; do
    line=$(awk -F'\t' -v name="$check" '$1 == name' <<<"$runs" | head -1)
    if [[ -z "$line" ]]; then
        echo "  FAIL  $check: no run on this commit" >&2
        failed=1
        continue
    fi
    IFS=$'\t' read -r _ state conclusion <<<"$line"
    case "$state/$conclusion" in
    completed/success | completed/skipped) echo "  ok  $check: $conclusion" ;;
    completed/*)
        echo "  FAIL  $check: $conclusion" >&2
        failed=1
        ;;
    *)
        echo "  FAIL  $check: $state (wait for it to finish)" >&2
        failed=1
        ;;
    esac
done <<<"$required"

if ((failed)); then
    echo "release-gate: $ref didn't pass $branch's required checks" >&2
    exit 1
fi
echo "release-gate: $ref passed $branch's required checks"
