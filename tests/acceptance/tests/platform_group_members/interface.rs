//! Cases 1 and 2: the interface (specification, section 3, G1 and G3). No process is started.

use std::error::Error;
use std::io;
use std::path::PathBuf;

use pero_platform::{Pid, ProcessGroupError, process_group_has_members};

use crate::support::pid;

/// The bound that G3 names for the error type.
fn is_an_error<E: Error + Send + Sync + 'static>() {}

/// The cause of the two variants that keep one.
fn cause() -> io::Error {
    io::Error::other("cause")
}

/// Case 1: both names are reached from the crate root, the function has the signature of
/// section 3, and the error is an error that can cross threads. The case is that this compiles.
#[test]
fn case_01_the_function_and_its_error_are_reached_from_the_crate_root() {
    let function: fn(Pid) -> Result<bool, ProcessGroupError> = process_group_has_members;
    is_an_error::<ProcessGroupError>();
    // Nothing is called here: the looks are in the other modules.
    let _ = function;
}

/// Case 2: every variant can be built by hand, as a test of 122 does to script “cannot tell”;
/// the texts are those of section 3; `Read` and `Os` keep their cause as the source, and no
/// text repeats it.
#[test]
fn case_02_the_texts_and_the_sources_of_the_five_errors() {
    let group = pid(4242);
    let stat = PathBuf::from("/proc/4243/stat");

    let errors = [
        (
            ProcessGroupError::Read {
                group,
                path: stat.clone(),
                source: cause(),
            },
            "cannot read /proc/4243/stat to look at process group 4242",
            true,
        ),
        (
            ProcessGroupError::Malformed { group, path: stat },
            "cannot parse /proc/4243/stat to look at process group 4242",
            false,
        ),
        (
            ProcessGroupError::Foreign {
                group,
                path: PathBuf::from("/proc/self"),
            },
            "cannot look at process group 4242: /proc/self does not show the calling process",
            false,
        ),
        (
            ProcessGroupError::Os {
                group,
                source: cause(),
            },
            "the system cannot describe process group 4242",
            true,
        ),
        (
            ProcessGroupError::Unsettled { group, lists: 16 },
            "cannot tell whether process group 4242 has members: the processes kept changing during 16 lists",
            false,
        ),
    ];

    for (error, text, has_source) in errors {
        let shown = error.to_string();
        assert_eq!(shown, text, "the text of {error:?}");
        assert!(
            !shown.contains("cause"),
            "the text of {error:?} repeats its source: {shown}"
        );
        match error.source() {
            Some(source) => {
                assert!(
                    has_source,
                    "{error:?} has the source {source}, expected none"
                );
                assert_eq!(source.to_string(), "cause", "the source of {error:?}");
            }
            None => assert!(!has_source, "{error:?} has no source, expected its cause"),
        }
    }
}
