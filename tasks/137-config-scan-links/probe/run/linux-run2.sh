#!/bin/bash
# Design 1 of 137-config-scan-links, the probe on Linux, run 2: the secrets read of 136 while
# its link leads in turn to a file of the user and to /bin/sh; main under the swap with more
# calls, for the answers that come from the folder that holds the link; and the design with a
# paced swapper in the layouts that run 1 ran without one. The container is that of run 1:
# /src is the task worktree (read-only), /src/target/design1-137 the scratch folder, /e an
# ext4 volume that other tasks use too, /t a tmpfs, /tgt a build volume. The setup runs as the
# root of the container; the build and every probe run as the user pero. On /e the run works
# in the folder /e/design1-137, which it leaves empty.
set -u
S=/src/target/design1-137
exec > $S/out/linux-run2.log 2>&1
date -u
uname -srm; nproc; cat /proc/loadavg
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates curl build-essential util-linux >/dev/null || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
E=/e/design1-137
mkdir -p "$E" || { echo "SETUP FAILED: $E"; exit 3; }
chown pero "$E" /tgt
findmnt -n -T /e -o TARGET,FSTYPE,SOURCE,OPTIONS; findmnt -n -T /t -o TARGET,FSTYPE,SOURCE; findmnt -n -T /tmp -o TARGET,FSTYPE
ls -ld "$E" /t /tmp /tgt
ls -ln /bin/sh /usr/bin/dash
echo "fs.protected_symlinks $(cat /proc/sys/fs/protected_symlinks)"

cat > /home/pero/go.sh <<'INNER'
set -u
S=/src/target/design1-137
E=/e/design1-137
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup CARGO_TARGET_DIR=/tgt PATH=/cargo/bin:$PATH
cd $S/probe
rustc --version; id -u
cargo build --release --locked >$S/out/linux-build2.log 2>&1 || { echo "BUILD FAILED"; tail -30 $S/out/linux-build2.log; exit 4; }
P=/tgt/release/probe137
[ -x "$P" ] || { echo "NO BINARY"; exit 5; }
R=$S/out/linux-run2.txt
: > $R
run() { echo "--- $*" >> $R; timeout 900 "$@" >> $R 2>&1; echo "exit $?" >> $R; }
K=1000
M=1000000

echo "=== (0) fixed paths with the final probe: the sticky folder, the bound of E6" >> $R
for place in $E /t /tmp; do run $P fixed $place; done

echo "=== (1) the secrets read of 136, its link in turn to a file of the user and to /bin/sh" >> $R
for place in $E /t /tmp; do
  run $P secrets $place $((2*M))
  run $P secrets $place $((1*M)) --paced
  run $P secrets $place $((1*M)) --fault
  run $P secrets $place $((1*M)) --fault --paced
done

echo "=== (2) main under the swap, more calls, ext4" >> $R
run $P swap above $E $((4*M)) --reader control
run $P swap last $E $((4*M)) --reader control
run $P swap entry $E $((2*M)) --reader control
run $P swap files $E $((2*M)) --reader control

echo "=== (3) the design with a paced swapper, ext4" >> $R
run $P swap last $E $((500*K)) --reader new --paced
run $P swap source $E $((500*K)) --reader new --paced
run $P swap entry $E $((500*K)) --reader new --paced
run $P swap files $E $((500*K)) --reader new --paced
run $P swap wabove $E $((2*M)) --reader new --paced
run $P swap wlast $E $((2*M)) --reader new --paced
cat /proc/loadavg >> $R

echo "=== done" >> $R
INNER
chown pero /home/pero/go.sh
runuser -u pero -- bash /home/pero/go.sh
echo "runner exit $?"
# The folder of this run on the shared volume: every call of the probe removed what it made.
ls -la "$E"
date -u
