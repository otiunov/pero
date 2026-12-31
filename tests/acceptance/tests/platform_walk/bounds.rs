//! Cases 3 and 4: the bound of 40 links, and the paths that are refused before or without a
//! walk (specification, L7, L9, A4, A5, W6, N2, D12, G1).

use std::io::ErrorKind;

use pero_platform::walk_path;

use crate::support::{
    Folder, Names, expect_bytes, expect_io, expect_io_as, expect_not_absolute, expect_too_many,
    expect_walked, file, link, read,
};

/// The message of `TooManyLinks` for a path (specification, section 4).
fn too_many_text(path: &str) -> String {
    format!("more than 40 symbolic links on the path {path}")
}

/// `file(<c>/real, "end")` and a chain of links: `l1` leads to `l2`, and so on, and the last
/// one, `l<count>`, leads to `real`.
fn a_chain_of_links(c: &Folder, count: usize) {
    file(&c.at("real"), b"end");
    for number in 1..count {
        link(&c.at(&format!("l{number}")), &format!("l{}", number + 1));
    }
    link(&c.at(&format!("l{count}")), "real");
}

#[test]
fn case_03_forty_links_are_read_and_one_more_is_refused() {
    // (a) Forty links are read on both systems, also where the system itself refuses the
    // path.
    {
        let c = Folder::in_c();
        a_chain_of_links(&c, 40);
        let l1 = c.at("l1");
        expect_bytes("case 3 (a): read(<c>/l1)", &read(&l1), b"end");
        expect_walked(
            "case 3 (a): walk_path(<c>/l1)",
            walk_path(&l1),
            &c.at("real"),
            Names::File,
            40,
        );
    }

    // (b) The same with one link more.
    {
        let c = Folder::in_c();
        a_chain_of_links(&c, 41);
        let l1 = c.at("l1");
        let error = expect_too_many("case 3 (b): read(<c>/l1)", read(&l1), &l1);
        assert_eq!(
            error.to_string(),
            too_many_text(&l1),
            "case 3 (b): the message of read(<c>/l1)"
        );
        let error = expect_too_many("case 3 (b): walk_path(<c>/l1)", walk_path(&l1), &l1);
        assert_eq!(
            error.to_string(),
            too_many_text(&l1),
            "case 3 (b): the message of walk_path(<c>/l1)"
        );
    }

    // (c) A circle ends at the bound and not with an error of the system.
    {
        let c = Folder::in_c();
        let (a, through) = (c.at("a"), c.at("a/x"));
        link(&a, "b");
        link(&c.at("b"), "a");
        expect_too_many("case 3 (c): read(<c>/a)", read(&a), &a);
        expect_too_many(
            "case 3 (c): walk_path(<c>/a/x)",
            walk_path(&through),
            &through,
        );
    }

    // (d) A link that the walk comes to again counts each time.
    {
        let c = Folder::in_c();
        file(&c.at("k/f"), b"in");
        link(&c.at("k/self"), ".");
        let p40 = format!("{}{}/f", c.at("k"), "/self".repeat(40));
        let p41 = format!("{}{}/f", c.at("k"), "/self".repeat(41));
        expect_bytes("case 3 (d): read(p40)", &read(&p40), b"in");
        expect_walked(
            "case 3 (d): walk_path(p40)",
            walk_path(&p40),
            &c.at("k/f"),
            Names::File,
            40,
        );
        expect_too_many("case 3 (d): read(p41)", read(&p41), &p41);
    }
}

#[test]
fn case_04_paths_that_are_refused_before_or_without_a_walk() {
    let c = Folder::in_c();
    file(&c.at("d/f"), b"f");

    // A text that does not start with `/`, the empty text included: nothing is asked.
    for p in ["d/f", "", "./d/f"] {
        let what = format!("case 4: read({p:?})");
        let error = expect_not_absolute(&what, read(p), p);
        if p == "d/f" {
            assert_eq!(
                error.to_string(),
                "the path d/f does not start with /",
                "{what}: the message"
            );
        }
        let what = format!("case 4: walk_path({p:?})");
        let error = expect_not_absolute(&what, walk_path(p), p);
        if p == "d/f" {
            assert_eq!(
                error.to_string(),
                "the path d/f does not start with /",
                "{what}: the message"
            );
        }
    }

    // A NUL byte is found before anything is asked, so the second path is not `Io(NotFound)`
    // for the part `missing` in front of the byte.
    for (name, p) in [
        ("<c>/d<NUL>/f", format!("{}\0/f", c.at("d"))),
        ("<c>/missing/a<NUL>b", format!("{}\0b", c.at("missing/a"))),
    ] {
        expect_io(
            &format!("case 4: read({name})"),
            read(&p),
            &p,
            ErrorKind::InvalidInput,
        );
        expect_io(
            &format!("case 4: walk_path({name})"),
            walk_path(&p),
            &p,
            ErrorKind::InvalidInput,
        );
    }

    // A part of 300 letters: the error of the system for the same path.
    let long = c.at(&"a".repeat(300));
    expect_io_as(
        "case 4: read(<c>/ and a part of 300 letters a)",
        read(&long),
        &long,
        &long,
    );
    expect_io_as(
        "case 4: walk_path(<c>/ and a part of 300 letters a)",
        walk_path(&long),
        &long,
        &long,
    );
}
