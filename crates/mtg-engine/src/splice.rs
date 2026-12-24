//! Splice (CR 702.47): as a spell is cast, its controller may reveal cards with splice
//! from their hand. The spell gains the rules text of each revealed card, following its
//! own (a text-changing effect, CR 612.10, 702.47c), and each splice cost is paid as an
//! additional cost (CR 601.2b, 601.2f–h).

use crate::ability::*;
use crate::casting::add_cost;
use crate::eval::Ctx;
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::object::Characteristics;
use crate::types::*;
use crate::{Answer, Decision};
use smol_str::SmolStr;

/// `Event::Custom` name: the card `obj` was spliced onto the spell whose id is `amount`.
pub const SPLICED: &str = "spliced";

/// How many cards that could be spliced onto a spell are tried together.
const SPLICES_TRIED: usize = 6;

/// A card `p` may splice onto a spell: its characteristics, and the cost.
type Spliceable = (ObjectId, Characteristics, Cost);

/// The cards in `p`'s hand that can be spliced onto `spell` (CR 702.47a), the required
/// choices (targets) of which are possible (CR 702.47b).
fn spliceable(g: &Game, p: PlayerId, spell: ObjectId) -> Vec<Spliceable> {
    let ctx = Ctx::new(Some(spell), p);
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

/// Whether the spell `chars` with the additional costs `extra` could be paid for with some of
/// `cards` spliced onto it, or none of them. (Another one's targets can make the total cost
/// less: "Spells you cast cost {1} less to cast for each target", CR 601.2f.)
fn payable_with_some(
    chars: &Characteristics,
    extra: &Cost,
    cards: &[Spliceable],
    payable: &mut dyn FnMut(&Characteristics, &Cost) -> bool,
) -> bool {
    if payable(chars, extra) {
        return true;
    }
    let cards = &cards[..cards.len().min(SPLICES_TRIED)];
    cards.iter().enumerate().any(|(i, c)| {
        let (chars, extra) = with_splice(chars, extra, c);
        payable_with_some(&chars, &extra, &cards[i + 1..], payable)
    })
}

/// Whether `card`, which `p` could cast as the spell `chars`, could be paid for only once
/// cards are spliced onto it.
pub(crate) fn payable_with_splices(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: &Characteristics,
    payable: &mut dyn FnMut(&Characteristics, &Cost) -> bool,
) -> bool {
    let cards = spliceable(g, p, card);
    !cards.is_empty() && payable_with_some(chars, &Cost::free(), &cards, payable)
}

/// CR 601.2b, 702.47a–b: offers a player to splice cards from their hand onto the spell
/// they're casting, with the additional costs `extra` announced so far. Returns the splice
/// costs to add to the spell's total cost.
pub(crate) fn offer_splices(
    g: &mut Game,
    announcing: &crate::cost_choices::Announcing<'_>,
    extra: &Cost,
) -> Vec<Cost> {
    let (p, spell, opt) = (announcing.p, announcing.id, announcing.opt);
    // The spell, with the text of the cards chosen so far.
    let mut spell_chars = g.obj(spell).chars.clone();
    // The additional costs announced so far (the splice costs chosen included).
    let mut committed = extra.clone();
    let mut chosen: Vec<(ObjectId, Cost)> = Vec::new();
    let cards = spliceable(g, p, spell);
    for (i, offered) in cards.iter().enumerate() {
        let (card, chars, cost) = offered;
        let later = &cards[i + 1..];
        // CR 601.2f: what the total cost would be, with the cost increases and reductions
        // (which apply to the splice costs too), those for targets still to be chosen included,
        // the ones the text of this card and of others that may be spliced asks for among them.
        let mut could_pay = |chars: &Characteristics, extra: &Cost, later: &[Spliceable]| {
            announcing.undecided(g, |g| {
                g.special.splices_decided = true;
                let ok = payable_with_some(chars, extra, later, &mut |chars, extra| {
                    g.total_costs_with(p, spell, chars, opt, 0, extra)
                        .iter()
                        .any(|total| g.can_pay_cost_optimistic(p, total, Some(spell), chars))
                });
                g.special.splices_decided = false;
                ok
            })
        };
        let (spliced, with) = with_splice(&spell_chars, &committed, offered);
        if !could_pay(&spliced, &with, later) {
            continue;
        }
        let needed = !could_pay(&spell_chars, &committed, later);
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
    for (card, _) in &chosen {
        g.emit(crate::events::Event::Custom {
            name: "revealed".into(),
            player: Some(p),
            obj: Some(*card),
            amount: 0,
        });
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
    let cards: Vec<ObjectId> = chosen.iter().map(|(c, _)| *c).collect();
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
    let id = g.new_effect_id();
    let ts = g.new_timestamp();
    g.effects.push(ContinuousEffect {
        id,
        source: Some(spell),
        controller,
        timestamp: ts,
        duration: Duration::Permanent,
        affected: Affected::Objects(vec![spell]),
        mods: vec![Modification::AddText {
            abilities,
            text: SmolStr::new(text.join("\n")),
        }],
        layer1: None,
        created_turn: g.turn.number,
    });
    g.dirty = true;
}

/// Whether a continuous effect is the text a spell gained from cards spliced onto it.
fn is_splice_effect(e: &ContinuousEffect, spell: ObjectId) -> bool {
    e.source == Some(spell)
        && matches!(&e.affected, Affected::Objects(v) if v.as_slice() == [spell])
        && e.mods
            .iter()
            .all(|m| matches!(m, Modification::AddText { .. }))
}

/// A copy of a spell copies the choices made while casting it, including the cards
/// spliced onto it (CR 707.10): the copy gains the same text.
pub fn copy_splices(g: &mut Game, from: ObjectId, to: ObjectId) {
    let spliced: Vec<ContinuousEffect> = g
        .effects
        .iter()
        .filter(|e| is_splice_effect(e, from))
        .cloned()
        .collect();
    for mut e in spliced {
        e.id = g.new_effect_id();
        e.source = Some(to);
        e.affected = Affected::Objects(vec![to]);
        g.effects.push(e);
        g.dirty = true;
    }
}
