#!/bin/bash
# The hard-link swap on the Mac; nothing is removed.
B="$1"
P=$B/probe/target/release/probe136
while read -r line; do
  echo "--- hard 200000 $line" >> $B/out/mac-hard.txt
  # shellcheck disable=SC2086
  timeout 300 $P hard $B/mac-tmp 200000 $line --no-delete >> $B/out/mac-hard.txt 2>&1
  echo "exit $?" >> $B/out/mac-hard.txt
done <<'LIST'
--reader walk
--reader walk --pipe
--reader look-values
--reader open
LIST
