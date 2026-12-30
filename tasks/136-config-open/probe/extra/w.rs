// Scratch: does a writer that waits in the open of a named pipe come through on its own?
// w <folder> <what> : what = idle | lstat | readlink | stat | access
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let pipe = PathBuf::from(&args[1]).join(format!("w-{}-{}", std::process::id(), &args[2]));
    assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
    let through = Arc::new(AtomicBool::new(false));
    let t2 = Arc::clone(&through);
    let p2 = pipe.clone();
    let started = Instant::now();
    std::thread::spawn(move || {
        let r = std::fs::OpenOptions::new().write(true).open(&p2);
        t2.store(true, Ordering::SeqCst);
        eprintln!("writer: open returned {:?}", r.map(|_| "a handle"));
    });
    let mut calls = 0u64;
    while started.elapsed().as_secs() < 5 && !through.load(Ordering::SeqCst) {
        calls += 1;
        match args[2].as_str() {
            "idle" => std::hint::spin_loop(),
            "lstat" => { let _ = std::fs::symlink_metadata(&pipe); }
            "stat" => { let _ = std::fs::metadata(&pipe); }
            "readlink" => { let _ = std::fs::read_link(&pipe); }
            _ => panic!(),
        }
    }
    println!("{}: through={} after {} ms and {} calls", args[2], through.load(Ordering::SeqCst), started.elapsed().as_millis(), calls);
    if !through.load(Ordering::SeqCst) {
        // let the writer go, so that the process ends cleanly
        let _ = std::fs::OpenOptions::new().read(true).custom_flags_nonblock().open(&pipe);
    }
}
trait Nb { fn custom_flags_nonblock(&mut self) -> &mut Self; }
impl Nb for std::fs::OpenOptions {
    fn custom_flags_nonblock(&mut self) -> &mut Self {
        use std::os::unix::fs::OpenOptionsExt;
        // O_NONBLOCK: 0x4 on macOS, 0o4000 on Linux
        self.custom_flags(if cfg!(target_os = "macos") { 0x4 } else { 0o4000 })
    }
}
