#!/bin/bash
# Design 2 of 136-config-open, the probe on Linux. Runs inside an ubuntu:26.04 container:
# /src is the task worktree (read-only), /src/target/design2-136 the scratch folder (writable),
# /e an ext4 volume that other tasks use too, /t a tmpfs, /tmp the overlay of the container,
# /tgt a build volume. The setup runs as the root of the container; the build and every probe
# run as the user pero. On /e the run works in a folder of its own.
set -u
S=/src/target/design2-136
exec > $S/out/linux-run7.log 2>&1
date -u
uname -srm; nproc
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates curl build-essential util-linux >/dev/null || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
useradd -m pero2
E=/e/d136-design2
mkdir "$E" || { echo "SETUP FAILED: $E is there already"; exit 3; }
chown pero "$E" /tgt
findmnt -n -T /e -o TARGET,FSTYPE,SOURCE,OPTIONS; findmnt -n -T /t -o TARGET,FSTYPE,SOURCE; findmnt -n -T /tmp -o TARGET,FSTYPE
ls -ld /e "$E" /t /tmp /tgt
echo "fs.protected_symlinks $(cat /proc/sys/fs/protected_symlinks); fs.protected_hardlinks $(cat /proc/sys/fs/protected_hardlinks)"
ln --version | head -1; mv --version | head -1

# A link of another user in a folder that every user may write, with and without the sticky bit.
mkdir /t/pub /t/open /t/own
chmod 1777 /t/pub; chmod 0777 /t/open; chown pero /t/own; chmod 755 /t/own
runuser -u pero -- sh -c "printf 'aaaaaaaaaa' > /t/own/f && chmod 600 /t/own/f && ln -s /t/own/f /t/pub/mine"
runuser -u pero2 -- sh -c "ln -s /t/own/f /t/pub/foreign && ln -s /t/own /t/pub/foreign-dir && ln -s /t/own/f /t/open/foreign"
ln -s /t/own/f /t/pub/of-root
ls -ln /t/pub /t/open /t/own

cat > /home/pero/go.sh <<'INNER'
set -u
S=/src/target/design2-136
E=/e/d136-design2
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup CARGO_TARGET_DIR=/tgt PATH=/cargo/bin:$PATH
cd $S/probe
rustc --version; id -u
cargo build --release --locked >$S/out/linux-build7.log 2>&1 || { echo "BUILD FAILED"; tail -30 $S/out/linux-build7.log; exit 4; }
P=/tgt/release/probe136
[ -x "$P" ] || { echo "NO BINARY"; exit 5; }
R=$S/out/linux-run7.txt
: > $R
run() { echo "--- $*" >> $R; timeout 1200 "$@" >> $R 2>&1; echo "exit $?" >> $R; }
M=1000000

echo "=== (1) the path crosses the replaced link two times" >> $R
run $P twice $E $((4*M)) --reader walk-d1 --paced
run $P twice $E $((4*M)) --reader walk-d1 --paced --absolute
run $P twice $E $((4*M)) --reader walk-d1
run $P twice /t $((2*M)) --reader walk-d1 --paced
run $P twice /tmp $((2*M)) --reader walk-d1 --paced
run $P twice $E $((4*M)) --reader walk --paced
run $P twice $E $((4*M)) --reader walk --paced --absolute
run $P twice $E $((8*M)) --reader walk
run $P twice $E $((4*M)) --reader walk --absolute
run $P twice /t $((2*M)) --reader walk --paced
run $P twice /t $((4*M)) --reader walk
run $P twice /tmp $((2*M)) --reader walk
run $P twice $E $((2*M)) --reader open --paced
run $P twice /t $((2*M)) --reader open --paced

echo "=== (2) a file and a link in turn under one name" >> $R
for place in $E /t; do
  for reader in walk walk-look-other walk-open-other walk-open-follow walk1; do
    run $P hard $place $((2*M)) --reader $reader --link --paced
  done
  run $P hard $place $((4*M)) --reader walk --link
done
run $P hard $E $((4*M)) --reader walk-open-follow --link
run $P hard $E $((2*M)) --reader walk --link --paced --absolute

echo "=== (3) the remedy of design 2 where that of design 1 ran" >> $R
run $P above $E $((16*M)) --reader walk --decoy-folder
run $P above $E $((8*M)) --reader walk --decoy-folder --absolute
run $P above $E $((8*M)) --reader walk --decoy
run $P last $E $((8*M)) --reader walk
run $P gone $E $((2*M)) --reader walk --paced --move-away
run $P hard $E $((2*M)) --reader walk
run $P hard $E $((2*M)) --reader walk --pipe
run $P above /t $((4*M)) --reader walk --decoy-folder
run $P last /t $((4*M)) --reader walk
run $P gone /t $((2*M)) --reader walk --paced --move-away
run $P above /tmp $((4*M)) --reader walk --decoy-folder

echo "=== (4) fixed paths, the system against the walk of design 2" >> $R
for place in $E /t /tmp; do run $P fixed $place 0; done

echo "=== (5) a link whose mode is taken away" >> $R
run $P unreadable $E 0

echo "=== (6) a link of another user in a folder that every user may write" >> $R
for path in /t/pub/foreign /t/pub/foreign-dir/f /t/pub/mine /t/pub/of-root /t/open/foreign; do run $P sticky $path 0; done

echo "=== (7) the cost of one read, nothing moved" >> $R
for place in $E /t /tmp; do
  for reader in open walk-d1 walk; do
    run $P above $place $((2*M)) --reader $reader --no-swap
  done
done

echo "=== (8) the fault of the system by the number of processors that the probe may use" >> $R
for set in 0 0,1 0-3; do
  run taskset -c $set $P above $E $((8*M)) --reader open --decoy-folder
  run taskset -c $set $P last $E $((4*M)) --reader open
done
run $P above $E $((8*M)) --reader open --decoy-folder
run $P last $E $((4*M)) --reader open
run taskset -c 0,1 $P above $E $((8*M)) --reader walk --decoy-folder
echo "=== done" >> $R
INNER
chown pero /home/pero/go.sh
runuser -u pero -- bash /home/pero/go.sh
echo "runner exit $?"
# The folder of this run on the shared volume: the probe removed what it made there.
ls -la "$E"
rmdir "$E" && echo "the folder of the run on /e is removed"
ls -la /e
date -u
