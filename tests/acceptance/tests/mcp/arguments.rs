//! Cases 1 and 2: the arguments of `pero mcp` (specification, AR1).
//!
//! Arguments are parsed by a wrapper of this target, a `clap::Parser` that flattens the
//! argument type: the grammar that the binary puts behind `pero mcp`.

use pero_api::mcp::McpArgs;

/// The wrapper of the test cases.
#[derive(Debug, clap::Parser)]
#[command(name = "pero", no_binary_name = true)]
struct Line<A: clap::Args> {
    #[command(flatten)]
    args: A,
}

/// `parse::<A>(args)` of the test cases.
fn parse<A: clap::Args>(args: &[&str]) -> Result<A, clap::Error> {
    <Line<A> as clap::Parser>::try_parse_from(args).map(|line| line.args)
}

#[test]
fn case_01_no_argument_is_accepted() {
    match parse::<McpArgs>(&[]) {
        Ok(McpArgs {}) => {}
        Err(error) => panic!("no argument is not accepted: {error}"),
    }
}

#[test]
fn case_02_every_argument_is_refused_and_help_ends_with_0() {
    // “Refused”: an `Err` whose `exit_code()` is 2 and whose `use_stderr()` is true.
    let refused: [&[&str]; 4] = [
        &["extra"],
        &["--json"],
        &["--socket", "x"],
        &["--read-only"],
    ];
    for args in refused {
        match parse::<McpArgs>(args) {
            Ok(parsed) => panic!("the arguments {args:?} are accepted as {parsed:?}"),
            Err(error) => {
                assert_eq!(error.exit_code(), 2, "{args:?}: {error}");
                assert!(error.use_stderr(), "{args:?}: {error}");
            }
        }
    }

    match parse::<McpArgs>(&["--help"]) {
        Ok(parsed) => panic!("--help is accepted as {parsed:?}"),
        Err(error) => assert_eq!(error.exit_code(), 0, "{error}"),
    }
}
