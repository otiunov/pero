#!/bin/sh
# probe137 on the Mac (APFS): the secrets read of 136 while its link leads in turn to a file
# of the user and to /bin/sh.
set -u
W=<worktree>
P="$W/target/design1-137/tgt-mac/release/probe137"
T="$W/target/design1-137/mac-tmp"
"$P" secrets "$T" 500000
"$P" secrets "$T" 200000 --paced
"$P" secrets "$T" 200000 --fault
"$P" secrets "$T" 200000 --fault --paced
echo "mac-run3 done"
