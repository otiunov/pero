"""Sums the swap lines of the probe outputs, so that the totals of the specification can be checked.

Usage: python3 sum_runs.py <out folder> [file ...]
"""

import collections
import os
import re
import sys

LOOKUPS = {"wabove", "wlast", "wgone"}


def system_of(place, name):
    if name.startswith("mac"):
        return "apfs"
    if place.startswith("/e/"):
        return "ext4"
    if place.startswith("/t"):
        if place.startswith("/tmp"):
            return "overlayfs"
        return "tmpfs"
    return "?" + place


def main():
    folder = sys.argv[1]
    names = sys.argv[2:] or sorted(os.listdir(folder))
    rows = collections.OrderedDict()
    for name in names:
        if not name.endswith(".txt"):
            continue
        with open(os.path.join(folder, name), encoding="utf-8", errors="replace") as handle:
            for line in handle:
                if not line.startswith("swap "):
                    continue
                fields = dict(re.findall(r"(\w+)=(\S+)", line))
                key = (
                    system_of(fields.get("place", ""), name),
                    fields["reader"],
                    "lookup" if fields["layout"] in LOOKUPS else "scan",
                    fields["layout"],
                    fields.get("paced", "?"),
                    fields.get("absolute", "?"),
                    fields.get("spare_inside", "?"),
                )
                row = rows.setdefault(key, collections.Counter())
                for what in ("calls", "refused", "other", "from_decoy"):
                    row[what] += int(fields.get(what, 0))
                row["runs"] += 1
                row["files"] = row.get("files", 0)
    for key, row in sorted(rows.items()):
        print(" ".join(key), dict(row))
    print()
    totals = collections.OrderedDict()
    for key, row in rows.items():
        system, reader, kind, layout, paced, absolute, spare = key
        if spare == "true":
            continue
        short = (reader, kind, system)
        total = totals.setdefault(short, collections.Counter())
        for what in ("calls", "refused", "other", "from_decoy"):
            total[what] += row[what]
        if paced == "true":
            total["paced_calls"] += row["calls"]
            total["paced_refused"] += row["refused"]
    for short, total in sorted(totals.items()):
        print(" ".join(short), dict(total))
    print()
    grand = collections.Counter()
    for short, total in totals.items():
        reader, kind, system = short
        grand[(reader, kind, "calls")] += total["calls"]
        grand[(reader, kind, "other")] += total["other"]
        grand[(reader, kind, "paced_calls")] += total["paced_calls"]
        grand[(reader, kind, "paced_refused")] += total["paced_refused"]
    for key, value in sorted(grand.items()):
        print(" ".join(key), value)


main()
