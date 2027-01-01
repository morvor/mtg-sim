//! CR 702.94 Miracle: "You may reveal this card from your hand as you draw it if it's the
//! first card you've drawn this turn. When you reveal this card this way, you may cast it
//! by paying [cost] rather than its mana cost." The player looks at the card as they draw
//! it before choosing whether to reveal it (CR 121.9).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::eval::Ctx;
use crate::game::{Game, PendingTrigger};
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::types::*;

pub struct Miracle;

/// The custom effect of the linked triggered ability of the card's miracle ability with
/// that index: `CAST_MIRACLE` followed by it and, if the ability's cost is "equal to its
/// mana cost reduced by {N}", by `:` and N.
const CAST_MIRACLE: &str = "miracle_cast:";

/// The costs of the card's miracle abilities, printed and given ("Nonland cards in your hand
/// have miracle {0}"), each one its own ability (CR 113.2c).
fn miracle_costs(c: &Characteristics) -> Vec<Cost> {
    c.keywords()
        .filter(|k| k.kind == KeywordKind::Miracle)
        .map(|k| k.cost.clone().unwrap_or_default())
        .collect()
}

impl KeywordRules for Miracle {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Miracle]
    }

    fn after_draw(&self, g: &mut Game, p: PlayerId, card: ObjectId, nth: u32) {
        if nth != 1 {
            return;
        }
        // The card's characteristics in its owner's hand, including miracle abilities
        // effects give cards there ("Each instant and sorcery card in your hand has
        // miracle {2}").
        if g.dirty {
            g.recompute();
        }
        if g.obj(card).zone != Zone::Hand(p) {
            return;
        }
        // Each is chosen for separately (interpretation
        // `reveal-as-drawn-for-each-ability`). CR 121.9: the card is already in the player's
        // hand, so they can look at it before choosing whether to reveal it.
        let name = g.obj(card).chars.name.clone();
        let mut revealed = Vec::new();
        for (k, cost) in miracle_costs(&g.obj(card).chars).into_iter().enumerate() {
            let shown = cost.mana.as_ref().map(|m| m.to_string());
            let shown = shown.unwrap_or_default();
            let ask = format!("Reveal {name} (miracle {shown})?");
            if g.ask_yes_no(p, Some(card), &ask, true) {
                let own =
                    crate::cast_faces::own_cost_reduction(g, card, KeywordKind::Miracle, &cost);
                let own = own.map(|n| format!(":{n}")).unwrap_or_default();
                revealed.push((
                    format!("{CAST_MIRACLE}{k}{own}"),
                    format!("Miracle {shown}"),
                ));
            }
        }
        if revealed.is_empty() {
            return;
        }
        // CR 702.94b: they play with it revealed until it leaves their hand or the linked
        // triggered ability resolves or otherwise leaves the stack (CR 701.20a: a card
        // whose revealing made an ability trigger stays revealed until then).
        crate::reveal::reveal(g, p, &[card], None);
        // "When you reveal this card this way, ...": it triggers now and is put on the
        // stack the next time a player would receive priority.
        for (effect, text) in revealed {
            g.trigger_order += 1;
            let body = Body::effect(Effect::Custom(effect.into()));
            let ability = AbilityDef::new(
                AbilityKind::Triggered(TriggeredAbility::new(
                    TriggerCond::Custom("miracle".into()),
                    body.clone(),
                )),
                &text,
            );
            let lki = Box::new(g.obj(card).chars.clone());
            let order = g.trigger_order;
            g.pending_triggers.push(PendingTrigger {
                source: card,
                controller: p,
                ability,
                // Stamped with its trigger time (CR 603.2, 611.2b).
                event: g.stamped_now(EventInfo {
                    object: Some(card),
                    player: Some(p),
                    ..Default::default()
                }),
                source_lki: Some(lki),
                saved: None,
                body: Some(body),
                order,
            });
        }
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some(which) = name.strip_prefix(CAST_MIRACLE) else {
            return false;
        };
        let (k, own) = match which.split_once(':') {
            Some((k, n)) => (k, n.parse().ok()),
            None => (which, None),
        };
        if let Ok(k) = k.parse() {
            cast_miracle(g, ctx, k, own);
        }
        true
    }
}

/// The trigger of the card's `k`th miracle ability resolving: its controller may cast the
/// card from its owner's hand, normally their own, by paying that ability's cost rather than its
/// mana cost (CR 702.94a; for a copy of the trigger another player controls, interpretation
/// `copied-miracle-trigger-casts-from-the-owners-hand`).
///
/// The ability exists apart from what gave the card miracle (CR 113.7a): its cost is the one
/// it had as it triggered. It lets its controller cast "it", the card, so as any of its faces
/// or halves, or as both halves of a split card with fuse (CR 702.102a); a cost that's "equal
/// to its mana cost reduced by {`own`}" is that of what is cast (as foretell's is: Dream
/// Devourer's ruling, 2021-02-05).
fn cast_miracle(g: &mut Game, ctx: &mut Ctx, k: usize, own: Option<u32>) {
    let Some(card) = ctx.source else {
        return;
    };
    let p = ctx.controller;
    if !g.is_live(card) || g.obj(card).zone != Zone::Hand(g.obj(card).owner) {
        return;
    }
    let had = ctx.source_lki.as_ref();
    let Some(cost) = had.and_then(|c| miracle_costs(c).into_iter().nth(k)) else {
        return;
    };
    let mut faces = crate::casting::castable_faces(g, card);
    if crate::casting::fusable_from_hand(g, p, card) {
        faces.push(FaceState::Fused);
    }
    if faces.is_empty() || !g.ask_yes_no(p, Some(card), "Cast it for its miracle cost?", true) {
        return;
    }
    let mut opt = crate::cast_faces::choose_way_to_cast(g, p, card, Some(&faces));
    opt.method = CastMethod::Keyword(KeywordKind::Miracle);
    let as_drawn = opt.face == FaceState::Front && !opt.prototyped;
    opt.alt_cost = Some(match own.filter(|_| !as_drawn) {
        None => cost,
        Some(n) => {
            let mut m = crate::cast_faces::mana_cost_as(g, card, &opt);
            m.reduce_generic(n);
            Cost::mana(m)
        }
    });
    opt.any_time = true;
    opt.tag = Some("miracle");
    let _ = g.cast_with_option(p, card, opt);
}

inventory::submit! { KeywordRegistration(&Miracle) }
