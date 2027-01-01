# Test cases of 033-platform-link-attempt

Written from `spec.md` of this folder. The statements that a case holds are named by their letters there (Q, R, X, C, H, G, B, K, T, D, V).

## Kinds, and who runs what

| Kind | What it is | Who writes it | Who runs it |
| --- | --- | --- | --- |
| A | Acceptance test in the new target `tests/acceptance/tests/platform_attempt/`, one test for each case, on both systems | The acceptance test author, from `spec.md` and this file alone | `scripts/check.sh`: locally on macOS 27, on the pull request on Linux, and in `check-macos` |
| U | Unit test in `crates/pero-platform/src/attempt.rs`, against the private trait with the double of the walk’s unit tests | The developer | The same |
| R | A point of the code review | The code reviewer | |
| I | A command of the integration tester | The integration tester | |
| P | The run at the publish of the task | The publish session | |

The acceptance cases are 1 to 14 (fixed) and 20 to 26 (swap). The name of a test carries the number of its case. A case with several parts is one test that walks its parts and names the failing part in its message. The rules T1 to T9 of the specification hold for every acceptance case.

## Conventions of the acceptance cases

- `t` is the path of a new temporary folder as `tempfile::tempdir()` gives it, and `c` is `std::fs::canonicalize(t)`, a path without a link. A case “in `c`” builds every path from `c`; a case “in `t`” from `t`. Both must be absolute, valid UTF-8 and without a `/` at the end, or the test fails with a message that says so. Every part and every round that says “new” has a folder of its own.
- `dir(p)` creates the folder `p` with the folders above it. `file(p, bytes)` creates the file with these bytes and the mode `0o644`, which is read back. `link(p, text)` is `std::os::unix::fs::symlink(text, p)`; the text is used exactly as written. `put(p, text)` replaces what is at `p` by a link in one step: `link(p.next, text)`, then `std::fs::rename(p.next, p)`. `remove(p)` is `std::fs::remove_file(p)`.
- `A` is `WalkAttempt::new(10_000)`; `A(n)` is `WalkAttempt::new(n)`. One `A` is one attempt; a part that says “a new attempt” makes one.
- `Place(p; n)` is an `Ok` whose place has a `path()` with exactly the bytes of `p` and `links()` equal to `n`.
- `File` and `Folder` are about the `Found` of the same `Ok`: for `File`, `is_file()` is true, `is_folder()` is false and `kind` is `None`; for `Folder`, `is_folder()` is true, `is_file()` is false and `kind` is `Some(EntryKind::Folder)`.
- `Io(K)` is `AttemptError::Io` whose `source` has the kind `K`. `IoAs(q)` is `AttemptError::Io` whose `source` has the kind of the error that the test’s own `std::fs::symlink_metadata(q)` gives, which must be an error. The text of the system is never compared.
- In every error that a case expects and that has the field `path`, it is checked to be what the call asked (specification, section 4): the text given to `walk`; the walked path of the place with the name added for `entry`; the walked path of the place for `list` and `enter`. Of `NotAName` the fields `folder` and `name` are checked, and of `OtherAttempt` the field `place`, which is the walked path of the place that was given.
- *The volume gives a number again* is asked by the cases 13, 25 and 26 in one way: in a folder of its own in the temporary folder of the case, `link(p, "a")`, and then 100 times a `put`, of `put(p, "b")` and `put(p, "a")` in turn, with `ino()` of `std::fs::symlink_metadata(p)` noted at the start and after every `put`. The volume gives a number again when two of the 101 noted numbers are the same.
- *The fill* of the cases 8, 13, 25 and 26, below a folder `b`: `file(b/fill/target, b"#")` and the 41 links `link(b/fill/f00, "target")` to `link(b/fill/f40, "target")`. An attempt *walks the fill* when it makes `walk(b/fill/f00)` to `walk(b/fill/f40)` in that order, each of which must be `File`, and in a case in `c` must be `Place(c/fill/target; 1)`. After that the attempt has at least 41 records, 40 of them held, and no link that it reads for the first time later is held.
- `me` is `pero_platform::current_uid()`.
- A name is given to `entry` as `std::ffi::OsStr`; a name with bytes that are no UTF-8 is built with `std::os::unix::ffi::OsStrExt::from_bytes`.

## The fixed acceptance cases

### Case 1. A walk of a text, and what it gives

- Kind A, both systems. Holds Q1, Q7, G1, G3.
- Start, in `c`: `file(c/d/f, b"abc")` with its mode then set to `0o640` and read back; `link(c/l, "d")`; `link(c/d/up, "../d/f")`; `link(c/abs, "<c>/d")`.
- One attempt `A`, and for every step that expects an `Ok` the same values are compared with `pero_platform::walk_path` of the same text: `path()`, `links()`, `kind()`, `mode()` and `owner()` (G1).
  1. `walk(c/d/f)`: `Place(c/d/f; 0)`, `File`; `size` is 3, `mode` is `0o640`, `owner` is `me`; and `device`, `file_number`, `size`, `modified_seconds`, `modified_nanoseconds`, `changed_seconds` and `changed_nanoseconds` are `dev()`, `ino()`, `size()`, `mtime()`, `mtime_nsec()`, `ctime()` and `ctime_nsec()` of the test’s own `std::fs::symlink_metadata(c/d/f)`.
  2. `walk(c/d)`: `Place(c/d; 0)`, `Folder`.
  3. `walk(c/l/f)`: `Place(c/d/f; 1)`, `File`. `walk(c/l)`: `Place(c/d; 1)`, `Folder`.
  4. `walk(c/d/up)`: `Place(c/d/f; 1)`, `File`. `walk(c/abs/f)`: `Place(c/d/f; 1)`, `File`.
  5. `walk(c/d/)`, `walk(c/d/.)` and `walk(c//d/./)`: each `Place(c/d; 0)`, `Folder`. `walk(c/d/f/)`: `IoAs(c/d/f/.)`.
  6. `walk(c/l/../d/f)`: `Place(c/d/f; 1)`, `File`.
  7. `walk("/")`: `Place(/; 0)`, `Folder`.
  8. A second folder in `t`, with `file(t/d/f, b"abc")`: `walk(t/d/f)` is an `Ok` whose `path()`, `links()`, kind, `mode` and `owner` are those of `walk_path(t/d/f)`.
  9. `holds()`: true.

### Case 2. Texts that are refused, and errors that are answers

- Kind A, both systems. Holds Q1, Q5, X3, G1, G3.
- Start, in `c`: `file(c/f, b"x")`; `link(c/dangling, "nowhere")`; `link(c/x, "y")`; `link(c/y, "x")`.
- One attempt `A`:
  1. `walk("")`, `walk("d/f")` and `walk("./f")`: each `AttemptError::NotAbsolute` with the text as `path`. The message of the second is `the path d/f does not start with /`.
  2. `walk("/a\0b")`: `Io(InvalidInput)`.
  3. `walk(c/missing)` and `walk(c/dangling)`: each `Io(NotFound)`.
  4. `walk(c/f/x)`: `IoAs(c/f/x)`.
  5. `walk(c/x)`: `AttemptError::TooManyLinks`; its message is `more than 40 symbolic links on the path <c>/x`.
  6. `walk(c/f)`: `Place(c/f; 0)`, `File`: the attempt goes on after every error above.
  7. `holds()`: true.

### Case 3. The entry of a folder at a place

- Kind A, both systems. Holds Q2, Q7, G2, G3.
- Start, in `c`: `file(c/s/pero/a.yaml, b"a")`; `file(c/files/b, b"bb")`; `link(c/s/pero/b.yaml, "../../files/b")`; `link(c/s/pero/dangling, "nowhere")`; `link(c/s/sub, "pero")`.
- One attempt `A`:
  1. `walk(c/s)` gives the place `p`. `entry(p, "pero")`: `Place(c/s/pero; 0)`, `Folder`; its place is `q`.
  2. `entry(q, "a.yaml")`: `Place(c/s/pero/a.yaml; 0)`, `File`, `size` 1; its place is `fp`.
  3. `entry(q, "b.yaml")`: `Place(c/files/b; 1)`, `File`, `size` 2.
  4. `entry(q, "dangling")` and `entry(q, "missing")`: each `Io(NotFound)`, with `path` `c/s/pero/dangling` and `c/s/pero/missing`.
  5. `entry(p, "sub")`: `Place(c/s/pero; 1)`, `Folder`.
  6. `entry(q, n)` for `n` the empty name, `.`, `..`, `a/b` and the two bytes `a` and NUL: each `AttemptError::NotAName` with `folder` `c/s/pero` and `name` `n`.
  7. `entry(fp, "x")`: `IoAs(c/s/pero/a.yaml/x)`.
  8. `walk("/")` gives the place `root`; with `first` the first part of `c`: `entry(root, first)`: `Place(/<first>; 0)`, `Folder`. The path has one `/`.
  9. `holds()`: true.

### Case 4. The count of links goes on below a place

- Kind A, both systems. Holds Q2, B3, X3 (137 P2).
- Start, in `c`: `dir(c/n0)`; `link(c/n1, "n0")`, `link(c/n2, "n1")` and so on to `link(c/n39, "n38")`; `file(c/n0/f, b"f")`; `link(c/n0/one, "f")`; `link(c/n0/two, "one")`; `link(c/n0/x, "y")`; `link(c/n0/y, "x")`.
- One attempt `A`:
  1. `walk(c/n39)`: `Place(c/n0; 39)`, `Folder`; its place is `p`.
  2. `entry(p, "f")`: `Place(c/n0/f; 39)`, `File`.
  3. `entry(p, "one")`: `Place(c/n0/f; 40)`, `File`.
  4. `entry(p, "two")`: `AttemptError::TooManyLinks` with `path` `c/n0/two`.
  5. `entry(p, "x")`: `AttemptError::TooManyLinks` with `path` `c/n0/x`.
  6. `entry(p, "f")`: as step 2.
  7. `walk(c/n0)` gives the place `p0`, `Place(c/n0; 0)`. `entry(p0, "two")`: `Place(c/n0/f; 2)`, `File`.
  8. `holds()`: true. The attempt keeps more than 40 links, so some are not held.

### Case 5. The listing

- Kind A, both systems. Holds Q3, G2.
- Start, in `c`: `file(c/d/a, b"")`; `file(c/d/b, b"")`; `link(c/d/l, "a")`; `dir(c/d/sub)`; `dir(c/empty)`; `link(c/ld, "d")`; `file(c/f, b"")`; `dir(c/closed)`.
- One attempt `A`:
  1. `walk(c/d)` gives `p`. `list(p)` is `Ok`; every item is `Ok`; the names, as a set, are `a`, `b`, `l` and `sub`. No item is `.` or `..`.
  2. `walk(c/empty)` gives `e`. `list(e)` is `Ok` and gives no item.
  3. `walk(c/ld)`: `Place(c/d; 1)`; `list` of its place gives the four names of step 1.
  4. `walk(c/f)` gives `fp`. `list(fp)`: `AttemptError::Io` with `path` `c/f`, whose source has the kind of the error of the test’s own `std::fs::read_dir(c/f)`.
  5. `walk(c/closed)` gives `cp`. With the mode of `c/closed` set to `0o300` under a guard: `list(cp)` is kept, the guard is dropped, and the result is `Io(PermissionDenied)` with `path` `c/closed`. As the user id 0: `did not check: a folder that may not be read`.
  6. A name that is no UTF-8: the test makes, with `std::fs::write`, a file in a new folder `c/raw` whose name is the one byte `0xff`. When that fails: `did not check: the volume takes no name that is not UTF-8`. Otherwise `list` of the place of `walk(c/raw)` gives one item whose bytes are that byte, and `entry` of that place with that name is `File`.
  7. `holds()`: true.

### Case 6. Whether a folder may be entered

- Kind A, both systems. Holds Q4, G2.
- Start, in `c`: `dir(c/open)`; `dir(c/shut)`; `file(c/f, b"")`.
- One attempt `A`:
  1. `walk(c/open)` gives `p`. `enter(p)`: `Ok(())`.
  2. `walk(c/shut)` gives `s`. With the mode of `c/shut` set to `0o600` under a guard: `enter(s)` is kept, the guard is dropped, and the result is `Io(PermissionDenied)` with `path` `c/shut`. As the user id 0: `did not check: a folder that may not be searched`.
  3. `walk(c/f)` gives `fp`. `enter(fp)` answers as the test’s own `std::fs::symlink_metadata(c/f/.)`: an `Io` of the same kind with `path` `c/f` for its error, and `Ok(())` for its `Ok`.
  4. `walk("/")` gives `root`. `enter(root)`: `Ok(())`.
  5. `holds()`: true.

### Case 7. The end check of links that are held

- Kind A, both systems. Holds C2, C3, C4, C6, H1, H2, H3, H5, X3 (137 H4, point 5).
- Every part has a new folder in `c` with `file(c/r1/v, b"1")`, `file(c/r2/v, b"22")`, `link(c/cur, "r1")` and `link(c/other, "r1")`, and a new attempt `A` that makes `walk(c/cur/v)`, which is `Place(c/r1/v; 1)`. Then the part makes its change, and then `holds()` is asked:
  1. No change: true.
  2. `put(c/cur, "r2")`: false.
  3. `put(c/cur, "r1")`, a new link with the same text: false.
  4. `put(c/cur, "r2")`, then `put(c/cur, "r1")`, there and back: false.
  5. `remove(c/cur)`: false.
  6. `remove(c/cur)`, then `dir(c/cur)`: false. In another folder `remove(c/cur)`, then `file(c/cur, b"x")`: false.
  7. `put(c/other, "r2")`, a link that the attempt did not read: true.
  8. `std::fs::write(c/r1/v, b"333")`: true. The end check asks links, and nothing else.
  9. The attempt makes `walk(c/r1/v)` in the place of `walk(c/cur/v)`, so it read no link; then `put(c/cur, "r2")`: true.
  10. With `link(c/gone, "nowhere")` in the folder, the attempt also makes `walk(c/gone/x)`, which is `Io(NotFound)`; then `put(c/gone, "nowhere")`: false. A link that a failed walk crossed is kept.

### Case 8. The end check of a link that is not held

- Kind A, both systems. Holds R4, C2, H3, H5.
- Every part has a new folder in `c` with the fill, `file(c/r1/v, b"1")`, `file(c/r2/v, b"22")` and `link(c/cur, "r1")`; and a new attempt `A` that walks the fill and then makes `walk(c/cur/v)`, which is `Place(c/r1/v; 1)`. So `c/fill/f40` and `c/cur` are the forty-first and the forty-second link of the attempt. Then the change, then `holds()`:
  1. No change: true.
  2. `put(c/cur, "r2")`: false.
  3. `put(c/cur, "r1")`, a new link with the same text, once: false.
  4. `remove(c/cur)`: false.
  5. `put(c/fill/f40, "target")`: false.
  6. `put(c/fill/f00, "target")`: false.
- No part replaces a link after the fortieth twice: what `holds()` then says depends on the file system (H4). Unit case 49 holds the rule, and case 13, part 3, stages it where the volume gives no number again.

### Case 9. One link under two spellings

- Kind A, both systems; it may not run. Holds R3, R6, C2, H2 (137 H4, point 7).
- It runs where the volume of the temporary folder ignores case: the test makes `file(c/casecheck, b"")` and asks `std::fs::symlink_metadata(c/CASECHECK)`. When that fails: `did not run: the volume of the temporary folder tells case apart`.
- Every part has a new folder in `c` with `file(c/r1/v, b"1")`, `file(c/r2/v, b"22")` and `link(c/cur, "r1")`, and a new attempt:
  1. `A`: `walk(c/cur/v)`: `Place(c/r1/v; 1)`. `walk(c/CUR/v)`: `Place(c/r1/v; 1)`. `holds()`: true.
  2. `A`: `walk(c/cur/v)`: `Place(c/r1/v; 1)`. Then `put(c/cur, "r2")`. `walk(c/CUR/v)`: `Place(c/r2/v; 1)`. `holds()`: false.
  3. `A`: `walk(c/cur/v)`: `Place(c/r1/v; 1)`. Then `put(c/cur, "r2")` and `put(c/cur, "r1")`. `walk(c/CUR/v)`: `Place(c/r1/v; 1)`. `holds()`: false.
  4. `A(1)`: `walk(c/cur/v)`: `Place(c/r1/v; 1)`. `walk(c/CUR/v)`: `AttemptError::TooManyKept` with `bound` 1: the second walked path of a link is a kept path of its own. With `A(2)` both are `Ok`, and `holds()` is true.

### Case 10. One link under a second path of its folder

- Kind A, both systems; it may not run. Holds R3, C2, H2.
- `c2` is a second path of the folder `c`: a path with other bytes that names the same folder, by device and file number, and that holds no symbolic link. The test looks for it as case 24 of `platform_walk` does: on macOS `/System/Volumes/Data` followed by `c`; on Linux the same folder below another mount point of its file system, from `/proc/self/mountinfo`. When there is none: `did not run: the temporary folder has no second path`.
- The parts 1 to 3 of case 9, with `c2/cur/v` in the place of `c/CUR/v`. The places of the second walk are `Place(c2/r1/v; 1)`, `Place(c2/r2/v; 1)` and `Place(c2/r1/v; 1)`.

### Case 11. The bound

- Kind A, both systems. Holds R6, X2, C5, Q5.
- Every part has a new folder in `c` with `file(c/v, b"v")` and `link(c/l1, "v")` to `link(c/l4, "v")`:
  1. `A(3)`: `walk(c/l1)`, `walk(c/l2)` and `walk(c/l3)` are each `Place(c/v; 1)`; the place of the first is `p`. `walk(c/l1)` again: `Place(c/v; 1)`. `walk(c/l4)`: `AttemptError::TooManyKept` with `bound` 3 and `path` `c/l4`; its message is `more than 3 symbolic links were read in one attempt; the path <c>/l4 was not answered`. Then `walk(c/v)`, `walk(c/l1)`, `entry(p, "x")`, `list(p)` and `enter(p)`: each `TooManyKept` with `bound` 3 and with its own `path`. `holds()`: true.
  2. The same as part 1, and `put(c/l2, "v")` before `holds()`: false.
  3. `A(0)`: `walk(c/v)`: `Place(c/v; 0)`. `walk(c/l1)`: `TooManyKept` with `bound` 0. `holds()`: true.
  4. `A(4)`: the four links are each `Place(c/v; 1)`. `holds()`: true.

### Case 12. Ten thousand links in one attempt

- Kind A, both systems. Holds R4, R6, B1, H5 (137 E6).
- Start, in `c`: `file(c/files/w, b"w")`; `dir(c/s/pero)`; the 10 000 links `link(c/s/pero/w00000.yaml, "../../files/w")` to `link(c/s/pero/w09999.yaml, "../../files/w")`; `link(c/extra, "files/w")`.
- One attempt `A`: `walk(c/s/pero)` gives `p`. `list(p)` gives 10 000 names. For every name `entry(p, name)` is `Place(c/files/w; 1)`, `File`. Then `walk(c/extra)`: `AttemptError::TooManyKept` with `bound` 10 000. `holds()`: true.
- On a machine whose limit of descriptors is below 10 000 the case also shows that the links do not stay open; unit case 44 holds the number on every machine.
- On a volume whose links count 0 while they are at rest this case, and the cases 4, 8 and 13 with it, fails and names `OutOfDate`: that is the limit G4 of the specification (its sections 7 and 13), which unit case 66 holds, and no volume that was run is such a one. The case does nothing about it.

### Case 13. One link under a second path of its folder, after the fortieth link

- Kind A, both systems; it may not run. Holds R3 (the cases 2 and 3), R4, C2, H3, H4.
- `c2` is the second path of the folder `c`, found as in case 10. When there is none: `did not run: the temporary folder has no second path`.
- Every part has a new folder in `c` with the fill, `file(c/r1/v, b"1")`, `file(c/r2/v, b"22")` and `link(c/cur, "r1")`, and a new attempt `A` that walks the fill first. So the record of `c/cur` is not held, and the second walked path of that link meets a record that is known by its number, its text and its change date:
  1. `walk(c/cur/v)`: `Place(c/r1/v; 1)`. `walk(c2/cur/v)`: `Place(c2/r1/v; 1)`. `holds()`: true.
  2. `walk(c/cur/v)`: `Place(c/r1/v; 1)`. Then `put(c/cur, "r2")`. `walk(c2/cur/v)`: `Place(c2/r2/v; 1)`. `holds()`: false. The new link was made while the old one was there, so it has another number on every file system.
  3. Only where the volume of `c` does not give a number again; where it does, the part writes `did not check: the volume gives a file number again, so a link after the fortieth that went there and back can pass` and asserts nothing. `walk(c/cur/v)`: `Place(c/r1/v; 1)`. Then `put(c/cur, "r2")` and `put(c/cur, "r1")`. `walk(c2/cur/v)`: `Place(c2/r1/v; 1)`. `holds()`: false.
- With case 26 this is the layout in which the first limit of section 13 of the specification is widest; the row `039-platform-link-handle` makes part 3 strict where a file handle is given.

### Case 14. A place of another attempt

- Kind A, both systems. Holds Q8, Q5, X3.
- Start, in `c`: `file(c/d/f, b"x")`; `link(c/l, "d")`.
- Two attempts, `A1` and `A2`, each an `A`. `A1.walk(c/d)` gives the place `p1`, and `A2.walk(c/d)` gives `p2`; both are `Place(c/d; 0)`.
  1. `p1 == p1.clone()` is true. `p1 == p2` is false: the two have one walked path and one count, and are of two attempts.
  2. `A2.entry(&p1, "f")`, `A2.list(&p1)` and `A2.enter(&p1)`: each `AttemptError::OtherAttempt` whose `place` is `c/d`. The message of the first is `the place <c>/d was given by another attempt`.
  3. `A2.entry(&p1, "..")`: `OtherAttempt`, not `NotAName`: the place is judged before the name (Q5).
  4. `A2.entry(&p2, "f")`: `Place(c/d/f; 0)`, `File`: the attempt goes on. `A1.entry(&p1.clone(), "f")`: the same.
  5. `A1.holds()`: true. Then `A2.enter(&p1)`: `OtherAttempt`: a place of an attempt that has ended is refused as well.
  6. A third attempt `A3`, made after `A1` has ended: `A3.list(&p1)`: `OtherAttempt`. `A3.holds()` and `A2.holds()`: true.
  7. `A4` is `A(0)`. `A4.walk(c/l)`: `AttemptError::TooManyKept` with `bound` 0. Then `A4.enter(&p2)`: `TooManyKept`, not `OtherAttempt`: the state comes first (Q5).

## The swap cases

In every swap case a *call* of the reader is one attempt (T6). The cases make the same *scan* of a text `s`, which in the cases 20 to 24 is the whole call:

1. `A`; `walk(s)` must be `Folder`, with the place `space`.
2. `entry(space, "pero")` must be `Folder`, with the place `pero`.
3. `list(pero)`; its names, every item `Ok`, sorted by their bytes.
4. For every name `entry(pero, name)` must be `File`; its `size` is taken.
5. `held` is `holds()`.

The *answer* is the text `name=size` for every name, joined with `,`. The verdict: when a step answered `AttemptError::OutOfDate`, or `held` is false, the call is *out of date*, whatever came before; otherwise an answer that the case lists is that answer; and everything else is *not allowed*, with its text: another answer, a step that “must be” and is not, and any other error. The rounds, the floors and the lines are T7. The two swappers are T5: the one *in bursts* makes 1 001 moves as fast as it can and then rests until two calls more have returned; the *paced* one rests so after every move.

### Case 20. One link above a tree

- Kind A, both systems; the swapper in bursts (T5, D14). Holds H1, H5, H6, C6.
- A round, in `t`: for `(r1, 1)` and `(r2, 2)`, `file(t/<tree>/space/pero/a.yaml, n bytes)` and `file(t/<tree>/space/pero/b.yaml, n bytes)`; `link(t/cur, "r1")`. The cycle of the swapper: `put(t/cur, "r2")`, `put(t/cur, "r1")`. The call is the scan of `t/cur/space`.
- Allowed: `a.yaml=1,b.yaml=1`; `a.yaml=2,b.yaml=2`; out of date. A round must see both answers.

### Case 21. Two links that each go there and back

- Kind A, both systems; the swapper in bursts. Holds H1, H2 (137 H4, point 5).
- A round, in `t`: for `(oa, 1)` and `(ob, 2)`, `file(t/<tree>/space/pero/m.yaml, n bytes)` and `link(t/<tree>/space/pero/w.yaml, "<t>/inner/w")`; `file(t/ia/w, 1 byte)`; `file(t/ib/w, 2 bytes)`; `link(t/outer, "oa")`; `link(t/inner, "ia")`. The cycle: `put(t/outer, "ob")`, `put(t/inner, "ib")`, `put(t/inner, "ia")`, `put(t/outer, "oa")`. So the two links are together (oa, ia), (ob, ia), (ob, ib), (ob, ia), and never (oa, ib). The call is the scan of `t/outer/space`.
- Allowed: `m.yaml=1,w.yaml=1`; `m.yaml=2,w.yaml=1`; `m.yaml=2,w.yaml=2`; out of date. `m.yaml=1,w.yaml=2` is the mix and is not allowed. A round must see two different answers.

### Case 22. One link under two spellings, replaced

- Kind A, both systems; the swapper in bursts; it may not run, with the reason of case 9. Holds H2 (137 H4, point 7).
- A round, in `t`: for `(r1, 1)` and `(r2, 2)`, `file(t/<tree>/v, n bytes)`, `link(t/<tree>/space/pero/x.yaml, "<t>/cur/v")` and `link(t/<tree>/space/pero/y.yaml, "<t>/CUR/v")`; `link(t/cur, "r1")`. The cycle: `put(t/cur, "r2")`, `put(t/cur, "r1")`. The call is the scan of `t/cur/space`.
- Allowed: `x.yaml=1,y.yaml=1`; `x.yaml=2,y.yaml=2`; out of date. A round must see both answers.

### Case 23. One link under a second path, replaced

- Kind A, both systems; the swapper in bursts; it may not run, with the reason of case 10, for the folder `t` of the first round. Holds H2.
- Case 22, with `t2`, the second path of the folder `t`, in the link of `y.yaml`: `link(t/<tree>/space/pero/y.yaml, "<t2>/cur/v")`.
- Allowed, and what a round must see: as case 22.

### Case 24. One move costs at most one attempt

- Kind A, both systems; the paced swapper (T5). Holds H5 (T6).
- A round: the entries, the cycle and the call of case 21, with the paced swapper: one move, and the next only when two calls more have returned after that move has returned. The attempt of a call reads fewer than 40 links, so every link of it is held, the two that move included.
- Allowed: the three answers of case 21, and out of date. Two calls in a row that are out of date are not allowed, and the text of that failure says so. A round must see two different answers.
- Why it cannot fail by a replacement that takes long: a held link feels a move at one moment (H5). A call that is made wholly while a replacement is under way answers for the old link and holds; only a call that has that moment between its hold and its end check is out of date, and the call after it is made while the swapper rests. The probe ran this call under a busy journal on ext4: 131 896 attempts out of date in 600 000, and none right after another (M18).

### Case 25. Two links that each go there and back, after the fortieth link

- Kind A, both systems; the swapper in bursts. Holds R4, C2, H4, C6.
- A round, in `t`: the entries and the cycle of case 21, and the fill below `t`. The call is one attempt `A` that walks the fill and then makes the steps 1 to 5 of the scan of `t/outer/space` in the same attempt. So the 40 links that the attempt holds are at rest, and no link that moves is held.
- Before its first round the case asks whether the volume of `t` gives a number again (the conventions).
- Allowed: the three answers of case 21, and out of date. The mix `m.yaml=1,w.yaml=2`: where the volume does not give a number again it is not allowed, as in case 21 (H4). Where it does, the case writes `platform_attempt: case 25 did not check: the volume gives a file number again, so a link after the fortieth that went there and back can pass`, counts the mix as a fourth allowed answer and writes it in its line as `K times the mix`, behind the three answers.
- A round must see two different answers of the three. Its floor of calls is 2 000 (T7).
- A count of 0 on a volume that gives a number again does not say that the limit is empty there: this is the layout that shows it least (specification, section 7).

### Case 26. One link under a second path, replaced, after the fortieth link

- Kind A, both systems; the swapper in bursts; it may not run, with the reason of case 10, for the folder `t` of the first round. Holds R3, R4, C2, H4, C6.
- A round, in `t`: the entries and the cycle of case 23, and the fill below `t`. The call is one attempt `A` that walks the fill and then makes the steps 1 to 5 of the scan of `t/cur/space` in the same attempt. So the link `cur` is not held, and it is read under two walked paths, `t/cur` and `t2/cur`.
- Before its first round the case asks whether the volume of `t` gives a number again (the conventions).
- Allowed: `x.yaml=1,y.yaml=1`; `x.yaml=2,y.yaml=2`; out of date. The two mixes, `x.yaml=1,y.yaml=2` and `x.yaml=2,y.yaml=1`: where the volume does not give a number again they are not allowed, as in case 23 (H4). Where it does, the case writes `platform_attempt: case 26 did not check: the volume gives a file number again, so a link after the fortieth that went there and back can pass`, counts the two mixes together as a third allowed answer and writes it in its line as `K times the mix`, behind the two answers.
- A round must see both answers. Its floor of calls is 2 000 (T7).
- This is the layout in which the first limit of section 13 of the specification is widest. On the kernel 7.0.12 the probe saw no mix in it (M16); with the change date cut to a tick of 4 milliseconds, which stands in for a kernel before 6.13, it saw one in 3 332 of 40 000 attempts (M20). The count of this case on ext4 is what says how a kernel fares.

## The unit cases

Each is one test of the module `attempt::tests`, whose name begins with `case_N_`. “The double” answers from a script or from a real temporary folder and counts every question by its kind (the question about an entry, the hold, the listing) and its path, and every handle that is alive.

| No | What the test does | Expected | Holds |
| --- | --- | --- | --- |
| 40 | Two walks of one attempt cross one link, and `entry` comes to it a third time | One hold of the link in the whole attempt; the second and the third crossing ask nothing about the entry. All three give the text and the owner of the one record | R1 |
| 41 | `entry` of a name that is no link; then `entry` of a name whose walked path is a kept path | The first: exactly one question, about the entry path, and the `Found` has the values of that one answer. The second: no question about the entry path | Q2 |
| 42 | `entry` of a name that is a link new to the attempt, whose text is one name of a file | The entry path is asked once and held once; the folder is asked once, for 028 L6; then the part of the text and the look. Nothing is asked twice | Q2, R2 |
| 43 | A place with the count 39; `entry` of a link `a`; and `entry` of a link `b` whose text names a link `c` that is new to the attempt | The count of the first answer is 40; the second is `TooManyLinks`, with `path` as the call asked, and the attempt stays open: the next call is asked as usual. The records of that walk are kept, the one of `c`, its last link, which was refused, as the one of `b`: a second `entry` of `b` is `TooManyLinks` again and makes no hold of `b` or of `c`, and the end check asks the path of `b` and the path of `c` and is false when the path of `c` then gives another number | Q2, B3, X3 |
| 44 | An attempt walks 45 different links, then asks `holds`; a second attempt walks 45 and is dropped | At no moment more than 41 handles are alive; after the forty-first link and after every later one exactly 40; after `holds`, and after the drop, none | R4, R7, B1 |
| 45 | A held record, and a second walked path whose hold gives the same device and file number with any text | One record, kept under both paths; the new handle is closed; two kept paths count for the bound | R3, R6 |
| 46 | A record that is not held, and a second walked path whose hold gives its number: once with its text and its change date, once with another text, once with its text and another change date (in the seconds, and in the nanoseconds alone) | With its text and its change date: the same record, kept under both paths. In each of the other three: `OutOfDate`, and the attempt is out of date | R3 |
| 47 | A second link in the folder of a kept link | The questions are those of case 42: none about the walked path of the first link, and none about a folder but the one of 028 L6 | R5 |
| 48 | The end check of three held records, with scripted answers at the check | The kept paths are asked in the order in which they were kept, one question each. All with their numbers: true. One with another number: false, and the paths behind it are not asked. No symbolic link, an error `NotFound`, and an error `InvalidInput`: each false, and each asked once | C2, C3, C4, D10 |
| 49 | The end check of records that are not held, with scripted holds at the check | One hold for each. The number, the text and the change date of the record: the path holds, also when the hold says that the mount has `nosymfollow`. Another number: false. The number with another text: false. The number and the text with another change date, in the nanoseconds alone: false. No link, an open that failed, and a hold that gave nothing: each false, after one hold. A late hold, which is the number, the text and the change date of the record from a handle with the link count 0: false, after one hold. That is so whatever the question about the entry had counted when the record was made: the part is made once with a record whose question had counted 1 and once with one whose question had counted 0, and both are false (D19). **And the rest, as it is:** a hold that gives a link with the number, the text and the change date of the record holds, also when the script has replaced the link twice in between. And a held record whose path gives its number holds, also with another change date and also with the link count 0: neither is compared for a held link, whose name still gives it | C2, D10, D19, H4, H5 |
| 50 | A link that is kept under two walked paths; at the check the second path names a link with another number | Both paths are asked; `holds` is false | C2, D7 |
| 51 | An attempt is made out of date in each of six ways: a hold that finds no link; a question without an answer sixteen times; sixteen holds that give nothing; sixteen late holds of the forty-first link of an attempt; a link at the look; a known number of a record that is not held with another text | The call answers `OutOfDate`. Every later `walk`, `entry`, `list` and `enter` answers `OutOfDate` with its own `path` and asks nothing, also for a text that `walk` would refuse, for a name that `entry` would refuse and for a place of another attempt; `holds` is false and asks nothing | X1, C1, Q5 |
| 52 | `new(2)`, and three links | The third is `TooManyKept`, and no hold of it was made. Every later call is `TooManyKept` and asks nothing, also `walk` of a text without `/` in front, `entry` of the name `..` and a call with a place of another attempt. `holds` asks the two kept paths | R6, X2, C5, Q5 |
| 53 | A walk that crosses a link and then fails with `NotFound` | `Io`; the path is walked once, and no second walk is made. The next call is asked as usual. The record of the link is asked at the end check | X3, X4 |
| 54 | A hold that gives nothing 15 times and then a link; one that gives nothing 16 times; a hold on a mount with `nosymfollow`, once of a link that is new to the attempt and once of one whose number is that of a held record, by `walk` and by `entry` | Answered after 16 holds; `OutOfDate` after 16; `NoFollowMount` in each of the four, with `path` as the call asked and `link` the walked path of the link. No record is made or changed by it, the attempt stays open, a second walk to the new link asks and holds it again, and the end check asks nothing about it | R2, X1, X3 |
| 55 | `walk` of a text without `/` in front and of one with a NUL byte; `entry` of the five names of acceptance case 3 | `NotAbsolute`, `Io` with `InvalidInput`, `NotAName`: no question in any of them | Q1, Q2 |
| 56 | `list` and `enter` through the double; the listing of the double gives a name, then an error of the kind `Other`, then a name | `list` asks one listing of the walked path and hands on the names. The second item is `Err(AttemptError::Io)` whose source has the kind `Other` and whose `path` is the walked path of the place; the third item still comes; the attempt is open afterwards and its `holds` is true. An error of the listing itself is `Io` with the same `path`. `enter` asks the walked path with `/.` once, and `/.` for the place `/`; an answer without one is asked again, and the sixteenth makes the attempt out of date | Q3, Q4, D12 |
| 57 | The ten variants of `AttemptError` are written with `to_string()`; a function with the bound `Send` takes the five types; the item type of `Listing` is named as `Result<OsString, AttemptError>` | The texts of section 4, with the values; it compiles | Section 4 |
| 58 | The public `WalkAttempt` on a real temporary folder with one link: `walk`, `entry`, `list`, `enter`, `holds`; and once more with a `put` of the link before `holds` | The answers of the acceptance cases 1, 3, 5 and 6 for such a folder; true; and false after the `put` | G1, G2, G3, H3 |
| 59 | A hold gives a text of 13 bytes in a vector with room for 1 024, once for one of the first 40 links and once for a later one | Each record keeps the text in 13 bytes: as a boxed slice, or as a vector whose capacity is 13 | B2 |
| 60 | **A late hold of a link that is not held.** The forty-first link of an attempt, whose question counts 1. Its first hold is late: a link with the link count 0, with a text, a change date and the flag of a mount with `nosymfollow` of its own. Its second hold gives a link with the count 1 and another text and date. The same with 15 late holds in front; with 16; with one hold that gives nothing, one late hold and then an answer; and the first part once more for a link whose question counts 0: a first hold with the count 0, and a second hold with the count 1 and another text and date. And a second walked path whose hold gives the number of a record that is not held, late, with the text and the change date of the record, and then once more with the count 1 | The second hold is the answer: the text of the record and the target of the walk are its text, and no `NoFollowMount` comes. Its change date is the one of the record: a later hold of that number with that text and the date of the first hold makes the attempt out of date. After 15: answered, with 16 holds. After 16: `OutOfDate`, and the attempt is out of date. The two kinds count together towards the 16. With the count 0 in the question nothing differs: the first hold is late and is made again, and the second hold is the answer, because what the question counted is not read (D19). Under the second walked path the late hold is made again although it has the text and the date of the record, and the hold after it is the same record | R2, X1, D19 |
| 65 | **A late hold of a link that is held, or will be.** The first link of an attempt, with a first hold that is late, and a second hold scripted with the count 1 and another text; made once with a question about the entry that counts 1 and once with one that counts 0, and nothing differs. The same with the flag of a mount with `nosymfollow` in the late hold. Then a second walked path whose hold gives the number of that held record, late and with another text. And the fortieth and the forty-first link of one attempt, each with a late first hold | One hold of the first link: the late hold is used, the record is held and has its text, and the walk follows it; the second hold of the script is never made. With the flag: `NoFollowMount`, after one hold. Under the second walked path: one hold, the record is the answer with its own text, and the attempt stays open. The fortieth link is answered after one hold, and the forty-first after two. At the end check each held record is asked by its path, and holds when the path gives its number | R2, R3, H5, D16 |
| 61 | The walk of one path, as `walk_path` and `open_walked` make it, through the double, with a hold that gives a link with the link count 0, once after a question that counted 1 and once after a question that counted 0 | One hold in each, and its text is followed: the walk of one path answers as before | K4 |
| 62 | Through the double, a link at the last part, in a folder with the sticky bit and the write bit for others, that belongs neither to `me` nor to the owner of the folder: by `walk` of its text, and by `entry` of its name below the place of the folder | `ForeignLink` in both, with `path` as the call asked, `link` the walked path of the link and `owner` the owner of the link. The attempt stays open, and the next call is asked as usual. The record of the link is kept: a second walk to it makes no hold, and the end check asks its path and is false when the path then gives another number | X3, G1 |
| 63 | Through the double, an entry that the question finds a symbolic link and whose open fails with `PermissionDenied`: by `walk` of its text, and by `entry` of its name | `UnreadableLink` in both, with `path` as the call asked and `link` the walked path of the link. The attempt stays open. No record is kept of the link: a second walk to it asks and opens again, and the end check asks nothing about it and is true | X3, G1 |
| 64 | Through the double, two attempts: `entry`, `list` and `enter` of the second with a place of the first, while the first is alive, after its `holds` and after it was dropped; then with a place of its own. And `WalkAttempt::new` 1 000 times, each attempt dropped at once, with a place of the first kept | `OtherAttempt` with the walked path of the place as `place`, each time; no question is asked, no record is made, and the state does not change. The place of its own is asked as usual. None of the 1 000 attempts takes the kept place | Q8, Q5, X3 |
| 66 | **A file system whose links count 0 while they are at rest.** Through the double, a device `z` on which every question about a link and every handle of a link gives the link count 0, with nothing replaced, and a device `n` whose links count 1. *Part 1:* an attempt walks 40 different links of `z` and asks `holds`. *Part 2:* a new attempt walks the same 40 links; then a second walked path whose hold gives the number of one of those records; then a link of `n` that is new to the attempt; then a link of `z` whose number no record has. *Part 3:* a new attempt walks the 40 links of `z` and the link of `n`, and asks `holds` | *Part 1:* each link is answered after one hold and its record is held; the end check asks each of the 40 paths once, and `holds` is true. *Part 2:* the second walked path is answered after one hold, by the record; the link of `n` is answered after one hold, and its record is not held; the last link is held sixteen times, every hold is late, the call answers `OutOfDate`, every later call answers `OutOfDate` and asks nothing, and `holds` is false and asks nothing. *Part 3:* `holds` is true: the end check holds the link of `n` once, and asks the 40 others by their paths | R2, C2, X1, G4, D19 |

## Review, integration and publish

| No | Kind | What | Expected | Holds |
| --- | --- | --- | --- | --- |
| 70 | R | `src/attempt.rs` is searched for the texts `unsafe`, `target_os` and `libc::`, and for everything in it that lives longer than an attempt; the difference of the branch is read for `src/sys/`, for every manifest, for `src/lib.rs` and for `src/walk.rs` | None of the texts. One `static` in `src/attempt.rs`, the `AtomicU64` of Q8, and no other `static`, no thread-local value and no cache. In `src/sys/` only the two fields of K1 in `mod.rs`, filled from the answer that `hold_link` already has: no new call, no `unsafe`, no branch by system. No change in a manifest. `lib.rs` has the three changes of K3. In `walk.rs` only what K4 allows; the unit cases of 028 and 036 have their names and their assertions | K1 to K5, Q8, R7 |
| 71 | R | Every call to the system in `src/attempt.rs` and in what it calls; and everything there that could wait or read the process | `std::fs::symlink_metadata`, the hold of `src/sys/`, `std::fs::read_dir`, and no other. No sleep, no clock, no lock, no read of the environment or of the current directory; of the process only the effective user id, for 028 L6, and the one atomic step of Q8 | Q6, B4 |
| 72 | R | The doc comments of the five public items, and the two attributes `#[must_use]` | What section 4 lists: the first limit of section 13, what one replacement can cost a link that is read after the fortieth, that no attempt holds which reads such a link on a file system whose links count 0 while they are at rest, and that a listing is outside the end check. The two attributes have the texts of section 4 | Section 4, D18 |
| 73 | I | `scripts/check.sh` in the worktree on macOS 27; then the target `platform_attempt` 20 times with `--nocapture` | Green; 20 times `ok`; on the Mac of the loop no line `did not run` for the cases 9, 10, 13, 22, 23 and 26, and no line `did not check` for the cases 13, 25 and 26, so no mix is allowed there and part 3 of case 13 is asserted. The lines of the swap cases of every run are in `integration-N.md` | T1 to T9, H4, V1 |
| 74 | I | In a container of `ubuntu:26.04`, as an ordinary user, without a privilege and without a `mount`: the unit tests of `pero-platform` and the targets `platform_attempt` and `platform_walk`, once with `TMPDIR` on ext4 that has two mount points, and once with `TMPDIR` on tmpfs. The two mount points come from naming one volume twice in the `docker run`: `-v pero-linux-ext4:/e -v pero-linux-ext4:/e2`, with `TMPDIR` below `/e` | All `ok`. On ext4 the cases 10, 13, 23 and 26 of `platform_attempt` run: no line `did not run` for them. It is a condition of publishing: on the pull request check the temporary folder has no second path, so there R3, case 1, is held by unit case 45 alone and the layout of the cases 13 and 26 is not staged at all. On ext4 the cases 13, 25 and 26 each write their line `did not check`, and the report gives the lines of numbers of 25 and 26, with the counts of the mix and the kernel of the line of the system. On tmpfs the cases 10, 13, 23 and 26 write `did not run`, and case 25 writes no line `did not check`. A count above 0 fails nothing and contradicts no statement; it is news for the first limit of section 13 of the specification, which saw none on the kernel 7.0.12, and is reported as such. A count of 0 is not “the limit is empty on that kernel” (section 7 of the specification). Every volume of the loop lies on one ext4 device, which other sessions load; no case can fail by that load, because case 24 moves held links alone and no other case forbids out of date | R3, H2, H4, H5, K4, V1 |
| 75 | I | `git diff --stat` of the branch against main for `tests/acceptance/` | Only files below `tests/acceptance/tests/platform_attempt/` | K5 |
| 76 | P | The run of `check-macos` for the pushed branch; and the log of the Linux check of the pull request | Section 7 of the specification, V1 to V6, with the seven lines of the swap cases from the run on macOS. From the Linux check: the line of the system, the lines of the cases 25 and 26, and every line `did not run` and `did not check` of the cases 13, 25 and 26, reported word for word; no count is a condition, and a count of 0 goes to the board with the words of V3 | H4, H7, V1 to V6 |
