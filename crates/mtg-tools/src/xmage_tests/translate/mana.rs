//! What a test says of the mana a player could have: how many options there are, and some of
//! them. What it says of one player's one after another is one check
//! ([`Check::ManaToHave`]): an option more is only noticed by who knows them all.

use super::{Interp, Value, Value as V, R};
use crate::scenario::{mana::said, Check, Op, Seat};

/// Of the options.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Part {
    All,
    Size,
    /// All of them as a text, "[{R}, {G}]".
    Text,
    /// An iterator over them, which only ever gives the first.
    Iterator,
    First,
    FirstText,
    /// Whether the text is this one.
    Is(String),
}

impl Interp<'_> {
    pub(super) fn mana_call(&mut self, v: &Value, n: &str, args: &[Value]) -> Option<R<Value>> {
        let (p, part) = match (v, n, args) {
            (V::Player(p), "getManaAvailable" | "getAvailableManaTest", [_]) => (*p, Part::All),
            (V::Mana(p, part), ..) => {
                let part = match (part, n, args) {
                    (Part::All, "size", []) => Part::Size,
                    (Part::All, "toString", []) => Part::Text,
                    (Part::All, "iterator", []) => Part::Iterator,
                    (Part::All, "getAtIndex", [V::Int(0)]) => Part::First,
                    (Part::Iterator, "next", []) => Part::First,
                    (Part::First, "toString", []) => Part::FirstText,
                    (Part::Text, "equals", [V::Str(x)]) => Part::Is(x.clone()),
                    _ => return Some(Err(format!("ManaOptions.{n}"))),
                };
                (*p, part)
            }
            _ => return None,
        };
        Some(Ok(V::Mana(p, part)))
    }

    pub(super) fn mana_assertion(&mut self, n: &str, args: &[Value]) -> Option<R<Value>> {
        if !args.iter().any(|a| matches!(a, V::Mana(..))) {
            return None;
        }
        Some(self.of_mana(n, args))
    }

    fn of_mana(&mut self, n: &str, args: &[Value]) -> R<Value> {
        let (p, options, size) = match (n, args) {
            ("assertManaOptions", [V::Str(x), V::Mana(p, Part::All)]) => {
                (*p, vec![x.clone()], None)
            }
            ("assertEquals", [.., V::Int(k), V::Mana(p, Part::Size)]) => {
                (*p, vec![], Some(*k as u32))
            }
            ("assertEquals", [.., V::Str(x), V::Mana(p, Part::FirstText)]) => {
                (*p, vec![x.clone()], None)
            }
            ("assertEquals", [.., V::Str(x), V::Mana(p, Part::Text)])
            | ("assertTrue", [.., V::Mana(p, Part::Is(x))]) => {
                let inner = x.strip_prefix('[').and_then(|x| x.strip_suffix(']'));
                let inner = inner.ok_or("a list of mana")?;
                let all: Vec<String> = inner
                    .split(", ")
                    .filter(|o| !o.is_empty())
                    .map(String::from)
                    .collect();
                let n = all.len() as u32;
                (*p, all, Some(n))
            }
            _ => return Err(format!("{n} of the mana a player could have")),
        };
        // (What only some things can be paid with is told in words of its own.)
        if options.iter().any(|o| said(o).is_none()) {
            return Err("mana of limited use among the mana a player could have".into());
        }
        let more = self.code.is_empty() && self.pure == 0;
        if let (true, Some((all, n))) = (more, self.said_of_mana(p)) {
            all.extend(options);
            *n = n.or(size);
            return Ok(V::Unit);
        }
        self.check(Check::ManaToHave {
            seat: p,
            options,
            size,
        })
    }

    /// What was just said of that player's mana, which more is added to.
    fn said_of_mana(&mut self, p: Seat) -> Option<(&mut Vec<String>, &mut Option<u32>)> {
        let checks = self.ops.iter_mut().rev();
        let mut since = checks.take_while(|o| matches!(o, Op::Check(_) | Op::Code(_)));
        since.find_map(|o| match o {
            Op::Check(Check::ManaToHave {
                seat,
                options,
                size,
            }) if *seat == p => Some((options, size)),
            _ => None,
        })
    }
}
