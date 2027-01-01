//! Cases 1 and 2: a walk of a text in a tree that nobody changes (specification, Q1, Q5, Q7,
//! X3, G1, G3).

use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::MetadataExt;

use pero_platform::{Found, Place, WalkAttempt, walk_path};

use crate::support::{
    Folder, expect_file, expect_folder, expect_io, expect_io_as, expect_not_absolute, expect_ok,
    expect_too_many_links, file, link, me, set_mode,
};

/// G1: an `Ok` of `walk` has the values of `pero_platform::walk_path` of the same text:
/// `path()`, `links()`, `kind()`, `mode()` and `owner()`.
fn expect_as_walk_path(what: &str, place: &Place, found: &Found, text: &str) {
    let walked = match walk_path(text) {
        Ok(walked) => walked,
        Err(error) => panic!(
            "{what}: walk_path({text:?}) must answer for the comparison, and it gave the error \
             {error:?}"
        ),
    };
    assert!(
        place.path().as_os_str() == walked.path().as_os_str(),
        "{what}: path() is {:?}, and walk_path({text:?}) gives {:?}",
        place.path(),
        walked.path()
    );
    assert_eq!(
        (place.links(), found.kind, found.mode, found.owner),
        (walked.links(), walked.kind(), walked.mode(), walked.owner()),
        "{what}: links(), the kind, the mode and the owner, and those of walk_path({text:?})"
    );
}

#[test]
fn case_01_a_walk_of_a_text_and_what_it_gives() {
    let c = Folder::in_c();
    file(&c.at("d/f"), b"abc");
    set_mode(&c.at("d/f"), 0o640);
    link(&c.at("l"), "d");
    link(&c.at("d/up"), "../d/f");
    link(&c.at("abs"), &c.at("d"));
    let (the_file, the_folder) = (c.at("d/f"), c.at("d"));

    let mut attempt = WalkAttempt::new(10_000);

    // Step 1: a file, and every value of the one answer about it.
    let what = "case 1, step 1: walk(c/d/f)";
    let (place, found) = expect_file(what, attempt.walk(&the_file), &the_file, 0);
    expect_as_walk_path(what, &place, &found, &the_file);
    assert_eq!(found.size, 3, "{what}: the size");
    assert_eq!(found.mode, 0o640, "{what}: the mode");
    assert_eq!(found.owner, me(), "{what}: the owner");
    let own = match fs::symlink_metadata(&the_file) {
        Ok(own) => own,
        Err(error) => panic!("{what}: the test's own std::fs::symlink_metadata failed: {error}"),
    };
    assert_eq!(
        (
            found.device,
            found.file_number,
            found.size,
            found.modified_seconds,
            found.modified_nanoseconds,
            found.changed_seconds,
            found.changed_nanoseconds
        ),
        (
            own.dev(),
            own.ino(),
            own.size(),
            own.mtime(),
            own.mtime_nsec(),
            own.ctime(),
            own.ctime_nsec()
        ),
        "{what}: the device, the file number, the size and the four parts of the two dates, and \
         those of the test's own std::fs::symlink_metadata"
    );

    // Step 2: a folder.
    let what = "case 1, step 2: walk(c/d)";
    let (place, found) = expect_folder(what, attempt.walk(&the_folder), &the_folder, 0);
    expect_as_walk_path(what, &place, &found, &the_folder);

    // Step 3: through a link, and a link at the last part.
    let what = "case 1, step 3: walk(c/l/f)";
    let (place, found) = expect_file(what, attempt.walk(&c.at("l/f")), &the_file, 1);
    expect_as_walk_path(what, &place, &found, &c.at("l/f"));
    let what = "case 1, step 3: walk(c/l)";
    let (place, found) = expect_folder(what, attempt.walk(&c.at("l")), &the_folder, 1);
    expect_as_walk_path(what, &place, &found, &c.at("l"));

    // Step 4: a text with `..`, and an absolute text.
    let what = "case 1, step 4: walk(c/d/up)";
    let (place, found) = expect_file(what, attempt.walk(&c.at("d/up")), &the_file, 1);
    expect_as_walk_path(what, &place, &found, &c.at("d/up"));
    let what = "case 1, step 4: walk(c/abs/f)";
    let (place, found) = expect_file(what, attempt.walk(&c.at("abs/f")), &the_file, 1);
    expect_as_walk_path(what, &place, &found, &c.at("abs/f"));

    // Step 5: the folder mark.
    for text in [c.at("d/"), c.at("d/."), format!("{}//d/./", c.root())] {
        let what = format!("case 1, step 5: walk({text:?})");
        let (place, found) = expect_folder(&what, attempt.walk(&text), &the_folder, 0);
        expect_as_walk_path(&what, &place, &found, &text);
    }
    expect_io_as(
        "case 1, step 5: walk(c/d/f/)",
        attempt.walk(&c.at("d/f/")),
        &c.at("d/f/"),
        &c.at("d/f/."),
    );

    // Step 6: `..` behind a link goes up from the target of the link.
    let what = "case 1, step 6: walk(c/l/../d/f)";
    let (place, found) = expect_file(what, attempt.walk(&c.at("l/../d/f")), &the_file, 1);
    expect_as_walk_path(what, &place, &found, &c.at("l/../d/f"));

    // Step 7: the root.
    let what = "case 1, step 7: walk(\"/\")";
    let (place, found) = expect_folder(what, attempt.walk("/"), "/", 0);
    expect_as_walk_path(what, &place, &found, "/");

    // Step 8: a second folder, with the text as `tempfile` gives it.
    let t = Folder::bare();
    file(&t.at("d/f"), b"abc");
    let what = "case 1, step 8: walk(t/d/f)";
    let (place, found) = expect_ok(what, attempt.walk(&t.at("d/f")));
    expect_as_walk_path(what, &place, &found, &t.at("d/f"));

    // Step 9.
    assert!(attempt.holds(), "case 1, step 9: holds()");
}

#[test]
fn case_02_texts_that_are_refused_and_errors_that_are_answers() {
    let c = Folder::in_c();
    file(&c.at("f"), b"x");
    link(&c.at("dangling"), "nowhere");
    link(&c.at("x"), "y");
    link(&c.at("y"), "x");

    let mut attempt = WalkAttempt::new(10_000);

    // Step 1: texts that do not start with `/`.
    for text in ["", "d/f", "./f"] {
        let what = format!("case 2, step 1: walk({text:?})");
        let error = expect_not_absolute(&what, attempt.walk(text), text);
        if text == "d/f" {
            assert_eq!(
                error.to_string(),
                "the path d/f does not start with /",
                "{what}: the message"
            );
        }
    }

    // Step 2: a NUL byte.
    expect_io(
        "case 2, step 2: walk(\"/a\\0b\")",
        attempt.walk("/a\0b"),
        "/a\0b",
        ErrorKind::InvalidInput,
    );

    // Step 3: nothing there, and a link that leads nowhere.
    for rest in ["missing", "dangling"] {
        let text = c.at(rest);
        expect_io(
            &format!("case 2, step 3: walk(c/{rest})"),
            attempt.walk(&text),
            &text,
            ErrorKind::NotFound,
        );
    }

    // Step 4: a file where a folder must be.
    expect_io_as(
        "case 2, step 4: walk(c/f/x)",
        attempt.walk(&c.at("f/x")),
        &c.at("f/x"),
        &c.at("f/x"),
    );

    // Step 5: a circle of two links.
    let what = "case 2, step 5: walk(c/x)";
    let error = expect_too_many_links(what, attempt.walk(&c.at("x")), &c.at("x"));
    assert_eq!(
        error.to_string(),
        format!("more than 40 symbolic links on the path {}", c.at("x")),
        "{what}: the message"
    );

    // Step 6: the attempt goes on after every error above.
    expect_file(
        "case 2, step 6: walk(c/f)",
        attempt.walk(&c.at("f")),
        &c.at("f"),
        0,
    );

    // Step 7.
    assert!(attempt.holds(), "case 2, step 7: holds()");
}
