//! Reads an `Input` as JSON on stdin and writes the `Outcome` as JSON on stdout.
use std::io::Read;

fn main() {
    let mut s = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut s) {
        eprintln!("mtg-replace-ref: reading stdin: {e}");
        std::process::exit(2);
    }
    match mtg_replace_ref::run_json(&s) {
        Ok(out) => println!("{out}"),
        Err(e) => {
            eprintln!("mtg-replace-ref: bad input: {e}");
            std::process::exit(1);
        }
    }
}
