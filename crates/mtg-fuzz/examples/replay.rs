//! Replays fuzz inputs on stable: `cargo run --release -p mtg-fuzz --example replay --
//! <target> <file or directory>...`, printing each input's time (a crash panics with
//! its message).

use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let mut args = std::env::args().skip(1);
    let target = args
        .next()
        .expect("usage: replay <target> <file or dir>...");
    let mut files: Vec<PathBuf> = Vec::new();
    for a in args {
        let p = PathBuf::from(a);
        if p.is_dir() {
            let mut v: Vec<PathBuf> = std::fs::read_dir(&p)
                .unwrap()
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.is_file())
                .collect();
            v.sort();
            files.extend(v);
        } else {
            files.push(p);
        }
    }
    let all = Instant::now();
    for f in &files {
        let data = std::fs::read(f).unwrap();
        let t = Instant::now();
        mtg_fuzz::run(&target, &data);
        println!("{} {} bytes {:?}", f.display(), data.len(), t.elapsed());
    }
    println!("{} inputs in {:?}", files.len(), all.elapsed());
}
