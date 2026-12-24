//! "Put up to four target basic land cards from a player's graveyard on top of their
//! library in any order. That player draws a card at the beginning of the next turn's
//! upkeep." (Lodestone Bauble's activated ability): targets "from a player's graveyard",
//! the player chosen (not targeted) as the targets are chosen (CR 601.2c via 602.2b,
//! 115.10), even when no targets are chosen (its ruling: "If you choose zero targets, you
//! still choose a player. That player will draw a card at the beginning of the next turn's
//! upkeep."); the targets must be cards in that player's graveyard, and "that player" is
//! that player.
//!
//! Compiled as the text with "target player's graveyard", its player target replaced by
//! the player chosen with the targets (the `choose_with_targets` hook, keyed to the marker
//! [`CHOOSE`] in the ability's effect), kept on the ability on the stack as the chosen
//! player (`stack::CHOOSER_KEY`, `PlayerRel::Chosen`; interpretation
//! `player-chosen-before-targets`).

use super::AbilityPattern;
use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::oracle::CompileContext;
use crate::types::{Entity, ObjectId, PlayerId};

/// `Effect::Custom` marking the ability whose player is chosen with its targets (it does
/// nothing as the ability resolves).
pub const CHOOSE: &str = "choose: a player chosen with the targets";

const FROM: &str = " cards from a player's graveyard ";

/// The ability compiled with a targeted player, that target (slot 0) then replaced by the
/// player chosen with the targets.
fn from_a_players_graveyard(text: &str, ctx: &CompileContext) -> Option<Vec<Ability>> {
    if !text.contains(FROM) || !text.contains("That player ") {
        return None;
    }
    let compiled = text.replacen(FROM, " cards from target player's graveyard ", 1);
    let abilities = crate::oracle::parse_ability(&compiled, ctx)?;
    let [a] = abilities.as_slice() else {
        return None;
    };
    let mut kind = a.kind.clone();
    let AbilityKind::Activated(act) = &mut kind else {
        return None;
    };
    let body = &mut act.body;
    // [target player, target cards owned by target 0]
    let ok_targets = matches!(
        body.targets.as_slice(),
        [
            TargetSpec {
                what: TargetKind::Player(_),
                ..
            },
            TargetSpec {
                what: TargetKind::Object(_),
                ..
            }
        ]
    );
    if !ok_targets {
        return None;
    }
    let mut cards = body.targets.remove(1);
    let TargetKind::Object(Filter::And(parts)) = &mut cards.what else {
        return None;
    };
    let mut owner = false;
    for f in parts.iter_mut() {
        if matches!(f, Filter::OwnedBy(PlayerRel::Target(0))) {
            *f = Filter::OwnedBy(PlayerRel::Chosen);
            owner = true;
        }
    }
    if !owner {
        return None;
    }
    body.targets = vec![cards];
    // [move target 1, as target player 0: the rest]
    let Effect::Seq(steps) = std::mem::take(&mut body.effect) else {
        return None;
    };
    let [Effect::Move {
        what: Sel::Target(1),
        to,
    }, Effect::AsPlayer {
        who: PlayerRef::Target(0),
        effect,
    }] = steps.as_slice()
    else {
        return None;
    };
    body.effect = Effect::Seq(vec![
        Effect::Custom(CHOOSE.into()),
        Effect::Move {
            what: Sel::Target(0),
            to: to.clone(),
        },
        Effect::AsPlayer {
            who: PlayerRef::ChosenOpponent,
            effect: effect.clone(),
        },
    ]);
    Some(vec![AbilityDef::with_link(kind, text, a.link)])
}

inventory::submit! { AbilityPattern { name: "target cards from a player's graveyard (a player chosen with the targets)", priority: 100, parse: from_a_players_graveyard } }

fn marked(e: &Effect) -> bool {
    match e {
        Effect::Custom(n) => n == CHOOSE,
        Effect::Seq(v) => v.iter().any(marked),
        _ => false,
    }
}

/// The cards in `p`'s graveyard the targets' filters allow with `p` the chosen player
/// (Lodestone Bauble: its basic land cards).
fn target_cards(g: &Game, p: PlayerId, body: &Body, ctx: &Ctx) -> usize {
    let mut c = ctx.clone();
    c.chosen_player = Some(p);
    g.player(p)
        .graveyard
        .iter()
        .filter(|card| {
            body.targets.iter().any(|t| match &t.what {
                TargetKind::Object(f) => g.matches(**card, f, &c),
                _ => false,
            })
        })
        .count()
}

struct Rules;

impl KeywordRules for Rules {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn choose_with_targets(
        &self,
        g: &mut Game,
        stack_obj: ObjectId,
        body: &Body,
        ctx: &mut Ctx,
        _costs: crate::cost_choices::Costs<'_>,
    ) -> bool {
        if !marked(&body.effect) {
            return true;
        }
        // Any player (CR 801.5a: within the controller's range of influence); by default
        // the one with the most cards in their graveyard the targets could be.
        let mut players: Vec<PlayerId> = g
            .players_in_game()
            .into_iter()
            .filter(|p| crate::multiplayer::range::player_in_range(g, ctx.controller, *p))
            .collect();
        players.sort_by_key(|p| std::cmp::Reverse(target_cards(g, *p, body, ctx)));
        let cands = players.into_iter().map(Entity::Player).collect();
        let pick = g.ask_entities(
            ctx.controller,
            Some(stack_obj),
            "Choose a player (the targets come from their graveyard)",
            cands,
            1,
            1,
        );
        let Some(Entity::Player(p)) = pick.first().copied() else {
            return false;
        };
        ctx.chosen_player = Some(p);
        if let Some(si) = g.objects[stack_obj.0 as usize].stack.as_mut() {
            si.chosen_values
                .insert(crate::stack::CHOOSER_KEY, i64::from(p.0));
        }
        g.log(|_| format!("{p} is chosen with the targets"));
        true
    }
    fn custom_effect(&self, _g: &mut Game, name: &str, _ctx: &mut Ctx) -> bool {
        // The marker does nothing as the ability resolves.
        name == CHOOSE
    }
}

inventory::submit! { KeywordRegistration(&Rules) }
