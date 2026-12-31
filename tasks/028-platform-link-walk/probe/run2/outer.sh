#!/bin/bash
# Design 2 of 028-platform-link-walk: the run inside ubuntu:26.04, as the root of the container
# for the setup only. The work is done by the user pero, in inner.sh. Nothing is mounted here
# and no namespace is made.
set -u
RUN="$1"
O=/w/out/$RUN
mkdir -p "$O"
exec > "$O/outer.log" 2>&1
date -u
uname -sr; nproc
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq && apt-get install -y -qq --no-install-recommends ca-certificates build-essential util-linux >/dev/null || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
mkdir -p /e/design2-028 /tgt/028
chown pero /e/design2-028 /tgt/028 /t "$O"
chown -R pero /tgt/028
findmnt -n -T /e -o TARGET,FSTYPE,SOURCE,OPTIONS
findmnt -n -T /e2 -o TARGET,FSTYPE,SOURCE,OPTIONS
findmnt -n -T /t -o TARGET,FSTYPE,SOURCE,OPTIONS
findmnt -n -T /tmp -o TARGET,FSTYPE,OPTIONS
cat /proc/sys/fs/protected_symlinks /proc/sys/fs/protected_hardlinks
grep -c nosymfollow /proc/self/mountinfo

runuser -u pero -- bash /w/linux/inner.sh "$RUN"
echo "runner exit $?"
date -u
