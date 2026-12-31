#!/bin/sh
# probe137 on the Mac (APFS): the fixed paths with the final probe, and the cost of one scan
# and of one lookup while nothing moves.
set -u
W=<worktree>
P="$W/target/design1-137/tgt-mac/release/probe137"
T="$W/target/design1-137/mac-tmp"
echo "=== fixed"
"$P" fixed "$T"
echo "=== cost"
for reader in control noend new; do
  "$P" cost "$T" 5000 --reader $reader
  "$P" cost "$T" 5000 --reader $reader --behind-link
  "$P" cost "$T" 5000 --reader $reader --sources 50 --files 2
  "$P" cost "$T" 5000 --reader $reader --sources 50 --files 2 --behind-link
  "$P" cost "$T" 2000 --reader $reader --file-links
  "$P" cost-lookup "$T" 300000 --reader $reader
  "$P" cost-lookup "$T" 300000 --reader $reader --behind-link
done
echo "mac-run4 done"
