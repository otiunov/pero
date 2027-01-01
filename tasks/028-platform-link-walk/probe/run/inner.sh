#!/bin/bash
# Design 1 of 028-platform-link-walk: what the user pero runs inside the container.
# inner.sh <run> : builds the probe and the test targets into /tgt/028 and runs them on ext4
# (/e/design1-028), tmpfs (/t) and the file system of the container (/tmp, overlayfs).
set -u
RUN="$1"
O=/w/out/$RUN
export CARGO_HOME=/cargo RUSTUP_HOME=/cargo/rustup PATH=/cargo/bin:$PATH CARGO_INCREMENTAL=0
exec > "$O/inner.log" 2>&1
rustc --version; id -u; nproc

echo "=== unshare as an ordinary user"
unshare -Urm sh -c 'mount -t tmpfs -o nosymfollow none /mnt/nsf && echo mounted'
echo "unshare exit $?"

echo "=== build the probe"
cargo build --release --offline --manifest-path /w/probe/Cargo.toml --target-dir /tgt/028 > "$O/build-probe.log" 2>&1 || { echo "BUILD FAILED probe"; tail -30 "$O/build-probe.log"; exit 4; }
P=/tgt/028/release/probe028
[ -x "$P" ] || { echo "NO PROBE"; exit 5; }

E=/e/design1-028/$RUN
E2=/e2/design1-028/$RUN
mkdir -p "$E" /t/$RUN /tmp/$RUN
place_of() { case "$1" in e) echo "$E";; t) echo "/t/$RUN";; tmp) echo "/tmp/$RUN";; esac; }

echo "=== sys and fixed"
for fs in e t tmp; do
  B=$(place_of $fs)
  PROBE_FOREIGN=/t/pub/foreign timeout 300 "$P" sys "$B/sys" > "$O/sys-$fs.txt" 2>&1; echo "sys $fs exit $?"
  timeout 300 "$P" fixed "$B/fixed" > "$O/fixed-$fs.txt" 2>&1; echo "fixed $fs exit $?"
  tail -1 "$O/fixed-$fs.txt"
done
if grep -q " /mnt/nsf " /proc/self/mountinfo; then
  timeout 60 "$P" nsf /mnt/nsf/p > "$O/nsf.txt" 2>&1; echo "nsf exit $?"; cat "$O/nsf.txt"
else
  echo "nsf did not run: no mount with nosymfollow could be made"
fi

n=0
swap() { # fs layout reader calls paced
  n=$((n+1))
  B=$(place_of "$1")/s$n
  if [ "$2" = twice-alt ] || [ "$2" = scan-alt ]; then
    PROBE_ALT="$E2/s$n" timeout 900 "$P" swap "$B" "$2" "$3" "$4" "$5" >> "$O/swap-$1.txt" 2>&1
  else
    timeout 900 "$P" swap "$B" "$2" "$3" "$4" "$5" >> "$O/swap-$1.txt" 2>&1
  fi
  echo "swap $1 $2 $3 $4 paced=$5 exit $?"
}
cost() { # fs layout reader calls
  n=$((n+1))
  timeout 300 "$P" cost "$(place_of "$1")/c$n" "$2" "$3" "$4" >> "$O/cost-$1.txt" 2>&1
  echo "cost $1 $2 $3 exit $?"
}

echo "=== the read of one path"
for fs in e t tmp; do
  swap $fs above new-open 2000000 0
  swap $fs last new-open 2000000 0
  swap $fs twice new-open 2000000 0
  swap $fs pair new-open 1000000 0
done
swap e above sys-open 2000000 0
swap e above old-open 2000000 0
swap e twice old-open 1000000 0
swap e pair old-open 1000000 0
swap e twice-alt old-open 1000000 0
swap e twice-alt id-open 1000000 0
swap e twice-alt loose-open 1000000 0
swap e twice-alt new-open 2000000 0
swap e twice-alt new-open 1000000 1

echo "=== the attempt of many walks"
swap e scan-two old-scan 2000000 0
swap e scan-two number-scan 2000000 0
swap e scan-two new-scan 2000000 0
swap t scan-two old-scan 1000000 0
swap t scan-two number-scan 1000000 0
swap t scan-two new-scan 1000000 0
swap tmp scan-two new-scan 1000000 0
for fs in e t; do
  swap $fs scan-plain old-scan 1000000 0
  swap $fs scan-plain new-scan 1000000 0
  swap $fs scan-plain old-scan 500000 1
  swap $fs scan-plain new-scan 500000 1
done
swap e scan-alt old-scan 1000000 0
swap e scan-alt new-scan 1000000 0

echo "=== the cost, nothing moved"
for fs in e t; do
  for layout in above last twice pair; do
    cost $fs $layout sys-open 400000
    cost $fs $layout old-open 400000
    cost $fs $layout new-open 400000
  done
  for layout in scan-plain scan-100 scan-100links; do
    cost $fs $layout old-scan 100000
    cost $fs $layout new-scan 100000
  done
done

echo "=== the frozen targets against the prototype walk (copy) and the walk of main (base)"
for tree in copy base; do
  cd /w/$tree || exit 6
  cargo test --offline --locked -p pero-acceptance --test config_open --test config_links --test config_sources --no-run --target-dir /tgt/028 > "$O/build-$tree.log" 2>&1 || { echo "BUILD FAILED $tree"; tail -40 "$O/build-$tree.log"; exit 4; }
done
bin_of() { sed -n "s/.*Executable tests\/$2\/main.rs (\(.*\))\$/\1/p" "$O/build-$1.log" | tail -1; }
run_target() { # tree target fs
  BIN=$(bin_of "$1" "$2")
  [ -x "$BIN" ] || { echo "NO BINARY $1 $2"; return; }
  T=$(place_of "$3")/tmp-$1
  mkdir -p "$T"
  TMPDIR="$T" timeout 1500 "$BIN" --nocapture > "$O/$1-$2-$3.out" 2>&1
  echo "target $1 $2 on $3 exit $?"
  grep "^test result" "$O/$1-$2-$3.out"
  grep -F "$2: " "$O/$1-$2-$3.out"
  grep -B2 -A12 "panicked" "$O/$1-$2-$3.out" | head -60
}
for fs in e t; do
  run_target copy config_open $fs
  run_target copy config_links $fs
  run_target base config_links $fs
done
run_target copy config_sources e
echo "=== done"
