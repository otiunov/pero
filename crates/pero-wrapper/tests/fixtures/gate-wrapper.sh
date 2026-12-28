#!/bin/sh
# Stands for a `pero wrapper` that runs until the test lets it end (120-wrapper-run, the
# unit test of a stop request made while the wait for the wrapper is pending).
# It reads its standard input to the end, then waits until the file `go.txt` exists in the
# folder that holds the file named by PERO_TEST_CLOCK, and exits with 7. It gives up after
# 200 rounds of a tenth of a second, so it ends by itself also when the test fails.
# A wrapper is started without a PATH, so only what the shell has built in and programs
# named by an absolute path are used.
dir="${PERO_TEST_CLOCK%/*}"
/bin/cat > /dev/null
echo ready > "$dir/ready.txt"
i=0
while [ ! -f "$dir/go.txt" ] && [ $i -lt 200 ]; do
  /bin/sleep 0.1
  i=$((i+1))
done
exit 7
