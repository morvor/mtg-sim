//! The protocol target: a game played through [`Session`] with both seats external, whose
//! answers are the input's lines.
//!
//! Input: a header byte (the seed), each seat's deck ([`crate::decks::deck`]), then one
//! line per answer. A line starting with `{` (or an empty line) is sent as it is; a line
//! starting with byte 0 is sent as it is without that byte; any other line is shaped into
//! an answer for the request at hand ([`shaped`]), mostly well-formed JSON with near-miss
//! values. A line starting with byte 1 is first offered to the seat that isn't asked,
//! which must be refused. When the lines run out, every request is answered
//! `{"default": true}`.
//!
//! Checked (`docs/AGENT_PROTOCOL.md`): no panic; every request is well formed (it
//! serializes to one line of JSON and back, its options are numbered 0, 1, …; a priority
//! request offers pass first and conceding last); every answer the protocol must reject
//! (one that can't be parsed, has no answer field or several, the wrong `id`, an index out
//! of range for a `choose_one`) is answered with the same decision again, `error` set and
//! `attempt` increased, until the retries run out; a re-ask always carries an `error`;
//! the game ends without the engine failing ([`Session::failure`]), after which answers
//! are refused.

use crate::input::Input;
use mtg_api::agent::ProtocolOptions;
use mtg_api::request::{AnswerSpec, JsonAnswer, Request};
use mtg_api::session::{Seat, Session, SessionError};
use mtg_engine::{GameConfig, PlayerId};
use serde_json::{json, Value};

pub const MAX_TURNS: u32 = 6;
pub const MAX_ACTIONS: u64 = 400;
pub const MAX_RETRIES: u32 = 2;
/// Requests after which the harness gives up (the game must have ended long before).
const MAX_REQUESTS: usize = 20_000;

pub fn protocol(data: &[u8]) {
    let data = data.to_vec();
    crate::with_big_stack(move || {
        if let Err(e) = check(&data) {
            panic!("{e}");
        }
    })
}

/// Whether the protocol must reject `line` as an answer to `req`, and why.
pub fn must_reject(line: &str, req: &Request) -> Option<&'static str> {
    let Ok(a) = JsonAnswer::parse(line) else {
        return Some("it can't be parsed");
    };
    let fields = [
        a.index.is_some(),
        a.indices.is_some(),
        a.number.is_some(),
        a.numbers.is_some(),
        a.bool.is_some(),
        a.text.is_some(),
        a.split.is_some(),
        a.default == Some(true),
    ]
    .iter()
    .filter(|b| **b)
    .count();
    if fields != 1 {
        return Some("it doesn't have exactly one answer field");
    }
    if a.id.is_some_and(|id| id != req.id) {
        return Some("its id isn't the request's");
    }
    if matches!(req.answer, AnswerSpec::ChooseOne)
        && a.index.is_some_and(|i| i >= req.options.len())
    {
        return Some("its index is out of range");
    }
    None
}

/// Checks that `req` is well formed.
pub fn check_request(req: &Request) -> Result<(), String> {
    let line = serde_json::to_string(req).map_err(|e| format!("request doesn't serialize: {e}"))?;
    if line.contains('\n') {
        return Err("a request isn't one line".into());
    }
    let back: Request =
        serde_json::from_str(&line).map_err(|e| format!("request doesn't parse back: {e}"))?;
    if back.id != req.id || back.options.len() != req.options.len() || back.kind != req.kind {
        return Err("request changed through JSON".into());
    }
    for (i, o) in req.options.iter().enumerate() {
        if o.index != i {
            return Err(format!("option {i} has index {}", o.index));
        }
    }
    if req.kind == "priority" {
        let kind = |i: usize| {
            req.options
                .get(i)
                .and_then(|o| o.action.as_ref())
                .map(|a| a.kind.clone())
        };
        if kind(0).as_deref() != Some("pass") {
            return Err(format!("priority option 0 is {:?}, not pass", kind(0)));
        }
        // Conceding is offered for the seat's own decisions only (CR 724.6).
        let last = kind(req.options.len() - 1);
        if req.seat == req.player && last.as_deref() != Some("concede") {
            return Err(format!("the last priority option is {last:?}, not concede"));
        }
    }
    Ok(())
}

/// An answer to `req` shaped from `b` (the line's bytes): mostly well-formed JSON with
/// values near the options' range, sometimes not.
pub fn shaped(b: &[u8], req: &Request) -> String {
    let mut input = Input::new(b);
    let n = req.options.len();
    let mut small = || -> i64 {
        let x = input.u8();
        match x % 8 {
            6 => n as i64 + (x / 8) as i64,
            7 => -((x / 8) as i64),
            _ => (x / 8) as i64 % (n.max(1) as i64 + 1),
        }
    };
    let shape = b.first().copied().unwrap_or(0);
    let mut v: Value = match shape % 12 {
        0 => json!({ "index": small().max(0) }),
        1 => {
            let k = small().clamp(0, 12) as usize;
            json!({ "indices": (0..k).map(|_| small()).collect::<Vec<_>>() })
        }
        2 => json!({ "number": small() }),
        3 => {
            let k = n + (small().rem_euclid(3) as usize);
            json!({ "numbers": (0..k).map(|_| small()).collect::<Vec<_>>() })
        }
        4 => json!({ "bool": small() % 2 == 0 }),
        5 => {
            let t = ["Lightning Bolt", "", "grizzly bears", "Fire // Ice"];
            json!({ "text": t[small().rem_euclid(4) as usize] })
        }
        6 => {
            let (mut a, mut c) = (vec![], vec![]);
            for i in 0..n {
                if small() % 2 == 0 {
                    a.push(i as i64)
                } else {
                    c.push(i as i64)
                }
            }
            if small() % 4 == 0 {
                a.push(small());
            }
            json!({ "split": [a, c] })
        }
        7 => json!({ "default": small() % 4 != 0 }),
        8 => json!({ "index": small(), "bool": true }),
        9 => json!({}),
        10 => json!({ "index": small(), "extra": 1 }),
        _ => {
            let t = ["answer", "decision", ""];
            json!({ "index": small(), "type": t[small().rem_euclid(3) as usize] })
        }
    };
    // An id: none, the request's, or another.
    match shape / 12 % 4 {
        1 => v["id"] = json!(req.id),
        2 => v["id"] = json!(req.id + 1),
        3 => v["id"] = json!(-1),
        _ => {}
    }
    v.to_string()
}

/// Plays the game of `data` through a session.
pub fn check(data: &[u8]) -> Result<(), String> {
    let mut input = Input::new(data);
    let seed = input.u8() as u64;
    let decks = vec![
        crate::decks::deck(&mut input),
        crate::decks::deck(&mut input),
    ];
    let config = GameConfig {
        seed,
        max_turns: MAX_TURNS,
        max_actions: MAX_ACTIONS,
        ..Default::default()
    };
    let options = ProtocolOptions {
        max_retries: MAX_RETRIES,
        ..Default::default()
    };
    let mut s = Session::start(config, decks, vec![Seat::External, Seat::External], options)
        .map_err(|e| format!("the decks were refused: {e:?}"))?;
    // The previous request and its answer, if the protocol must reject it.
    let mut prev: Option<(Request, Option<&'static str>)> = None;
    let mut requests = 0;
    while let Some(req) = s.next() {
        requests += 1;
        if requests > MAX_REQUESTS {
            return Err(format!("still asking after {MAX_REQUESTS} requests"));
        }
        check_request(&req)?;
        if let Some((p, rejected)) = &prev {
            let again = p.seat == req.seat && p.id == req.id;
            if again && (req.attempt != p.attempt + 1 || req.error.is_none()) {
                return Err(format!(
                    "decision {} asked again with attempt {} after {} and error {:?}",
                    req.id, req.attempt, p.attempt, req.error
                ));
            }
            if !again && (req.attempt != 0 || req.error.is_some()) {
                return Err(format!(
                    "new decision {} has attempt {} and error {:?}",
                    req.id, req.attempt, req.error
                ));
            }
            if let Some(why) = rejected {
                if !again && p.attempt < MAX_RETRIES {
                    return Err(format!(
                        "an answer to decision {} ({}) was accepted though {why}",
                        p.id, p.kind
                    ));
                }
            }
        }
        let seat = PlayerId(req.seat);
        let line = input.line();
        let text = match line {
            None => r#"{"default": true}"#.to_string(),
            Some(l) if l.is_empty() || l[0] == b'{' => String::from_utf8_lossy(l).into_owned(),
            Some(l) if l[0] == 0 => String::from_utf8_lossy(&l[1..]).into_owned(),
            Some(l) => shaped(&l[1..], &req),
        };
        if line.is_some_and(|l| l.first() == Some(&1)) {
            let other = PlayerId(1 - req.seat.min(1));
            if s.answer_json(other, &text) != Err(SessionError::WrongSeat { pending: seat }) {
                return Err("an answer from the seat that wasn't asked was taken".into());
            }
        }
        let rejected = must_reject(&text, &req);
        s.answer_json(seat, &text)
            .map_err(|e| format!("the pending decision couldn't be answered: {e}"))?;
        prev = Some((req, rejected));
    }
    // The session catches a panic of its game thread and ends the game (under libFuzzer
    // its panic hook aborts the process first; replayed on stable, only this sees it).
    if let Some(f) = s.failure() {
        return Err(format!("the engine failed: {f}"));
    }
    if let Some((p, Some(why))) = &prev {
        if p.attempt < MAX_RETRIES {
            return Err(format!(
                "the game ended on an answer to decision {} that should have been rejected: {why}",
                p.id
            ));
        }
    }
    if s.answer_json(PlayerId(0), "{\"index\": 0}") != Err(SessionError::GameOver) {
        return Err("an answer after the game ended wasn't refused".into());
    }
    Ok(())
}
