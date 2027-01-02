//! What a question says of objects that are still being chosen (`crate::prompts`): "each
//! creature card chosen this way with the lowest mana value", where the text of a card says it
//! of what it has named by then ("revealed this way", "the creature they chose").

use super::players::Case;
use super::*;

impl Renderer<'_> {
    /// Whether `s` is a variable that has no name yet for the player who reads: what the
    /// players choose.
    fn being_chosen(&self, s: &Sel) -> bool {
        self.names.is_some() && matches!(s, Sel::Var(_)) && self.selection_name(s).is_none()
    }

    /// Of a noun, that it's one of the objects of `s`: "chosen this way".
    pub(super) fn one_of_those_chosen(&self, s: &Sel) -> Option<&'static str> {
        self.being_chosen(s).then_some("chosen this way")
    }

    /// Those of the objects being chosen that have the greatest or the least of a quality among
    /// them, or that are one player's.
    pub(super) fn those_being_chosen(&mut self, s: &Sel, case: Case) -> Option<String> {
        // "The creature they chose": of those chosen, the one some player controls.
        if let Sel::All(Filter::And(v)) = s {
            let theirs: Vec<Filter> = v
                .iter()
                .filter(|f| !matches!(f, Filter::In(x) if self.being_chosen(x)))
                .cloned()
                .collect();
            let [whose] = theirs.as_slice() else {
                return None;
            };
            let some = theirs.len() < v.len() && !matches!(whose, Filter::InZone(_));
            return some.then(|| {
                let said = format!("the chosen {}", self.noun(whose, Num::One));
                super::players::decline(said, case)
            });
        }
        let Sel::Matching(inner, f) = s else {
            return None;
        };
        let said = match (inner.as_ref(), f) {
            (Sel::Matching(x, g), Filter::ValueCmp(a, cmp, b)) if self.being_chosen(x) => {
                let Value::Extreme(of, among, greatest) = b.as_ref() else {
                    return None;
                };
                let same = format!("{of:?} {among:?}") == format!("{a:?} {inner:?}");
                let word = match (greatest, cmp) {
                    (true, Cmp::Ge) => "greatest",
                    (false, Cmp::Le) => "lowest",
                    _ => return None,
                };
                let stat = super::extremes::tested_stat(a).filter(|_| same)?;
                let n = self.noun(g, Num::One);
                format!("each {n} chosen this way with the {word} {stat}")
            }
            (x, Filter::ControlledBy(_)) if self.being_chosen(x) => {
                format!("the chosen {}", self.noun(f, Num::One))
            }
            _ => return None,
        };
        Some(super::players::decline(said, case))
    }

    /// Whether the objects of `s` are said one by one ("each creature card chosen this way").
    pub(super) fn one_by_one(&self, s: &Sel) -> bool {
        matches!(s, Sel::Matching(x, Filter::ValueCmp(..))
            if matches!(x.as_ref(), Sel::Matching(y, _) if self.being_chosen(y)))
    }

    /// "If the copy is a permanent spell, it gains haste" (CR 707.10f): what's done to a copy
    /// of a spell only if it's one.
    pub(super) fn if_the_copy_is_a_permanent(&mut self, e: &Effect) -> Option<String> {
        let Effect::Modify {
            what,
            mods,
            duration,
        } = e
        else {
            return None;
        };
        match what {
            Sel::Matching(x, Filter::PermanentCard) if matches!(**x, Sel::Var(vars::CREATED)) => {
                let it = Effect::Modify {
                    what: (**x).clone(),
                    mods: mods.clone(),
                    duration: duration.clone(),
                };
                let gains = self.effect(&it);
                Some(format!("if the copy is a permanent spell, {gains}"))
            }
            _ => None,
        }
    }
}
