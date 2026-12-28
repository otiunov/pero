#!/bin/sh
# Stands for a `pero wrapper` that ends without a step result (020-skeleton, case 80).
# It reads its standard input to the end, as `pero wrapper` does, so that the start of its
# process can be read and the step can be handed over, and then exits with 0 without writing
# a file. Only what the shell has built in is used: a wrapper is started without a PATH.
while read -r line; do
  :
done
exit 0
