//! `settle-ref < input.json > output.json`: run the reference on a JSON [`mtg_settle_ref::Input`].

use std::io::Read;

fn main() {
    let mut s = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut s) {
        eprintln!("settle-ref: reading stdin: {e}");
        std::process::exit(2);
    }
    match mtg_settle_ref::settle_json(&s) {
        Ok(out) => println!("{out}"),
        Err(e) => {
            eprintln!("settle-ref: {e}");
            std::process::exit(1);
        }
    }
}
