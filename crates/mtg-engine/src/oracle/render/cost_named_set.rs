//! "Exile ~ and artifacts you control named Eye of Vecna and Hand of Vecna" (The Book of
//! Vile Darkness; `patterns/cost_parts.rs`, `self_and_one_of_each_name`): the source and
//! one object with each name, as one instruction.

use super::*;

impl Renderer<'_> {
    /// The non-symbol parts of `c` as that instruction, if they're that shape.
    pub(crate) fn self_and_named(&mut self, c: &Cost) -> Option<String> {
        let rest: Vec<&CostPart> = c
            .parts
            .iter()
            .filter(|p| {
                !matches!(
                    p,
                    CostPart::Tap | CostPart::Untap | CostPart::Loyalty(_) | CostPart::And
                )
            })
            .collect();
        let (verb, items) = match rest.split_first()? {
            (CostPart::ExileSelf, items) => ("Exile", items),
            (CostPart::SacrificeSelf, items) => ("Sacrifice", items),
            _ => return None,
        };
        if items.len() < 2 {
            return None;
        }
        let mut names = Vec::new();
        let mut base: Option<Vec<Filter>> = None;
        for p in items {
            let filter = match (verb, p) {
                (
                    "Exile",
                    CostPart::Exile {
                        filter,
                        zone: ZoneKind::Battlefield,
                        count: Value::Const(1),
                    },
                ) => filter,
                (
                    "Sacrifice",
                    CostPart::Sacrifice {
                        filter,
                        count: Value::Const(1),
                    },
                ) => filter,
                _ => return None,
            };
            let Filter::And(v) = filter else {
                return None;
            };
            let (Some(Filter::Named(n)), others) = v.split_last().map(|(l, o)| (Some(l), o))?
            else {
                return None;
            };
            names.push(n.to_string());
            match &base {
                Some(b) if format!("{b:?}") != format!("{others:?}") => return None,
                Some(_) => {}
                None => base = Some(others.to_vec()),
            }
        }
        let noun = self.noun(&Filter::and(base?), Num::Many);
        Some(format!("{verb} ~ and {noun} named {}", names.join(" and ")))
    }
}
