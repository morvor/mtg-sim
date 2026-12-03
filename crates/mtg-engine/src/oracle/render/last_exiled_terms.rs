//! "As long as a card exiled with ~ is a creature card, ~ has the power, toughness, and
//! creature types of the last creature card exiled with it. It's still a Shapeshifter."
//! (`patterns/last_exiled_characteristics.rs`).

use super::*;

impl Renderer<'_> {
    /// The static ability, if it's that shape.
    pub(crate) fn last_exiled_static(&mut self, s: &StaticAbility) -> Option<String> {
        let StaticEffect::Continuous {
            affected: Filter::Source,
            mods,
        } = &s.effect
        else {
            return None;
        };
        let mut items = Vec::new();
        let mut sels: Vec<&Sel> = Vec::new();
        let mut still = None;
        for m in mods {
            match m {
                Modification::SetPT(p, t) => {
                    if let Some(p) = p {
                        let Value::PowerOf(x) = p else {
                            return None;
                        };
                        sels.push(x);
                        items.push("power");
                    }
                    if let Some(t) = t {
                        let Value::ToughnessOf(x) = t else {
                            return None;
                        };
                        sels.push(x);
                        items.push("toughness");
                    }
                }
                Modification::CreatureTypesOf(x) => {
                    sels.push(x);
                    items.push("creature types");
                }
                Modification::AddSubtypes(v) if still.is_none() && v.len() == 1 => {
                    still = Some(v[0].to_string())
                }
                _ => return None,
            }
        }
        let of = sels.first().copied();
        if sels
            .iter()
            .any(|x| format!("{x:?}") != format!("{:?}", sels[0]))
        {
            return None;
        }
        let Some(Sel::Last(inner)) = of else {
            return None;
        };
        let Sel::Matching(linked, f) = inner.as_ref() else {
            return None;
        };
        if !matches!(linked.as_ref(), Sel::Linked) || items.is_empty() {
            return None;
        }
        let noun = self.noun(f, Num::One);
        let cond = match &s.condition {
            None => String::new(),
            Some(Condition::SelNonEmpty(Sel::Matching(l, g)))
                if matches!(l.as_ref(), Sel::Linked) =>
            {
                let n = with_article(&self.noun(g, Num::One));
                format!("As long as a card exiled with ~ is {n}, ")
            }
            Some(_) => return None,
        };
        let list = join_list(
            &items.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
            "and",
        );
        let mut out =
            format!("{cond}~ has the {list} of the last {noun} exiled with {{alt:it|~}}.");
        if let Some(t) = still {
            out.push_str(&format!(" It's still {}.", with_article(&t)));
        }
        Some(out)
    }
}
