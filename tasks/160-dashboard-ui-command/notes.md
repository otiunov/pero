# 160-dashboard-ui-command: notes

## Design, iteration 1

Written: `spec.md`, `test-cases.md`, this file, and the new section `160-dashboard-ui-command` of `docs/open-questions.md`. No product code and no test was written, and no tracked file outside these places was changed. The change of `docs/open-questions.md` only adds lines.

Test cases: 47 A, 11 U, 6 C, 8 R, 2 I. The acceptance target is `dashboard_ui`.

No split. One optional task is named in `spec.md`, section 11: wiring the command into the binary before 300 does.

### What was decided, and why

The reasons are in `spec.md`, section 3. In short:

- The task does not touch `crates/pero`. `ui` is a library function with the shape of `pero_api::cli::run`, and 300 gets the call (section 5.7). So no person can start `pero ui` before 300, unless the optional task is taken.
- Two keys. The link key works once and is answered with a redirect; the session key is the first path segment of every later request. The concept says “one-time key” and “without the key its local port serves nothing”; a key that works once cannot also be the key of every request of a page. The link key works once because a browser that is started with the link shows it in the process list.
- No cookie. A cookie of `127.0.0.1` belongs to every port of that address, so every local server would receive it and could set it.
- `Host` must be `127.0.0.1` or `localhost`, with any port; `Origin` must be absent or `http://` and the `Host`. The port is not compared, so `ssh -L` with another local port works.
- `Referrer-Policy` is `same-origin` and not `no-referrer`. With `no-referrer` the Fetch standard makes a browser write `Origin: null` on a same-origin request whose mode is not `cors`, and the `Origin` check would then refuse the dashboard's own request. This is my reading of the standard; no browser was run.
- Only the read-only commands are forwarded, by `CommandInfo::read_only`, as 013 asked. A new command needs no change here.
- The stop does not drain. The limits and the two time limits are those of 150, with 32 connections.
- `ui` uses the default of `hyper` for a client that closes its sending side: the connection ends and the forward is dropped. The server of 150 does the opposite (`half_close(true)`), because there a command must run to its end. Here a tab that is closed should free its connection.
- The pages are embedded by a build script without a dependency. The Vite output moves to `crates/pero-dashboard/pages/dist`, because the build script needs a folder to watch that always exists and that holds no `node_modules`.
- Without built pages the Rust build still works and embeds one page that says so. Two acceptance cases fail in that state, by intent.

### What was built and run

Everything ran on this Mac (Darwin 27.3.0, Rust 1.101.0), offline. Nothing ran on Linux and nothing as root. Every run had an alarm (`perl -e 'alarm shift; exec @ARGV'`), and `pgrep -fl design1-160` showed no process after each. No signal was sent. Every listener was bound to `127.0.0.1` with the port 0, and every connection went to such a listener of the same run.

Two scratch crates, each with a workspace of its own, under `target/design1-160/`.

`target/design1-160/embed`, a crate without dependencies, with a build script that lists a folder and generates `include_bytes!` lines:

- With `cargo::rerun-if-changed=pages`, where `pages` always exists: a second build compiled nothing. After `pages/dist/index.html` and two files below `pages/dist/assets` were created, the script ran again and the table had them. Without a change it did not run. A changed nested file and a new nested file each made it run. So watching the parent folder finds the appearance of `dist`.
- With a watched path that does not exist: the script ran and the crate was compiled on each of three builds in a row. That is why the output cannot stay in `ui/dist` and be watched there.
- Size and memory, with one embedded file of 2 097 152 random bytes: the debug binary grew from 642 168 to 2 755 720 bytes; the release binary has 2 611 904 bytes. The resident memory of the process (`ps -o rss=`) without touching the data was 1 744 KB in debug and 1 664 KB in release, against 1 712 to 1 728 KB before the data was embedded. After the process had read every embedded byte it was 3 776 KB and 3 696 KB. So embedded pages cost file size, and memory only where they are served.

`target/design1-160/gate`, with `hyper` 1.13.1 and Tokio as in the lock file of the workspace:

- `hyper` hands these to the service without refusing them: a request with no `Host`, in HTTP/1.1 and in HTTP/1.0; two `Host` headers, both visible; a target in absolute form, with a scheme and an authority; `OPTIONS *`; `CONNECT` with an authority and an empty path; paths with `//`, `%2e%2e` and `..`, with nothing decoded and nothing normalised. A fragment is dropped by the parser. So the gate must make every one of these checks itself, as G1 and G2 say.
- With `keep_alive(false)` every answer to an HTTP/1.1 request has `connection: close` and a second request on the connection is not served; an answer to an HTTP/1.0 request has no `connection` header. An answer to `HEAD` keeps its `content-length` and has no body. Bytes that are no HTTP get `400 Bad Request` with an empty body.
- The order host, origin, key and the entry behaved as the specification says: `GET /<K>` gave 303 with `location: /<S>/` and `content-length: 0`, a second `GET /<K>` gave 403, `/<S>` without the slash gave 403, and `/<S>/?x=1` gave 404. After the listener was dropped a connection was refused.
- `src/bin/drop.rs`: with the default of `hyper`, a client that closes the connection, or only its sending side, before the answer makes `hyper` end the connection and drop the future of the request. With `half_close(true)` the future was not dropped: that run ended by its own check with the exit code 101 and the text “timed out: the first request is dropped”, which was the result looked for and no fault.
- `src/bin/bind.rs`: a second bind of `127.0.0.1:<port>` while a listener of the same process holds the port fails with the kind `AddrInUse` (case 3); after the holder is dropped the bind works (cases 2, 60). A writer on a loopback connection whose peer never reads got 637 988 bytes in before it had to wait.

Also read, not built:

- `sysctl` of this Mac: `net.inet.tcp.autorcvbufmax` and `autosndbufmax` are 4 194 304. With the 637 988 bytes measured above, the answer of 16 MiB of case 41 is far more than a loopback connection takes here.
- `git check-ignore`: `crates/pero-dashboard/pages/dist/**` is ignored by the rule `dist` of `.gitignore`, and `crates/pero-dashboard/pages/not-built.html` is not. So `.gitignore` needs no change.

### What was not run, and what was only worked out by hand

- Linux. The second bind of a held port and the behaviour of `hyper` are expected to be the same there; that was not run. For case 41 the default limits of the TCP buffers on Linux, about 4 MiB to send and 6 MiB to receive, are from memory and were not measured. If a system takes 16 MiB without a reader, the case fails there and does not pass.
- Bun, Vite and the UI build. `node_modules` is absent in this worktree, and nothing was installed or fetched. So the two Vite settings of E9 were not tried, the size of today's pages is an estimate (about 200 KB, React and ReactDOM), and nobody has yet seen that the built `index.html` holds only addresses that start with `./`. Cases 19, 20 and 82 are the first to look.
- A browser. The reading of the Fetch standard about `Origin` and the referrer policy, the content security policy and the redirect were not tried in one. No test of this task uses a browser; 161 is the first task that can.
- `scripts/check.sh`, and any build or test of the workspace itself. The design changes no code.
- The acceptance cases themselves. The harness helper of section 5.5 is specified and not written.

### What the launch named and was not found

“Section 12 of 013 for what 021 added, as far as it is on this branch”: `tasks/013-contracts-api/spec.md` on this branch has no word about a task 021, and no task folder of that number exists here. Nothing was taken up from it. If 021 changes the table of commands, the read-only rule follows it without a change (F3).

### What is left under `target/`

Nothing outside `target/design1-160/` was created. Both folders are ignored by git and are not part of the commit.

- `target/design1-160/embed/`: `Cargo.toml`, `build.rs`, `src/main.rs`, `pages/not-built.html`, `pages/dist/` with four files, one of them `assets/big.bin` of 2 MiB, the logs `build1.log` to `build11.log`, and the build output in its own `target/`.
- `target/design1-160/gate/`: `Cargo.toml`, `Cargo.lock`, `src/main.rs`, `src/bin/drop.rs`, `src/bin/bind.rs`, the logs `build.log`, `build2.log`, `build3.log` and `run1.log` to `run4.log`, and the build output in its own `target/`.

The build output of each can be cleared with `cargo clean` in its folder, or with `cargo clean` of the worktree. The sources and the logs can only be removed with `rm`, so they stay.

### For the main session

- `scripts/check.sh` and CI need no change (`spec.md`, section 9).
- In a checkout in which the dashboard was never built, `cargo test --workspace` without the script has two failing acceptance cases, 19 and 20, by intent. `scripts/check.sh` is green in every checkout. The worktree of every later task starts in that state.
- Every run of the check rebuilds `pero-dashboard` and what depends on it once, because `vite build` rewrites the pages.
- For the person, from `docs/open-questions.md`: the literal reading of “one-time key” with the session key in the address; that another machine reaches the dashboard only through a forwarded port; that `pero ui` cannot be started from the binary before 300; the limit of 2 MiB and 256 files for the pages; the two cases that fail without built pages.
