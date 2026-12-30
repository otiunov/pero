//! Cases 10 to 15: the read of a workflow file through symbolic links, nothing moved during
//! a call (specification, Y1 to Y3, X1, X3, X4, X6, X8 to X10, G2 to G4, G6, D3, D6, D10,
//! D12, T5).
//!
//! A source of a case is the folder `src`, so the workflow files of the space folder `f` lie
//! in `<f>/src/pero`.

use std::io::ErrorKind;

use crate::support::pipe::{a_writer_on_a_pipe, every_call};
use crate::support::{
    Folder, TOO_MANY, dir, expect_bytes, expect_wnot_a_file, expect_wread, expect_wread_text,
    expect_wtoo_large, file, is_bytes, is_wnot_a_file, kept, link, pipe, put, remove_file,
    remove_folder, rename, scan, short, threaded, tree,
};

#[test]
fn case_10_a_workflow_file_behind_links_is_read_and_nothing_of_the_walk_shows() {
    let t = Folder::bare();
    file(&t.at("real/space/src/pero/a.yaml"), b"one", 0o644);
    link(&t.at("cur"), "real");
    file(&t.at("files/b"), b"bee", 0o644);
    // A link with an absolute text, and a link with a relative text into a chain of two.
    link(&t.at("real/space/src/pero/b.yaml"), &t.at("files/b"));
    link(&t.at("files/c1"), "c2");
    link(&t.at("files/c2"), "b");
    link(&t.at("real/space/src/pero/c.yaml"), "../../../../files/c1");

    let s = scan(&t.at("cur/space"));
    // The path of each value is the text through the link `cur`, as the scan gave it.
    let folder = t.at("cur/space/src/pero");
    let a = kept(&s, &format!("{folder}/a.yaml"));
    let b = kept(&s, &format!("{folder}/b.yaml"));
    let c = kept(&s, &format!("{folder}/c.yaml"));

    let before = tree(t.root());
    expect_bytes("case 10, read(100) of a.yaml", a.read(100), b"one");
    expect_bytes("case 10, read(100) of b.yaml", b.read(100), b"bee");
    expect_bytes("case 10, read(100) of c.yaml", c.read(100), b"bee");
    expect_wtoo_large(
        "case 10, read(2) of a.yaml",
        a.read(2),
        &format!("{folder}/a.yaml"),
        2,
    );
    assert_eq!(
        tree(t.root()),
        before,
        "case 10: the reads changed the tree"
    );
}

#[test]
fn case_11_a_kept_workflow_file_walks_its_text_anew_at_every_call() {
    let t = Folder::bare();
    file(&t.at("r1/space/src/pero/a.yaml"), b"one", 0o644);
    file(&t.at("r2/space/src/pero/a.yaml"), b"two", 0o644);
    let cur = t.at("cur");
    link(&cur, "r1");
    let p = t.at("cur/space/src/pero/a.yaml");
    let s = scan(&t.at("cur/space"));
    let a = kept(&s, &p);
    // The scan is dropped: the kept value is all that the reads have.
    drop(s);

    // (1) Nothing has moved.
    expect_bytes("case 11 (1)", a.read(100), b"one");

    // (2) The link is moved, by a rename.
    put(&cur, "r2");
    expect_bytes("case 11 (2)", a.read(100), b"two");

    // (3) The folder that the link left is gone.
    rename(&t.at("r1"), &t.at("away"));
    expect_bytes("case 11 (3)", a.read(100), b"two");

    // (4) A link that is removed is gone, and the read says so.
    remove_file(&cur);
    expect_wread("case 11 (4)", a.read(100), &p, ErrorKind::NotFound);

    // (5) The same value answers again.
    link(&cur, "r2");
    expect_bytes("case 11 (5)", a.read(100), b"two");
}

/// A chain of links in `<c>/files` for case 12: `<name>2` leads to `<name>3`, and so on, and
/// the last one, `<name><last>`, leads to the file `<name>`, which holds `new`. The workflow
/// file leads to `<name>2`, so the chain has `last` links with it.
fn chain_behind_a_workflow_file(c: &Folder, workflow_file: &str, name: &str, last: u32) {
    file(&c.at(&format!("files/{name}")), b"new", 0o644);
    link(&c.at(&format!("files/{name}{last}")), name);
    for number in (2..last).rev() {
        link(
            &c.at(&format!("files/{name}{number}")),
            &format!("{name}{}", number + 1),
        );
    }
    link(workflow_file, &c.at(&format!("files/{name}2")));
}

#[test]
fn case_12_a_workflow_file_that_became_a_link_is_read_by_what_the_link_leads_to() {
    let c = Folder::bare_in_c();
    let path = |name: &str| c.at(&format!("space/src/pero/{name}.yaml"));
    for name in ["a", "b", "c", "d", "e", "f"] {
        file(&path(name), b"old", 0o644);
    }
    let s = scan(&c.at("space"));
    let [a, b, cc, d, e, f] = ["a", "b", "c", "d", "e", "f"].map(|name| kept(&s, &path(name)));

    // Each of the six files is removed and replaced.
    for name in ["a", "b", "c", "d", "e", "f"] {
        remove_file(&path(name));
    }
    // `a.yaml`: forty links. `b.yaml`: forty-one.
    chain_behind_a_workflow_file(&c, &path("a"), "a", 40);
    chain_behind_a_workflow_file(&c, &path("b"), "b", 41);
    // `c.yaml`: a link to itself.
    link(&path("c"), "c.yaml");
    // `d.yaml`: a link to a folder.
    dir(&c.at("files/d"));
    link(&path("d"), &c.at("files/d"));
    // `e.yaml`: a link to nothing.
    link(&path("e"), &c.at("files/nowhere"));
    // `f.yaml`: a link to a named pipe. Nothing ever opens it for writing.
    pipe(&c.at("files/p"));
    link(&path("f"), &c.at("files/p"));

    expect_bytes("case 12, read(100) of a.yaml", a.read(100), b"new");
    expect_wread_text(
        "case 12, read(100) of b.yaml",
        b.read(100),
        &path("b"),
        TOO_MANY,
    );
    expect_wread_text(
        "case 12, read(100) of c.yaml",
        cc.read(100),
        &path("c"),
        TOO_MANY,
    );
    expect_wnot_a_file("case 12, read(100) of d.yaml", d.read(100), &path("d"));
    expect_wread(
        "case 12, read(100) of e.yaml",
        e.read(100),
        &path("e"),
        ErrorKind::NotFound,
    );
    // The call returns: nothing waits for a writer.
    let of_f = threaded(
        "case 12: the read of a workflow file that became a link to a named pipe to return",
        move || f.read(100),
    );
    expect_wnot_a_file("case 12, read(100) of f.yaml", of_f, &path("f"));
}

#[test]
fn case_13_the_dots_in_the_text_of_a_path_are_walked() {
    let c = Folder::bare_in_c();
    let x = c.at("x");
    dir(&x);
    file(&c.at("space/src/pero/a.yaml"), b"one", 0o644);
    file(&c.at("space/space/src/pero/a.yaml"), b"inner", 0o644);
    let p = c.at("x/../space/src/pero/a.yaml");
    let a = kept(&scan(&c.at("x/../space")), &p);
    let a2 = kept(&scan(&c.at("./space")), &c.at("./space/src/pero/a.yaml"));

    // (1) A `..` and a `.` in the text of a path are walked.
    expect_bytes("case 13 (1), through x/..", a.read(100), b"one");
    expect_bytes("case 13 (1), through .", a2.read(100), b"one");

    // (2) The part in front of a `..` must be a folder, as the system has it.
    remove_folder(&x);
    file(&x, b"x", 0o644);
    expect_wread("case 13 (2)", a.read(100), &p, ErrorKind::NotADirectory);

    // (3) The `..` is the folder above what the link leads to, `<c>/space`, and not the
    // folder above the link.
    remove_file(&x);
    link(&x, "space/src");
    expect_bytes("case 13 (3)", a.read(100), b"inner");
}

#[test]
fn case_14_no_owner_and_no_mode_of_a_workflow_file_is_checked() {
    let t = Folder::bare();
    let sh = t.at("space/src/pero/sh.yaml");
    let open = t.at("space/src/pero/open.yaml");
    link(&sh, "/bin/sh");
    file(&open, b"wide", 0o666);
    let s = scan(&t.at("space"));
    let (of_sh, of_open) = (kept(&s, &sh), kept(&s, &open));

    let bytes = match std::fs::read("/bin/sh") {
        Ok(bytes) => bytes,
        Err(error) => panic!("case 14 cannot run: cannot read /bin/sh: {error}"),
    };
    assert!(
        bytes.len() > 10,
        "case 14 cannot run: /bin/sh has {} bytes, and the case needs more than 10",
        bytes.len()
    );

    // A file of another owner and a file that everybody may write are read.
    expect_wtoo_large("case 14, read(10) of sh.yaml", of_sh.read(10), &sh, 10);
    expect_bytes(
        "case 14, read(usize::MAX) of sh.yaml",
        of_sh.read(usize::MAX),
        &bytes,
    );
    expect_bytes(
        "case 14, read(100) of open.yaml",
        of_open.read(100),
        b"wide",
    );
}

#[test]
fn case_15_a_workflow_file_that_became_a_named_pipe_is_refused_and_not_opened() {
    let t = Folder::bare();
    let tested = t.at("space/src/pero/d.yaml");
    let witness = t.at("witness");
    file(&tested, b"old", 0o644);
    let e = t.at("space/src/pero/e.yaml");
    file(&e, b"one", 0o644);
    let s = scan(&t.at("space"));
    let (of_d, of_e) = (kept(&s, &tested), kept(&s, &e));

    remove_file(&tested);
    pipe(&tested);
    pipe(&witness);

    let p = tested.clone();
    a_writer_on_a_pipe(15, &tested, &witness, move || {
        every_call("the named pipe", || {
            let answer = of_d.read(100);
            if is_wnot_a_file(&answer, &p) {
                Ok(())
            } else {
                Err(format!(
                    "expected WorkflowFileError::NotAFile for {p:?}, got {}",
                    short(&answer)
                ))
            }
        })?;
        every_call("the regular file", || {
            let answer = of_e.read(100);
            if is_bytes(&answer, b"one") {
                Ok(())
            } else {
                Err(format!(
                    "expected the bytes \"one\", got {}",
                    short(&answer)
                ))
            }
        })
    });
}
