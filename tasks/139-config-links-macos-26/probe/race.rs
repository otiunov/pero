//! The probe of the design of 139-config-links-macos-26: what the system answers for a
//! symbolic link while another thread replaces it by a rename, question by question.
//!
//! One name, `cur`, is a link to the folder `r1` or `r2` in turn; one name, `p`, is a link to
//! the file `r1/f` or `r2/f` in turn. Swapper threads make a new link under a spare name and
//! rename it over the name, again and again. Reader threads ask, in a loop:
//!
//! 1. `read_link(cur)`: the text, or an error by its number;
//! 2. `symlink_metadata(cur)`: a link, another kind, or an error;
//! 3. `symlink_metadata(cur/f)`, where the system follows `cur`: the size, or an error;
//! 4. `read_link(p)` and `symlink_metadata(p)`, the same for a link at the last part.
//!
//! After every `read_link` that says "invalid argument" for a name that is a link at every
//! moment, the reader asks `symlink_metadata` for the same name at once and counts what it
//! says, and then asks `read_link` again and again, up to a bound, and counts how many
//! questions it took until a text came.
//!
//! Arguments: the work folder, the number of readers, the rounds of each reader, the number of
//! swappers. Nothing here sleeps; the swappers end when the readers have ended.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::os::unix::fs::{MetadataExt, symlink};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Instant;

const EINVAL: i32 = 22;
const AGAIN_BOUND: u32 = 100_000;

#[derive(Default)]
struct Counts {
    by_name: BTreeMap<String, u64>,
}

impl Counts {
    fn add(&mut self, name: String) {
        *self.by_name.entry(name).or_insert(0) += 1;
    }

    fn merge(&mut self, other: Counts) {
        for (name, count) in other.by_name {
            *self.by_name.entry(name).or_insert(0) += count;
        }
    }
}

fn error_name(error: &io::Error) -> String {
    match error.raw_os_error() {
        Some(number) => format!("errno {number} ({:?})", error.kind()),
        None => format!("no errno ({:?}: {error})", error.kind()),
    }
}

fn kind_name(about: &fs::Metadata) -> String {
    let kind = about.file_type();
    if kind.is_symlink() {
        "a link".to_owned()
    } else if kind.is_dir() {
        "a folder".to_owned()
    } else if kind.is_file() {
        format!("a file of the size {}", about.size())
    } else {
        format!("another kind, mode {:o}", about.mode())
    }
}

/// Asks for the text of a name that is a link at every moment, and counts the answer. After
/// "invalid argument" it asks what the name is, and then for the text again until it comes.
fn ask_link(what: &str, name: &str, texts: [&str; 2], counts: &mut Counts) {
    match fs::read_link(name) {
        Ok(text) => {
            let text = text.to_string_lossy().into_owned();
            if texts.contains(&text.as_str()) {
                counts.add(format!("{what}: read_link: one of the two texts"));
            } else {
                counts.add(format!("{what}: read_link: ANOTHER TEXT {text:?}"));
            }
        }
        Err(error) => {
            counts.add(format!("{what}: read_link: {}", error_name(&error)));
            if error.raw_os_error() == Some(EINVAL) {
                match fs::symlink_metadata(name) {
                    Ok(about) => counts.add(format!(
                        "{what}: after invalid argument, symlink_metadata: {}",
                        kind_name(&about)
                    )),
                    Err(error) => counts.add(format!(
                        "{what}: after invalid argument, symlink_metadata: {}",
                        error_name(&error)
                    )),
                }
                let mut asked = 0;
                let came = loop {
                    asked += 1;
                    match fs::read_link(name) {
                        Ok(_) => break true,
                        Err(_) if asked >= AGAIN_BOUND => break false,
                        Err(_) => {}
                    }
                };
                if came {
                    let bucket = match asked {
                        1 => "1".to_owned(),
                        2 => "2".to_owned(),
                        3..=4 => "3 to 4".to_owned(),
                        5..=8 => "5 to 8".to_owned(),
                        9..=16 => "9 to 16".to_owned(),
                        17..=64 => "17 to 64".to_owned(),
                        65..=1024 => "65 to 1024".to_owned(),
                        _ => "more than 1024".to_owned(),
                    };
                    counts.add(format!(
                        "{what}: after invalid argument, the text came at question {bucket}"
                    ));
                } else {
                    counts.add(format!(
                        "{what}: after invalid argument, NO TEXT in {AGAIN_BOUND} questions"
                    ));
                }
            }
        }
    }
    match fs::symlink_metadata(name) {
        Ok(about) => counts.add(format!("{what}: symlink_metadata: {}", kind_name(&about))),
        Err(error) => counts.add(format!("{what}: symlink_metadata: {}", error_name(&error))),
    }
}

fn reader(folder: &str, rounds: u64) -> Counts {
    let mut counts = Counts::default();
    let cur = format!("{folder}/cur");
    let through = format!("{folder}/cur/f");
    let p = format!("{folder}/p");
    for _ in 0..rounds {
        ask_link("cur", &cur, ["r1", "r2"], &mut counts);
        match fs::symlink_metadata(&through) {
            Ok(about) => counts.add(format!("cur/f, followed by the system: {}", kind_name(&about))),
            Err(error) => counts.add(format!(
                "cur/f, followed by the system: {}",
                error_name(&error)
            )),
        }
        ask_link("p", &p, ["r1/f", "r2/f"], &mut counts);
    }
    counts
}

fn swapper(folder: &str, number: usize, stop: &AtomicBool, moves: &AtomicU64) {
    let cur = format!("{folder}/cur");
    let p = format!("{folder}/p");
    let spare_cur = format!("{folder}/cur.next.{number}");
    let spare_p = format!("{folder}/p.next.{number}");
    loop {
        for (to_cur, to_p) in [("r2", "r2/f"), ("r1", "r1/f")] {
            if stop.load(Ordering::SeqCst) {
                return;
            }
            symlink(to_cur, &spare_cur).expect("the spare link of cur");
            fs::rename(&spare_cur, &cur).expect("the rename over cur");
            symlink(to_p, &spare_p).expect("the spare link of p");
            fs::rename(&spare_p, &p).expect("the rename over p");
            moves.fetch_add(2, Ordering::SeqCst);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 5 {
        eprintln!("usage: race <work folder> <readers> <rounds of each reader> <swappers>");
        std::process::exit(2);
    }
    let readers: usize = args[2].parse().expect("the number of readers");
    let rounds: u64 = args[3].parse().expect("the rounds of each reader");
    let swappers: usize = args[4].parse().expect("the number of swappers");
    let folder = format!("{}/race-{}", args[1], std::process::id());
    fs::create_dir_all(format!("{folder}/r1")).expect("r1");
    fs::create_dir_all(format!("{folder}/r2")).expect("r2");
    fs::write(format!("{folder}/r1/f"), b"1").expect("r1/f");
    fs::write(format!("{folder}/r2/f"), b"22").expect("r2/f");
    symlink("r1", format!("{folder}/cur")).expect("cur");
    symlink("r1/f", format!("{folder}/p")).expect("p");

    let stop = Arc::new(AtomicBool::new(false));
    let moves = Arc::new(AtomicU64::new(0));
    let started = Instant::now();
    let swapping: Vec<_> = (0..swappers)
        .map(|number| {
            let (folder, stop, moves) = (folder.clone(), Arc::clone(&stop), Arc::clone(&moves));
            std::thread::spawn(move || swapper(&folder, number, &stop, &moves))
        })
        .collect();
    let reading: Vec<_> = (0..readers)
        .map(|_| {
            let folder = folder.clone();
            std::thread::spawn(move || reader(&folder, rounds))
        })
        .collect();
    let mut counts = Counts::default();
    for thread in reading {
        counts.merge(thread.join().expect("a reader"));
    }
    stop.store(true, Ordering::SeqCst);
    for thread in swapping {
        thread.join().expect("a swapper");
    }
    let took = started.elapsed();

    println!(
        "race: {readers} readers of {rounds} rounds each, {swappers} swappers, {} moves, {:.1} s, {} processors",
        moves.load(Ordering::SeqCst),
        took.as_secs_f64(),
        std::thread::available_parallelism().map_or(0, |n| n.get())
    );
    for (name, count) in &counts.by_name {
        println!("{count:>12}  {name}");
    }
}
