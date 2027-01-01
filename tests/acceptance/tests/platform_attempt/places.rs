//! Cases 3, 4 and 14: the entry of a folder at a place, the count of links below a place, and
//! a place of another attempt (specification, Q2, Q5, Q7, Q8, B3, X3, G2, G3).

use std::ffi::OsStr;
use std::io::ErrorKind;
use std::os::unix::ffi::OsStrExt;

use pero_platform::WalkAttempt;

use crate::support::{
    Folder, dir, expect_file, expect_folder, expect_io, expect_io_as, expect_not_a_name, expect_ok,
    expect_other_attempt, expect_place, expect_too_many_kept, expect_too_many_links, file, link,
};

/// A name for `entry`.
fn name(text: &str) -> &OsStr {
    OsStr::new(text)
}

#[test]
fn case_03_the_entry_of_a_folder_at_a_place() {
    let c = Folder::in_c();
    file(&c.at("s/pero/a.yaml"), b"a");
    file(&c.at("files/b"), b"bb");
    link(&c.at("s/pero/b.yaml"), "../../files/b");
    link(&c.at("s/pero/dangling"), "nowhere");
    link(&c.at("s/sub"), "pero");
    let pero = c.at("s/pero");

    let mut attempt = WalkAttempt::new(10_000);

    // Step 1: a folder below a place.
    let (p, _) = expect_ok("case 3, step 1: walk(c/s)", attempt.walk(&c.at("s")));
    let (q, _) = expect_folder(
        "case 3, step 1: entry(p, \"pero\")",
        attempt.entry(&p, name("pero")),
        &pero,
        0,
    );

    // Step 2: a file.
    let what = "case 3, step 2: entry(q, \"a.yaml\")";
    let (fp, found) = expect_file(
        what,
        attempt.entry(&q, name("a.yaml")),
        &c.at("s/pero/a.yaml"),
        0,
    );
    assert_eq!(found.size, 1, "{what}: the size");

    // Step 3: a link to a file.
    let what = "case 3, step 3: entry(q, \"b.yaml\")";
    let (_, found) = expect_file(what, attempt.entry(&q, name("b.yaml")), &c.at("files/b"), 1);
    assert_eq!(found.size, 2, "{what}: the size");

    // Step 4: a link that leads nowhere, and a name that is not there.
    for entry in ["dangling", "missing"] {
        expect_io(
            &format!("case 3, step 4: entry(q, {entry:?})"),
            attempt.entry(&q, name(entry)),
            &c.at(&format!("s/pero/{entry}")),
            ErrorKind::NotFound,
        );
    }

    // Step 5: a link to a folder.
    expect_folder(
        "case 3, step 5: entry(p, \"sub\")",
        attempt.entry(&p, name("sub")),
        &pero,
        1,
    );

    // Step 6: what is not the name of one entry.
    let not_names: [&[u8]; 5] = [b"", b".", b"..", b"a/b", b"a\0"];
    for bytes in not_names {
        let not_a_name = OsStr::from_bytes(bytes);
        expect_not_a_name(
            &format!("case 3, step 6: entry(q, {not_a_name:?})"),
            attempt.entry(&q, not_a_name),
            &pero,
            not_a_name,
        );
    }

    // Step 7: an entry below a file.
    expect_io_as(
        "case 3, step 7: entry(fp, \"x\")",
        attempt.entry(&fp, name("x")),
        &c.at("s/pero/a.yaml/x"),
        &c.at("s/pero/a.yaml/x"),
    );

    // Step 8: an entry of the root has one `/`.
    let (root, _) = expect_ok("case 3, step 8: walk(\"/\")", attempt.walk("/"));
    let first = match c.root().split('/').nth(1) {
        Some(first) if !first.is_empty() => first,
        _ => panic!(
            "case 3, step 8: the temporary folder {:?} has no first part",
            c.root()
        ),
    };
    expect_folder(
        &format!("case 3, step 8: entry(root, {first:?})"),
        attempt.entry(&root, name(first)),
        &format!("/{first}"),
        0,
    );

    // Step 9.
    assert!(attempt.holds(), "case 3, step 9: holds()");
}

#[test]
fn case_04_the_count_of_links_goes_on_below_a_place() {
    let c = Folder::in_c();
    dir(&c.at("n0"));
    for index in 1..=39 {
        link(&c.at(&format!("n{index}")), &format!("n{}", index - 1));
    }
    file(&c.at("n0/f"), b"f");
    link(&c.at("n0/one"), "f");
    link(&c.at("n0/two"), "one");
    link(&c.at("n0/x"), "y");
    link(&c.at("n0/y"), "x");
    let (the_folder, the_file) = (c.at("n0"), c.at("n0/f"));

    let mut attempt = WalkAttempt::new(10_000);

    // Step 1: 39 links on the way to the place.
    let (p, _) = expect_folder(
        "case 4, step 1: walk(c/n39)",
        attempt.walk(&c.at("n39")),
        &the_folder,
        39,
    );

    // Step 2: an entry that is no link keeps the count of the place.
    expect_file(
        "case 4, step 2: entry(p, \"f\")",
        attempt.entry(&p, name("f")),
        &the_file,
        39,
    );

    // Step 3: the fortieth link.
    expect_file(
        "case 4, step 3: entry(p, \"one\")",
        attempt.entry(&p, name("one")),
        &the_file,
        40,
    );

    // Step 4: the forty-first.
    expect_too_many_links(
        "case 4, step 4: entry(p, \"two\")",
        attempt.entry(&p, name("two")),
        &c.at("n0/two"),
    );

    // Step 5: a circle.
    expect_too_many_links(
        "case 4, step 5: entry(p, \"x\")",
        attempt.entry(&p, name("x")),
        &c.at("n0/x"),
    );

    // Step 6: the attempt goes on.
    expect_file(
        "case 4, step 6: entry(p, \"f\")",
        attempt.entry(&p, name("f")),
        &the_file,
        39,
    );

    // Step 7: the same folder with the count 0.
    let (p0, _) = expect_place(
        "case 4, step 7: walk(c/n0)",
        attempt.walk(&the_folder),
        &the_folder,
        0,
    );
    expect_file(
        "case 4, step 7: entry(p0, \"two\")",
        attempt.entry(&p0, name("two")),
        &the_file,
        2,
    );

    // Step 8: the attempt keeps more than 40 links, so some are not held.
    assert!(attempt.holds(), "case 4, step 8: holds()");
}

#[test]
fn case_14_a_place_of_another_attempt() {
    let c = Folder::in_c();
    file(&c.at("d/f"), b"x");
    link(&c.at("l"), "d");
    let (the_folder, the_file) = (c.at("d"), c.at("d/f"));

    let mut a1 = WalkAttempt::new(10_000);
    let mut a2 = WalkAttempt::new(10_000);
    let (p1, _) = expect_place(
        "case 14: A1.walk(c/d)",
        a1.walk(&the_folder),
        &the_folder,
        0,
    );
    let (p2, _) = expect_place(
        "case 14: A2.walk(c/d)",
        a2.walk(&the_folder),
        &the_folder,
        0,
    );

    // Part 1: a clone of a place is the place, and two places of two attempts are not equal.
    assert!(p1 == p1.clone(), "case 14, part 1: p1 == p1.clone()");
    assert!(
        p1 != p2,
        "case 14, part 1: p1 == p2, and the two are of two attempts"
    );

    // Part 2: the three calls that take a place.
    let what = "case 14, part 2: A2.entry(&p1, \"f\")";
    let error = expect_other_attempt(what, a2.entry(&p1, name("f")), &the_folder);
    assert_eq!(
        error.to_string(),
        format!("the place {the_folder} was given by another attempt"),
        "{what}: the message"
    );
    expect_other_attempt("case 14, part 2: A2.list(&p1)", a2.list(&p1), &the_folder);
    expect_other_attempt("case 14, part 2: A2.enter(&p1)", a2.enter(&p1), &the_folder);

    // Part 3: the place is judged before the name.
    expect_other_attempt(
        "case 14, part 3: A2.entry(&p1, \"..\")",
        a2.entry(&p1, name("..")),
        &the_folder,
    );

    // Part 4: both attempts go on with their own places.
    expect_file(
        "case 14, part 4: A2.entry(&p2, \"f\")",
        a2.entry(&p2, name("f")),
        &the_file,
        0,
    );
    expect_file(
        "case 14, part 4: A1.entry(&p1.clone(), \"f\")",
        a1.entry(&p1.clone(), name("f")),
        &the_file,
        0,
    );

    // Part 5: a place of an attempt that has ended.
    assert!(a1.holds(), "case 14, part 5: A1.holds()");
    expect_other_attempt("case 14, part 5: A2.enter(&p1)", a2.enter(&p1), &the_folder);

    // Part 6: an attempt that was made after the first has ended.
    let mut a3 = WalkAttempt::new(10_000);
    expect_other_attempt("case 14, part 6: A3.list(&p1)", a3.list(&p1), &the_folder);
    assert!(a3.holds(), "case 14, part 6: A3.holds()");
    assert!(a2.holds(), "case 14, part 6: A2.holds()");

    // Part 7: the state comes before the place.
    let mut a4 = WalkAttempt::new(0);
    expect_too_many_kept(
        "case 14, part 7: A4.walk(c/l)",
        a4.walk(&c.at("l")),
        &c.at("l"),
        0,
    );
    expect_too_many_kept(
        "case 14, part 7: A4.enter(&p2)",
        a4.enter(&p2),
        &the_folder,
        0,
    );
}
