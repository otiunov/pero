Verdict: approved

# 133-config-access: design review 1

Reviewed: `spec.md` and `test-cases.md` at commit d161787, with `notes.md` and the section `## 133-config-access` of `docs/open-questions.md`. Read against `docs/concept.md` (“Layout on disk and configuration”, “Space inheritance”, “How the daemon learns about changes”, “Development on a shared machine”, “Access” with “Access to spaces”), `CLAUDE.md`, the specifications of 130, 131, 140 and 150 with the reviews they name, and the merged code of `crates/pero-config` and `crates/pero-access`.

No P0, P1 or P2 finding. Six P3 findings for the backlog. Three questions go to the person; none of them blocks this task.

How the expected values were checked: with a reader of my own and by running the designer's written-out cases against it, both. The details are in “What was run”.

## Findings

### P0, P1, P2

None.

### P3

**F1. One half of S8 has no case that fails for its wrong variant: a parent gets nothing from its child.**
`spec.md` S8 and D8 (“a parent nothing from its child”); `test-cases.md` cases 24 and 37; `CLAUDE.md`, “Design rules” (“The daemon acts only within the spaces the caller has access to”).
In both cases the child names only `alice`, whom the parent names with the same level. A reader that adds the access of every child to its parent passes all 42 written-out cases and my own 20 tests. Resolved by one more entry in the child that the parent lacks; the row, with values that were run, is in “For the acceptance test author”.

**F2. The specification does not say how a name with a backslash is written in double quotes, and the message for a bare key with a dot gives no hint.**
`spec.md` section 5.2 (“A name that is no bare key of TOML is written in quotes: a name with … `\`”), N1, and the note for 302 in section 10; 140, section 14, the note for 133 (“must be able to write every name the system can return: a group name can hold spaces, `@`, `\` and a dot”); concept, “Access to spaces” (“An administrator sets this”: a person writes these names by hand).
Tried with my reader: `"CORP\dave"` is `ConfigError::File` (“missing escaped value”), `"CORP\tom"`, `"CORP\bob"`, `"CORP\nick"` and `"CORP\eve"` are refused as a control character, and `"CORP\xabier"` is accepted without a word as the name `CORP«ier`, because TOML 1.1 reads `\xab` as one character. All of it follows from N1 and fails closed. `first.last = "member"` gives `invalid type: map, expected a string` at line 2, column 1. Resolved by two sentences in section 5.2 and in the note for 302: write a name with a backslash in single quotes, or double the backslash inside double quotes; and a name with a dot always in quotes.

**F3. Case 42 makes the check depend on the machine: the user that runs the tests must have an entry in the user database.**
`test-cases.md`, case 42 and the paragraph below it; `CLAUDE.md`, “Tests” (`scripts/check.sh` runs on the Mac of the loop and in GitHub Actions).
The case fails, and is not skipped, where `user_by_uid` knows no user for the test, for example in a container that is started with a bare user id. That is a stated choice and the right one of the two, since a skip would pass without a check; the kind I cases of 140 are written to hold on every machine. For the backlog: say it in the documentation of the check when a third place runs it.

**F4. A9 is written as a decision in the specification and as a recommendation in the open questions, and its own reason reaches one case further than the note for 300 goes.**
`spec.md` section 10, the row “The mapping names somebody else, and the folder of the socket fails condition 4” and the note for 300, A9; `docs/open-questions.md`, A9 (“300 builds and tests it and may still decide otherwise”); 140, section 14, condition 4 (“yours to decide with 133”); `CLAUDE.md`, “Roles and the loop” (work inside the crate your task owns).
Nothing of section 6 depends on A9 and no case holds it, so it is a note that the design of 300 takes up with the answer of the person; the two documents should say so in the same words. The reason of A9 (“would serve none of the users it names, who cannot read its log”) holds just as well for a mapping with the default socket in a data root that other users cannot search: there the daemon starts and says nothing. The design of 300 should give that case a line in the log at least.

**F5. A4 does not name the second kind of name that cannot be written: one that is not UTF-8.**
`spec.md` D5, N2, A4 (“a user or a group whose name holds a control character cannot be named”); `crates/pero-platform/src/user.rs` (a group name that is not UTF-8 is left out of `User::groups`); `CLAUDE.md`, “Source of truth” (what the concept does not define is recorded as an assumption).
A TOML file is UTF-8, so such a name cannot stand in either key, and 140 would never see it either. One clause in A4 and in the note for 302.

**F6. The note for 302 does not say what opens the socket.**
`spec.md` section 10, the note for 302, and A10; concept, “API and MCP” (“File system permissions control access”); 140, design review 2, F20 (“it then belongs into A17 as one sentence”).
A person should read, where the two keys are described, that a mapping that names anybody but the daemon's own user, `root` included, opens the socket to every user of the machine, and that only the access check then stands between such a user and a space. One sentence for 302.

## The ten points

**1. Against the concept.** No finding.
- The split is the concept's own. “Layout on disk and configuration” says: “Daemon-wide settings such as the socket path and the roots exist only in the main file; the parent and access exist only in the space file.” The space files are part of the daemon configuration (“Per-space settings live in the daemon configuration … Each space has its own small file in a folder next to the main configuration file”), so “The daemon configuration lists, for each space, …, and names the administrators” is kept: the list for each space in its file, the administrators, who are a fact of the daemon (“Administrator: all spaces and the daemon settings”), in the main file. The same sentence decides half of A2 without an assumption: the main file cannot give access.
- “Access is never inherited” holds. The order “built-in default, main file, parent space, the space's own file” is the order of the values that are inherited, and “Space inheritance” lists those: “variables, secrets, pools and the time zone”. Access is not among them: 131 D13 fixes the inherited list without it, 140 D16 decided it for access, and 140, section 14, forbids copying the grants of a parent. “The parent is set by an administrator …, because it grants access” speaks of what a child reads through its parent; D8 reads it so, and I agree.
- The concept knows no level `administrator` of one space in the first version: “Administrator: all spaces and the daemon settings”. The sentence of `CLAUDE.md` (“maps identities to spaces with a level: reader, member or administrator”) lists the three levels and does not say that a space gives all three; 140 D15 decided it, and the merged `AccessMap::new` refuses such a grant. “A member or an administrator of that space” stands under the draft mode of the second wave. D6 refuses the text where the person reads the fault, and D20 keeps the door: a later wave changes S5 and drops one variant.
- A personal space: the concept says that it is API-managed, names the team space as its parent, has schedules off, and that “An administrator sets this, not the user”. It names no way in which a space gets its user. A6 (a space file written by an administrator, and a restart) matches; no command of the first version creates a space. “The space defines the owner” (“Access”) says that a workflow belongs to its space; it asks for no key `owner`, and the design has none. The “owners of the daemon” of D9 are another thing, the term of 140 D6.

**2. The shape of the keys.** No finding beyond F2 and F5.
- Every kind of name has an answer in the specification. A dot, a space, `@`, `:`: as a bare key a fault of the document (`ConfigError::File`), in quotes a name (5.2, S3, cases 20, 23, 27). A quote inside: `"a\"b"` (N1, cases 7, 23). Upper case: kept, and `Alice` and `alice` are two names (N3, cases 7, 16, 23). Digits: a name and never an id (N3, N4, cases 7, 23). One text as user and as group: two subjects (N5, cases 8, 22). Two names that differ in case on macOS: two entries, of which only the one that equals the text the system returns gives anything (N3, A4, with the comparison of 140). Empty: refused (N2, cases 15, 33). Thousands of characters: accepted up to the bound of the file (N3, case 40 with 100 000). A control character: refused (N2). A character that cannot be seen and is no control character, such as U+00A0, U+200B and U+FEFF: accepted (N3; tried), which is the rule of 130 V3 for every text. Open: the backslash in double quotes (F2) and a name that is not UTF-8 (F5).
- `NamedTwice` cannot be reached through `access`: a key that comes twice is a fault of the TOML reader, also as `alice` and `"alice"` (tried: `duplicate key` at the line of the second). The specification says so in D7, in the table of 5.4, in M5 and in S3, the documentation comment of the variant says “in one list of `administrators`”, and cases 16 and 29 hold both sides.
- `BTreeSet` and `BTreeMap` in a public signature are in line with `CLAUDE.md`, “Contracts” (maps are `BTreeMap`), and with what `Config` and `Space` return for `vars` and `pools`. `AccessSubject` is a type of `pero-config` and no contract, and there is no base type for a user name. `pero_contracts::api::AccessLevel` is the right type: 130, section 10, and 140, section 14, ask for it, `Grants` of 140 holds it, and a type of two values of its own would only add a conversion in 300. That it has a third value is covered by R1 (a load never returns it), by case 38, and by the unit case 43, which stops the build when the contracts add a level.

**3. Names are never looked up.** No finding; a question for the person (below), which blocks nothing.
It is the simplest decision and the only one open to this crate: 140, section 8, lists the lookup under what 133 must not do, and both loads run in every client command, so a lookup here would ask the user database at every call of the CLI. It fails closed. A report at the start would be 300's, next to F21 of 140, and would need a lookup by name that `pero-platform` does not have (it has `user_by_uid` only; main at 9e0a27d adds nothing of the kind), so it is a new platform task first.

**4. No default access, and “administrators and owners only”.** No finding.
An owner is what 140 D6 says: the user the daemon runs as and the user id 0, each an administrator that the mapping cannot take away; D9 and section 5.1 cite it. A folder-only space of a fresh install is reached by these two and by whoever the main file names under `administrators`, and by nobody else until a space file names somebody. A daemon of one user needs no key at all. Frozen by case 39 (no key: `names_other_than` is false for the empty text and for the name of the owner, the owner has `Administrator` in the folder-only space, `bob` has no level anywhere), by case 21 (no main file: one space, no access, no administrator) and by case 4. That a real daemon without the keys serves its user is frozen by the tests of 020 and is 300's to keep. On a laptop the daemon runs as the person, so this is what that person expects; a daemon installed under another account needs one line in `administrators`, which the note for 232 says.

**5. A fault in `administrators` stops every client command.** No finding.
It is the rule of 130 for every key: D7 (“a client command checks the whole file and every `PERO_DAEMON_` variable, also for settings that it does not use”), A6, and C1, which case 46 of 130 holds; 131 M4 did the same for its five settings of the main file (“Both loads check the five settings”). A client that skipped this one key would be the exception and would break 130 C1. 130 A5 (an unknown variable is an error) is kept by M8. What is new is the content and not the kind: the main file already holds values of the daemon that every client reads, and now also who administers Pero. User and group names are no secret values, and A7 says it to the person; that is enough.

**6. The socket.**
- A9: no finding beyond F4. `pero-config` never looks at the folder of the socket and gets no statement about it (section 10: “checks the socket as a text and never looks at the file system for it”). 140 gave the choice to “300 with 133” and fixed only that such a daemon “does not bind with `Everyone`”; A9 picks one of the two outcomes that 140 left, so it contradicts neither 140 nor 150. It is a note for the design of 300 and a real question for the person (below).
- A10: accepted. 140, design review 2, F20 calls accepting it sound, “since the guard holds either way”; the configuration cannot tell `root` from another name without a lookup. F6 asks for the sentence in the documentation.
- A11: agrees with 150, A3 (“There is no setting for the mode and none for a group”), and with “few moving parts”. The folder of the socket still decides who can reach the file.
- `157-api-connection-share`: a real task of the first version, small, in `pero-api`. It comes from 150, design review 1, finding 7 (P3: “Resolve in the note for 133 and 300, before `Everyone` is first used: a share per user id, or a reserve for the user of the daemon”), and this design is right that it is neither its own crate nor a setting. With `Everyone` the socket admits every user of the machine that can reach the file, also one without any level, and each can hold all 64 connections and keep everybody, the owner too, out of the CLI. It depends only on 150, which is merged, so it can start now and adds no time to 300, which waits for ten other tasks. My ruling: put it on the board and into the “Depends on” of 300, as 018 is; it is no finding against 133. For its designer: a share for each user id alone does not keep the owner in when many users connect, and a reserve for the owners does; the design should say which of the two it closes. The other choice is the person's (below).

**7. The six lines for 300.** No finding.
They compile against the merged `pero-access` and give the right map: `build()` of my tests is the code of section 10 word for word, with `AccessMap::new(BTreeSet<Subject>, BTreeMap<SpaceName, Grants>)` and `Subject::user` and `Subject::group` taking `impl Into<String>`; the built map equals the map written by hand (case 37). Nothing forces a later change of `pero-config` or `pero-access` in the first version. The highest grant counts, as 140 D14 has it (`level_in` takes the maximum), and nothing here works against it: D7 hands both entries on, case 37 has `alice` as member by name and reader through `eng` and expects member, and case 38 has an administrators group that beats a reader entry.

**8. A restart for everything.** No finding; decided before this task.
130 D16 (read once; 016 B38: `daemon_reload` does not read the configuration again), 131 D21 with its A15, which is already marked for the person, and 140 D12 with its section 7 (a grant that is removed from the configuration is gone “At the next start of the daemon”). The reload command and the check of file dates of the concept and of `CLAUDE.md` are about workflow files (“Workflow file changes are found by …”). A restart is cheap by design, because steps survive it, and a level given through a group ends within a minute after the user has left the group. A8 points to 131 and 140 and adds no new question.

**9. The test cases.**
- Kind A: every case can be written from the document alone, through public items only, with exact input and exact expected values. I typed cases 2 to 5, 7 to 25 and 27 to 41 from `test-cases.md` into tests of my own, and they pass against a reader that I wrote from the specification.
- No name of a real user of a machine is in a frozen case. `root` and `staff` stand there as texts of a file and as identities that a test builds; nothing looks them up.
- Case 42 is frozen as a file, in the target `config_access`, and rightly so; what is not frozen is every value in it, which the test reads from the machine at run time. It says what it does where it cannot run: it fails and says why (F3). It ran here with the user name and 13 group names.
- Case 41 with T1 is what 130, code review 1, finding 5 asked for (“each variable set to a value that every kind refuses, such as one control character, must give `ConfigError::Value` with the name of that row”), as a frozen case in place of a unit test and for both loads. The merged code passes it.
- Wrong variants: the designer's 15 each fail a case. Of ten of my own, nine fail: a client load that does not check the key (15, 16, 17, 19), `access` checked before `secrets_file` or between `notify` and the paths (34), a fault of `access` reported after the parents or after every space file (34), no guard against arrays (11, 27), a level read through the reader of `AccessLevel` (27, 32, 34, 35), a bound of 255 bytes on a name (40), one text as user and as group counted as twice (8, 16). The tenth passes everything: F1.
- Coverage: every statement N1 to N5, M1 to M11, S1 to S12, R1 to R5, T1 and G1 to G5 has a case of kind A, U, R or C, with the one gap of F1.

**10. Frozen tests of 130, 131, 132 and 134.** No frozen case changes.
No frozen case holds `administrators` or `access` as an unknown key: a search of `config_main`, `config_spaces`, `config_secrets` and `config_sources` for `access` and `admin`, without regard to case, finds nothing, and the only name of this field that they use as unknown is the top-level key `tokens` (`config_main/file_faults.rs`, `config_spaces/file_text.rs`), which stays unknown. No frozen test compares the list after “expected one of”, counts the rows of `SETTINGS` or matches an error enum exhaustively. Run against my reader with both keys: `config_main` 61 passed and 1 failed, `config_spaces` 72, `config_secrets` 64, `config_sources` 60, the unit tests of the crate 72. The one failure is case 55 of 130, which could not find `crates/pero-config/src` from the place of the copy; it is no effect of the keys, and the designer saw the same. So no test change goes through this review.

## For the acceptance test author

- The target is new, `tests/acceptance/tests/config_access/`, and `tests/acceptance/Cargo.toml` has what it needs (`pero-config`, `pero-access`, `pero-contracts`, `pero-platform`, `tempfile`; checked).
- Keep to what the document fixes. Where a row gives only the line (`File(MF:2)`, `File(MF:3)`, `File(SF(team):3)`) or only the variant (`File(MF)`, `File(SF(team))`, the list of case 40), assert no column and no message, although the reader of today gives one.
- For F1, add a second part to the test of case 24 and leave the part of the document as it is. It is within S8, and this review agrees to it. The files of case 24 with one more line at the end of the file of `alice-dev`, so that its text ends with `[access.users]<LF>alice = "member"<LF>dana = "reader"<LF>`. Expected: `access()` of `team` is `{U(alice): member, G(eng): reader}`, of `alice-dev` it is `{U(alice): member, U(dana): reader}`, of `bare` it is empty. Run: it passes against my reader and fails against the variant that gives a parent the access of its children. List it in `notes.md` as added by this review.
- `build()` is the code of section 10 of the specification, and `check` needs `pero_access::Authorizer` in scope.
- Case 42 writes its line with `writeln!(std::io::stderr(), …)`, never skips, and puts no name of the machine into the file. Write every name of the system in double quotes with a backslash in front of every backslash and every double quote.
- In case 3 the expected texts are those of `{:?}`: `"a\nb"` and `"a\"b\\c\td"` hold a backslash and a letter, no control character.

## For the person

Three questions. Each has a default in the design, and none blocks 133.

1. **A daemon whose mapping names other users, with a socket folder that is not safe (A9).** Needed before the design of 300.
   - Refuse to start, the default of the design. The fault is seen by whoever starts the service. Cost: no schedule runs until somebody repairs the folder or the mapping, also after a reboot.
   - Serve the daemon's own user alone and say so in the log. Schedules keep running and the owner keeps the CLI. Cost: every user the mapping names gets a refused connection without a reason, and only the log of the daemon says why.
2. **The share of connections for each user (the proposed task 157).**
   - Build it, my ruling. Cost: one small pull request in `pero-api` and one more task that 300 depends on; it can run now.
   - Accept it as a known limit of the first version. Cost: on a daemon with a mapping, any user of the machine that can reach the socket can hold all 64 connections and keep everybody, the owner too, out of the CLI until it lets go, and can make the daemon hold up to 64 MiB of request bodies. Schedules keep running. 302 then says so.
3. **A name that no user and no group has (A4).**
   - Accept it without a word, the default of the design. No cost now; a mistyped name is found when the person who was meant reports that the space cannot be seen.
   - Write a warning to the log of the daemon at its start. Cost: a new task of `pero-platform` (a lookup of a user and of a group by name on both systems), one lookup for every name at every start, which a directory service can make slow, and a line in 300. Never a refusal.

Already with the person or decided, nothing new here: A8 (131, A15, and 140), A2 (the concept sentence of point 1, and 140 D6), A6, A7 (130, A6), A10 (accepted, F6) and A11 (150, A3).

## What was run

All on macOS, in the task worktree, under `target/dr1-133/`, each binary under an alarm. Nothing ran on Linux.

- A reader of my own: a scratch package with a copy of `crates/pero-config/src` and an `access.rs` written from the specification, with another private shape than the designer's (`Vec<Spanned<String>>` and `BTreeMap<Spanned<String>, Spanned<String>>`). The versions of `toml` and `serde` equal those of the workspace lock file.
- My 20 tests, typed from `test-cases.md` (cases 2 to 5, 7 to 25, 27 to 41): 20 passed.
- The designer's 42 written-out cases against my reader: 42 passed. Case 42 printed its line, with 13 group names.
- Ten wrong variants of my reader against both sets: nine fail, one passes (point 9, F1). The row for F1: passes unchanged, fails with that variant, passes again after the file was restored.
- The four frozen targets and the unit tests of the crate against my reader (point 10).
- 30 texts of names through `Spaces::load` (point 2, F2).
- The search of case 52 on the worktree: no line. `cargo tree --offline -p pero-config --edges normal --depth 1`: the five lines of case 50.

Not checked:

- Anything on Linux. No expected value depends on the system except those of case 42, which are read at run time; `x86_64-unknown-linux-gnu` is installed, so case 53 can run, and I did not run it.
- `scripts/check.sh` and the target `config_access`, which do not exist for this task yet.
- Case 55 of 130 against the new file, by a run; the search of case 52 stands in for it.

## Left under `target/`

- `target/dr1-133/`, 1.1 MB, ignored by git: the scratch package `mine/` without its build output, three scripts and the logs. The build output was removed with `cargo clean` in `mine/` (13 291 files, 1.4 GiB). Nothing was deleted with `rm`, and nothing needs it: the folder goes with the next `cargo clean` of the worktree, or with the worktree.
- `target/design1-133/`, 1.5 MB, the designer's, read and not changed.

No tracked file was changed but this one.
