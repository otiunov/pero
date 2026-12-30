// Scratch: a named pipe that is some seconds old; does a writer that waits in its open come
// through on its own? w2 <folder> <settle seconds> <rounds>
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use std::os::unix::fs::OpenOptionsExt;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let settle: u64 = args[2].parse().unwrap();
    let rounds: u32 = args[3].parse().unwrap();
    let pipe = PathBuf::from(&args[1]).join(format!("w2-{}", std::process::id()));
    assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
    let made = Instant::now();
    while made.elapsed().as_secs() < settle { std::hint::spin_loop(); }
    for round in 0..rounds {
        let through = Arc::new(AtomicBool::new(false));
        let t2 = Arc::clone(&through);
        let p2 = pipe.clone();
        let started = Instant::now();
        let writer = std::thread::spawn(move || {
            let r = std::fs::OpenOptions::new().write(true).open(&p2);
            t2.store(true, Ordering::SeqCst);
            assert!(r.is_ok());
        });
        while started.elapsed().as_secs() < 4 && !through.load(Ordering::SeqCst) { std::hint::spin_loop(); }
        let alone = through.load(Ordering::SeqCst);
        println!("round {round}: pipe {} s old; the writer came through on its own: {} ({} ms)", made.elapsed().as_secs(), alone, started.elapsed().as_millis());
        if !alone {
            let flags = if cfg!(target_os = "macos") { 0x4 } else { 0o4000 };
            while !through.load(Ordering::SeqCst) {
                let _ = std::fs::OpenOptions::new().read(true).custom_flags(flags).open(&pipe);
                std::thread::yield_now();
            }
        }
        writer.join().unwrap();
    }
}
