//! Splice (CR 702.47): as a spell is cast, its controller may reveal cards with splice
//! from their hand. The spell gains the rules text of each revealed card, following its
//! own (a text-changing effect, CR 612.10, 702.47c), and each splice cost is paid as an
//! additional cost (CR 601.2b, 601.2f–h).

use crate::ability::*;
use crate::casting::add_cost;
use crate::cost_choices::Announcing;
use crate::eval::Ctx;
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::object::Characteristics;
use crate::target_costs::TRIES;
use crate::types::*;
use crate::{Answer, Decision};
use smol_str::SmolStr;
use std::sync::Arc;

/// `Event::Custom` name: the card `obj` was spliced onto the spell whose id is `amount`.
pub const SPLICED: &str = "spliced";

/// How many cards that could be spliced onto a spell are tried together ([`with_targets`]).
const SPLICES_TRIED: usize = 6;

/// A card `p` may splice onto a spell: its characteristics, and the cost.
pub(crate) type Spliceable = (ObjectId, Characteristics, Cost);

/// The cards in `p`'s hand that can be spliced onto `spell` (CR 702.47a), the required
/// choices (targets) of which are possible (CR 702.47b).
pub(crate) fn spliceable(g: &Game, p: PlayerId, spell: ObjectId) -> Vec<Spliceable> {
    let as_spell = Arc::new(g.obj(spell).chars.clone());
    let ctx = crate::spell_preview::choosing_targets(g, p, spell, as_spell);
    let mut out = Vec::new();
    for card in g.player(p).hand.iter().copied().filter(|c| *c != spell) {
        let chars = &g.obj(card).chars;
        let Some(kw) = chars.keywords().find(|k| k.kind == KeywordKind::Splice) else {
            continue;
        };
        let quality = kw.filter.clone().unwrap_or(Filter::Any);
        if !g.matches(spell, &quality, &Ctx::new(Some(card), p)) {
            continue;
        }
        let targets_ok = chars.abilities.iter().all(|a| match &a.kind {
            AbilityKind::Spell(s) => {
                s.body.modal.is_some() || g.targets_possible(&s.body.targets, &ctx, spell)
            }
            _ => true,
        });
        if targets_ok {
            let cost = kw.cost.clone().unwrap_or_else(Cost::free);
            out.push((card, chars.clone(), cost));
        }
    }
    out
}

/// The spell `chars` with the additional costs `extra`, once `card` is spliced onto it.
fn with_splice(
    chars: &Characteristics,
    extra: &Cost,
    (_, card, cost): &Spliceable,
) -> (Characteristics, Cost) {
    let (mut chars, mut extra) = (chars.clone(), extra.clone());
    chars.abilities.extend(card.abilities.iter().cloned());
    add_cost(&mut extra, cost);
    (chars, extra)
}

/// How closely [`payable_with_some`] asks its `payable` to look.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    /// At the text the spell would have, and what it would cost.
    Whole,
    /// Whether it could be paid for if its targets make it as cheap as they can: at the text of
    /// more cards than those whose costs are counted.
    AtBest,
}

/// Whether the spell `chars` with the additional costs `extra` could be paid for with some of
/// `cards` spliced onto it, or none of them. (Another one's targets can make the total cost
/// less: "Spells you cast cost {1} less to cast for each target", CR 601.2f.)
fn payable_with_some(
    chars: &Characteristics,
    extra: &Cost,
    cards: &[Spliceable],
    payable: &mut dyn FnMut(&Characteristics, &Cost, Look) -> bool,
) -> bool {
    payable(chars, extra, Look::Whole) || payable_with_one_of(chars, extra, cards, payable)
}

/// [`payable_with_some`] with at least one of them.
fn payable_with_one_of(
    chars: &Characteristics,
    extra: &Cost,
    cards: &[Spliceable],
    payable: &mut dyn FnMut(&Characteristics, &Cost, Look) -> bool,
) -> bool {
    if cards.len() > 1 {
        let mut all = chars.clone();
        for (_, card, _) in cards {
            all.abilities.extend(card.abilities.iter().cloned());
        }
        if !payable(&all, extra, Look::AtBest) {
            return false;
        }
    }
    cards.iter().enumerate().any(|(i, c)| {
        let (chars, extra) = with_splice(chars, extra, c);
        payable_with_some(&chars, &extra, &cards[i + 1..], payable)
    })
}

/// Whether `card`, which `p` could cast as the spell `chars`, could be paid for with cards
/// spliced onto it that have targets, which make it cheaper.
pub(crate) fn payable_with_splices(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    payable: &dyn Fn(&Characteristics, &Cost) -> bool,
) -> bool {
    let cards = with_targets(&spliceable(g, p, card));
    let mut payable = |chars: &Characteristics, extra: &Cost, _| payable(chars, extra);
    payable_with_one_of(chars, &Cost::free(), &cards, &mut payable)
}

/// Those of `cards` that have targets for the spell they're spliced onto. Of many, the ones
/// whose splice costs take the least mana: a target makes the spell only a little cheaper.
fn with_targets(cards: &[Spliceable]) -> Vec<Spliceable> {
    let has_targets = |(_, card, _): &&Spliceable| {
        card.abilities.iter().any(|a| match &a.kind {
            AbilityKind::Spell(s) => !s.body.targets.is_empty() || s.body.modal.is_some(),
            _ => false,
        })
    };
    let mut cards: Vec<Spliceable> = cards.iter().filter(has_targets).cloned().collect();
    cards.sort_by_key(|(_, _, cost)| cost.mana.as_ref().map_or(0, |m| m.mana_value()));
    cards.truncate(SPLICES_TRIED);
    cards
}

/// Whether the spell being cast (`announcing`), with the additional costs `extra` recorded as
/// `paid` and no other but splice costs, could be cast with cards spliced onto it whose targets
/// make it cheaper, or without them ([`Announcing::completable`]). `None` if there are none.
pub(crate) fn completable_with_some(
    g: &mut Game,
    announcing: &Announcing<'_>,
    extra: &Cost,
    paid: &[SmolStr],
    tries: &mut u32,
) -> Option<bool> {
    let (chars, spell) = (announcing.chars, announcing.id);
    if !crate::target_costs::depends_on_targets(g, chars, announcing.opt) {
        return None;
    }
    let cards = with_targets(&spliceable(g, announcing.p, spell));
    if cards.is_empty() {
        return None;
    }
    let before = g.special.splices_decided.replace(spell);
    let ok = castable_with_some(g, announcing, (chars, extra), paid, &cards, tries);
    g.special.splices_decided = before;
    Some(ok)
}

/// Whether the spell being cast (`announcing`) could be cast with the text `chars` and the
/// additional costs `extra` (those announced recorded as `paid`), with some of `later` spliced
/// onto it too or none of them: with some X, modes and targets the total cost could be paid, and
/// it depends on none that's still to be announced (CR 601.2f). (`tries`: as for
/// [`Announcing::completable`].)
fn castable_with_some(
    g: &mut Game,
    announcing: &Announcing<'_>,
    (chars, extra): (&Characteristics, &Cost),
    paid: &[SmolStr],
    later: &[Spliceable],
    tries: &mut u32,
) -> bool {
    let (p, spell, opt) = (announcing.p, announcing.id, announcing.opt);
    // (Only for a target could the spell cost less with more cards spliced onto it.)
    let targeted = crate::target_costs::depends_on_targets(g, chars, opt);
    let later = if targeted {
        with_targets(later)
    } else {
        Vec::new()
    };
    let mut castable = |chars: &Characteristics, extra: &Cost, look: Look| {
        let before = std::mem::replace(&mut g.objects[spell.0 as usize].chars, chars.clone());
        let announcing = Announcing {
            declined: announcing.declined.clone(),
            ..Announcing::new(p, spell, chars, opt)
        };
        let ok = announcing.payable(g, extra, paid.to_vec())
            && (look == Look::AtBest
                || announcing
                    .completable(g, extra, paid.to_vec(), tries)
                    .unwrap_or(true));
        g.objects[spell.0 as usize].chars = before;
        ok
    };
    payable_with_some(chars, extra, &later, &mut castable)
}

/// CR 601.2b, 702.47a–b: offers a player to splice cards from their hand onto the spell
/// they're casting, with the additional costs `extra` announced so far. Returns the splice
/// costs to add to the spell's total cost.
pub(crate) fn offer_splices(g: &mut Game, announcing: &Announcing<'_>, extra: &Cost) -> Vec<Cost> {
    let (p, spell) = (announcing.p, announcing.id);
    // The spell, with the text of the cards chosen so far.
    let mut spell_chars = g.obj(spell).chars.clone();
    // The additional costs announced so far (the splice costs chosen included).
    let mut committed = extra.clone();
    let mut chosen: Vec<(ObjectId, Cost)> = Vec::new();
    let cards = spliceable(g, p, spell);
    let paid = g.obj(spell).stack.as_deref();
    let paid = paid.map_or_else(Vec::new, |si| si.cast.paid.clone());
    // (Each check below is of the spell with certain cards spliced onto it.)
    g.special.splices_decided = Some(spell);
    let castable = |g: &mut Game, with: (&Characteristics, &Cost), later: &[Spliceable]| {
        castable_with_some(g, announcing, with, &paid, later, &mut TRIES.clone())
    };
    for (i, offered) in cards.iter().enumerate() {
        let (card, chars, cost) = offered;
        let later = &cards[i + 1..];
        // CR 601.2f: what the total cost would be, with the cost increases and reductions
        // (which apply to the splice costs too), those for targets still to be chosen included,
        // the ones the text of this card and of others that may be spliced asks for among them.
        let (spliced, with) = with_splice(&spell_chars, &committed, offered);
        if !castable(g, (&spliced, &with), later) {
            continue;
        }
        let needed = !castable(g, (&spell_chars, &committed), later);
        let answer = g.ask(
            p,
            Decision::OptionalCost {
                source: *card,
                name: "splice".to_string(),
                repeatable: false,
                min: u32::from(needed),
                max: None,
            },
        );
        let yes = match answer {
            Answer::Bool(yes) => yes,
            Answer::Default => needed,
            _ => false,
        };
        if yes {
            committed = with;
            spell_chars = spliced;
            // The splice ability is used (see `structure`).
            let _ = chars.keywords_of(KeywordKind::Splice).count();
            chosen.push((*card, cost.clone()));
        }
    }
    if chosen.is_empty() {
        return vec![];
    }
    // CR 702.47b: the cards are revealed all at once, and their controller chooses the
    // order in which their effects happen (after the main spell's).
    if chosen.len() > 1 {
        let names: Vec<String> = chosen
            .iter()
            .map(|(c, _)| g.obj(*c).chars.name.to_string())
            .collect();
        let order = g.ask_order(p, "Order the effects of the spliced cards", names);
        let old = std::mem::take(&mut chosen);
        chosen = order.into_iter().map(|i| old[i].clone()).collect();
    }
    // They stay revealed until the spell leaves the stack (CR 701.20a).
    let cards: Vec<ObjectId> = chosen.iter().map(|(c, _)| *c).collect();
    crate::reveal::reveal(g, p, &cards, Some(spell));
    for (card, _) in &chosen {
        // Which cards were spliced onto which spell ("each card with the same name as a
        // card spliced onto that spell").
        g.emit(crate::events::Event::Custom {
            name: SPLICED.into(),
            player: Some(p),
            obj: Some(*card),
            amount: spell.0 as i32,
        });
    }
    for (card, _) in &chosen {
        g.log(|g| format!("{} splices {}", p, g.describe(*card)));
    }
    add_spliced_text(g, spell, p, &cards);
    g.recompute();
    chosen.into_iter().map(|(_, c)| c).collect()
}

/// The cards spliced onto any of `spells` (CR 702.47a), from this turn's events (each
/// once, in the order they were spliced).
pub fn spliced_onto(g: &Game, spells: &[ObjectId]) -> Vec<ObjectId> {
    let mut out = Vec::new();
    for ev in g.turn_events.iter().chain(g.events.iter()) {
        if let crate::events::Event::Custom {
            name,
            obj: Some(card),
            amount,
            ..
        } = ev
        {
            if name == SPLICED
                && spells.iter().any(|s| s.0 as i32 == *amount)
                && !out.contains(card)
            {
                out.push(*card);
            }
        }
    }
    out
}

/// CR 702.47c: `spell` gains the rules text of each of `cards` (spliced onto it), after
/// its own; the main spell's effects happen first (CR 702.47b). The effect ends when the
/// spell leaves the stack (CR 702.47e), as it then becomes a new object.
pub fn add_spliced_text(g: &mut Game, spell: ObjectId, controller: PlayerId, cards: &[ObjectId]) {
    if cards.is_empty() {
        return;
    }
    let mut abilities = Vec::new();
    let mut text: Vec<String> = Vec::new();
    for card in cards {
        let c = &g.obj(*card).chars;
        abilities.extend(c.abilities.iter().cloned());
        text.push(c.rules_text.to_string());
    }
    let text = Modification::AddText {
        abilities,
        text: SmolStr::new(text.join("\n")),
    };
    if let Some(si) = g.objects[spell.0 as usize].stack.as_mut() {
        si.spliced.push(text.clone());
    }
    give_text(g, spell, controller, text);
}

/// The effect by which `spell` has the text it gained from the cards spliced onto it.
fn give_text(g: &mut Game, spell: ObjectId, controller: PlayerId, text: Modification) {
    let id = g.new_effect_id();
    let ts = g.new_timestamp();
    g.effects.push(ContinuousEffect {
        id,
        source: Some(spell),
        controller,
        timestamp: ts,
        duration: Duration::Permanent,
        affected: Affected::Objects(vec![spell]),
        mods: vec![text],
        layer1: None,
        created_turn: g.turn.number,
    });
    g.dirty = true;
}

/// A copy of a spell copies the choices made while casting it, including the cards
/// spliced onto it (CR 707.10): the copy `copy`, which has the original's stack information,
/// gains the same text. So does one of a spell that has left the stack (CR 608.2h), whose
/// own effect is over: the copies epic makes each upkeep (CR 702.50a), or storm's of a spell
/// that was countered.
pub fn copy_splices(g: &mut Game, copy: ObjectId) {
    let o = g.obj(copy);
    let controller = o.controller;
    let spliced = o.stack.as_ref().map(|si| si.spliced.clone());
    for text in spliced.unwrap_or_default() {
        give_text(g, copy, controller, text);
    }
}
