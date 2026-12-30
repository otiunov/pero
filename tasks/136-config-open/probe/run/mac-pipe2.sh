#!/bin/bash
# The writer on a named pipe, on the Mac, with no container of this design running.
B="$1"
P=$B/probe/target/release/probe136
for reader in idle open walk-nolook walk; do
  for round in 1 2 3; do
    echo "--- pipe 20000 --reader $reader" >> $B/out/mac-pipe2.txt
    timeout 120 $P pipe $B/mac-tmp 20000 --reader $reader --no-delete >> $B/out/mac-pipe2.txt 2>&1
    echo "exit $?" >> $B/out/mac-pipe2.txt
  done
done
