#!/usr/bin/env bash
# Runs commands side by side and waits for all of them. Each is one argument, a line for bash:
#
#   tools/ci/together.sh 'tools/shaders.sh' 'blood build qooked.main --release -o build/qooked'
#
# What a command says comes in one piece when it has ended, with its time. If one of them fails, so does this, after the others have ended.
# A command may have several lines. The first that is not empty is its name.
set -uo pipefail
logs=$(mktemp -d)
trap 'rm -rf "$logs"' EXIT
declare -A number
n=0 bad=0
for command; do
  n=$((n + 1))
  (
    code=0
    bash -eo pipefail -c "$command" < /dev/null || code=$?
    echo $SECONDS > "$logs/$n.time"
    exit $code
  ) > "$logs/$n" 2>&1 &
  number[$!]=$n
done
while [ ${#number[@]} -gt 0 ]; do
  code=0
  wait -n -p ended "${!number[@]}" || code=$?
  n=${number[$ended]}
  name=$(grep -m1 '[^ ]' <<< "${!n}" | sed 's/^ *//')
  echo "::group::$name ($(cat "$logs/$n.time") s)"
  cat "$logs/$n"
  echo "::endgroup::"
  if [ $code != 0 ]; then
    echo "::error::failed with $code: $name"
    bad=1
  fi
  unset "number[$ended]"
done
exit $bad
