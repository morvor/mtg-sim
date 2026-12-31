//! Temporary probe (not to be committed).
use mtg_engine::*;
use serde_json::Value;

fn walk(v: &Value, path: &mut Vec<String>, out: &mut Vec<(String, Value)>, key: &str) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                if k == key {
                    out.push((path.join("/"), x.clone()));
                }
                path.push(k.clone());
                walk(x, path, out, key);
                path.pop();
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                path.push(i.to_string());
                walk(x, path, out, key);
                path.pop();
            }
        }
        _ => {}
    }
}

fn dump(names: &[String]) {
    for n in names {
        let def = card(n);
        for f in &def.faces {
            for a in &f.chars.abilities {
                println!("{}: {}", f.chars.name, serde_json::to_string(&**a).unwrap());
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--ast") {
        dump(&args[1..]);
        return;
    }
    let key = std::env::args().nth(1).unwrap_or("May".into());
    let mut n = 0;
    for sc in mtg_data::cards().iter() {
        let Some(def) = CardDb::global().get(&sc.name) else {
            continue;
        };
        for (i, f) in def.faces.iter().enumerate() {
            for a in &f.chars.abilities {
                let Ok(j) = serde_json::to_value(&**a) else {
                    continue;
                };
                let mut out = vec![];
                walk(&j, &mut vec![], &mut out, &key);
                for (p, m) in out {
                    n += 1;
                    println!("{}\t{}\t{}\t{}", def.name, i, p, m);
                }
            }
        }
    }
    eprintln!("{n}");
}
