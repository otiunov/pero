#!/bin/bash
# Design 1 of 033-platform-link-attempt: what the user pero runs inside the container.
# inner.sh <run> : builds the scratch probe into /tgt/u033/t and runs it on ext4
# (/e/design1-033), tmpfs (/t) and the file system of the container (/tmp, overlayfs).
# Nothing is deleted here but the build output, by cargo clean.
set -u
RUN="$1"
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup PATH=/cargo/bin:$PATH CARGO_INCREMENTAL=0
export CARGO_TARGET_DIR=/tgt/u033/t
rustc --version
id -u
ulimit -n

echo "=== build the probe"
cargo build --release --offline --locked --manifest-path /src/target/design1-033/probe/Cargo.toml > /tmp/build.log 2>&1 || { echo "BUILD FAILED"; tail -30 /tmp/build.log; exit 4; }
P=/tgt/u033/t/release/probe028
[ -x "$P" ] || { echo "NO PROBE"; exit 5; }

E=/e/design1-033/$RUN
E2=/e2/design1-033/$RUN
mkdir -p "$E" "/t/$RUN" "/tmp/$RUN"
place_of() { case "$1" in e) echo "$E";; t) echo "/t/$RUN";; tmp) echo "/tmp/$RUN";; esac; }

echo "=== the premise of a file handle"
for fs in e t tmp; do
  B=$(place_of $fs)
  echo "--- $fs"
  timeout 600 "$P" premise-handle "$B/ph" 200000 2>&1
  echo "exit $?"
done

n=0
swap() { # fs layout reader calls paced
  n=$((n+1))
  B=$(place_of "$1")/s$n
  echo "--- swap on $1"
  case "$2" in
    late-alt|scan-alt)
      PROBE_ALT="$E2/s$n" timeout 900 "$P" swap "$B" "$2" "$3" "$4" "$5" 2>&1 ;;
    *)
      timeout 900 "$P" swap "$B" "$2" "$3" "$4" "$5" 2>&1 ;;
  esac
  echo "exit $?"
}
cost() { # fs layout reader calls
  n=$((n+1))
  echo "--- cost on $1"
  timeout 600 "$P" cost "$(place_of "$1")/c$n" "$2" "$3" "$4" 2>&1
  echo "exit $?"
}

echo "=== the attempt with every link held (fewer than 41 links)"
swap e scan-two late-scan 500000 0
swap e scan-alt late-scan 500000 0

echo "=== two links that each go there and back, behind 41 links: nothing of the scan is held"
for reader in new2-scan late-scan latefh-scan; do
  swap e late-two $reader 500000 0
done
for reader in late-scan latefh-scan; do
  swap t late-two $reader 500000 0
  swap tmp late-two $reader 300000 0
done

echo "=== one link under two mounts, behind 41 links"
for reader in new2-scan late-scan latefh-scan; do
  swap e late-alt $reader 500000 0
done

echo "=== paced, behind 41 links"
swap e late-two late-scan 200000 1
swap e late-two latefh-scan 200000 1
swap e late-alt late-scan 200000 1

echo "=== the cost, nothing moved"
for fs in e t; do
  for reader in old-scan new2-scan late-scan; do
    cost $fs scan-100 $reader 20000
  done
  for reader in old-scan new2-scan late-scan latefh-scan l4-scan; do
    cost $fs scan-100links $reader 5000
  done
done
export PROBE_N=9999 PROBE_FDS=1
for reader in old-scan late-scan latefh-scan; do
  cost e scan-n $reader 20
done
cost t scan-n late-scan 20

echo "=== cargo clean"
cargo clean --manifest-path /src/target/design1-033/probe/Cargo.toml 2>&1
ls -A /tgt/u033
echo "=== done"
