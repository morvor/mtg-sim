//! Aligning a rendering with the Oracle text it came from.
//!
//! The round trip only says whether the two match. The probe needs to know *what* differs,
//! so this finds, over every way of reading the rendering's `{opt:...}` and `{alt:...|...}`
//! tokens, the one closest to the Oracle text (fewest words left out or added), and what
//! that one leaves out and adds.

use mtg_engine::oracle::render::compare::{normalize_unit, token_eq};

/// One step of an alignment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Op {
    /// In both, as the Oracle text has it and as the rendering does ("it" may be "~it", the
    /// object itself, or `thatit`, another one).
    Same(String, String),
    /// Only in the Oracle text: the rendering leaves it out.
    Oracle(String),
    /// Only in the rendering.
    Rendered(String),
}

/// The rendering as a lattice: every path from node 0 to the last node is one reading of
/// it. Edges go from lower to higher nodes; an edge without a token is an empty step.
struct Lattice {
    /// Per node, the edges into it: (from, token).
    into: Vec<Vec<(usize, Option<String>)>>,
}

impl Lattice {
    fn node(&mut self) -> usize {
        self.into.push(Vec::new());
        self.into.len() - 1
    }

    fn of(tokens: &[String]) -> Lattice {
        let mut l = Lattice {
            into: vec![Vec::new()],
        };
        l.extend(0, tokens);
        l
    }

    /// Adds `tokens` after node `at`; returns the node they end at.
    fn extend(&mut self, mut at: usize, tokens: &[String]) -> usize {
        for t in tokens {
            let ends: Vec<usize> = match alternatives(t) {
                Some(alts) => alts.iter().map(|a| self.extend(at, a)).collect(),
                None => {
                    let n = self.node();
                    self.into[n].push((at, Some(t.clone())));
                    at = n;
                    continue;
                }
            };
            let n = self.node();
            for e in ends {
                self.into[n].push((e, None));
            }
            at = n;
        }
        at
    }
}

/// The readings of a special token, each normalized: `{opt:it}` is nothing or "it".
fn alternatives(t: &str) -> Option<Vec<Vec<String>>> {
    if let Some(i) = t.strip_prefix("{opt:").and_then(|x| x.strip_suffix('}')) {
        return Some(vec![Vec::new(), normalize_unit(i)]);
    }
    let i = t.strip_prefix("{alt:").and_then(|x| x.strip_suffix('}'))?;
    let (mut depth, mut start, mut out) = (0usize, 0, Vec::new());
    for (k, ch) in i.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            '|' if depth == 0 => {
                out.push(normalize_unit(&i[start..k]));
                start = k + 1;
            }
            _ => {}
        }
    }
    out.push(normalize_unit(&i[start..]));
    Some(out)
}

/// What leaving a token out costs: a quantifier may be left out ("each", "a").
fn weight(t: &str) -> u32 {
    if matches!(t, "a" | "each") {
        1
    } else {
        10
    }
}

/// The closest alignment of the normalized tokens of the Oracle text and of the rendering.
pub fn align(oracle: &[String], rendered: &[String]) -> Vec<Op> {
    let l = Lattice::of(rendered);
    let (n, m) = (l.into.len(), oracle.len() + 1);
    const INF: u32 = u32::MAX;
    // (cost, the step taken: the edge used, if any, and whether an Oracle token was)
    let mut best = vec![(INF, None::<usize>, false); n * m];
    best[0] = (0, None, false);
    for v in 0..n {
        for j in 0..m {
            let mut b = best[v * m + j];
            for (e, (from, t)) in l.into[v].iter().enumerate() {
                let skip = best[from * m + j].0;
                if skip < INF {
                    let c = skip + t.as_deref().map_or(0, weight);
                    if c < b.0 {
                        b = (c, Some(e), false);
                    }
                }
                if let (Some(t), true) = (t, j > 0) {
                    let c = best[from * m + j - 1].0;
                    if c < b.0 && token_eq(&oracle[j - 1], t) {
                        b = (c, Some(e), true);
                    }
                }
            }
            if j > 0 {
                let c = best[v * m + j - 1].0;
                if c < INF && c + weight(&oracle[j - 1]) < b.0 {
                    b = (c + weight(&oracle[j - 1]), None, true);
                }
            }
            best[v * m + j] = b;
        }
    }
    let mut ops = Vec::new();
    let (mut v, mut j) = (n - 1, m - 1);
    while v > 0 || j > 0 {
        match best[v * m + j] {
            (_, Some(e), both) => {
                let (from, t) = &l.into[v][e];
                match t {
                    Some(t) if both => {
                        j -= 1;
                        ops.push(Op::Same(oracle[j].clone(), t.clone()));
                    }
                    Some(t) => ops.push(Op::Rendered(t.clone())),
                    None => {}
                }
                v = *from;
            }
            (_, None, _) => {
                j -= 1;
                ops.push(Op::Oracle(oracle[j].clone()));
            }
        }
    }
    ops.reverse();
    ops
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(oracle: &str, rendered: &str) -> String {
        align(&normalize_unit(oracle), &normalize_unit(rendered))
            .iter()
            .map(|o| match o {
                Op::Same(t, _) => t.clone(),
                Op::Oracle(t) => format!("-{t}"),
                Op::Rendered(t) => format!("+{t}"),
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    #[test]
    fn the_closest_reading_of_the_rendering_is_used() {
        assert_eq!(
            show(
                "Destroy another creature.",
                "Destroy {alt:target creature|a creature {opt:you control}}."
            ),
            "destroy -other +a creature"
        );
        assert_eq!(
            show(
                "Scry 2.",
                "{opt:You may} {alt:scry 1|{alt:surveil 2|scry 2}}."
            ),
            "scry 2"
        );
    }

    #[test]
    fn everything_is_left_out_of_an_empty_rendering() {
        assert_eq!(show("Draw a card.", ""), "-draw -a -card");
        assert_eq!(show("", "Draw a card."), "+draw +a +card");
    }
}
