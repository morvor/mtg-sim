//! CR 702.60 Ripple. "Ripple N" means "When you cast this spell, you may reveal the top N
//! cards of your library, or, if there are fewer than N cards in your library, you may
//! reveal all the cards in your library. If you reveal cards from your library this way,
//! you may cast any of those cards with the same name as this spell without paying their
//! mana costs, then put all revealed cards not cast this way on the bottom of your
//! library in any order." (CR 702.60a). A triggered ability that functions on the stack;
//! each instance triggers separately (CR 702.60b).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::{may_cast_in_one_of, ways_to_cast_for, FREE};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::{Keyword, KeywordKind};
use crate::object::{CastMethod, Zone};
use smol_str::SmolStr;

/// Prefix of the custom effect of a ripple ability; the number of cards follows it.
const RIPPLE: &str = "ripple:";

pub struct Ripple;

impl KeywordRules for Ripple {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Ripple]
    }

    fn derived(&self, kw: &Keyword) -> Option<Vec<Ability>> {
        let n = kw.n.unwrap_or(0).max(0);
        let mut t = TriggeredAbility::new(
            TriggerCond::CastSpell {
                who: PlayerRel::You,
                filter: Filter::Source,
            },
            Body::effect(Effect::Custom(SmolStr::new(format!("{RIPPLE}{n}")))),
        );
        t.zone = FunctionZone::Stack;
        Some(vec![AbilityDef::new(
            AbilityKind::Triggered(t),
            KeywordKind::Ripple.name(),
        )])
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some(n) = name
            .strip_prefix(RIPPLE)
            .and_then(|n| n.parse::<u32>().ok())
        else {
            return false;
        };
        ripple(g, n, ctx);
        true
    }
}

fn ripple(g: &mut Game, n: u32, ctx: &mut Ctx) {
    let p = ctx.controller;
    // "this spell": as it last existed on the stack if it has left it.
    let Some(spell) = ctx.source else {
        return;
    };
    let spell_chars = g.obj(spell).chars.clone();
    let revealed = crate::library::top_cards(g, p, n);
    if revealed.is_empty()
        || !g.ask_yes_no(
            p,
            Some(spell),
            &format!("Reveal the top {n} cards of your library (ripple)?"),
            true,
        )
    {
        return;
    }
    crate::reveal::reveal_in(g, p, &revealed, Some(ctx));
    for card in revealed.clone() {
        let card = crate::zones::revealed_again(g, card);
        if g.obj(card).zone != Zone::Library(p) {
            continue;
        }
        // A card with the spell's name may be cast as any of its faces or halves (Hit // Run as
        // Run, for Hit: Thrumming Stone's ruling), another only as a spell with it (Bonecrusher
        // Giant as Stomp, for Stomp). Register `ripple-casts-any-half-of-a-card-with-the-name`.
        let named = g.obj(card).chars.shares_name_with(&spell_chars);
        let ways = ways_to_cast_for(g, p, card, true, CastMethod::Free, |c| {
            (named || c.shares_name_with(&spell_chars)).then(Cost::free)
        });
        may_cast_in_one_of(g, p, card, ways, "Cast", FREE);
    }
    let rest: Vec<_> = revealed
        .into_iter()
        .map(|c| crate::zones::revealed_again(g, c))
        .filter(|c| g.is_live(*c) && g.obj(*c).zone == Zone::Library(p))
        .collect();
    crate::library::place_rest(g, p, rest, &Destination::library_bottom(), ctx);
}

inventory::submit! { KeywordRegistration(&Ripple) }
