//! Splice (CR 702.47): as a spell is cast, its controller may reveal cards with splice
//! from their hand. The spell gains the rules text of each revealed card, following its
//! own (a text-changing effect, CR 612.10, 702.47c), and each splice cost is paid as an
//! additional cost (CR 601.2b, 601.2f–h).

use crate::ability::*;
use crate::casting::add_cost;
use crate::eval::Ctx;
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::types::*;
use crate::{Answer, Decision};
use smol_str::SmolStr;

/// `Event::Custom` name: the card `obj` was spliced onto the spell whose id is `amount`.
pub const SPLICED: &str = "spliced";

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
    let spell_ctx = Ctx::new(Some(spell), p);
    let mut chosen: Vec<(ObjectId, Cost)> = Vec::new();
    for card in g.player(p).hand.clone() {
        let chars = g.obj(card).chars.clone();
        let Some(kw) = chars
            .keywords()
            .find(|k| k.kind == KeywordKind::Splice)
            .cloned()
        else {
            continue;
        };
        let quality = kw.filter.clone().unwrap_or(Filter::Any);
        if !g.matches(spell, &quality, &Ctx::new(Some(card), p)) {
            continue;
        }
        // CR 702.47b: the card's required choices (targets) must be possible.
        let targets_ok = chars.abilities.iter().all(|a| match &a.kind {
            AbilityKind::Spell(s) => {
                s.body.modal.is_some() || g.targets_possible(&s.body.targets, &spell_ctx, spell)
            }
            _ => true,
        });
        let cost = kw.cost.clone().unwrap_or_else(Cost::free);
        let mut with = committed.clone();
        add_cost(&mut with, &cost);
        // CR 601.2f: what the total cost would be, with the cost increases and reductions
        // (which apply to the splice costs too), those for targets still to be chosen included,
        // the ones this card's text asks for among them.
        let mut spliced = spell_chars.clone();
        spliced.abilities.extend(chars.abilities.iter().cloned());
        // Whatever may pay for the spell may pay for them ("mana of any type can be spent to cast
        // that spell", convoke), as when checking whether it can be cast.
        let payable =
            announcing.undecided(g, |g| g.total_cost_payable(p, spell, &spliced, opt, &with));
        if !targets_ok || !payable {
            continue;
        }
        let yes = matches!(
            g.ask(
                p,
                Decision::OptionalCost {
                    source: card,
                    name: "splice".to_string(),
                    repeatable: false,
                    min: 0,
                    max: None,
                },
            ),
            Answer::Bool(true)
        );
        if yes {
            committed = with;
            spell_chars = spliced;
            // The splice ability is used (see `structure`).
            let _ = chars.keywords_of(KeywordKind::Splice).count();
            chosen.push((card, cost));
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
