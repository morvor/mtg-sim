//! What the abilities of the cards of `docs/agents/items/cards7-history.md` ask about the
//! history of the game and of the event they triggered on (grammar:
//! `oracle/patterns/history_7.rs`):
//!
//! * "if this spell is the first spell you've cast this game" (First Contact,
//!   [`FIRST_SPELL_THIS_GAME`]): a copy isn't cast (CR 707.10), and spells that were countered
//!   were cast all the same (CR 601.2i);
//! * "if all cards exiled with ~ share a card type" (All Good Things..., [`SHARE_A_CARD_TYPE`]);
//! * "you've begun an extra turn this game" (H.M.S. Bounty, Unlikely Timeship,
//!   [`BEGUN_AN_EXTRA_TURN`]);
//! * "if at least one permanent or player was dealt exactly 2 of that damage" (Matoc,
//!   Lavamancer, [`dealt_of_that_damage`]);
//! * "when they lose the game, for each artifact and creature they controlled" (Miss
//!   Highwater, [`loses_controlling`]): the permanents the player controlled as they lost,
//!   before those they own left the game (CR 603.10f, 800.4a);
//! * "if another player spent mana to cast it, you and that player ..." (Yume, Chronicler of
//!   Valor, [`WAS_HELPED`], [`HELPED`]): each player who did, if a spell had several instances of
//!   assist;
//! * "have the value of X become 5" (Glava, Five-Advents Mage, [`set_x`]): of a spell or an
//!   activated ability on the stack; what was chosen and paid as it was put there stays as it
//!   is (CR 601.2, 602.2b), and its mana value there changes (register
//!   `changed-x-on-the-stack-counts-in-mana-value`);
//! * "when you spend this mana to cast an Aura spell this turn" (The Unluckiest Planeswalker,
//!   [`THIS_TURN`]).

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::eval::Ctx;
use crate::events::Event;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::{EventInfo, Zone};
use crate::types::*;

/// `Condition::Custom`: the source spell is the first spell its controller has cast this game.
pub const FIRST_SPELL_THIS_GAME: &str = "cast: ~ is the first spell you've cast this game";
/// `Condition::Custom`: the cards exiled with the source that are still in exile share a card
/// type; so do a single card, and no cards at all (rulings on All Good Things...).
pub const SHARE_A_CARD_TYPE: &str = "linked: all cards exiled with ~ share a card type";
/// `Condition::Custom`: the ability's controller has begun an extra turn this game.
pub const BEGUN_AN_EXTRA_TURN: &str = "turn: you've begun an extra turn this game";
/// `Condition::Custom` prefix, with the number: some permanent or player was dealt exactly
/// that much of the damage the ability triggered on.
pub const DEALT_EXACTLY: &str = "damage: a permanent or player was dealt exactly this much of it:";
/// `Condition::Custom`: a player other than its caster spent mana to cast the spell the ability
/// triggered on (with assist, CR 702.132a).
pub const WAS_HELPED: &str = "cast: another player spent mana to cast that spell";
/// `Condition::Custom` about the iterated player: they're that other player.
pub const HELPED: &str = "cast: this player spent mana to cast another player's spell, that spell";
/// `TriggerCond::Custom` prefix, with a filter as JSON: a player loses the game. The trigger's
/// objects are the permanents matching the filter they controlled as they lost.
pub const LOSES_CONTROLLING: &str = "a player loses the game, controlling:";
/// `Effect::Custom` prefix, with the number: the value of X of the spell or ability the ability
/// triggered on becomes that number.
pub const SET_X: &str = "stack: the value of X of that spell or ability becomes:";
/// `Filter::Custom` in the spell filter of a mana's trigger: only during the turn the mana was
/// made. It becomes [`IN_TURN`] as the mana is made.
pub const THIS_TURN: &str = "mana spent: this turn";
/// `Filter::Custom` prefix, with a turn's number: only during that turn.
pub const IN_TURN: &str = "mana spent: in turn ";

/// "If at least one permanent or player was dealt exactly N of that damage".
pub fn dealt_of_that_damage(n: u32) -> Condition {
    Condition::Custom(format!("{DEALT_EXACTLY}{n}").into())
}

/// The number of [`dealt_of_that_damage`].
pub fn dealt_of_that_damage_n(name: &str) -> Option<i32> {
    name.strip_prefix(DEALT_EXACTLY)?.parse().ok()
}

/// "When [a player] loses the game", the trigger's objects being the permanents matching `f`
/// they controlled.
pub fn loses_controlling(f: &Filter) -> Option<TriggerCond> {
    let json = serde_json::to_string(f).ok()?;
    Some(TriggerCond::Custom(
        format!("{LOSES_CONTROLLING}{json}").into(),
    ))
}

/// The filter of [`loses_controlling`].
pub fn loses_controlling_what(name: &str) -> Option<Filter> {
    serde_json::from_str(name.strip_prefix(LOSES_CONTROLLING)?).ok()
}

/// "Have the value of X become N".
pub fn set_x(n: u32) -> Effect {
    Effect::Custom(format!("{SET_X}{n}").into())
}

/// The number of [`set_x`].
pub fn set_x_n(name: &str) -> Option<i32> {
    name.strip_prefix(SET_X)?.parse().ok()
}

/// The spell filter of a mana's trigger as the mana is made this turn ([`THIS_TURN`]).
pub fn made_now(g: &Game, f: &Filter) -> Filter {
    match f {
        Filter::Custom(n) if n == THIS_TURN => {
            Filter::Custom(format!("{IN_TURN}{}", g.turn.number).into())
        }
        Filter::And(v) => Filter::And(v.iter().map(|x| made_now(g, x)).collect()),
        f => f.clone(),
    }
}

/// Whether `spell` is the first spell `p` has cast this game.
fn first_spell_this_game(g: &Game, p: PlayerId, spell: ObjectId) -> bool {
    let earlier = g
        .game_events
        .iter()
        .any(|e| matches!(e, Event::SpellCast { player, .. } if *player == p));
    let mut now = g.history.spells_cast.iter().filter(|(q, _)| *q == p);
    !earlier && now.next().is_some_and(|(_, s)| *s == spell)
}

/// Whether the cards exiled with the source share a card type.
fn exiled_share_a_card_type(g: &Game, ctx: &Ctx) -> bool {
    let exiled = Filter::and(vec![
        Filter::Card,
        Filter::In(Box::new(Sel::Linked)),
        Filter::InZone(ZoneKind::Exile),
    ]);
    let mut shared: Option<CardTypeSet> = None;
    for o in g.objects_matching(&exiled, ctx) {
        let types = g.obj(o).chars.card_types;
        shared = Some(shared.map_or(types, |s| s.intersection(types)));
    }
    shared.is_none_or(|s| !s.is_empty())
}

/// Whether some permanent or player was dealt exactly `n` of the event's damage.
fn dealt_exactly(ctx: &Ctx, n: i32) -> bool {
    let Some(ev) = ctx.event.as_ref() else {
        return false;
    };
    let total = |to: &Entity| -> i64 {
        let dealt = ev.recipients.iter().zip(&ev.amounts);
        dealt
            .filter(|(r, _)| *r == to)
            .map(|(_, a)| i64::from(*a))
            .sum()
    };
    ev.recipients.iter().any(|r| total(r) == i64::from(n))
}

/// The other players who spent mana to cast the spell the ability triggered on (more than one
/// only if the spell had several instances of assist).
fn helpers<'a>(g: &'a Game, ctx: &Ctx) -> &'a [PlayerId] {
    let spell = ctx.event.as_ref().and_then(|e| e.spell);
    let on_stack = spell.and_then(|s| g.try_obj(s)?.stack.as_deref());
    on_stack.map_or(&[], |si| &si.cast.assisted_by)
}

/// The spell or ability on the stack that the ability triggered on, if it's still there.
fn still_on_the_stack(g: &Game, ctx: &Ctx) -> Option<ObjectId> {
    let s = ctx.event.as_ref().and_then(|e| e.spell)?;
    (g.is_live(s) && g.obj(s).zone == Zone::Stack).then_some(s)
}

struct History7;

impl KeywordRules for History7 {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        Some(match name {
            FIRST_SPELL_THIS_GAME => ctx
                .source
                .is_some_and(|s| first_spell_this_game(g, ctx.controller, s)),
            SHARE_A_CARD_TYPE => exiled_share_a_card_type(g, ctx),
            BEGUN_AN_EXTRA_TURN => g.player(ctx.controller).extra_turns_begun > 0,
            WAS_HELPED => !helpers(g, ctx).is_empty(),
            HELPED => ctx
                .iter_player
                .is_some_and(|p| helpers(g, ctx).contains(&p)),
            _ => dealt_exactly(ctx, dealt_of_that_damage_n(name)?),
        })
    }

    fn custom_filter(&self, g: &Game, name: &str, _id: ObjectId, _ctx: &Ctx) -> Option<bool> {
        if name == THIS_TURN {
            return Some(true);
        }
        let turn = name.strip_prefix(IN_TURN)?;
        Some(turn == g.turn.number.to_string())
    }

    fn custom_trigger(
        &self,
        g: &Game,
        name: &str,
        _src: ObjectId,
        ctl: PlayerId,
        ev: &Event,
    ) -> Option<Vec<EventInfo>> {
        let what = loses_controlling_what(name)?;
        let Event::PlayerLost { player } = ev else {
            return Some(vec![]);
        };
        let mut ctx = Ctx::new(None, ctl);
        // CR 603.10f: what was destroyed as they lost was theirs immediately before.
        ctx.battlefield_before = g.lookback_battlefield.clone();
        let theirs = Filter::and(vec![Filter::Permanent, what]);
        let mut objects = g.objects_matching(&theirs, &ctx);
        objects.retain(|o| g.obj(*o).controller == *player);
        Some(vec![EventInfo {
            player: Some(*player),
            objects,
            ..Default::default()
        }])
    }

    fn custom_trigger_looks_back(&self, name: &str, ev: &Event) -> Option<bool> {
        name.starts_with(LOSES_CONTROLLING)
            .then(|| matches!(ev, Event::PlayerLost { .. }))
    }

    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        let Some(n) = set_x_n(name) else {
            return false;
        };
        let there = still_on_the_stack(g, ctx);
        ctx.prev_happened = there.is_some();
        if let Some(s) = there {
            if let Some(si) = g.objects[s.0 as usize].stack.as_mut() {
                si.x = Some(n);
                si.cast.x = Some(n);
            }
            g.log(|g| format!("{}: X is now {n}", g.describe(s)));
            g.dirty = true;
        }
        true
    }

    /// CR 608.2d: "you may have the value of X become 5" can't be chosen for what has left the
    /// stack.
    fn custom_effect_possible(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        set_x_n(name)?;
        Some(still_on_the_stack(g, ctx).is_some())
    }
}

inventory::submit! { KeywordRegistration(&History7) }
