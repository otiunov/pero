#!/bin/bash
# Design 1 of 033-platform-link-attempt: the run inside ubuntu:26.04, as the root of the
# container for the setup only. The work is done by the user pero, in inner.sh. Nothing is
# mounted here, no namespace is made, and nothing is deleted. Everything is written to the
# standard output.
set -u
RUN="$1"
date -u
uname -sr
nproc
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq >/dev/null 2>&1
apt-get install -y -qq --no-install-recommends ca-certificates build-essential util-linux >/dev/null 2>&1 || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
mkdir -p /e/design1-033 /tgt/u033
chown pero /e/design1-033 /tgt/u033 /t
findmnt -n -T /e -o TARGET,FSTYPE,OPTIONS
findmnt -n -T /e2 -o TARGET,FSTYPE,OPTIONS
findmnt -n -T /t -o TARGET,FSTYPE,OPTIONS
findmnt -n -T /tmp -o TARGET,FSTYPE,OPTIONS
runuser -u pero -- bash /src/target/design1-033/linux/inner.sh "$RUN"
echo "runner exit $?"
date -u
