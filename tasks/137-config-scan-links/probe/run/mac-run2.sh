#!/bin/sh
# probe137 on the Mac (APFS): one listing while an entry of the listed folder is renamed over,
# and the layouts whose replaced link is an entry of a listed folder.
set -u
W=<worktree>
P="$W/target/design1-137/tgt-mac/release/probe137"
T="$W/target/design1-137/mac-tmp"
"$P" listing "$T" 300000 --plain 100
"$P" listing "$T" 300000 --plain 100 --spare-inside
"$P" listing "$T" 30000 --plain 3000
"$P" listing "$T" 30000 --plain 3000 --spare-inside
"$P" listing "$T" 10000 --plain 9000
for reader in control noend new; do
  "$P" swap entry "$T" 100000 --reader "$reader"
done
"$P" swap entry "$T" 100000 --reader new --spare-inside
"$P" swap source "$T" 100000 --reader new --spare-inside
"$P" swap source "$T" 100000 --reader control
echo "mac-run2 done"
