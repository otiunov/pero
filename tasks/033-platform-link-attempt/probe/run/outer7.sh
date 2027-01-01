#!/bin/bash
# Design 3 of 033-platform-link-attempt: the setup as the root of the container, and the work
# by the user pero in inner7.sh. Nothing is built, nothing is mounted here, no namespace is
# made, and nothing is deleted. Everything is written to the standard output.
set -u
RUN="$1"
date -u
uname -sr
useradd -m pero
mkdir -p /e/design3-033
chown pero /e/design3-033
runuser -u pero -- bash /src/target/design3-033/linux/inner7.sh "$RUN"
echo "runner exit $?"
date -u
