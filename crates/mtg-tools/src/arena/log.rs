//! Reading MTG Arena game records: the client log (`Player.log`, detailed logging on) and
//! 17lands-style replay exports (one JSON file per game).
//!
//! A client log interleaves the game rules engine's (GRE) messages with everything else
//! the client logs. A message is a header line (`... Match to <id>: GreToClientEvent`,
//! `<id> to Match: ClientToGremessage`, or older and fixture formats) followed by a JSON
//! value, on the same line or the next ones (sometimes pretty-printed over many lines). The
//! reader doesn't depend on the exact header: it tries every line that starts a JSON
//! object (or a header line naming a GRE message), reads one balanced JSON value from
//! there, and keeps it if it is a GRE event or a client-to-GRE message.

use serde_json::Value;

/// One message of a game record.
#[derive(Clone, Debug)]
pub enum Item {
    /// A GRE-to-client message (`greToClientMessages[i]`: `type`, `gameStateMessage`, ...).
    Gre(Value),
    /// A client-to-GRE message's payload (`type: ClientMessageType_*`).
    Client(Value),
}

/// A parsed record.
#[derive(Clone, Debug, Default)]
pub struct Record {
    pub items: Vec<Item>,
    /// The JSON values read that weren't GRE or client-to-GRE messages.
    pub other_json: usize,
    /// Lines that looked like a message start but didn't hold valid JSON.
    pub bad_json: usize,
    /// The seat of the player whose view this is, when the record says so (17lands
    /// exports' `seat_id`; in a log, the seats GRE messages are addressed to).
    pub seat: Option<u32>,
    /// The record marks itself as synthetic test data (`"_synthetic": true`).
    pub synthetic: bool,
}

/// Reads a file: a 17lands replay export (a JSON object with `events`) or a client log.
pub fn read(path: &std::path::Path) -> std::io::Result<Record> {
    let bytes = std::fs::read(path)?;
    let text = String::from_utf8_lossy(&bytes);
    Ok(parse(&text))
}

/// Parses a record's text (see [`read`]).
pub fn parse(text: &str) -> Record {
    let trimmed = text.trim_start();
    if trimmed.starts_with('{') {
        if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
            if v.get("events").is_some_and(Value::is_array) {
                return parse_replay(&v);
            }
        }
    }
    parse_log(text)
}

/// A 17lands replay export: `{"seat_id", "opponent_seat_id", "events": [...]}` whose
/// events are GRE messages (`type: GREMessageType_*`) and client messages
/// (`type: ClientMessageType_*`).
pub fn parse_replay(v: &Value) -> Record {
    let mut r = Record {
        seat: v.get("seat_id").and_then(Value::as_u64).map(|s| s as u32),
        synthetic: v.get("_synthetic").and_then(Value::as_bool) == Some(true),
        ..Default::default()
    };
    for e in v["events"].as_array().into_iter().flatten() {
        let ty = e.get("type").and_then(Value::as_str).unwrap_or("");
        if ty.starts_with("GREMessageType_") {
            r.items.push(Item::Gre(e.clone()));
        } else if ty.starts_with("ClientMessageType_") {
            r.items.push(Item::Client(e.clone()));
        } else if let Some(p) = e.get("payload").filter(|p| p.is_object()) {
            r.items.push(Item::Client(p.clone()));
        } else {
            r.other_json += 1;
        }
    }
    r
}

/// Whether a line can start a message's JSON: it starts with `{`, or it is a header line
/// naming a GRE message with the JSON on the same line.
fn json_start(line: &str) -> Option<usize> {
    let t = line.trim_start();
    if t.starts_with('{') {
        return Some(line.len() - t.len());
    }
    let lower_hit = line.contains("GreToClientEvent")
        || line.contains("greToClientEvent")
        || line.contains("ClientToGremessage")
        || line.contains("ClientToGREMessage");
    if lower_hit {
        return line.find('{');
    }
    None
}

/// The deepest nesting a JSON value read from a record may have: serde_json's own limit,
/// so a deeper value couldn't be parsed anyway.
const MAX_DEPTH: usize = 128;

/// The end (exclusive byte offset) of the balanced JSON object or array starting at
/// `start` in `s`, minding strings and escapes. `None` when there is none, or when what
/// follows can't be a JSON value: nested deeper than [`MAX_DEPTH`], or a string running
/// over a line break (JSON strings can't hold one). Those two limits keep reading a
/// malformed record (a line of `{` after another) from scanning the rest of the file
/// from every line.
pub fn balanced_end(s: &str, start: usize) -> Option<usize> {
    let b = s.as_bytes();
    let mut depth = 0usize;
    let mut in_str = false;
    let mut esc = false;
    let mut i = start;
    while i < b.len() {
        let c = b[i];
        if in_str {
            if c == b'\n' || c == b'\r' {
                return None;
            }
            if esc {
                esc = false;
            } else if c == b'\\' {
                esc = true;
            } else if c == b'"' {
                in_str = false;
            }
        } else {
            match c {
                b'"' => in_str = true,
                b'{' | b'[' => {
                    depth += 1;
                    if depth > MAX_DEPTH {
                        return None;
                    }
                }
                b'}' | b']' => {
                    depth = depth.checked_sub(1)?;
                    if depth == 0 {
                        return Some(i + 1);
                    }
                }
                _ => {}
            }
        }
        i += 1;
    }
    None
}

/// A client log.
pub fn parse_log(text: &str) -> Record {
    let mut r = Record {
        // A fixture saying it is synthetic in its first lines (a comment, or the engine
        // version line of a made-up log).
        synthetic: text
            .lines()
            .take(5)
            .any(|l| l.to_lowercase().contains("synthetic")),
        ..Default::default()
    };
    let mut seats: std::collections::BTreeSet<u32> = Default::default();
    // Byte offsets of line starts.
    let mut pos = 0usize;
    while pos < text.len() {
        let line_end = text[pos..].find('\n').map_or(text.len(), |i| pos + i);
        let line = &text[pos..line_end];
        let Some(off) = json_start(line) else {
            pos = line_end + 1;
            continue;
        };
        let start = pos + off;
        let Some(end) = balanced_end(text, start) else {
            r.bad_json += 1;
            pos = line_end + 1;
            continue;
        };
        match serde_json::from_str::<Value>(&text[start..end]) {
            Ok(v) => {
                let before = r.items.len();
                push_value(&mut r, &v, &mut seats);
                if r.items.len() == before {
                    r.other_json += 1;
                }
                // Continue after the value (at the next line start).
                pos = text[end..].find('\n').map_or(text.len(), |i| end + i + 1);
            }
            Err(_) => {
                r.bad_json += 1;
                pos = line_end + 1;
            }
        }
    }
    if seats.len() == 1 {
        r.seat = seats.into_iter().next();
    }
    r
}

fn push_value(r: &mut Record, v: &Value, seats: &mut std::collections::BTreeSet<u32>) {
    if let Some(ev) = v.get("greToClientEvent") {
        for m in ev
            .get("greToClientMessages")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            if m.get("gameStateMessage").is_some() {
                if let Some(ids) = m.get("systemSeatIds").and_then(Value::as_array) {
                    if ids.len() == 1 {
                        if let Some(s) = ids[0].as_u64() {
                            seats.insert(s as u32);
                        }
                    }
                }
            }
            r.items.push(Item::Gre(m.clone()));
        }
        return;
    }
    if let Some(p) = v.get("payload").filter(|p| p.is_object()) {
        if p.get("type")
            .and_then(Value::as_str)
            .is_some_and(|t| t.starts_with("ClientMessageType_"))
        {
            r.items.push(Item::Client(p.clone()));
        }
    }
}
