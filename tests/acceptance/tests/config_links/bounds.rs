//! Cases 2, 3 and 9: the bounds of a walk and of an attempt (specification, P2, P3, P9, E6,
//! N7, G1, D8, section 4.3; 136 X9).
//!
//! The crate reads every link itself, so a way of 40 links is read on both systems, also
//! where the system itself refuses the path, and one link more, or a circle, ends with the
//! text of the crate and not with the error of the system.

use pero_config::scan_space;

use crate::support::answers::{
    Cause, Shape, expect_found, expect_scan, expect_sread, expect_wread, look,
};
use crate::support::{Folder, TOO_MANY, TOO_MANY_KEPT, chain_of, dir, file, link, remove_file};

/// The links `l1` to `l<count>` in the folder `c`: each leads to the next, and the last one
/// to `real`. All texts are relative.
fn links_to_real(c: &Folder, count: u32) {
    for number in 1..count {
        link(&c.at(&format!("l{number}")), &format!("l{}", number + 1));
    }
    link(&c.at(&format!("l{count}")), "real");
}

#[test]
fn case_02_forty_links_on_one_way_are_read_and_forty_one_are_refused_with_the_text_of_the_crate() {
    // (a) Forty links are read on both systems.
    let c = Folder::in_c();
    file(&c.at("real/pero/w.yaml"), b"one");
    links_to_real(&c, 40);
    let l1 = c.at("l1");
    expect_scan(
        "case 2 (a), the scan through forty links",
        &scan_space(&l1),
        &Shape::of_one_source(&l1, &[("w.yaml", 3)]),
    );

    // (b) One link more.
    let c = Folder::in_c();
    file(&c.at("real/pero/w.yaml"), b"one");
    links_to_real(&c, 41);
    let l1 = c.at("l1");
    let answer = scan_space(&l1);
    expect_sread(
        "case 2 (b), the scan through forty-one links",
        &answer,
        &l1,
        &Cause::text(TOO_MANY),
    );
    assert_eq!(
        chain_of("case 2 (b)", &answer),
        format!("cannot read {l1}: more than 40 symbolic links on the path"),
        "case 2 (b): the chain of the error"
    );

    // (c) The links on the way to the space folder count for a question about an entry: 39
    // and 1 are read, and 39 and 2 are not.
    let c = Folder::in_c();
    links_to_real(&c, 39);
    file(&c.at("store/f"), b"one");
    link(&c.at("real/pero/w.yaml"), "../../store/f");
    link(&c.at("store/m"), "f");
    link(&c.at("real/pero/x.yaml"), "../../store/m");
    let l1 = c.at("l1");
    expect_scan(
        "case 2 (c), the scan through thirty-nine links, with a file behind one link more and \
         a file behind two",
        &scan_space(&l1),
        &Shape::of_one_source(&l1, &[("w.yaml", 3)])
            .with_faults(vec![(format!("{l1}/pero/x.yaml"), Cause::text(TOO_MANY))]),
    );

    // (d) The lookup through forty links.
    let c = Folder::in_c();
    dir(&c.at("real/app"));
    links_to_real(&c, 40);
    let candidate = c.at("l1/app");
    expect_found(
        "case 2 (d), the lookup through forty links",
        &look("app", &[c.at("l1")]),
        &candidate,
    );

    // (e) One link more.
    let c = Folder::in_c();
    dir(&c.at("real/app"));
    links_to_real(&c, 41);
    let candidate = c.at("l1/app");
    let answer = look("app", &[c.at("l1")]);
    expect_wread(
        "case 2 (e), the lookup through forty-one links",
        &answer,
        "app",
        &candidate,
        &Cause::text(TOO_MANY),
    );
    assert_eq!(
        chain_of("case 2 (e)", &answer),
        format!(
            "cannot look at {candidate}, where the working directory \"app\" leads: more than \
             40 symbolic links on the path"
        ),
        "case 2 (e): the chain of the error"
    );
}

#[test]
fn case_03_a_link_in_a_circle_ends_at_the_bound_of_the_crate_in_every_question() {
    // (a) The space folder itself.
    let t = Folder::bare();
    let circle = t.at("loop");
    link(&circle, &circle);
    expect_sread(
        "case 3 (a), the scan of a link in a circle",
        &scan_space(&circle),
        &circle,
        &Cause::text(TOO_MANY),
    );

    // (b) The entry `pero` of the space folder.
    let t = Folder::bare();
    let pero = t.at("space/pero");
    link(&pero, &pero);
    expect_sread(
        "case 3 (b), the scan of a folder whose entry pero is a link in a circle",
        &scan_space(&t.at("space")),
        &pero,
        &Cause::text(TOO_MANY),
    );

    // (c) A source, the entry `pero` of a source, and a workflow file.
    let t = Folder::bare();
    let s = t.at("space");
    file(&t.at("space/ok/pero/a.yaml"), b"one");
    link(&t.at("space/b"), &t.at("space/b"));
    dir(&t.at("space/a"));
    link(&t.at("space/a/pero"), &t.at("space/a/pero"));
    link(&t.at("space/ok/pero/loop.yaml"), "loop.yaml");
    expect_scan(
        "case 3 (c), the scan of a folder with three links in a circle",
        &scan_space(&s),
        &Shape::of_sources(&s, &["ok"], &[("ok/pero/a.yaml", 3)]).with_faults(vec![
            (format!("{s}/a/pero"), Cause::text(TOO_MANY)),
            (format!("{s}/b"), Cause::text(TOO_MANY)),
            (format!("{s}/ok/pero/loop.yaml"), Cause::text(TOO_MANY)),
        ]),
    );

    // (d) The candidate of the first root, and not the folder of the second root.
    let t = Folder::bare();
    let candidate = t.at("own/loop");
    link(&candidate, &candidate);
    dir(&t.at("main/loop"));
    expect_wread(
        "case 3 (d), the lookup of a candidate that is a link in a circle",
        &look("loop", &[t.at("own"), t.at("main")]),
        "loop",
        &candidate,
        &Cause::text(TOO_MANY),
    );
}

/// How many workflow files case 9 has, each through 40 links.
const FILES: u32 = 250;

/// How many links lie on the way of each of them: the workflow file itself and 39 more.
const LINKS_OF_A_FILE: u32 = 40;

#[test]
fn case_09_an_attempt_reads_ten_thousand_links_and_refuses_one_more() {
    let c = Folder::in_c();
    dir(&c.at("space/app/pero"));
    // Each of 250 workflow files leads through 40 links, which are 10 000 links on the way of
    // the scan, and none of them lies on the way of another.
    for n in 0..FILES {
        file(&c.at(&format!("store/f{n:03}")), b"x");
        for number in 1..LINKS_OF_A_FILE - 1 {
            link(
                &c.at(&format!("store/l{n:03}-{number}")),
                &format!("l{n:03}-{}", number + 1),
            );
        }
        link(
            &c.at(&format!("store/l{n:03}-{}", LINKS_OF_A_FILE - 1)),
            &format!("f{n:03}"),
        );
        link(
            &c.at(&format!("space/app/pero/w{n:03}.yaml")),
            &format!("../../../store/l{n:03}-1"),
        );
    }
    let s = c.at("space");
    let names: Vec<String> = (0..FILES)
        .map(|n| format!("app/pero/w{n:03}.yaml"))
        .collect();
    let files: Vec<(&str, u64)> = names.iter().map(|name| (name.as_str(), 1)).collect();
    let all = Shape::of_sources(&s, &["app"], &files);

    // (1) Exactly 10 000 links are no error.
    expect_scan(
        "case 9 (1), the scan with exactly 10 000 links on its way",
        &scan_space(&s),
        &all,
    );

    // (2) One link more: no result with a part of the files, and no fault of an entry.
    let one_more = c.at("space/app/pero/z.yaml");
    link(&one_more, "../../../store/f000");
    let answer = scan_space(&s);
    expect_sread(
        "case 9 (2), the scan with 10 001 links on its way",
        &answer,
        &s,
        &Cause::text(TOO_MANY_KEPT),
    );
    assert_eq!(
        chain_of("case 9 (2)", &answer),
        format!("cannot read {s}: more than 10000 symbolic links were read"),
        "case 9 (2): the chain of the error"
    );

    // (3) Without it the scan is read again.
    remove_file(&one_more);
    expect_scan(
        "case 9 (3), the scan after the one link more was removed",
        &scan_space(&s),
        &all,
    );
}
