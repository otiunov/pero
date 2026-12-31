#!/bin/bash
# Design 1 of 028-platform-link-walk: the run inside ubuntu:26.04, as the root of the container
# for the setup only. The work is done by the user pero, in inner.sh. Modelled on
# target/main-session/linux-026/run2.sh.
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
useradd -m other
mkdir -p /e/design1-028 /tgt/028
chown pero /e/design1-028 /tgt/028 /t "$O"
findmnt -n -T /e -o TARGET,FSTYPE,SOURCE,OPTIONS
findmnt -n -T /e2 -o TARGET,FSTYPE,SOURCE,OPTIONS
findmnt -n -T /t -o TARGET,FSTYPE,SOURCE,OPTIONS
findmnt -n -T /tmp -o TARGET,FSTYPE,OPTIONS
cat /proc/sys/fs/protected_symlinks /proc/sys/fs/protected_hardlinks

# A link of a second user in a folder that every user may write, for the probe.
mkdir /t/pub
chmod 1777 /t/pub
runuser -u other -- ln -s /etc/hostname /t/pub/foreign
ls -ln /t/pub

# A mount with the option nosymfollow: can the root of this container make one?
mkdir -p /mnt/nsf
echo "=== mount as the root of the container"
mount -t tmpfs -o nosymfollow none /mnt/nsf
echo "mount exit $?"

runuser -u pero -- bash /w/linux/inner.sh "$RUN"
echo "runner exit $?"
date -u
