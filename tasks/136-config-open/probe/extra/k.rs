fn main() {
    let s = std::fs::metadata("/nonexistent-136/x").unwrap_err();
    println!("{:?}", s.kind());
    let l = std::fs::read_link("/").unwrap_err();
    println!("readlink of a folder: {:?} {:?}", l.kind(), l.raw_os_error());
    let l = std::fs::read_link("/etc/hosts").unwrap_err();
    println!("readlink of a file: {:?} {:?}", l.kind(), l.raw_os_error());
    let l = std::fs::read_link("/etc/hosts/x").unwrap_err();
    println!("readlink through a file: {:?} {:?}", l.kind(), l.raw_os_error());
    let l = std::fs::read_link("/etc/hosts/").unwrap_err();
    println!("readlink of a file with a slash: {:?} {:?}", l.kind(), l.raw_os_error());
    let l = std::fs::read_link("/a\0b").unwrap_err();
    println!("readlink with NUL: {:?} {:?}", l.kind(), l.raw_os_error());
    println!("readlink /tmp: {:?}", std::fs::read_link("/tmp"));
    println!("readlink /tmp/: {:?}", std::fs::read_link("/tmp/").map_err(|e| (e.kind(), e.raw_os_error())));
    let long = format!("/{}", "a".repeat(300));
    let l = std::fs::read_link(&long).unwrap_err();
    println!("readlink of a long name: {:?} {:?}", l.kind(), l.raw_os_error());
}
