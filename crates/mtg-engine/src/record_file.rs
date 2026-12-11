//! Writing the differential harnesses' records (`settle_export`, `layers_export`,
//! `combat_export`): one JSON line per record, serialized whole first and written with a
//! single call, so a test binary that crashes (an abort, a stack overflow, a killed
//! process) mid-record leaves no truncated line behind. (`write!` of a `serde_json::Value`
//! writes it token by token, many calls on an unbuffered file.)

use serde_json::Value as J;
use std::io::Write;

/// Writes `record` and a newline to `w` in one `write_all`.
pub fn write_record(w: &mut impl Write, record: &J) -> std::io::Result<()> {
    let mut line = serde_json::to_string(record)?;
    line.push('\n');
    w.write_all(line.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A writer that keeps what its first `write` call gets and then "crashes": a record
    /// written in pieces is left truncated.
    struct CrashAfterOneWrite(Vec<u8>, usize);

    impl Write for CrashAfterOneWrite {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.1 += 1;
            if self.1 > 1 {
                panic!("the test binary crashed mid-record");
            }
            self.0.extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn a_crash_while_writing_leaves_no_truncated_record() {
        let record = json!({
            "test": "some::test",
            "steps": [{"at": "top", "state": {"objects": [1, 2, 3]}}, {"at": "check"}],
            "did": true,
        });
        let mut w = CrashAfterOneWrite(Vec::new(), 0);
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            write_record(&mut w, &record).unwrap();
            // A second record after the crash point: never started, nothing half-written.
            write_record(&mut w, &record).unwrap();
        }));
        assert!(r.is_err());
        let text = String::from_utf8(w.0).unwrap();
        assert_eq!(text, format!("{record}\n"));
        for line in text.lines() {
            assert_eq!(serde_json::from_str::<J>(line).unwrap(), record);
        }
    }
}
