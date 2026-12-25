#!/usr/bin/env bash
# Has a workflow already passed with exactly these files? Then nobody has to wait for it a second time.
#
#   tools/ci/proven.sh name WORKFLOW               the name of the artifact that a run of it leaves: WORKFLOW-TREE
#   tools/ci/proven.sh find WORKFLOW [JOB ...]     the number of a run that passed, or nothing. These JOBs may have been left out in it,
#                                                  but not failed. A JOB may be a pattern, 'Tests / *'
#
# WORKFLOW is a file in .github/workflows without its .yml. TREE is the checksum that git gives to all files of the checkout together. The
# workflows and the scripts are among them, so a run with other or fewer checks has another TREE. The commit does not matter: a merge
# of a branch that was up to date has the same files as the branch, and the same TREE.
#
# The artifact only says which run to ask about. It proves nothing, because anybody can open a pull request whose workflow leaves one with
# this name. What counts is what GitHub says about the run: it ran in this repository and for no fork, its commit has the same TREE, it was
# this workflow (or one that calls it), it has ended, and every job of it has passed. When in doubt, the answer is nothing, and everything
# runs.
# Needs the program gh, GH_TOKEN with the permission `actions: read`, and GITHUB_REPOSITORY.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/../.."
usage() { sed -n '2,/^set /s/^# \{0,1\}//p' "$0" | sed '$d' >&2; exit 64; }
[ $# -ge 2 ] || usage
what=$1 workflow=$2
shift 2
[ -f ".github/workflows/$workflow.yml" ] || { echo "proven.sh: there is no workflow $workflow" >&2; exit 64; }
tree=$(git rev-parse 'HEAD^{tree}')
name=$workflow-$tree
case $what in
  name) echo "$name"; exit 0 ;;
  find) ;;
  *) usage ;;
esac

api() { gh api "repos/$GITHUB_REPOSITORY/actions/$1" "${@:2}"; }
passed() { # RUN [JOB ...]: is it a proof?
  local run=$1 jobs job result left missing=
  shift
  [ "$(api "runs/$run" --jq "
    (.repository.id == .head_repository.id) and .head_commit.tree_id == \"$tree\" and .status == \"completed\" and .conclusion == \"success\" and
    ([.path, (.referenced_workflows[]?.path)] | any(test(\"(^|/)[.]github/workflows/${workflow}[.]yml(@|\$)\")))")" = true ] || return 1
  # All jobs, also the good ones: then no answer cannot look like a run in which nothing has failed.
  jobs=$(api "runs/$run/jobs?per_page=100" --paginate --jq '.jobs[] | [.conclusion // "unfinished", .name] | @tsv') || return 1
  [ -n "$jobs" ] || return 1
  while IFS=$'\t' read -r result job; do
    [ "$result" != success ] || continue
    if [ "$result" = skipped ]; then
      # shellcheck disable=SC2254 # it is a pattern
      for left; do case $job in $left) continue 2 ;; esac; done
    fi
    missing+=" \"$job\" ($result)"
  done <<< "$jobs"
  [ -z "$missing" ] || { echo "proven.sh: run $run is no proof, for want of$missing" >&2; return 1; }
}
runs=$(api "artifacts?name=$name&per_page=100" --jq '.artifacts[] | select(.expired | not) | .workflow_run.id' | sort -rnu) || runs=
for run in $runs; do
  [ "$run" != "${GITHUB_RUN_ID:-}" ] || continue
  if passed "$run" "$@"; then
    echo "proven.sh: these files passed in https://github.com/$GITHUB_REPOSITORY/actions/runs/$run" >&2
    echo "$run"
    exit 0
  fi
done
echo "proven.sh: no run of $workflow has passed with these files ($name)" >&2
