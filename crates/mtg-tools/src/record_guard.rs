//! A panic while comparing one record of the `--snapshots` comparisons (`settle-diff`,
//! `layers-diff`, `combat-diff`, `costs-diff`, `stack-diff`) is caught and counted as an error of the run
//! (which then exits 1), so one bad record doesn't hide the summary of every other one (work
//! item harness-robustness-1).

use std::any::Any;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// The message of a panic's payload.
pub fn panic_message(p: &(dyn Any + Send)) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        s.to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "panic".into()
    }
}

/// Runs `f` (the comparison of one record), catching a panic: its message. (The panic hook
/// still prints the panic, with its location, as it happens.)
pub fn catch<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    catch_unwind(AssertUnwindSafe(f)).map_err(|p| {
        let m = panic_message(&*p);
        m.chars().take(60).collect()
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value as J};

    /// A snapshot directory of its own with these lines in one file.
    fn dir_with(name: &str, lines: &[J]) -> String {
        let dir = std::env::temp_dir().join(format!(
            "mtg-tools-record-guard-{}-{name}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
        std::fs::write(dir.join("x-1.jsonl"), text).unwrap();
        dir.to_string_lossy().into_owned()
    }

    fn doctored(test: &str, n: u64) -> J {
        json!({"test": test, "index": n, "state": {}, "observed": {}, "doctored": n == 1})
    }

    /// Each harness's `--snapshots`: a record whose comparison panics (a panicking stub on
    /// a doctored record) is an error of the run, dumped, and the records after it are
    /// still compared.
    #[test]
    fn a_panicking_record_is_counted_and_the_other_records_are_compared() {
        let lines: Vec<J> = (0..3).map(|n| doctored("a::test", n)).collect();
        let panics_on_the_doctored = |v: &J| {
            if v["doctored"] == true {
                panic!("a comparison panicked on a doctored record");
            }
        };
        // settle-diff
        {
            use crate::settle_diff::*;
            let dir = dir_with("settle", &lines);
            let dump = format!("{dir}/dump");
            let opts = Opts {
                show: 20,
                dump: Some(dump.clone()),
                quiet: true,
                show_known: false,
            };
            let t = snapshots_with(&dir, &opts, &|t, _, v, _| {
                panics_on_the_doctored(v);
                t.agreed += 1;
            });
            assert_eq!(t.agreed, 2);
            assert_eq!(t.errors.len(), 1, "{:?}", t.errors);
            let (k, n) = t.errors.iter().next().unwrap();
            assert!(k.starts_with("comparison panicked (a::test #2)"), "{k}");
            assert_eq!(*n, 1);
            assert!(std::path::Path::new(&format!("{dump}/panic_a__test__2.json")).exists());
            let _ = std::fs::remove_dir_all(&dir);
        }
        // combat-diff
        {
            use crate::combat_diff::*;
            let dir = dir_with("combat", &lines);
            let dump = format!("{dir}/dump");
            let opts = Opts {
                show: 20,
                dump: Some(dump.clone()),
                quiet: true,
                show_known: false,
                skip_cards: false,
            };
            let t = snapshots_with(&dir, &opts, &|t, _, v, _| {
                panics_on_the_doctored(v);
                t.agreed += 1;
            });
            assert_eq!(t.agreed, 2);
            assert_eq!(t.errors.len(), 1, "{:?}", t.errors);
            let k = t.errors.keys().next().unwrap();
            assert!(k.starts_with("comparison panicked (a::test #1)"), "{k}");
            assert!(std::path::Path::new(&format!("{dump}/panic_a__test__1.json")).exists());
            let _ = std::fs::remove_dir_all(&dir);
        }
        // layers-diff
        {
            use crate::layers_diff::*;
            let dir = dir_with("layers", &lines);
            let dump = format!("{dir}/dump");
            let opts = Opts {
                dump_all: false,
                show: 20,
                dump: Some(dump.clone()),
                quiet: true,
                show_known: false,
            };
            let t = snapshots_with(&dir, &opts, &|t, _, v, _| {
                panics_on_the_doctored(v);
                t.agreed += 1;
            });
            assert_eq!(t.agreed, 2);
            assert_eq!(t.errors.len(), 1, "{:?}", t.errors);
            let k = t.errors.keys().next().unwrap();
            assert!(k.starts_with("comparison panicked (a::test #2)"), "{k}");
            assert!(std::path::Path::new(&format!("{dump}/panic_a__test__2.json")).exists());
            let _ = std::fs::remove_dir_all(&dir);
        }
        // costs-diff (added by the review of nversion-costs-2)
        {
            use crate::costs_diff::*;
            let dir = dir_with("costs", &lines);
            let dump = format!("{dir}/dump");
            let opts = Opts {
                show: 20,
                dump: Some(dump.clone()),
                quiet: true,
                show_known: false,
            };
            let t = snapshots_with(&dir, &opts, &|t, _, v, _| {
                panics_on_the_doctored(v);
                t.agreed += 1;
            });
            assert_eq!(t.agreed, 2);
            assert_eq!(t.errors.len(), 1, "{:?}", t.errors);
            let k = t.errors.keys().next().unwrap();
            assert!(k.starts_with("comparison panicked (a::test #1)"), "{k}");
            assert!(std::path::Path::new(&format!("{dump}/panic_a__test__1.json")).exists());
            let _ = std::fs::remove_dir_all(&dir);
        }
        // stack-diff (nversion-stack-2)
        {
            use crate::stack_diff::*;
            let dir = dir_with("stack", &lines);
            let dump = format!("{dir}/dump");
            let opts = Opts {
                show: 20,
                dump: Some(dump.clone()),
                quiet: true,
                show_known: false,
            };
            let t = snapshots_with(&dir, &opts, &|t, _, v, _| {
                panics_on_the_doctored(v);
                t.agreed += 1;
            });
            assert_eq!(t.agreed, 2);
            assert_eq!(t.errors.len(), 1, "{:?}", t.errors);
            let k = t.errors.keys().next().unwrap();
            assert!(k.starts_with("comparison panicked (a::test #2)"), "{k}");
            assert!(std::path::Path::new(&format!("{dump}/panic_a__test__2.json")).exists());
            let _ = std::fs::remove_dir_all(&dir);
        }
    }

    /// layers-diff `--snapshots`: several boards of one test get labels (and dump files) of
    /// their own; the first keeps the test's name.
    #[test]
    fn several_boards_of_one_test_have_labels_of_their_own() {
        use crate::layers_diff::*;
        let lines: Vec<J> = (0..3)
            .map(|n| json!({"test": "one::test", "state": {"n": n}, "observed": {}}))
            .chain([json!({"test": "other::test", "state": {}, "observed": {}})])
            .collect();
        let dir = dir_with("labels", &lines);
        let opts = Opts {
            dump_all: false,
            show: 20,
            dump: None,
            quiet: true,
            show_known: false,
        };
        let labels = std::sync::Mutex::new(Vec::new());
        let _ = snapshots_with(&dir, &opts, &|_, label, _, _| {
            labels.lock().unwrap().push(label.to_string())
        });
        assert_eq!(
            labels.into_inner().unwrap(),
            vec!["one::test", "one::test #2", "one::test #3", "other::test"]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
