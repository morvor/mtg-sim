//! CR 702.94 Miracle: "You may reveal this card from your hand as you draw it if it's the
//! first card you've drawn this turn. When you reveal this card this way, you may cast it
//! by paying [cost] rather than its mana cost." The player looks at the card as they draw
//! it before choosing whether to reveal it (CR 121.9).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::CastOption;
use crate::eval::Ctx;
use crate::game::{Game, PendingTrigger};
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::types::*;

pub struct Miracle;

/// The custom effect of the linked triggered ability of the card's miracle ability with
/// that index: `CAST_MIRACLE` followed by it.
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
            let cost = cost.mana.map(|m| m.to_string()).unwrap_or_default();
            let ask = format!("Reveal {name} (miracle {cost})?");
            if g.ask_yes_no(p, Some(card), &ask, true) {
                revealed.push((k, format!("Miracle {cost}")));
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
        for (k, text) in revealed {
            g.trigger_order += 1;
            let body = Body::effect(Effect::Custom(format!("{CAST_MIRACLE}{k}").into()));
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
        match name.strip_prefix(CAST_MIRACLE).and_then(|k| k.parse().ok()) {
            Some(k) => {
                cast_miracle(g, ctx, k);
                true
            }
            None => false,
        }
    }
}

/// The trigger of the card's `k`th miracle ability resolving: its controller may cast the
/// card from their hand by paying that ability's cost rather than its mana cost (CR 702.94a).
/// The ability exists apart from what gave the card miracle (CR 113.7a): its cost is the one
/// it had as it triggered. The card is cast as any of its faces or halves it has the
/// ability with, for a cost that's "equal to its mana cost" by that face's (as foretell's
/// is: Dream Devourer's ruling, 2021-02-05).
fn cast_miracle(g: &mut Game, ctx: &mut Ctx, k: usize) {
    let Some(card) = ctx.source else {
        return;
    };
    let p = ctx.controller;
    if !g.is_live(card) || g.obj(card).zone != Zone::Hand(p) {
        return;
    }
    let own = ctx
        .source_lki
        .as_ref()
        .and_then(|c| miracle_costs(c).into_iter().nth(k));
    let faces = crate::casting::castable_faces(g, card);
    let several = faces != [FaceState::Front];
    let ways: Vec<CastOption> = faces
        .into_iter()
        .filter_map(|face| {
            let cost = match face {
                FaceState::Front => own.clone(),
                _ => crate::cast_faces::characteristics_as(g, card, face)
                    .and_then(|c| miracle_costs(&c).into_iter().nth(k)),
            }?;
            let mut opt = CastOption::normal(face);
            opt.method = CastMethod::Keyword(KeywordKind::Miracle);
            opt.alt_cost = Some(cost);
            opt.any_time = true;
            opt.tag = Some("miracle");
            Some(opt)
        })
        .collect();
    if ways.is_empty() || !g.ask_yes_no(p, Some(card), "Cast it for its miracle cost?", true) {
        return;
    }
    let only: Vec<FaceState> = ways.iter().map(|o| o.face).collect();
    let face = match several {
        true => crate::casting::choose_face_to_cast(g, p, card, Some(&only)),
        false => FaceState::Front,
    };
    if let Some(opt) = ways.into_iter().find(|o| o.face == face) {
        let _ = g.cast_with_option(p, card, opt);
    }
}

inventory::submit! { KeywordRegistration(&Miracle) }
