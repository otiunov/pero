//! Cases 48 to 55: what holds for every load (G2 to G5), the log level (L1, L2), what
//! `pero install` can rely on (I1, I2), and the rule for the source of the crate (W4, E3).

use std::fs;
use std::path::{Path, PathBuf};

use pero_config::{
    ClientConfig, Config, ConfigError, Environment, LogLevel, LogLevelError, ValueOrigin,
};
use tempfile::TempDir;

use crate::support::{
    HOME, bad, chain, env, env_and, file, has_control, load, load_client, os, secs, temp, text_of,
    value_error, workspace_root, write,
};

/// The folder of cases 48 and 49 and what its three loads returned: `pero.toml` with
/// `max_steps = 2`, loaded twice, then replaced by one with `max_steps = 5` and loaded again.
/// The environment of every load is `HOME=<the folder>`.
struct ThreeLoads {
    folder: TempDir,
    main_file: PathBuf,
    environment: Environment,
    results: [Config; 3],
}

fn three_loads() -> ThreeLoads {
    let folder = temp();
    let main_file = folder.path().join("pero.toml");
    write(&main_file, "max_steps = 2\n");
    let environment = env(&[("HOME", text_of(folder.path()))]);

    let first = Config::load(Some(&main_file), &environment).unwrap();
    let second = Config::load(Some(&main_file), &environment).unwrap();

    // The new file is written next to the old one and renamed over it, so the folder holds
    // one entry again when the third load runs.
    let next = folder.path().join("pero.toml.next");
    write(&next, "max_steps = 5\n");
    fs::rename(&next, &main_file).unwrap();
    let third = Config::load(Some(&main_file), &environment).unwrap();

    ThreeLoads {
        folder,
        main_file,
        environment,
        results: [first, second, third],
    }
}

#[test]
fn case_48_nothing_is_kept_between_two_loads() {
    let loads = three_loads();
    let [first, second, third] = &loads.results;
    assert_eq!(first, second);
    assert_eq!(first.max_steps(), 2);
    assert_eq!(second.max_steps(), 2);
    assert_eq!(third.max_steps(), 5);
    assert_eq!(third.file(), Some(text_of(&loads.main_file)));
}

#[test]
fn case_49_a_load_creates_nothing_and_does_not_look_at_the_roots() {
    let loads = three_loads();
    ClientConfig::load(Some(&loads.main_file), &loads.environment).unwrap();

    // The defaults of these loads were folders in `<the folder>/.pero`: none was created.
    let mut names: Vec<String> = fs::read_dir(loads.folder.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["pero.toml"]);

    let config = Config::load(
        None,
        &env(&[
            ("PERO_DAEMON_SPACES_ROOT", "/nonexistent/s"),
            ("PERO_DAEMON_APPS_ROOT", "/nonexistent/a"),
            ("PERO_DAEMON_DATA_ROOT", "/nonexistent/d"),
            ("PERO_DAEMON_SOCKET", "/nonexistent/p.sock"),
        ]),
    )
    .unwrap();
    assert_eq!(config.spaces_root(), "/nonexistent/s");
    assert_eq!(config.apps_root(), "/nonexistent/a");
    assert_eq!(config.data_root(), "/nonexistent/d");
    assert_eq!(config.socket(), "/nonexistent/p.sock");
}

#[test]
fn case_50_the_size_in_bytes_is_the_number_of_mebibytes_times_1048576() {
    let cases = [
        ("1", 1_048_576_u64),
        ("20480", 21_474_836_480),
        ("4294967295", 4_503_599_626_321_920),
    ];
    for (mebibytes, bytes) in cases {
        let config =
            Config::load(None, &env(&[HOME, ("PERO_DAEMON_MAX_SIZE_MB", mebibytes)])).unwrap();
        assert_eq!(
            config.max_size_bytes(),
            Some(bytes),
            "PERO_DAEMON_MAX_SIZE_MB={mebibytes}"
        );
    }
}

#[test]
fn case_51_a_log_level_has_one_text_and_the_levels_are_ordered() {
    let levels = [
        (LogLevel::Error, "error"),
        (LogLevel::Warn, "warn"),
        (LogLevel::Info, "info"),
        (LogLevel::Debug, "debug"),
        (LogLevel::Trace, "trace"),
    ];
    for (level, text) in levels {
        assert_eq!(level.as_str(), text);
        assert_eq!(level.to_string(), text);
        assert_eq!(text.parse::<LogLevel>(), Ok(level));
    }
    for pair in levels.windows(2) {
        assert!(pair[0].0 < pair[1].0, "{} < {}", pair[0].1, pair[1].1);
    }

    assert_eq!(
        "Info".parse::<LogLevel>(),
        Err(LogLevelError::Unknown {
            value: "Info".to_owned()
        })
    );
}

#[test]
fn case_52_the_chain_of_every_error_of_a_load_is_one_line() {
    let folder = temp();
    let missing = folder.path().join("missing.toml");
    let bad_toml = folder.path().join("bad.toml");
    write(&bad_toml, [0x66_u8, 0xff, 0x0a]);
    let home = env(&[HOME]);

    let mut results: Vec<(String, Result<Config, ConfigError>)> = Vec::new();

    // Four paths of the main file.
    let odd = os(b"/tmp/\xffpero.toml");
    results.push((
        "a path that is not valid UTF-8".to_owned(),
        Config::load(Some(Path::new(&odd)), &home),
    ));
    results.push((
        "a missing file".to_owned(),
        Config::load(Some(&missing), &home),
    ));
    results.push((
        "a file that is not valid UTF-8".to_owned(),
        Config::load(Some(&bad_toml), &home),
    ));
    results.push((
        "a folder".to_owned(),
        Config::load(Some(folder.path()), &home),
    ));

    // Eleven texts of the main file, with the escapes of TOML written out.
    let texts = [
        "sockt = 1\n",
        "\"a\\nb\" = 1\n",
        // The string is not closed.
        "socket = \"/x\n",
        "socket = \"/a\"\nsocket = \"/b\"\n",
        "max_steps = \"8\"\n",
        "socket = \"/x\\ny\"\n",
        "data_root = \"data\"\n",
        "max_steps = 0\n",
        "keep_logs = \"0d\"\n",
        "keep_runs = \"1w\"\n",
        "log_level = \"loud\\u0007\"\n",
    ];
    for text in texts {
        results.push((format!("the text {text:?}"), load(text, &[HOME])));
    }

    // Seven variables.
    let variables = [
        ("PERO_DAEMON_SOCKT", "x"),
        ("PERO_DAEMON_SOCKET", "/x\ny"),
        ("PERO_DAEMON_PATH", "a\0b"),
        ("PERO_DAEMON_MAX_STEPS", "1\n"),
        ("PERO_DAEMON_KEEP_LOGS", "1\td"),
        ("PERO_DAEMON_LOG_LEVEL", "in\rfo"),
    ];
    for (name, value) in variables {
        results.push((
            format!("{name}={value:?}"),
            Config::load(None, &env(&[HOME, (name, value)])),
        ));
    }
    results.push((
        "PERO_DAEMON_SOCKET that is not valid UTF-8".to_owned(),
        Config::load(None, &env_and(&[HOME], "PERO_DAEMON_SOCKET", bad())),
    ));

    // No home folder, and roots that overlap.
    results.push((
        "no variable at all".to_owned(),
        Config::load(None, &Environment::default()),
    ));
    results.push((
        "a data root around the default roots".to_owned(),
        Config::load(
            None,
            &env(&[HOME, ("PERO_DAEMON_DATA_ROOT", "/home/alice/.pero")]),
        ),
    ));

    assert_eq!(results.len(), 24);
    for (what, result) in results {
        let error = match result {
            Err(error) => error,
            Ok(config) => panic!("{what}: the load succeeded with {config:?}"),
        };
        let chain = chain(&error);
        assert!(!has_control(&chain), "{what}: the chain is {chain:?}");
        assert!(
            chain.chars().next().is_some_and(char::is_lowercase),
            "{what}: the chain is {chain:?}"
        );
        assert!(!chain.ends_with('.'), "{what}: the chain is {chain:?}");
    }
}

#[test]
fn case_53_no_text_of_a_main_file_makes_a_load_panic() {
    let texts = [
        // A byte order mark.
        "\u{feff}max_steps = 2\n",
        "max_steps = 2\r\nlog_level = \"x\"\r\n",
        "[\n",
        "\0\n",
        "a = [[[[[[[[[[[[[[[[1]]]]]]]]]]]]]]]]\n",
        "x = '''\n",
        "\u{2028}\n",
        "max_steps = 1e5\n",
        "max_steps = +inf\n",
        "[[socket]]\n",
        "socket.a = 1\n",
        "\"\" = 1\n",
    ];
    for text in texts {
        // Every call returns, with a value or an error: a panic fails the test.
        let _ = load(text, &[HOME]);
        let _ = load_client(text, &[HOME]);
    }

    // With `\r\n` line ends the lines are still those of the line feeds.
    let crlf = file("max_steps = 2\r\nlog_level = \"x\"\r\n");
    let expected = ValueOrigin::File {
        file: crlf.text().to_owned(),
        line: 2,
        column: 13,
    };
    let (setting, origin, _source) = value_error(Config::load(Some(crlf.path()), &env(&[HOME])));
    assert_eq!(setting, "log_level");
    assert_eq!(origin, expected);
    let (setting, origin, _source) =
        value_error(ClientConfig::load(Some(crlf.path()), &env(&[HOME])));
    assert_eq!(setting, "log_level");
    assert_eq!(origin, expected);

    let long = format!("path = \"{}\"\n", "a".repeat(200_000));
    let config = load(&long, &[HOME]).unwrap();
    assert_eq!(config.path().chars().count(), 200_000);
    load_client(&long, &[HOME]).unwrap();
}

#[test]
fn case_54_a_line_with_the_path_of_steps_is_a_valid_file_alone_and_in_front_of_another() {
    // `path = "/a b/\"q\"\\:/usr/bin"`: the string holds two escaped quotes and one escaped
    // backslash.
    let line = "path = \"/a b/\\\"q\\\"\\\\:/usr/bin\"\n";
    let existing = "# my settings\nmax_steps = 4\nkeep_runs = \"90d\"\n";

    let alone = load(line, &[HOME]).unwrap();
    assert_eq!(alone.path(), "/a b/\"q\"\\:/usr/bin");
    assert_eq!(alone.max_steps(), 8);

    let literal = load("path = '/opt/x y:/usr/bin'\n", &[HOME]).unwrap();
    assert_eq!(literal.path(), "/opt/x y:/usr/bin");

    let in_front = load(&format!("{line}{existing}"), &[HOME]).unwrap();
    assert_eq!(in_front.path(), "/a b/\"q\"\\:/usr/bin");
    assert_eq!(in_front.max_steps(), 4);
    assert_eq!(in_front.keep_runs(), Some(secs(7_776_000)));

    // A file that already had a `path`.
    match load("path = \"/a\"\npath = \"/b\"\n", &[HOME]) {
        Err(ConfigError::File { line, .. }) => assert_eq!(line, 2),
        other => panic!("expected ConfigError::File, got {other:?}"),
    }
}

/// Every `.rs` file under `folder`, at any depth.
fn rust_files(folder: &Path, found: &mut Vec<PathBuf>) {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => panic!("cannot list {}: {error}", folder.display()),
    };
    for entry in entries {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn case_55_the_source_of_the_crate_reads_nothing_of_the_process_and_has_no_code_by_system() {
    const FORBIDDEN: [&str; 6] = [
        "env::var",
        "env::home_dir",
        "env::current_dir",
        "env::set_var",
        "env::remove_var",
        "target_os",
    ];

    let source = workspace_root()
        .join("crates")
        .join("pero-config")
        .join("src");
    let mut files = Vec::new();
    rust_files(&source, &mut files);
    assert!(
        !files.is_empty(),
        "no .rs file was found below {}",
        source.display()
    );

    for path in files {
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => panic!("cannot read {}: {error}", path.display()),
        };
        for (index, line) in text.lines().enumerate() {
            // A comment line: its first characters after the white space are `//`.
            if line.trim_start().starts_with("//") {
                continue;
            }
            for forbidden in FORBIDDEN {
                assert!(
                    !line.contains(forbidden),
                    "{}, line {}, contains {forbidden}: {line}",
                    path.display(),
                    index + 1
                );
            }
        }
    }
}
