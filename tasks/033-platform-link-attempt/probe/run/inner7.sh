#!/bin/bash
# Design 3 of 033-platform-link-attempt, seventh run of the design: what a symbolic link at
# rest counts. Iteration 3 takes a hold for late when its handle gives the link count 0,
# whatever the question about the entry counted. On a file system whose links count 0 while
# they are at rest every hold of a link that is not held would then be late. This asks the
# three file systems of the container what they count for a link at rest: for one that was
# just made, and for one that has replaced it by a rename. The count is the one of lstat,
# which is the question about an entry; a handle of the link gives the count of the same
# object. Nothing moves while a count is read, nothing is built, and nothing is deleted.
set -u
RUN="$1"
id -u
one() { # the name of the file system as the design has it, and a folder on it
  d="$2/$RUN"
  mkdir -p "$d"
  echo "--- $1: the folder is on $(stat -f -c '%T' "$d")"
  ln -s a "$d/l"
  echo "a link that was just made: the link count $(stat -c '%h' "$d/l"), $(stat -c '%F' "$d/l"), the text $(readlink "$d/l")"
  ln -s b "$d/l.next"
  mv -T "$d/l.next" "$d/l"
  echo "the link that replaced it by a rename: the link count $(stat -c '%h' "$d/l"), $(stat -c '%F' "$d/l"), the text $(readlink "$d/l")"
  echo "exit $?"
}
one ext4 /e/design3-033
one tmpfs /t
one overlayfs /tmp
echo "=== done"
