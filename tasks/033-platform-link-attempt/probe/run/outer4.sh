#!/bin/bash
# Design 1 of 033-platform-link-attempt, fourth run: the setup as the root of the container,
# and the work by the user pero, in inner4.sh. Nothing is mounted here, no namespace is made,
# and nothing is deleted. Everything is written to the standard output.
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
runuser -u pero -- bash /src/target/design1-033/linux/inner4.sh "$RUN"
echo "runner exit $?"
date -u
