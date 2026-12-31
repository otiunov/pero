#!/bin/bash
# Design 1 of 137-config-scan-links, the probe on Linux, run 1. Runs inside an ubuntu:26.04
# container: /src is the task worktree (read-only), /src/target/design1-137 the scratch folder
# (writable), /e an ext4 volume that other tasks use too, /t a tmpfs, /tmp the overlay of the
# container, /tgt a build volume. The setup runs as the root of the container; the build and
# every probe run as the user pero. On /e the run works in the folder /e/design1-137, which
# it leaves empty: every call of the probe removes the folder that it made there.
set -u
S=/src/target/design1-137
exec > $S/out/linux-run1.log 2>&1
date -u
uname -srm; nproc; cat /proc/loadavg
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates curl build-essential util-linux >/dev/null || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
E=/e/design1-137
mkdir -p "$E" || { echo "SETUP FAILED: $E"; exit 3; }
chown pero "$E" /tgt
findmnt -n -T /e -o TARGET,FSTYPE,SOURCE,OPTIONS; findmnt -n -T /t -o TARGET,FSTYPE,SOURCE; findmnt -n -T /tmp -o TARGET,FSTYPE
ls -ld /e "$E" /t /tmp /tgt
echo "fs.protected_symlinks $(cat /proc/sys/fs/protected_symlinks)"

cat > /home/pero/go.sh <<'INNER'
set -u
S=/src/target/design1-137
E=/e/design1-137
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup CARGO_TARGET_DIR=/tgt PATH=/cargo/bin:$PATH
cd $S/probe
rustc --version; id -u
cargo build --release --locked >$S/out/linux-build1.log 2>&1 || { echo "BUILD FAILED"; tail -30 $S/out/linux-build1.log; exit 4; }
P=/tgt/release/probe137
[ -x "$P" ] || { echo "NO BINARY"; exit 5; }
R=$S/out/linux-run1.txt
: > $R
run() { echo "--- $*" >> $R; timeout 900 "$@" >> $R 2>&1; echo "exit $?" >> $R; }
K=1000
M=1000000

echo "=== (1) fixed paths, main against the design" >> $R
for place in $E /t /tmp; do run $P fixed $place; done

echo "=== (2) one listing while an entry of the listed folder is renamed over" >> $R
for place in $E /t /tmp; do
  run $P listing $place $((1*M)) --plain 100
  run $P listing $place $((300*K)) --plain 100 --spare-inside
  run $P listing $place $((100*K)) --plain 3000
  run $P listing $place $((50*K)) --plain 3000 --spare-inside
  run $P listing $place $((30*K)) --plain 9000
done

echo "=== (3) the design under the swap, ext4" >> $R
run $P swap above $E $((4*M)) --reader new
run $P swap above $E $((1*M)) --reader new --absolute
run $P swap last $E $((2*M)) --reader new
run $P swap last $E $((1*M)) --reader new --absolute
run $P swap source $E $((2*M)) --reader new
run $P swap source $E $((1*M)) --reader new --absolute
run $P swap entry $E $((1*M)) --reader new
run $P swap files $E $((2*M)) --reader new
run $P swap files $E $((1*M)) --reader new --absolute
run $P swap gone $E $((1*M)) --reader new --paced
run $P swap emptied $E $((1*M)) --reader new --paced
run $P swap above $E $((1*M)) --reader new --paced
cat /proc/loadavg >> $R

echo "=== (4) main and the two shapes that the design does not take, ext4" >> $R
for layout in above last source entry files; do
  for reader in control fresh noend; do
    run $P swap $layout $E $((200*K)) --reader $reader
  done
done
for layout in gone emptied; do
  for reader in control noend; do
    run $P swap $layout $E $((200*K)) --reader $reader --paced
  done
done
run $P swap source $E $((200*K)) --reader new --spare-inside
run $P swap entry $E $((200*K)) --reader new --spare-inside

echo "=== (5) the lookup, ext4" >> $R
run $P swap wabove $E $((8*M)) --reader new
run $P swap wabove $E $((2*M)) --reader new --absolute
run $P swap wlast $E $((8*M)) --reader new
run $P swap wlast $E $((2*M)) --reader new --absolute
run $P swap wgone $E $((2*M)) --reader new --paced
run $P swap wabove $E $((8*M)) --reader control
run $P swap wlast $E $((8*M)) --reader control
run $P swap wgone $E $((2*M)) --reader control --paced
run $P swap wabove $E $((2*M)) --reader noend
run $P swap wgone $E $((2*M)) --reader noend --paced
cat /proc/loadavg >> $R

echo "=== (6) tmpfs" >> $R
run $P swap above /t $((2*M)) --reader new
run $P swap last /t $((1*M)) --reader new
run $P swap source /t $((1*M)) --reader new
run $P swap entry /t $((1*M)) --reader new
run $P swap files /t $((1*M)) --reader new
run $P swap gone /t $((500*K)) --reader new --paced
run $P swap emptied /t $((500*K)) --reader new --paced
run $P swap wabove /t $((4*M)) --reader new
run $P swap wlast /t $((4*M)) --reader new
run $P swap wgone /t $((1*M)) --reader new --paced
run $P swap above /t $((200*K)) --reader control
run $P swap wabove /t $((2*M)) --reader control
run $P swap wlast /t $((2*M)) --reader control

echo "=== (7) overlayfs" >> $R
run $P swap above /tmp $((1*M)) --reader new
run $P swap last /tmp $((1*M)) --reader new
run $P swap source /tmp $((500*K)) --reader new
run $P swap entry /tmp $((500*K)) --reader new
run $P swap wabove /tmp $((2*M)) --reader new
run $P swap wlast /tmp $((2*M)) --reader new
run $P swap wabove /tmp $((2*M)) --reader control
run $P swap wlast /tmp $((2*M)) --reader control

echo "=== (8) the cost of one scan and of one lookup, nothing moved" >> $R
for place in $E /t /tmp; do
  for reader in control noend new; do
    run $P cost $place 20000 --reader $reader
    run $P cost $place 20000 --reader $reader --behind-link
    run $P cost $place 20000 --reader $reader --sources 50 --files 2
    run $P cost $place 20000 --reader $reader --sources 50 --files 2 --behind-link
    run $P cost $place 5000 --reader $reader --file-links
    run $P cost-lookup $place $((1*M)) --reader $reader
    run $P cost-lookup $place $((1*M)) --reader $reader --behind-link
  done
done
cat /proc/loadavg >> $R

echo "=== done" >> $R
INNER
chown pero /home/pero/go.sh
runuser -u pero -- bash /home/pero/go.sh
echo "runner exit $?"
# The folder of this run on the shared volume: every call of the probe removed what it made.
ls -la "$E"
date -u
