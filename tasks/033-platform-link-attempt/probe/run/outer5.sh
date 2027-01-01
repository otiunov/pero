#!/bin/bash
# Design 2 of 033-platform-link-attempt: the setup as the root of the container, and the work
# by the user pero, in the inner script that the second argument names. Nothing is mounted
# here, no namespace is made, and nothing is deleted. Everything is written to the standard
# output.
set -u
RUN="$1"
INNER="$2"
date -u
uname -sr
nproc
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq >/dev/null 2>&1
apt-get install -y -qq --no-install-recommends ca-certificates build-essential util-linux >/dev/null 2>&1 || { echo "SETUP FAILED: apt"; exit 3; }
useradd -m pero
mkdir -p /e/design2-033 /tgt/u033
chown pero /e/design2-033 /tgt/u033 /t
grep -E ' /e | /e2 | /tgt | /cargo | / ' /proc/self/mountinfo | cut -d' ' -f3,5,9-
runuser -u pero -- bash "/src/target/design2-033/linux/$INNER" "$RUN"
echo "runner exit $?"
date -u
