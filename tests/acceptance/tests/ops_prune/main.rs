//! Acceptance tests of task 230-ops-prune, written from `tasks/230-ops-prune/spec.md` and
//! `test-cases.md`: the command `pero prune` as the library function `pero_ops::prune`, its
//! settings, the checks of the data root, the retention rules, the report and the trim of
//! the log of the daemon.
//!
//! The number in a test name is the number of the test case it covers. The cases of kind A
//! are 1 to 72 and 106 to 113; the others are unit tests of the crate, commands of the
//! integration tester and points of the code review. Every case has one test, but for the
//! cases that the test cases themselves divide into several tests, which carry the letter of
//! their part: 2, 17, 18, 20, 23, 63, 68, 69 and 108. A case with variants “on a fresh start
//! for each” is one test that makes a new temporary folder for every variant.
//!
//! These tests let the product remove and trim files. Section 6 of the specification, OT1 to
//! OT7, holds for every module:
//!
//! - OT1. The product removes and trims only inside a temporary folder that the same test
//!   made with `tempfile::tempdir()`: `support::Tmp`. Every data root is `Tmp::root()`, the
//!   folder `data` of that temporary folder, or another folder below it that `Tmp::layout`
//!   names. Where a test itself removes something below its data root, case 111, it does so
//!   through `pero_state::FileStore` over that data root and in no other way.
//! - OT2. No path comes from an argument, an environment variable or the working directory,
//!   and none is built from a home folder, from the repository or from a build folder. No
//!   test reads or sets a variable of its process: the variables of a step are pairs that a
//!   test hands to `from_step`, and a home folder is a field of `PruneContext` that names a
//!   folder of the test's own temporary folder. The one text that is put in front of a path
//!   of the temporary folder is the constant `/System/Volumes/Data`, on macOS, for a second
//!   spelling (`Tmp::alias`).
//! - OT3. One real path is named as a data root, `/`, by its name in case 15 and through a
//!   link of the temporary folder in case 16, and only there. Both expect its refusal, and
//!   both fail at their start, before they call the product, when the effective user is 0.
//!   Case 14 hands the product texts that name nothing; it fails at its start for the user 0
//!   and where something is at one of its absolute texts.
//! - OT4. Every call of the product goes through `Tmp::prune_into`, which first shows of the
//!   data root what its `support::Proof` asks. For a data root that is to be cleaned, and
//!   for every data root of the temporary folder at which a folder is, that is `Inside`: the
//!   canonical path of the data root lies below the canonical path of the temporary folder
//!   that the test holds, and is not that path itself. A case that names a folder by a
//!   second spelling, 106 and 107, proves with `std::fs::metadata` that the spelling has the
//!   device number and the file number of the folder of the temporary folder it stands for,
//!   and fails without calling the product otherwise. The one call that is not made through
//!   `prune_into` is the awaited one of case 2, which makes the check of `Inside` itself.
//! - OT5. A link “beside the data root” leads into `support::Out`, a second temporary folder
//!   of the same test. Its picture, every name with its kind, the bytes of a file and the
//!   text of a link, is taken before the call and compared after it.
//! - OT6. No test sends a signal, starts a process, reads a clock, sleeps or opens a network
//!   connection: every time is a value of the context. The tests that change a mode, the
//!   cases 52, 110 and 113, change it on an entry of their own temporary folder and hold a
//!   `support::ModeGuard`, which sets the mode back when it is dropped, also when the test
//!   fails. Case 64 sets a mode that takes no permission from the owner.
//! - OT7. Nothing is deleted by a command or a script: a temporary folder is removed by the
//!   `TempDir` that made it.
//!
//! A case that cannot run where it must fails there, and says why: the cases 14, 15, 16, 52,
//! 110 and 113 for the user 0; the cases 52, 110 and 113 on a file system that does not
//! honour the permission bits; the cases with `big` and `Tmp::size` on a file system that
//! does not report the blocks of a synced file; the cases 36, 43 and 49 on one that reports
//! no block for the folders and the small files of a run. The cases 106 and 107 say on
//! standard error, directly, which form of the second spelling they ran with: only the first
//! form, which macOS has, tells a comparison of folders from a comparison of canonical paths.
//!
//! How the tests call and compare:
//!
//! - `prune` is polled once, through `support::ready`, which fails the test when the future
//!   is not ready. Case 2 awaits it on `#[tokio::test(flavor = "local")]` as well.
//! - A state is built through `RunStore` where the store can make it, and by hand, with
//!   `std::fs`, where only a crash, a person or a second process can leave it.
//! - “Unchanged” compares `pero_acceptance::tree` of the temporary folder before and after,
//!   and beside it the kind of every entry, the permission bits and the text of every link.
//! - Two weights are compared in `bytes` and `entries`. `on_disk` is compared only where a
//!   case names it, on files that the test synced.
//! - Where the operating system names the cause of a failure, a test compares the variant
//!   and the paths of the error and the beginning of a line, never the text of the cause.

mod age;
mod daemon_log;
mod interface;
mod output;
mod root;
mod settings;
mod size;
mod support;
