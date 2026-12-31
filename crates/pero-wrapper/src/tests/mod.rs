//! Unit tests of the wrapper.
//!
//! Process safety (specification of 120-wrapper-run, section 6). In every module but `real`
//! the product never holds the sender of the system: each path that could send gets a
//! recorder, and the only ids handed to such a path are 2147483647, the refusal ids, or the
//! id of a child that the test started and holds. The module `real` holds every test that
//! calls a public function which holds the sender of the system; its commands end at once
//! by themselves, and none sets a timeout or makes a stop request. No test sends a signal
//! itself.
//!
//! The tests of the stop sequence (`sequence`) can keep a trace of what the sequence did,
//! in its order: `trace` holds it for the thread of one test, with the one logger of the
//! test binary, which keeps the lines of the wrapper for the thread that wrote them.
//!
//! The tests of the log (task 121-wrapper-logs, section 7 of its specification): `mask`,
//! `encoder` and `logfile` start no process and hold no sender. `capture` runs the capture
//! over pipes in memory and scripted sources, with a `ManualClock`, and gives the stop
//! sequence the recorder; none of its tests can hang, because every source has a limit of
//! reads and every wait a bound of turns.
//!
//! The tests of 124-wrapper-links (section 8 of its specification): `newfile` holds the
//! opener and the result writer over links, a leftover, a folder and one named pipe that
//! its test holds open; it starts no process but `mkfifo`. Every link of a test, in
//! `newfile`, `logfile` and `real`, leads into the temporary folder of that test.

mod adopted;
mod capture;
mod document;
mod encoder;
mod listeners;
mod logfile;
mod mask;
mod newfile;
mod real;
mod sequence;
mod stopping;
mod support;
mod trace;
mod types;
