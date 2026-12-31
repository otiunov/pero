#!/bin/bash
# Design 2 of 136-config-open, the probe on Linux, run 10: the probe as it is at the end, as in run 9, with more calls. The
# rule for a link of another user in a sticky folder is asked for a link at the last part
# only, as Linux does, and also when the text of that link was kept from an earlier part of
# the same walk, which run 8 did not do. This run gives that final shape calls of its own,
# with the walk of design 1 and the open of the system beside it as controls. Runs inside an ubuntu:26.04 container:
# /src is the task worktree (read-only), /src/target/design2-136 the scratch folder (writable),
# /e an ext4 volume that other tasks use too, /t a tmpfs, /tmp the overlay of the container,
# /tgt a build volume. The setup runs as the root of the container; the build and every probe
# run as the user pero. On /e the run works in a folder of its own.
set -u
S=/src/target/design2-136
exec > $S/out/linux-run10.log 2>&1
date -u
uname -srm; nproc; cat /proc/loadavg
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates curl build-essential util-linux >/dev/null || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
useradd -m pero2
E=/e/d136-design2d
mkdir "$E" || { echo "SETUP FAILED: $E is there already"; exit 3; }
chown pero "$E" /tgt
findmnt -n -T /e -o TARGET,FSTYPE,SOURCE,OPTIONS; findmnt -n -T /t -o TARGET,FSTYPE,SOURCE; findmnt -n -T /tmp -o TARGET,FSTYPE
ls -ld /e "$E" /t /tmp /tgt
echo "fs.protected_symlinks $(cat /proc/sys/fs/protected_symlinks); fs.protected_hardlinks $(cat /proc/sys/fs/protected_hardlinks)"

# A link of another user in a folder that every user may write, with and without the sticky
# bit, and links of the user of the probe that lead to and through such a link.
mkdir /t/pub /t/open /t/own /t/links
chmod 1777 /t/pub; chmod 0777 /t/open; chown pero /t/own /t/links; chmod 755 /t/own /t/links
runuser -u pero -- sh -c "printf 'aaaaaaaaaa' > /t/own/f && chmod 600 /t/own/f && ln -s /t/own/f /t/pub/mine"
runuser -u pero2 -- sh -c "ln -s /t/own/f /t/pub/foreign && ln -s /t/own /t/pub/foreign-dir && ln -s /t/own/f /t/open/foreign"
ln -s /t/own/f /t/pub/of-root
runuser -u pero -- sh -c "ln -s /t/pub/foreign /t/links/to-foreign && ln -s /t/pub/foreign-dir /t/links/to-foreign-dir && ln -s /t/pub/foreign-dir/f /t/links/via"
# A path that crosses the link of the other user two times: above, and then as its last part.
runuser -u pero -- sh -c "ln -s /t/pub/foreign-dir /t/own/back"
ls -ln /t/pub /t/open /t/own /t/links

cat > /home/pero/go.sh <<'INNER'
set -u
S=/src/target/design2-136
E=/e/d136-design2d
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup CARGO_TARGET_DIR=/tgt PATH=/cargo/bin:$PATH
cd $S/probe
rustc --version; id -u
cargo build --release --locked >$S/out/linux-build10.log 2>&1 || { echo "BUILD FAILED"; tail -30 $S/out/linux-build10.log; exit 4; }
P=/tgt/release/probe136
[ -x "$P" ] || { echo "NO BINARY"; exit 5; }
R=$S/out/linux-run10.txt
: > $R
run() { echo "--- $*" >> $R; timeout 900 "$@" >> $R 2>&1; echo "exit $?" >> $R; }
M=1000000

echo "=== (1) a link of another user in a folder that every user may write" >> $R
for path in /t/pub/foreign /t/pub/foreign-dir/f /t/pub/foreign-dir /t/pub/foreign-dir/ /t/pub/foreign-dir/. /t/pub/mine /t/pub/of-root /t/open/foreign /t/links/to-foreign /t/links/to-foreign-dir/f /t/links/via /t/pub/foreign-dir/back /t/pub/foreign-dir/back/f; do
  run $P sticky $path 0
done

echo "=== (2) the path crosses the replaced link two times" >> $R
run $P twice $E $((8*M)) --reader walk --paced
run $P twice $E $((8*M)) --reader walk
run $P twice $E $((4*M)) --reader walk --paced --absolute
run $P twice $E $((4*M)) --reader walk --absolute
run $P twice /t $((4*M)) --reader walk --paced
run $P twice /t $((4*M)) --reader walk
run $P twice /t $((2*M)) --reader walk --absolute
run $P twice /tmp $((2*M)) --reader walk
echo "=== (2c) controls: the walk of design 1 in the same layout" >> $R
run $P twice $E $((2*M)) --reader walk-d1 --paced
run $P twice /t $((2*M)) --reader walk-d1 --paced

echo "=== (3) a file and a link in turn under one name" >> $R
run $P hard $E $((4*M)) --reader walk --link --paced
run $P hard /t $((4*M)) --reader walk --link --paced
run $P hard $E $((2*M)) --reader walk --link --paced --sticky

echo "=== (4) the remedy where that of design 1 ran" >> $R
run $P above $E $((16*M)) --reader walk --decoy-folder
run $P above $E $((8*M)) --reader walk --decoy-folder --absolute
run $P above $E $((8*M)) --reader walk --decoy
run $P last $E $((8*M)) --reader walk
run $P last $E $((4*M)) --reader walk --sticky
run $P gone $E $((2*M)) --reader walk --paced --move-away
run $P hard $E $((2*M)) --reader walk
run $P hard $E $((2*M)) --reader walk --pipe
run $P above /t $((8*M)) --reader walk --decoy-folder
run $P last /t $((8*M)) --reader walk
run $P last /t $((2*M)) --reader walk --sticky
run $P gone /t $((2*M)) --reader walk --paced --move-away
run $P above /tmp $((2*M)) --reader walk --decoy-folder
run $P last /tmp $((2*M)) --reader walk
echo "=== (4c) controls: the open of the system in the same layouts" >> $R
run $P above $E $((8*M)) --reader open --decoy-folder
run $P last $E $((4*M)) --reader open
cat /proc/loadavg >> $R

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
