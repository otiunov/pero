#!/bin/bash
# Smoke run of the probe on the Mac. It removes nothing: every run keeps its folder under mac-tmp.
cd "$(dirname "$0")"
P=probe/target/release/probe136
B=$PWD/mac-tmp
N=${1:-200000}
while read -r args; do
  timeout 300 $P $args --no-delete
  echo "exit $?"
done <<LIST
last $B $N --reader open
above $B $N --reader open --decoy
above $B $N --reader stat --decoy
above $B $N --reader walk --decoy
above $B $N --reader walk-nolook --decoy
above $B $N --reader readlink
above $B $N --reader compare --decoy
last $B $N --reader walk
above $B $N --reader open --no-swap
above $B $N --reader walk --no-swap
above $B $N --reader walk-nolook --no-swap
LIST
