#!/bin/bash
# Design 2 of 028-platform-link-walk, the second run: what the user pero runs inside the
# container. inner2.sh <run> : builds the probe as it is now into /tgt/028 and runs what the
# first run did not have: the question about and the open of a regular file whose name is
# replaced (premise 4), and the hard link with the link count of the handle in the folder rule.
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

echo "=== fixed, and premise 4"
for fs in e t tmp; do
  B=$(place_of $fs)
  timeout 300 "$P" fixed "$B/fixed" > "$O/fixed-$fs.txt" 2>&1; echo "fixed $fs exit $?"
  tail -1 "$O/fixed-$fs.txt"
  timeout 600 "$P" premise-file "$B/pf" 2000000 >> "$O/premise-$fs.txt" 2>&1; echo "premise-file $fs exit $?"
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

echo "=== outside the premise: a hard link, with the link count of the handle"
for fs in e t tmp; do
  swap $fs hard-case new2-open 2000000 0
done
echo "=== the same without the link count of the handle, as the first run had it"
export PROBE_NO_HELD_NLINK=1
swap e hard-case new2-open 2000000 0
unset PROBE_NO_HELD_NLINK

echo "=== inside the premise, once more with the probe as it is now"
swap e twice new2-open 1000000 0
swap e twice-alt new2-open 1000000 0
swap e pair new2-open 1000000 0
swap e alt-pair new2-open 1000000 0
echo "=== done"
