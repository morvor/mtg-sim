//! "You may cast it without paying its mana cost if it's an instant or sorcery spell [with
//! mana value N or less]", "... if that spell's mana value is N or less": a quality asked of
//! the spell the card would be cast as, whatever the card itself is (CR 601.3e); and what
//! happens to a card not cast.

use super::nouns::Det;
use super::players::Case;
use super::*;

/// The one card an earlier instruction found, and what the spell has to be.
fn found_card_and_quality(what: &Sel) -> Option<(Sel, Vec<Filter>)> {
    let Sel::All(Filter::And(v)) = what else {
        return None;
    };
    let [Filter::In(group), Filter::InZone(ZoneKind::Exile | ZoneKind::Library), quality @ ..] =
        v.as_slice()
    else {
        return None;
    };
    let one = match group.as_ref() {
        Sel::Var(x) => *x == vars::IT,
        Sel::TopOfLibrary(PlayerRef::You, n) => matches!(n, Value::Const(1)),
        _ => false,
    };
    let quality: Vec<Filter> = (quality.iter())
        .filter(|f| !matches!(f, Filter::Card))
        .cloned()
        .collect();
    (one && !quality.is_empty()).then(|| (Sel::Var(vars::IT), quality))
}

impl Renderer<'_> {
    /// "You may cast that card without paying its mana cost if [the spell has a quality]".
    pub(crate) fn cast_if_the_spell_is(&mut self, e: &Effect) -> Option<String> {
        let Effect::CastCard {
            who: PlayerRef::You,
            what,
            free: true,
            optional: true,
        } = e
        else {
            return None;
        };
        let (card, quality) = found_card_and_quality(what)?;
        if self.sel(&card, Case::Obj) != "it" {
            return None;
        }
        let only_its_mana_value = matches!(quality.as_slice(), [Filter::ManaValue(..)]);
        let mut spell = vec![Filter::Spell];
        spell.extend(quality);
        let spell = self.noun_det(&Filter::and(spell), Det::A);
        let mut asked = vec![format!("it's {spell}")];
        if let (true, Some(n)) = (
            only_its_mana_value,
            spell.strip_prefix("a spell with mana value "),
        ) {
            asked.push(format!("that spell's mana value is {n}"));
            asked.push(format!("the spell's mana value is {n}"));
        }
        Some(format!(
            "you may cast {{alt:it|that card|the exiled card}} without paying its mana cost if {{alt:{}}}",
            asked.join("|")
        ))
    }

    /// "If you don't cast it this way, [instruction]" after such a cast.
    pub(crate) fn if_that_card_isnt_cast(&mut self, v: &[Effect]) -> Option<(String, usize)> {
        let [cast, Effect::If {
            cond: Condition::Not(c),
            then,
            otherwise,
        }, ..] = v
        else {
            return None;
        };
        if !matches!(c.as_ref(), Condition::PrevHappened)
            || !matches!(otherwise.as_ref(), Effect::Noop)
        {
            return None;
        }
        let cast = self.cast_if_the_spell_is(cast)?;
        let then = self.effect(then);
        Some((
            format!(
                "{cast}. if {{alt:you don't|you don't cast it|you don't cast it this way|you don't cast that card this way|it wasn't cast this way}}, {then}"
            ),
            2,
        ))
    }
}
