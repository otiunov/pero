//! Cases 1 and 4: links on the way of a scan and of a lookup, nothing moved during a call
//! (specification, P1 to P7, N1 to N5, E1, G1, H4; 134 C3, F6 and R5).

use pero_config::{WorkflowFile, scan_space};

use crate::support::answers::{Shape, expect_found, expect_missing, expect_scan, look};
use crate::support::{Folder, dir, file, link, put, remove_file, rename, tree};

#[test]
fn case_01_links_on_the_way_of_a_scan_are_read_and_the_result_names_the_paths_as_given() {
    let t = Folder::bare();
    file(&t.at("r1/space/app/pero/a.yaml"), b"one");
    file(&t.at("r1/shared/lib/pero/b.yaml"), b"bee!");
    // A source that is a link with a `..` in its text.
    link(&t.at("r1/space/lib"), "../shared/lib");
    // A second source that leads to the same folder, with an absolute text that ends with `/`.
    link(
        &t.at("r1/space/twin"),
        &format!("{}/", t.at("r1/shared/lib")),
    );
    // A workflow file through three links.
    file(&t.at("r1/wf/c"), b"sea!!");
    link(&t.at("r1/wf/c1"), "c2");
    link(&t.at("r1/wf/c2"), "c");
    link(&t.at("r1/space/app/pero/c.yaml"), "../../../wf/c1");
    // A workflows folder that is a link.
    file(&t.at("r1/peros/x/d.yaml"), b"delta!");
    dir(&t.at("r1/space/px"));
    link(&t.at("r1/space/px/pero"), &t.at("r1/peros/x"));
    // A link above the space folder.
    link(&t.at("cur"), "r1");
    let s = t.at("cur/space");

    let before = tree(t.root());
    let first = scan_space(&s);
    let second = scan_space(&s);
    let third = scan_space(&format!("{s}/"));
    let after = tree(t.root());

    // Every path is the text through the links, as given, and nothing of the walk shows.
    let expected = Shape::of_sources(
        &s,
        &["app", "lib", "px", "twin"],
        &[
            ("app/pero/a.yaml", 3),
            ("app/pero/c.yaml", 5),
            ("lib/pero/b.yaml", 4),
            ("px/pero/d.yaml", 6),
            ("twin/pero/b.yaml", 4),
        ],
    );
    let scan = expect_scan("case 1, the first scan", &first, &expected);

    // One file under two sources.
    let stamp_of = |path: String| match scan.files().iter().find(|file| file.path() == path) {
        Some(file) => file.stamp(),
        None => panic!(
            "case 1: the scan has no file {path:?}; its files are {:?}",
            scan.files()
                .iter()
                .map(WorkflowFile::path)
                .collect::<Vec<_>>()
        ),
    };
    assert_eq!(
        stamp_of(format!("{s}/lib/pero/b.yaml")),
        stamp_of(format!("{s}/twin/pero/b.yaml")),
        "case 1: the stamps of the one file b.yaml under the sources lib and twin"
    );

    let again = expect_scan("case 1, the second scan", &second, &expected);
    assert!(
        scan.same_as(again),
        "case 1: same_as of two scans of a folder that nobody changed is false; the first is \
         {scan:?} and the second {again:?}"
    );
    expect_scan(
        "case 1, the scan of the folder followed by /",
        &third,
        &expected,
    );
    assert_eq!(before, after, "case 1: the tree after the three scans");
}

#[test]
fn case_04_a_link_that_was_moved_or_removed_is_read_anew_by_the_next_call() {
    let t = Folder::bare();
    file(&t.at("r1/space/app/pero/a.yaml"), b"one");
    file(&t.at("r2/space/app/pero/a.yaml"), b"three");
    file(&t.at("r2/space/app/pero/b.yaml"), b"two!");
    dir(&t.at("r1/apps/job"));
    dir(&t.at("r2/apps"));
    dir(&t.at("main/job"));
    link(&t.at("cur"), "r1");
    let s = t.at("cur/space");
    let roots = [t.at("cur/apps"), t.at("main")];

    let of_the_first_tree = Shape::of_sources(&s, &["app"], &[("app/pero/a.yaml", 3)]);
    let of_the_second_tree = Shape::of_sources(
        &s,
        &["app"],
        &[("app/pero/a.yaml", 5), ("app/pero/b.yaml", 4)],
    );
    let behind_the_link = t.at("cur/apps/job");
    let in_the_main_root = t.at("main/job");

    // (1) Nothing.
    expect_scan("case 4 (1), the scan", &scan_space(&s), &of_the_first_tree);
    expect_found(
        "case 4 (1), the lookup",
        &look("job", &roots),
        &behind_the_link,
    );

    // (2) The link is moved.
    put(&t.at("cur"), "r2");
    expect_scan(
        "case 4 (2), the scan after the link was moved",
        &scan_space(&s),
        &of_the_second_tree,
    );
    expect_found(
        "case 4 (2), the lookup after the link was moved",
        &look("job", &roots),
        &in_the_main_root,
    );

    // (3) The tree that the link left is gone.
    rename(&t.at("r1"), &t.at("away"));
    expect_scan(
        "case 4 (3), the scan after the old tree was moved away",
        &scan_space(&s),
        &of_the_second_tree,
    );
    expect_found(
        "case 4 (3), the lookup after the old tree was moved away",
        &look("job", &roots),
        &in_the_main_root,
    );

    // (4) A link that is removed is gone, and the scan says so.
    remove_file(&t.at("cur"));
    expect_missing(
        "case 4 (4), the scan after the link was removed",
        &scan_space(&s),
        &s,
    );
    expect_found(
        "case 4 (4), the lookup after the link was removed",
        &look("job", &roots),
        &in_the_main_root,
    );

    // (5) Nothing is kept from one call to the next.
    link(&t.at("cur"), "away");
    expect_scan(
        "case 4 (5), the scan after the link was made again",
        &scan_space(&s),
        &of_the_first_tree,
    );
    expect_found(
        "case 4 (5), the lookup after the link was made again",
        &look("job", &roots),
        &behind_the_link,
    );
}
