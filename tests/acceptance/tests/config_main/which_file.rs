//! Cases 16 to 20: which file is the main file, and a main file that cannot be read
//! (P1 to P6, R6, E1).

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use pero_config::{Config, ConfigError, PathOrigin};
use tempfile::TempDir;

use crate::support::{FIVE, HOME, bad, env, env_and, os, temp, text_of, write};

/// The files of this section, all in one temporary folder: `a` with `max_steps = 2`, `b` with
/// `max_steps = 3`, `broken` with `= = =`, and `missing`, a path at which nothing exists.
struct Files {
    dir: TempDir,
    a: PathBuf,
    b: PathBuf,
    broken: PathBuf,
    missing: PathBuf,
}

fn files() -> Files {
    let dir = temp();
    let a = dir.path().join("a.toml");
    let b = dir.path().join("b.toml");
    let broken = dir.path().join("broken.toml");
    let missing = dir.path().join("missing.toml");
    write(&a, "max_steps = 2\n");
    write(&b, "max_steps = 3\n");
    write(&broken, "= = =\n");
    Files {
        dir,
        a,
        b,
        broken,
        missing,
    }
}

#[test]
fn case_16_the_option_names_the_main_file_and_the_variable_only_without_it() {
    let files = files();
    let a = text_of(&files.a);

    let by_variable = Config::load(None, &env(&[HOME, ("PERO_CONFIG", a)])).unwrap();
    assert_eq!(by_variable.max_steps(), 2);
    assert_eq!(by_variable.file(), Some(a));

    // With the option the variable is not looked at, whatever it holds.
    for other in [&files.b, &files.broken, &files.missing] {
        let config = Config::load(
            Some(&files.a),
            &env(&[HOME, ("PERO_CONFIG", text_of(other))]),
        )
        .unwrap();
        assert_eq!(config.max_steps(), 2, "PERO_CONFIG={}", other.display());
        assert_eq!(config.file(), Some(a), "PERO_CONFIG={}", other.display());
    }
    let config = Config::load(Some(&files.a), &env_and(&[HOME], "PERO_CONFIG", bad())).unwrap();
    assert_eq!(config.max_steps(), 2);
    assert_eq!(config.file(), Some(a));

    let empty = Config::load(None, &env(&[HOME, ("PERO_CONFIG", "")])).unwrap();
    assert_eq!(empty.max_steps(), 8);
    assert_eq!(empty.file(), None);
}

#[test]
fn case_17_no_file_at_a_usual_place_in_the_home_folder_is_read() {
    let home = temp();
    write(&home.path().join("pero.toml"), "max_steps = 3\n");
    fs::create_dir(home.path().join(".pero")).unwrap();
    write(
        &home.path().join(".pero").join("pero.toml"),
        "max_steps = 3\n",
    );

    let config = Config::load(None, &env(&[("HOME", text_of(home.path()))])).unwrap();
    assert_eq!(config.max_steps(), 8);
    assert_eq!(config.file(), None);
}

#[test]
fn case_18_a_relative_path_is_opened_as_it_is_given_and_returned_unchanged() {
    let files = files();

    // `../` once for every component of the current directory leads to `/`, and from there
    // the path of `a` without its first `/` leads to `a`. The current directory is only read.
    let current = std::env::current_dir().unwrap();
    let mut rel = "../".repeat(current.components().count());
    let a = text_of(&files.a);
    match a.strip_prefix('/') {
        Some(rest) => rel.push_str(rest),
        None => panic!("the path {a} of a temporary file is not absolute"),
    }
    assert!(Path::new(&rel).is_relative());

    let by_option = Config::load(Some(Path::new(&rel)), &env(&[HOME])).unwrap();
    assert_eq!(by_option.max_steps(), 2);
    assert_eq!(by_option.file(), Some(rel.as_str()));

    let by_variable = Config::load(None, &env(&[HOME, ("PERO_CONFIG", &rel)])).unwrap();
    assert_eq!(by_variable.max_steps(), 2);
    assert_eq!(by_variable.file(), Some(rel.as_str()));
}

#[test]
fn case_19_a_main_file_that_is_missing_or_a_folder_or_not_utf8_is_an_error() {
    let files = files();
    let missing = text_of(&files.missing);

    let by_option = Config::load(Some(&files.missing), &env(&[HOME]));
    let by_variable = Config::load(None, &env(&[HOME, ("PERO_CONFIG", missing)]));
    for result in [by_option, by_variable] {
        let error = result.unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("cannot read the configuration file {missing}")
        );
        match error {
            ConfigError::Read { file, source } => {
                assert_eq!(file, missing);
                assert_eq!(source.kind(), ErrorKind::NotFound);
            }
            other => panic!("expected ConfigError::Read, got {other:?}"),
        }
    }

    // The temporary folder itself. Case 71 has the other kinds that are no regular file.
    let folder = text_of(files.dir.path());
    match Config::load(Some(files.dir.path()), &env(&[HOME])) {
        Err(ConfigError::NotAFile { file }) => assert_eq!(file, folder),
        other => panic!("expected ConfigError::NotAFile, got {other:?}"),
    }

    let bad_toml = files.dir.path().join("bad.toml");
    write(&bad_toml, [0x66_u8, 0xff, 0x0a]);
    let error = Config::load(Some(&bad_toml), &env(&[HOME])).unwrap_err();
    assert_eq!(
        error.to_string(),
        format!(
            "the configuration file {} is not valid UTF-8",
            text_of(&bad_toml)
        )
    );
    match error {
        ConfigError::FileNotUtf8 { file } => assert_eq!(file, text_of(&bad_toml)),
        other => panic!("expected ConfigError::FileNotUtf8, got {other:?}"),
    }
}

#[test]
fn case_20_a_path_of_the_main_file_that_is_not_utf8_is_an_error_that_names_its_origin() {
    let odd = os(b"/tmp/\xffpero.toml");

    let by_option = Config::load(Some(Path::new(&odd)), &env(&FIVE)).unwrap_err();
    assert_eq!(
        by_option.to_string(),
        "the path of the configuration file, given by the option --config, is not valid UTF-8: /tmp/\u{fffd}pero.toml"
    );
    match by_option {
        ConfigError::FilePathNotUtf8 { given_by, path } => {
            assert_eq!(given_by, PathOrigin::Option);
            assert_eq!(path, "/tmp/\u{fffd}pero.toml");
        }
        other => panic!("expected ConfigError::FilePathNotUtf8, got {other:?}"),
    }

    let by_variable = Config::load(None, &env_and(&FIVE, "PERO_CONFIG", odd)).unwrap_err();
    assert_eq!(
        by_variable.to_string(),
        "the path of the configuration file, given by the environment variable PERO_CONFIG, is not valid UTF-8: /tmp/\u{fffd}pero.toml"
    );
    match by_variable {
        ConfigError::FilePathNotUtf8 { given_by, path } => {
            assert_eq!(given_by, PathOrigin::Variable);
            assert_eq!(path, "/tmp/\u{fffd}pero.toml");
        }
        other => panic!("expected ConfigError::FilePathNotUtf8, got {other:?}"),
    }
}
