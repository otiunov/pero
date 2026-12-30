//! Case 85: the arguments of the command.

use clap::Parser;

use crate::PruneArgs;

/// A parser of the test that holds the arguments of the command.
#[derive(Debug, Parser)]
struct Cli {
    #[command(flatten)]
    args: PruneArgs,
}

#[test]
fn case_85_the_command_has_the_one_flag_step_and_nothing_else() {
    let parsed = Cli::try_parse_from(["prune"]).unwrap();
    assert_eq!(parsed.args, PruneArgs { step: false });
    let parsed = Cli::try_parse_from(["prune", "--step"]).unwrap();
    assert_eq!(parsed.args, PruneArgs { step: true });

    let refused: [&[&str]; 5] = [
        &["prune", "--step", "--step"],
        &["prune", "--dry-run"],
        &["prune", "--data-root", "/x"],
        &["prune", "x"],
        &["prune", "--step=true"],
    ];
    for arguments in refused {
        let error = Cli::try_parse_from(arguments).unwrap_err();
        assert!(error.use_stderr(), "{arguments:?}");
        // A wrong usage, which the binary ends with the exit code 2.
        assert_eq!(error.exit_code(), 2, "{arguments:?}");
    }
}
