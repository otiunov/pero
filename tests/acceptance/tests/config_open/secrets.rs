//! Cases 5 to 9: the secrets read through symbolic links, nothing moved during a call
//! (specification, X1 to X4, X6, X8 to X11, S1, S3, G2 to G4, G6, D3, D6, D12, T5).

use std::io::ErrorKind;

use crate::support::pipe::{a_writer_on_a_pipe, every_call};
use crate::support::{
    Folder, ONE, TOO_MANY, TWO, as_user_0, chain_of, dir, expect_gives, expect_not_a_file,
    expect_open_to_others, expect_read, expect_read_text, expect_the_name_a, exposed, fetch_of,
    file, is_not_a_file, is_value, link, mode_until_dropped, pipe, put, remove_file, rename,
    set_mode, tree,
};

#[test]
fn case_05_a_secrets_file_behind_links_is_read_as_the_one_file_behind_them() {
    let case = Folder::case();
    let real = case.at("k/r1/prod.env");
    file(&real, ONE.as_bytes(), 0o600);

    // Eight spaces, each with its links and the path that its space file names.
    link(&case.at("k/cur"), "r1");
    link(&case.at("k/abs"), &case.at("k/r1"));
    link(&case.at("k/one"), "two");
    link(&case.at("k/two"), "r1");
    link(&case.at("k/last.env"), "r1/prod.env");
    link(&case.at("k/up"), "r1/../r1");
    link(&case.at("k/r1/back"), "..");
    link(&case.at("k/slash"), "r1/");
    let spaces = [
        // A link with a relative text.
        ("rel", case.at("k/cur/prod.env")),
        // A link with an absolute text.
        ("abs", case.at("k/abs/prod.env")),
        // A chain of two links.
        ("chain", case.at("k/one/prod.env")),
        // A link at the last part of the path.
        ("last", case.at("k/last.env")),
        // A `..` in the text of a link.
        ("dots", case.at("k/up/prod.env")),
        // A link that leads to the folder above.
        ("back", case.at("k/r1/back/r1/prod.env")),
        // A `//` and a `.` in the path.
        ("marks", case.at("k//cur/./prod.env")),
        // A link whose text ends with `/`.
        ("slash", case.at("k/slash/prod.env")),
    ];
    for (x, p) in &spaces {
        case.named(x, p);
    }

    let before = tree(case.root());
    for (x, _) in &spaces {
        expect_the_name_a(&format!("case 5, names({x})"), case.names(x));
        expect_gives(
            &format!("case 5, fetch({x})"),
            case.fetch(x, &["A"]),
            "made-up-one",
        );
    }
    assert_eq!(
        tree(case.root()),
        before,
        "case 5: the reads changed the tree"
    );

    // The mode is that of the one file behind the links, and the file of the error is the
    // text as the space file has it.
    set_mode(&real, 0o640);
    for (x, p) in &spaces {
        expect_open_to_others(
            &format!("case 5, names({x}) with the mode 0640"),
            case.names(x),
            x,
            p,
            0o640,
        );
    }
}

#[test]
fn case_06_what_the_links_lead_to_decides_the_refusal() {
    let case = Folder::case();
    file(&case.at("k/r1/prod.env"), ONE.as_bytes(), 0o600);
    dir(&case.at("k/r1/sub"));

    // `mark`: a `/` at the end of the path of a file.
    let mark = case.at("k/r1/prod.env/");
    // `text`: a link whose text names a file with a `/` at its end.
    link(&case.at("k/slash.env"), "r1/prod.env/");
    let text = case.at("k/slash.env");
    // `through`: a path through a link to a file.
    link(&case.at("k/f"), "r1/prod.env");
    let through = case.at("k/f/x.env");
    // `folder`: a link to a folder.
    link(&case.at("k/dir.env"), "r1/sub");
    let folder = case.at("k/dir.env");
    // `gone`: a link to nothing.
    link(&case.at("k/gone"), "nowhere");
    let gone = case.at("k/gone/prod.env");
    // `device`: a chain of two links to a device.
    link(&case.at("k/d1"), "d2");
    link(&case.at("k/d2"), "/dev/null");
    let device = case.at("k/d1");
    // `closed`: a file in a folder that may not be searched, through a link.
    file(&case.at("k/shut/prod.env"), ONE.as_bytes(), 0o600);
    link(&case.at("k/c"), "shut");
    let closed = case.at("k/c/prod.env");

    let spaces = [
        ("mark", &mark),
        ("text", &text),
        ("through", &through),
        ("folder", &folder),
        ("gone", &gone),
        ("device", &device),
        ("closed", &closed),
    ];
    for (x, p) in spaces {
        case.named(x, p);
    }

    let shut = case.at("k/shut");
    let guard = mode_until_dropped(&shut, 0o000);
    // Whether a mode stops this user, asked of the folder itself.
    let stopped = std::fs::read_dir(&shut).is_err();
    if !stopped {
        as_user_0(6, "a folder on the path that may not be searched");
    }
    let answers: Vec<_> = spaces
        .iter()
        .map(|(x, _)| (case.names(x), case.fetch(x, &["A"])))
        .collect();
    // The results are kept, the mode is given back, and only then are they checked.
    drop(guard);

    for ((x, p), (names, fetched)) in spaces.into_iter().zip(answers) {
        let (of_names, of_fetch) = (format!("case 6, names({x})"), format!("case 6, fetch({x})"));
        match x {
            "mark" | "text" | "through" => {
                expect_read(&of_names, names, x, p, ErrorKind::NotADirectory);
                expect_read(&of_fetch, fetched, x, p, ErrorKind::NotADirectory);
            }
            "folder" | "device" => {
                expect_not_a_file(&of_names, names, x, p);
                expect_not_a_file(&of_fetch, fetched, x, p);
            }
            "gone" => {
                expect_read(&of_names, names, x, p, ErrorKind::NotFound);
                expect_read(&of_fetch, fetched, x, p, ErrorKind::NotFound);
            }
            _ if stopped => {
                expect_read(&of_names, names, x, p, ErrorKind::PermissionDenied);
                expect_read(&of_fetch, fetched, x, p, ErrorKind::PermissionDenied);
            }
            _ => {
                expect_the_name_a(&of_names, names);
                expect_gives(&of_fetch, fetched, "made-up-one");
            }
        }
    }
}

/// One part of case 7: a new case folder in `c` with the file `<c>/k/prod.env`.
fn part_of_case_7() -> Folder {
    let case = Folder::case_in_c();
    file(&case.at("k/prod.env"), ONE.as_bytes(), 0o600);
    case
}

/// A chain of links in `<c>/k`: `l1` leads to `l2`, and so on, and the last one, `l<links>`,
/// leads to `prod.env`.
fn chain_of_links(case: &Folder, links: u32) {
    for number in 1..links {
        link(
            &case.at(&format!("k/l{number}")),
            &format!("l{}", number + 1),
        );
    }
    link(&case.at(&format!("k/l{links}")), "prod.env");
}

#[test]
fn case_07_forty_links_are_read_and_forty_one_are_refused_on_both_systems() {
    // (a) Forty links, also where the system itself refuses the path.
    let case = part_of_case_7();
    chain_of_links(&case, 40);
    case.named("prod", &case.at("k/l1"));
    expect_the_name_a("case 7 (a), names", case.names("prod"));
    expect_gives(
        "case 7 (a), fetch",
        case.fetch("prod", &["A"]),
        "made-up-one",
    );

    // (b) Forty-one links.
    let case = part_of_case_7();
    chain_of_links(&case, 41);
    let p = case.at("k/l1");
    case.named("prod", &p);
    let names = case.names("prod");
    assert_eq!(
        chain_of("case 7 (b), names", &names),
        format!(
            "cannot read the secrets file {p} of the space prod: more than 40 symbolic links on \
             the path"
        ),
        "case 7 (b): the chain of the error"
    );
    expect_read_text("case 7 (b), names", names, "prod", &p, TOO_MANY);
    expect_read_text(
        "case 7 (b), fetch",
        case.fetch("prod", &["A"]),
        "prod",
        &p,
        TOO_MANY,
    );

    // (c) Two links that lead to each other.
    let case = part_of_case_7();
    link(&case.at("k/a.env"), "b.env");
    link(&case.at("k/b.env"), "a.env");
    let p = case.at("k/a.env");
    case.named("prod", &p);
    expect_read_text(
        "case 7 (c), names",
        case.names("prod"),
        "prod",
        &p,
        TOO_MANY,
    );
    expect_read_text(
        "case 7 (c), fetch",
        case.fetch("prod", &["A"]),
        "prod",
        &p,
        TOO_MANY,
    );

    // (d) One link that the path meets forty times.
    let case = part_of_case_7();
    link(&case.at("k/d"), ".");
    case.named("prod", &case.at(&format!("k/{}prod.env", "d/".repeat(40))));
    expect_the_name_a("case 7 (d), names", case.names("prod"));
    expect_gives(
        "case 7 (d), fetch",
        case.fetch("prod", &["A"]),
        "made-up-one",
    );

    // (e) One link that the path meets forty-one times: the links are counted over the whole
    // path.
    let case = part_of_case_7();
    link(&case.at("k/d"), ".");
    let p = case.at(&format!("k/{}prod.env", "d/".repeat(41)));
    case.named("prod", &p);
    expect_read_text(
        "case 7 (e), names",
        case.names("prod"),
        "prod",
        &p,
        TOO_MANY,
    );
    expect_read_text(
        "case 7 (e), fetch",
        case.fetch("prod", &["A"]),
        "prod",
        &p,
        TOO_MANY,
    );
}

#[test]
fn case_08_a_secrets_file_that_is_a_named_pipe_is_refused_and_not_opened() {
    let case = Folder::case();
    let tested = case.at("k/prod.env");
    let witness = case.at("k/witness");
    pipe(&tested);
    pipe(&witness);
    file(&case.at("k/good.env"), ONE.as_bytes(), 0o600);
    case.named("prod", &tested);
    case.named("good", &case.at("k/good.env"));
    // One provider for the whole case.
    let provider = case.provider();

    let p = tested.clone();
    a_writer_on_a_pipe(8, &tested, &witness, move || {
        every_call("the named pipe", || {
            let answer = fetch_of(&provider, "prod", &["A"]);
            if is_not_a_file(&answer, "prod", &p) {
                Ok(())
            } else {
                Err(format!(
                    "expected SecretsError::NotAFile for the space prod and the file {p:?}, got \
                     {:?}",
                    exposed(&answer)
                ))
            }
        })?;
        every_call("the regular file", || {
            let answer = fetch_of(&provider, "good", &["A"]);
            if is_value(&answer, "made-up-one") {
                Ok(())
            } else {
                Err(format!(
                    "expected the one name A with the value \"made-up-one\", got {:?}",
                    exposed(&answer)
                ))
            }
        })
    });
}

#[test]
fn case_09_a_secrets_link_that_is_moved_is_followed_to_where_it_leads_now() {
    let case = Folder::case();
    file(&case.at("k/r1/prod.env"), ONE.as_bytes(), 0o600);
    file(&case.at("k/r2/prod.env"), TWO.as_bytes(), 0o600);
    let cur = case.at("k/cur");
    link(&cur, "r1");
    let p = case.at("k/cur/prod.env");
    case.named("prod", &p);
    // One provider for the whole case.
    let provider = case.provider();
    let fetch = || fetch_of(&provider, "prod", &["A"]);

    // (1) Nothing has moved.
    expect_gives("case 9 (1)", fetch(), "made-up-one");

    // (2) The link is moved, by a rename.
    put(&cur, "r2");
    expect_gives("case 9 (2)", fetch(), "made-up-two");

    // (3) The folder that the link left is gone.
    rename(&case.at("k/r1"), &case.at("k/away"));
    expect_gives("case 9 (3)", fetch(), "made-up-two");

    // (4) A link that is removed is gone, and the read says so.
    remove_file(&cur);
    expect_read("case 9 (4)", fetch(), "prod", &p, ErrorKind::NotFound);

    // (5) The same provider answers again.
    link(&cur, "r2");
    expect_gives("case 9 (5)", fetch(), "made-up-two");
}
