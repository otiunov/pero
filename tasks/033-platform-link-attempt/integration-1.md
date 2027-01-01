Verdict: approved

# Integration 1 of 033-platform-link-attempt

Tested: the branch `task/033-platform-link-attempt` at the merge commit `586096e`. That commit merges `origin/main` at `2cc2ba2` (task 142, `pero-config` only) into the branch head `bd7ec65` (code review 1 approved). The merge was an ordinary merge and was clean. Only `docs/open-questions.md` was merged automatically, and nothing in `crates/pero-platform` or `tests/acceptance/tests/platform_attempt/` changed. Every run below is on that tree, so the tree that will be published has already passed the whole check on macOS and on Linux.

## Findings

None at any level. No test failed on macOS or on Linux, so nothing was run again and nothing is flaky. No failure comes from merged code.

- No swap case named an answer. No case named `OutOfDate` where it must not: cases 4, 8, 12 and 13 passed in every run on both systems. Case 24 never reported two calls in a row out of date.
- The watchdog ended no round on any system.
- The mix of cases 25 and 26 is allowed on ext4. It was counted 0 times in each of the 4 runs on ext4: 160 000 calls for each case, on kernel 7.0.12-linuxkit. Section 7 of the specification applies: a count of 0 does not mean that the first limit of section 13 is empty on that kernel.

## What I ran

### macOS 27.3.1 (build 26C91), APFS, 12 processors

I built into a folder of my own, `target/it1-033/build`, which only this tree ever used, and cleared it at the end with `cargo clean` (7.0 GiB). The load average was 6 to 17, from other sessions and from my container run, which overlapped the first twelve runs of row 73.

1. `cargo test -p pero-acceptance --locked --test ops_wire_prune case_67`, alone and first: `1 passed`.
2. `scripts/check.sh` under `timeout 7200`: `==> all checks passed`, about 6 minutes.
   - 96 test programs: 4 646 passed, 0 failed, 0 ignored.
   - `pero-platform` has 157 unit tests. `platform_attempt` 21 passed in 65.0 s, `platform_walk` 25 passed.
   - `api_server` passed, case 51 included.
   - The lines of `platform_attempt` in the check are below, with the folder of a round written as `<c>`.
3. Row 73: `platform_attempt` 20 times, one after the other, each with `--nocapture` under `timeout 1800`, from `target/it1-033/mac20.sh`.
   - All 20 runs: exit 0 and `21 passed; 0 failed`, in 63.9 s to 95.3 s.
   - The only other line in every run: `platform_attempt: case 5 did not check: the volume takes no name that is not UTF-8`.
   - No run wrote `did not run` for any case, so cases 9, 10, 13, 22, 23 and 26 ran every time.
   - No run wrote `did not check` for cases 13, 25 or 26. APFS gives no number again, so the mix is not allowed here and part 3 of case 13 was asserted.
   - Every swap case passed 5 of 5 rounds in every run.

The lines of `platform_attempt` in the check on the Mac:

```
platform_attempt: the system: macos, version 27.3.1, build 26C91; processors 12; the folder of a round <c>
platform_attempt: case 5 did not check: the volume takes no name that is not UTF-8
platform_attempt: case 20: 5 of 5 rounds passed; the numbers of the reader: 50000 calls returned, 27582 moves, 20979 times a.yaml=1,b.yaml=1, 20976 times a.yaml=2,b.yaml=2, 8045 times out of date
platform_attempt: case 21: 5 of 5 rounds passed; the numbers of the reader: 50000 calls returned, 44954 moves, 4298 times m.yaml=1,w.yaml=1, 13706 times m.yaml=2,w.yaml=1, 8813 times m.yaml=2,w.yaml=2, 23183 times out of date
platform_attempt: case 23: 5 of 5 rounds passed; the numbers of the reader: 50000 calls returned, 59393 moves, 2391 times x.yaml=1,y.yaml=1, 2300 times x.yaml=2,y.yaml=2, 45309 times out of date
platform_attempt: case 22: 5 of 5 rounds passed; the numbers of the reader: 50000 calls returned, 59274 moves, 2452 times x.yaml=1,y.yaml=1, 2486 times x.yaml=2,y.yaml=2, 45062 times out of date
platform_attempt: case 24: 5 of 5 rounds passed; the numbers of the reader: 50000 calls returned, 17511 moves, 11788 times m.yaml=1,w.yaml=1, 23777 times m.yaml=2,w.yaml=1, 12016 times m.yaml=2,w.yaml=2, 2419 times out of date
platform_attempt: case 25: 5 of 5 rounds passed; the numbers of the reader: 10000 calls returned, 103868 moves, 51 times m.yaml=1,w.yaml=1, 986 times m.yaml=2,w.yaml=1, 86 times m.yaml=2,w.yaml=2, 8877 times out of date
platform_attempt: case 26: 5 of 5 rounds passed; the numbers of the reader: 10000 calls returned, 105715 moves, 97 times x.yaml=1,y.yaml=1, 101 times x.yaml=2,y.yaml=2, 9802 times out of date
```

#### The swap lines of the 20 runs of row 73

Every one of the 140 lines has the form `platform_attempt: case N: 5 of 5 rounds passed; the numbers of the reader: C calls returned, M moves, K times <answer> …, K times out of date`, and every line says 5 of 5 rounds. So the table keeps only the numbers. Each cell is C; M; the counts of the answers in the order of the test's line; out of date. The answers in that order are:

- case 20: `a.yaml=1,b.yaml=1`, `a.yaml=2,b.yaml=2`
- case 21, 24 and 25: `m.yaml=1,w.yaml=1`, `m.yaml=2,w.yaml=1`, `m.yaml=2,w.yaml=2`
- case 22, 23 and 26: `x.yaml=1,y.yaml=1`, `x.yaml=2,y.yaml=2`

Each run also wrote the line of the system as in the check. The lines word for word are in `target/it1-033/logs/mac-attempt-1.log` to `mac-attempt-20.log`, and collected in `target/it1-033/logs/mac20-swap-lines.txt`.

| Run | Case 20 | Case 21 | Case 22 | Case 23 |
| --- | --- | --- | --- | --- |
| 1 | 50000; 27216; 21119, 21102; 7779 | 50000; 45240; 3983, 13156, 8893; 23968 | 50000; 59233; 3192, 3135; 43673 | 50000; 60640; 2605, 2597; 44798 |
| 2 | 50000; 27498; 20986, 21053; 7961 | 50000; 45265; 4168, 13071, 8481; 24280 | 50000; 59109; 2401, 2503; 45096 | 50000; 59728; 2227, 2278; 45495 |
| 3 | 50000; 27581; 21150, 21107; 7743 | 50000; 44883; 4218, 13481, 8782; 23519 | 50000; 59564; 2359, 2504; 45137 | 50000; 60250; 2478, 2303; 45219 |
| 4 | 50000; 27315; 21168, 21076; 7756 | 50000; 45405; 3948, 13001, 8722; 24329 | 50000; 59200; 2543, 2490; 44967 | 50000; 59941; 2267, 2322; 45411 |
| 5 | 50000; 27448; 21133, 21054; 7813 | 50000; 45229; 4117, 13064, 8656; 24163 | 50000; 59142; 2389, 2376; 45235 | 50000; 60288; 2327, 2298; 45375 |
| 6 | 50000; 27461; 21209, 21158; 7633 | 50000; 45136; 4129, 13231, 8731; 23909 | 50000; 59493; 2350, 2294; 45356 | 50000; 60029; 2392, 2347; 45261 |
| 7 | 50000; 27423; 21079, 21149; 7772 | 50000; 45429; 4012, 13245, 8773; 23970 | 50000; 59724; 2260, 2329; 45411 | 50000; 57175; 3997, 4484; 41519 |
| 8 | 50000; 26586; 22034, 21697; 6269 | 50000; 43185; 5109, 14201, 9298; 21392 | 50000; 55613; 4756, 5083; 40161 | 50000; 60007; 2585, 2364; 45051 |
| 9 | 50000; 27428; 20826, 20662; 8512 | 50000; 45022; 4039, 13351, 8943; 23667 | 50000; 56628; 6443, 6067; 37490 | 50000; 60718; 6198, 5974; 37828 |
| 10 | 50000; 27330; 20798, 20927; 8275 | 50000; 45773; 3777, 13205, 9004; 24014 | 50000; 59139; 2298, 2321; 45381 | 50000; 59921; 2299, 2215; 45486 |
| 11 | 50000; 26119; 21837, 21421; 6742 | 50000; 45082; 4054, 13218, 8753; 23975 | 50000; 57248; 3560, 3675; 42765 | 50000; 60164; 2320, 2255; 45425 |
| 12 | 50000; 27876; 20224, 20286; 9490 | 50000; 44913; 4098, 13298, 8764; 23840 | 50000; 59391; 2674, 2618; 44708 | 50000; 61732; 4121, 4427; 41452 |
| 13 | 50000; 27302; 21236, 21217; 7547 | 50000; 44889; 4232, 13637, 8796; 23335 | 50000; 59179; 2556, 2460; 44984 | 50000; 60321; 2506, 2397; 45097 |
| 14 | 50000; 27229; 21046, 21034; 7920 | 50000; 45033; 4234, 13430, 8678; 23658 | 50000; 58828; 2332, 2458; 45210 | 50000; 60048; 2453, 2423; 45124 |
| 15 | 50000; 27526; 20751, 20720; 8529 | 50000; 46092; 3639, 12773, 9111; 24477 | 50000; 61551; 2250, 2293; 45457 | 50000; 61039; 2464, 2618; 44918 |
| 16 | 50000; 27408; 21023, 21022; 7955 | 50000; 45526; 4082, 12816, 8554; 24548 | 50000; 59017; 2602, 2614; 44784 | 50000; 59840; 2424, 2465; 45111 |
| 17 | 50000; 27217; 21295, 21177; 7528 | 50000; 45172; 4157, 13412, 8721; 23710 | 50000; 59163; 2762, 2721; 44517 | 50000; 60863; 2280, 2260; 45460 |
| 18 | 50000; 27385; 20455, 20350; 9195 | 50000; 45240; 4198, 13152, 8612; 24038 | 50000; 59342; 2548, 2509; 44943 | 50000; 59833; 2583, 2401; 45016 |
| 19 | 50000; 27207; 21200, 21234; 7566 | 50000; 45339; 4093, 13287, 8611; 24009 | 50000; 58930; 2491, 2626; 44883 | 50000; 59714; 2492, 2330; 45178 |
| 20 | 50000; 27181; 21265, 21196; 7539 | 50000; 45097; 4110, 13212, 8599; 24079 | 50000; 58956; 2436, 2261; 45303 | 50000; 59805; 2467, 2278; 45255 |

| Run | Case 24 | Case 25 | Case 26 |
| --- | --- | --- | --- |
| 1 | 71382; 12700; 16845, 34547, 17558; 2432 | 10000; 103990; 46, 944, 64; 8946 | 10000; 105938; 92, 101; 9807 |
| 2 | 50000; 17246; 11889, 24043, 12112; 1956 | 10000; 104344; 45, 966, 72; 8917 | 10000; 106272; 96, 100; 9804 |
| 3 | 50000; 17090; 11928, 23983, 12210; 1879 | 10000; 104787; 50, 991, 65; 8894 | 10000; 106533; 100, 107; 9793 |
| 4 | 50000; 17265; 11883, 23877, 12006; 2234 | 10000; 103572; 147, 946, 75; 8832 | 10000; 106863; 93, 105; 9802 |
| 5 | 50000; 17171; 11969, 24013, 12149; 1869 | 10000; 104914; 50, 1021, 52; 8877 | 10000; 105874; 97, 105; 9798 |
| 6 | 50000; 17185; 11921, 24085, 12105; 1889 | 10000; 104758; 43, 988, 66; 8903 | 10000; 106073; 95, 97; 9808 |
| 7 | 83282; 8734; 19539, 41327, 20841; 1575 | 10000; 104787; 292, 1332, 369; 8007 | 10000; 108624; 726, 799; 8475 |
| 8 | 245345; 5000; 61372, 121556, 60375; 2042 | 10000; 104819; 48, 952, 76; 8924 | 10000; 106048; 94, 107; 9799 |
| 9 | 55066; 14603; 13346, 26437, 13401; 1882 | 10000; 104518; 47, 974, 78; 8901 | 10000; 107354; 274, 236; 9490 |
| 10 | 50000; 17267; 11870, 23973, 12113; 2044 | 10000; 103997; 191, 1174, 250; 8385 | 10000; 106123; 93, 99; 9808 |
| 11 | 51097; 12258; 12203, 23660, 13149; 2085 | 10000; 106122; 49, 991, 76; 8884 | 10000; 108138; 90, 105; 9805 |
| 12 | 62690; 9410; 14372, 30673, 15293; 2352 | 10000; 105136; 60, 926, 86; 8928 | 10000; 108843; 419, 415; 9166 |
| 13 | 50000; 17363; 11878, 23935, 12038; 2149 | 10000; 104473; 47, 994, 85; 8874 | 10000; 106136; 92, 94; 9814 |
| 14 | 50000; 17183; 11953, 24031, 12039; 1977 | 10000; 103513; 47, 995, 72; 8886 | 10000; 105771; 94, 99; 9807 |
| 15 | 50000; 17197; 11899, 23903, 12032; 2166 | 10000; 105982; 49, 998, 77; 8876 | 10000; 105693; 96, 94; 9810 |
| 16 | 50000; 17269; 11988, 24088, 12113; 1811 | 10000; 104200; 49, 1075, 58; 8818 | 10000; 105943; 90, 104; 9806 |
| 17 | 50000; 17352; 11929, 24003, 12066; 2002 | 10000; 104143; 47, 1006, 62; 8885 | 10000; 105998; 93, 100; 9807 |
| 18 | 50000; 17357; 11872, 23897, 12074; 2157 | 10000; 103969; 49, 1021, 61; 8869 | 10000; 106002; 93, 98; 9809 |
| 19 | 50000; 17335; 11916, 24006, 12078; 2000 | 10000; 103900; 46, 990, 74; 8890 | 10000; 105496; 91, 100; 9809 |
| 20 | 50000; 17261; 11976, 24116, 12123; 1785 | 10000; 103919; 47, 1028, 65; 8860 | 10000; 105629; 93, 103; 9804 |

Case 24 held its rule in the 1 268 862 calls of the 20 runs. In runs 1, 7, 8, 9, 11 and 12 its rounds returned more than 10 000 calls each. Those runs overlapped the container run or a load average of 15 and more, and there the floor of 1 000 moves was the last floor to be met (run 8: 5 000 moves, exactly the floor of its five rounds, against 245 345 calls). The paced swapper waits for two calls per move, so T7 allows that.

### Linux, container `pero-linux-it1-033`

**Setup.**

- The container: `docker run --rm --init`, image `ubuntu:26.04`, kernel 7.0.12-linuxkit, 12 processors, rustc 1.101.0. Tests ran as an ordinary user with the id 1001 and a limit of 1 024 descriptors, with no privilege and no `mount`.
- Volumes and folders:
  - `pero-linux-cargo` at `/cargo`.
  - `pero-linux-ext4` at `/e` and again at `/e2`.
  - `pero-linux-target-137` at `/tgt`, with the build folders `/tgt/u033i/t` and `/tgt/u033i/w`.
  - `--tmpfs /t:exec,mode=1777`, and the worktree read-only at `/src`.
  - `/cargo`, `/e`, `/e2` and `/tgt` are all `254:1 … ext4 /dev/vda1`.
- Time limits: `timeout 11400` around the `docker run`, `timeout 10800` inside the container and `timeout 10000` for the user's script.
- Scripts and command: `target/it1-033/linux/outer.sh` and `inner.sh`, with the command in `target/it1-033/linux/docker-cmd.txt`.
- The builds ran with `CARGO_NET_OFFLINE=true`.
- The whole run took 14.5 minutes. The load average inside the container was 2 to 4.

**Row 74, part A**, built from `/src`. Every line below is word for word.

- *ext4* (`TMPDIR=/e/it1-033/tmp`):
  - The unit tests of `pero-platform`: `154 passed; 0 failed`.
  - `platform_attempt`, run 1: `21 passed; 0 failed`, 64.6 s.
  - `platform_walk`: `25 passed; 0 failed`.
  - Cases 10, 13, 23 and 26 ran: no line `did not run` names them.
- *tmpfs* (`TMPDIR=/t/tmp`):
  - The unit tests of `pero-platform`: `154 passed; 0 failed`.
  - `platform_attempt`: `21 passed; 0 failed`, 31.0 s.
  - `platform_walk`: `25 passed; 0 failed`.
  - Cases 10, 13, 23 and 26 wrote `did not run`, and case 25 wrote no `did not check`, as row 74 expects.
- *ext4 again:* `platform_attempt` three more times (runs 2 to 4): each `21 passed; 0 failed`, 62.7 s to 64.0 s.
- Both temporary folders were empty after the runs (`entries left … 0`).

The lines `did not run` and `did not check` of `platform_attempt`, the same in all four runs on ext4:

```
platform_attempt: case 9 did not run: the volume of the temporary folder tells case apart
platform_attempt: case 22 did not run: the volume of the temporary folder tells case apart
platform_attempt: case 13 did not check: the volume gives a file number again, so a link after the fortieth that went there and back can pass
platform_attempt: case 25 did not check: the volume gives a file number again, so a link after the fortieth that went there and back can pass
platform_attempt: case 26 did not check: the volume gives a file number again, so a link after the fortieth that went there and back can pass
```

The line of the system on ext4. The folder of a round differs by run, and this is run 1:

```
platform_attempt: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round /e/it1-033/tmp/.tmpSFZ4AA; its mount /e, type ext4, options rw,relatime
```

The number lines of cases 25 and 26 on ext4, word for word:

```
run 1: platform_attempt: case 25: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 2820753 moves, 1306 times m.yaml=1,w.yaml=1, 2652 times m.yaml=2,w.yaml=1, 1337 times m.yaml=2,w.yaml=2, 0 times the mix, 34705 times out of date
run 1: platform_attempt: case 26: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 2952834 moves, 2567 times x.yaml=1,y.yaml=1, 2570 times x.yaml=2,y.yaml=2, 0 times the mix, 34863 times out of date
run 2: platform_attempt: case 25: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 2839693 moves, 1343 times m.yaml=1,w.yaml=1, 2742 times m.yaml=2,w.yaml=1, 1370 times m.yaml=2,w.yaml=2, 0 times the mix, 34545 times out of date
run 2: platform_attempt: case 26: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 2975813 moves, 2641 times x.yaml=1,y.yaml=1, 2653 times x.yaml=2,y.yaml=2, 0 times the mix, 34706 times out of date
run 3: platform_attempt: case 25: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 2853214 moves, 1331 times m.yaml=1,w.yaml=1, 2712 times m.yaml=2,w.yaml=1, 1352 times m.yaml=2,w.yaml=2, 0 times the mix, 34605 times out of date
run 3: platform_attempt: case 26: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 3014425 moves, 2713 times x.yaml=1,y.yaml=1, 2737 times x.yaml=2,y.yaml=2, 0 times the mix, 34550 times out of date
run 4: platform_attempt: case 25: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 2862335 moves, 1329 times m.yaml=1,w.yaml=1, 2682 times m.yaml=2,w.yaml=1, 1353 times m.yaml=2,w.yaml=2, 0 times the mix, 34636 times out of date
run 4: platform_attempt: case 26: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 3015674 moves, 2701 times x.yaml=1,y.yaml=1, 2714 times x.yaml=2,y.yaml=2, 0 times the mix, 34585 times out of date
```

The other swap cases on ext4 passed 20 of 20 rounds in all four runs. Each cell is calls; moves; answers; out of date:

| Case | Run 1 | Run 2 | Run 3 | Run 4 |
| --- | --- | --- | --- | --- |
| 20 | 200000; 561433; 1529, 1573; 196898 | 200000; 574356; 926, 769; 198305 | 200000; 562942; 803, 745; 198452 | 200000; 562040; 936, 743; 198321 |
| 21 | 200000; 989286; 277, 1678, 393; 197652 | 200000; 1048352; 320, 1168, 416; 198096 | 200000; 1040675; 323, 1187, 436; 198054 | 200000; 1031425; 293, 1181, 423; 198103 |
| 23 | 200000; 1355780; 804, 803; 198393 | 200000; 1391317; 832, 838; 198330 | 200000; 1371769; 775, 797; 198428 | 200000; 1391911; 786, 790; 198424 |
| 24 | 200000; 100003; 25017, 75039, 50002; 49942 | 200000; 99988; 25042, 75055, 50009; 49894 | 200000; 99995; 25028, 75052, 49993; 49927 | 200000; 100003; 25020, 75058, 50004; 49918 |

The lines of `platform_attempt` on tmpfs, word for word. The folder of a round is as printed:

```
platform_attempt: the system: linux, kernel 7.0.12-linuxkit; processors 12; the folder of a round /t/tmp/.tmpjEjLdI; its mount /t, type tmpfs, options rw,nosuid,nodev,relatime
platform_attempt: case 9 did not run: the volume of the temporary folder tells case apart
platform_attempt: case 22 did not run: the volume of the temporary folder tells case apart
platform_attempt: case 10 did not run: the temporary folder has no second path
platform_attempt: case 13 did not run: the temporary folder has no second path
platform_attempt: case 23 did not run: the temporary folder has no second path
platform_attempt: case 26 did not run: the temporary folder has no second path
platform_attempt: case 20: 20 of 20 rounds passed; the numbers of the reader: 200000 calls returned, 1102800 moves, 762 times a.yaml=1,b.yaml=1, 753 times a.yaml=2,b.yaml=2, 198485 times out of date
platform_attempt: case 21: 20 of 20 rounds passed; the numbers of the reader: 200000 calls returned, 2064510 moves, 600 times m.yaml=1,w.yaml=1, 1286 times m.yaml=2,w.yaml=1, 639 times m.yaml=2,w.yaml=2, 197475 times out of date
platform_attempt: case 24: 20 of 20 rounds passed; the numbers of the reader: 200000 calls returned, 100014 moves, 45483 times m.yaml=1,w.yaml=1, 94937 times m.yaml=2,w.yaml=1, 50000 times m.yaml=2,w.yaml=2, 9580 times out of date
platform_attempt: case 25: 20 of 20 rounds passed; the numbers of the reader: 40000 calls returned, 5620603 moves, 2595 times m.yaml=1,w.yaml=1, 5287 times m.yaml=2,w.yaml=1, 2641 times m.yaml=2,w.yaml=2, 29477 times out of date
```

`platform_walk` passed its swap cases 20 of 20 rounds on both volumes. Its case 24 answered `0 times Changed` on ext4 and wrote `did not run` on tmpfs. Its other `did not run` lines (cases 9, 11, 13, 14 and 23) are those of earlier steps.

**Part B, the whole check on Linux.**

- I copied the tracked files (`target/it1-033/linux/tracked.txt`, the list of `git ls-files` at the merge commit) to `/t/src`, because the check writes the dashboard build into the tree. The SHA-256 of `attempt.rs`, `walk.rs`, `sys/mod.rs` and `lib.rs` of `pero-platform` were the same in `/src` and in the copy.
- Bun 1.5.0, the version of `crates/pero-dashboard/ui/.bun-version`, was installed into the test user's home in the container. That install and `bun install` inside the check are the only network connections.
- `scripts/check.sh` under `timeout 7200`, with `TMPDIR=/t/tmpb`: `check exit 0`, `==> all checks passed`, about 7 minutes.
  - 96 test programs: 4 643 passed, 0 failed, 0 ignored.
  - `pero-platform` 154, `platform_attempt` 21 and `platform_walk` 25.
  - `api_server` passed, case 51 included.
- In the check, on tmpfs, `platform_attempt` wrote the same `did not run` lines as part A, and every swap case passed 20 of 20 rounds.
- After the check one entry was left in `/t/tmpb`. I did not look into what it was (the Bun install of the check also ran with that `TMPDIR`), and it went with the container's tmpfs. No test reported it, and I record it as an observation only.

### Row 75 and the freeze

- `git diff --stat origin/main...HEAD -- tests/acceptance/` names only the 11 files below `tests/acceptance/tests/platform_attempt/`: `at_rest.rs`, `bounds.rs`, `end_check.rs`, `folders.rs`, `main.rs`, `places.rs`, `support.rs`, `support/mounts.rs`, `support/swap.rs`, `swapped.rs` and `two_paths.rs`, 3 317 insertions. These are the files that `notes.md` lists.
- `git diff --exit-code b8d2526 HEAD -- tests/acceptance/tests/platform_attempt` is empty after the merge.

## The rows of `test-cases.md`

| Row | Result |
| --- | --- |
| 73 | Met. `scripts/check.sh` is green on macOS 27. `platform_attempt` passed 20 times and once more in the check. No `did not run` and no `did not check` for the cases that the row names. The swap lines are above |
| 74 | Met. Everything passed on ext4 with two mount points and on tmpfs. On ext4 cases 10, 13, 23 and 26 ran. On ext4 cases 13, 25 and 26 wrote their `did not check`. On tmpfs cases 10, 13, 23 and 26 wrote `did not run` and case 25 no `did not check`. The mix was counted 0 times in 4 × 40 000 calls of each of cases 25 and 26, on kernel 7.0.12-linuxkit |
| 75 | Met: only files below `tests/acceptance/tests/platform_attempt/` |
| 76 | Not mine. It belongs to the publish step: the run of `check-macos` on macOS 26 and the log of the Linux check of the pull request |

## What I did not run

- macOS 26, the GitHub runners and a kernel before 6.13. None is at hand. Row 76 and V1 to V6 of the specification cover them.
- Cases 9 and 22 of `platform_attempt` on Linux: both volumes tell case apart, so they ran on macOS only. Case 5 is not checked on APFS.
- I did not start the `pero` binary or `pero prune` by hand, and I did not start any GitHub workflow.

## Output files

All are in `target/it1-033/` of the task worktree, which git ignores:

- `logs/case67.log`
- `logs/check-mac.log`
- `logs/mac20.log`
- `logs/mac-attempt-1.log` to `logs/mac-attempt-20.log`
- `logs/mac20-swap-lines.txt` and `logs/mac20-compact.txt`
- `logs/linux.log`: the container's whole output, with the whole log of the Linux check in it
- `mac20.sh`
- `linux/outer.sh`, `linux/inner.sh`, `linux/docker-cmd.txt` and `linux/tracked.txt`

## What is left, and slips

- In the worktree: `target/it1-033/` with the files above. Its build folder `target/it1-033/build` was cleared with `cargo clean` (7.0 GiB).
- In the volume `pero-linux-ext4`: the empty folders `it1-033/` and `it1-033/tmp/`.
- In the volume `pero-linux-target-137`: the empty folder `u033i/`. Both build folders were cleared with `cargo clean` (1.1 GiB and 8.0 GiB), and `ls -A /tgt/u033i` printed nothing.
- Only `rm` could remove these leftovers, so they stay.
- No container, image, volume or network was made or left. No process of this session is running.
- `~/.pero` did not exist at the start and does not exist at the end.
- Free disk was 73 GiB at the start, 72 GiB before the container run and 66 GiB at the end. Other sessions also write to it.
- One slip: one read-only command had an `awk` program with a `;` in it, against the rule of the loop. The command failed with a syntax error before it read anything, and I wrote it again without the `;`.
- Nothing was pushed, no pull request was opened, no `rm` was run, nothing was killed, and nothing ran as root on the Mac.
