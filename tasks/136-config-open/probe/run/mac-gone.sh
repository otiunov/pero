#!/bin/bash
# The gone layout on the Mac, in its form that removes nothing.
B="$1"
P=$B/probe/target/release/probe136
while read -r line; do
  echo "--- gone 200000 $line --move-away" >> $B/out/mac-gone.txt
  # shellcheck disable=SC2086
  timeout 300 $P gone $B/mac-tmp 200000 $line --move-away --no-delete >> $B/out/mac-gone.txt 2>&1
  echo "exit $?" >> $B/out/mac-gone.txt
done <<'LIST'
--reader walk1 --paced
--reader walk --paced
--reader open --paced
--reader walk --paced --absolute
LIST
