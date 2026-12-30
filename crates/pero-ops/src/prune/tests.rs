//! The unit tests of `pero prune`.
//!
//! They follow the removal safety of the task: the product removes and trims only inside a
//! `tempfile::TempDir` that the same test made; no path comes from an argument, an
//! environment variable, the working directory, the home folder, the repository or the build
//! folder; no test reads or sets a variable of its process, starts a process, sends a signal
//! or waits on real time. The walks run over a scripted store, which touches no file.

mod args;
mod daemon_log;
mod root;
mod script;
mod settings;
mod texts;
mod walks;
