#!/bin/sh
# probe137 on the Mac (APFS): the design alone under every swap, with more calls than run 1,
# and the paced cases of the acceptance tests.
set -u
W=<worktree>
P="$W/target/design1-137/tgt-mac/release/probe137"
T="$W/target/design1-137/mac-tmp"
for layout in above last source entry files; do
  "$P" swap $layout "$T" 300000 --reader new
done
"$P" swap above "$T" 100000 --reader new --absolute
"$P" swap files "$T" 100000 --reader new --absolute
"$P" swap gone "$T" 300000 --reader new --paced
"$P" swap emptied "$T" 300000 --reader new --paced
"$P" swap wabove "$T" 3000000 --reader new
"$P" swap wlast "$T" 3000000 --reader new
"$P" swap wgone "$T" 3000000 --reader new --paced
echo "mac-run5 done"
