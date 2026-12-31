#!/bin/sh
# probe137 on the Mac (APFS): every swap layout with every reader.
# $1: the number of scans of one run; a lookup run makes ten times as many calls.
set -u
W=<worktree>
P="$W/target/design1-137/tgt-mac/release/probe137"
T="$W/target/design1-137/mac-tmp"
N="${1:-50000}"
L=$((N * 10))
sw_vers
sysctl -n hw.ncpu
for layout in above last source files; do
  for reader in control fresh noend new; do
    "$P" swap "$layout" "$T" "$N" --reader "$reader"
  done
done
for layout in above last; do
  for reader in control new; do
    "$P" swap "$layout" "$T" "$N" --reader "$reader" --absolute
  done
done
for layout in gone emptied; do
  for reader in control fresh noend new; do
    "$P" swap "$layout" "$T" "$N" --reader "$reader" --paced
  done
done
for layout in above emptied; do
  "$P" swap "$layout" "$T" "$N" --reader new --paced
done
for layout in wabove wlast; do
  for reader in control noend new; do
    "$P" swap "$layout" "$T" "$L" --reader "$reader"
  done
done
for reader in control noend new; do
  "$P" swap wgone "$T" "$L" --reader "$reader" --paced
done
echo "mac-run1 done"
