#!/bin/bash
# Design 2 of 028-platform-link-walk: what the user pero runs inside the container.
# inner.sh <run> : builds the probe and the test targets into /tgt/028 and runs them on ext4
# (/e/design2-028), tmpfs (/t) and the file system of the container (/tmp, overlayfs).
# The readers of design 2: new2-open (the walk of the specification), path2-open (the way
# without a floor on macOS: the text by the path, checked against the handle).
set -u
RUN="$1"
O=/w/out/$RUN
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup PATH=/cargo/bin:$PATH CARGO_INCREMENTAL=0
exec > "$O/inner.log" 2>&1
rustc --version; id -u; nproc

echo "=== build the probe"
cargo build --release --offline --manifest-path /w/probe/Cargo.toml --target-dir /tgt/028 > "$O/build-probe.log" 2>&1 || { echo "BUILD FAILED probe"; tail -30 "$O/build-probe.log"; exit 4; }
P=/tgt/028/release/probe028
[ -x "$P" ] || { echo "NO PROBE"; exit 5; }

E=/e/design2-028/$RUN
E2=/e2/design2-028/$RUN
mkdir -p "$E" /t/$RUN /tmp/$RUN
place_of() { case "$1" in e) echo "$E";; t) echo "/t/$RUN";; tmp) echo "/tmp/$RUN";; esac; }

echo "=== fixed, and the premises"
for fs in e t tmp; do
  B=$(place_of $fs)
  timeout 300 "$P" fixed "$B/fixed" > "$O/fixed-$fs.txt" 2>&1; echo "fixed $fs exit $?"
  tail -1 "$O/fixed-$fs.txt"
  timeout 600 "$P" premise-entry "$B/pe" 2000000 >> "$O/premise-$fs.txt" 2>&1; echo "premise-entry $fs exit $?"
  timeout 600 "$P" premise-readlink "$B/pr" 2000000 >> "$O/premise-$fs.txt" 2>&1; echo "premise-readlink $fs exit $?"
  timeout 600 "$P" premise-hold "$B/ph" 2000000 >> "$O/premise-$fs.txt" 2>&1; echo "premise-hold $fs exit $?"
  timeout 600 "$P" premise-hold-path "$B/php" 2000000 >> "$O/premise-$fs.txt" 2>&1; echo "premise-hold-path $fs exit $?"
  timeout 600 "$P" premise-number "$B/pn" 200000 >> "$O/premise-$fs.txt" 2>&1; echo "premise-number $fs exit $?"
  cat "$O/premise-$fs.txt"
done

n=0
swap() { # fs layout reader calls paced
  n=$((n+1))
  B=$(place_of "$1")/s$n
  case "$2" in
    twice-alt|scan-alt|alt-pair|exchange-alt)
      PROBE_ALT="$E2/s$n" timeout 900 "$P" swap "$B" "$2" "$3" "$4" "$5" >> "$O/swap-$1.txt" 2>&1 ;;
    *)
      timeout 900 "$P" swap "$B" "$2" "$3" "$4" "$5" >> "$O/swap-$1.txt" 2>&1 ;;
  esac
  echo "swap $1 $2 $3 $4 paced=$5 exit $?"
}
cost() { # fs layout reader calls
  n=$((n+1))
  timeout 300 "$P" cost "$(place_of "$1")/c$n" "$2" "$3" "$4" >> "$O/cost-$1.txt" 2>&1
  echo "cost $1 $2 $3 exit $?"
}

echo "=== the read of one path, inside the premise"
for fs in e t tmp; do
  swap $fs above new2-open 2000000 0
  swap $fs last new2-open 2000000 0
  swap $fs twice new2-open 2000000 0
  swap $fs pair new2-open 1000000 0
done
swap e twice-alt new2-open 2000000 0
swap e twice-alt new2-open 1000000 1
swap e alt-pair new2-open 2000000 0
swap e alt-pair new2-open 1000000 1

echo "=== the limit that stays: two different links of one path"
for fs in e t tmp; do
  swap $fs two-links new2-open 2000000 0
  swap $fs two-links new2-open 1000000 1
done

echo "=== outside the premise: a hard link, an exchange, a folder that gives way"
for fs in e t; do
  swap $fs hard-case new2-open 2000000 0
done
swap e exchange-alt new2-open 2000000 0
swap e dir-link new2-open 1000000 0

echo "=== the way without a floor: the text by the path"
for fs in e t; do
  swap $fs above path2-open 2000000 0
  swap $fs twice path2-open 2000000 0
  swap $fs pair path2-open 1000000 0
done
swap e twice-alt path2-open 2000000 0

echo "=== the attempt of many walks, one run"
swap e scan-two new2-scan 1000000 0

echo "=== the cost, nothing moved"
for fs in e t; do
  for layout in above twice pair; do
    cost $fs $layout sys-open 400000
    cost $fs $layout old-open 400000
    cost $fs $layout new2-open 400000
    cost $fs $layout path2-open 400000
  done
done

echo "=== the frozen targets against the prototype walk of design 2 (copy)"
cd /w/copy || exit 6
cargo test --offline --locked -p pero-acceptance --test config_open --test config_links --test config_sources --no-run --target-dir /tgt/028 > "$O/build-copy.log" 2>&1 || { echo "BUILD FAILED copy"; tail -40 "$O/build-copy.log"; exit 4; }
bin_of() { sed -n "s/.*Executable tests\/$1\/main.rs (\(.*\))\$/\1/p" "$O/build-copy.log" | tail -1; }
run_target() { # target fs
  BIN=$(bin_of "$1")
  [ -x "$BIN" ] || { echo "NO BINARY $1"; return; }
  T=$(place_of "$2")/tmp-copy
  mkdir -p "$T"
  TMPDIR="$T" timeout 1500 "$BIN" --nocapture > "$O/copy-$1-$2.out" 2>&1
  echo "target $1 on $2 exit $?"
  grep "^test result" "$O/copy-$1-$2.out"
  grep -F "$1: " "$O/copy-$1-$2.out"
  grep -B2 -A12 "panicked" "$O/copy-$1-$2.out" | head -60
}
for fs in e t; do
  run_target config_open $fs
  run_target config_links $fs
done
run_target config_sources e
echo "=== done"
