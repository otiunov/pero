#!/bin/sh
# Stands for `pero wrapper` in the unit test of `Launcher::start` (020-skeleton, case 65).
# It writes its arguments, its environment, its own process id, its process group and its
# standard input, read to the end, into the folder that holds the file named by
# PERO_TEST_CLOCK, and exits with 7.
# A wrapper is started without a PATH, so only what the shell has built in and programs
# named by an absolute path are used.
dir="${PERO_TEST_CLOCK%/*}"
for argument in "$@"; do
  echo "$argument"
done > "$dir/args.txt"
/usr/bin/env > "$dir/env.txt"
echo "$$" > "$dir/pid.txt"
/bin/ps -o pgid= -p "$$" > "$dir/pgid.txt"
/bin/cat > "$dir/stdin.txt"
exit 7
