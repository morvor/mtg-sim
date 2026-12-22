//! "{1}{B}{R}: Note the name of target instant or sorcery card in your graveyard and put it
//! onto the battlefield face down. It's a 3/3 creature with "Whenever ~ deals combat damage
//! to a player, you may create a copy of the card with the noted name. You may cast the
//! copy without paying its mana cost" and "If ~ would leave the battlefield, exile it
//! instead of putting it anywhere else."" (Magar of the Magic Strings).
//!
//! The note ([`NOTE_NAME`]) records the card as it is in the graveyard in the linked-object
//! store (`linked_notes::NOTED_CARDS`); "the card with the noted name" is that card, as it
//! last existed there, for the face-down permanent it became ([`Sel::NotedCard`],
//! CR 707.14: the copy is created from that card's characteristics).

use super::{AbilityPattern, EffectPattern};
use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::linked_notes::{LinkKey, Noted, NOTED_CARDS};
use crate::oracle::effects::Builder;
use crate::oracle::phrases::end;
use crate::oracle::CompileContext;

/// `Effect::Custom`: notes the name of the ability's target card (as it is now).
pub const NOTE_NAME: &str = "note the name of the target card";

fn note_name_and_put_face_down(text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    let (cost, eff) = text.split_once(": ")?;
    let r = eff.strip_prefix("Note the name of ")?;
    let (card, rest) = r.split_once(" and put it onto the battlefield face down. It's a ")?;
    let (body, quoted) = rest.split_once(" with \"")?;
    let quoted = quoted
        .strip_suffix("\".")
        .or_else(|| quoted.strip_suffix('"'))?;
    let mut granted = Vec::new();
    for q in quoted.split("\" and \"") {
        let q = if q.ends_with('.') {
            q.to_string()
        } else {
            format!("{q}.")
        };
        let parsed = crate::oracle::parse_ability(&q, ctx)?;
        if parsed
            .iter()
            .any(|a| matches!(a.kind, AbilityKind::Unsupported(_)))
        {
            return None;
        }
        granted.extend(parsed);
    }
    let base = format!("{cost}: Put {card} onto the battlefield face down. It's a {body}.");
    let abilities = crate::oracle::parse_ability(&base, ctx)?;
    let [a] = abilities.as_slice() else {
        return None;
    };
    let mut kind = a.kind.clone();
    let AbilityKind::Activated(act) = &mut kind else {
        return None;
    };
    if act.body.targets.len() != 1 {
        return None;
    }
    let Effect::Move { what, mut to } = std::mem::take(&mut act.body.effect) else {
        return None;
    };
    if !to.face_down || !matches!(what, Sel::Target(0)) {
        return None;
    }
    to.with_mods
        .extend(granted.into_iter().map(Modification::AddAbility));
    act.body.effect = Effect::Seq(vec![
        Effect::Custom(NOTE_NAME.into()),
        Effect::Move { what, to },
    ]);
    Some(vec![AbilityDef::with_link(kind, text, a.link)])
}

inventory::submit! { AbilityPattern { name: "note the name of target card and put it onto the battlefield face down with abilities", priority: 100, parse: note_name_and_put_face_down } }

/// "create a copy of the card with the noted name" (CR 707.14).
fn copy_of_noted(l: &str, _b: &mut Builder) -> Option<Effect> {
    if end(l) != "create a copy of the card with the noted name" {
        return None;
    }
    Some(Effect::CopyCard {
        what: Sel::NotedCard,
        named: Some(crate::copy_rules::NamedCopy::LastKnown),
    })
}

inventory::submit! { EffectPattern { name: "create a copy of the card with the noted name", priority: 100, parse: copy_of_noted } }

struct NoteName;

impl KeywordRules for NoteName {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if name != NOTE_NAME {
            return false;
        }
        let cards: Vec<_> = ctx
            .targets
            .first()
            .into_iter()
            .flatten()
            .filter_map(|e| e.object())
            .filter(|o| g.is_live(*o))
            .collect();
        for c in cards {
            g.linked_notes
                .push(LinkKey::rule(NOTED_CARDS), vec![Noted::Object(c)]);
            g.log(|g| format!("The name {} is noted", g.obj(c).chars.name));
        }
        true
    }
}

inventory::submit! { KeywordRegistration(&NoteName) }
