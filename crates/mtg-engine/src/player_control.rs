//! Controlling another player (CR 724): Mindslaver, Worst Fears, Sorin Markov, Emrakul,
//! the Promised End ("control target player during that player's next turn"), Secret of
//! Bloodbending ("during their next combat phase") and Opposition Agent ("while they're
//! searching their libraries").
//!
//! * Decisions of a controlled player are made by the agent of the player controlling
//!   them ([`decider`], used by `Game::ask`, CR 724.5); only control of the player
//!   changes: objects keep their controllers and the controlled player stays the active
//!   player (CR 724.3). The controller keeps making their own decisions (CR 724.8).
//! * The controller can't make the controlled player concede (CR 724.6) or make
//!   decisions called for by the tournament rules ([`own_decisions`], CR 724.5b), and
//!   can't see or choose cards outside the game (CR 724.4).
//! * "During that player's next turn" applies to the next turn the player actually takes
//!   and lasts until the beginning of the following turn (CR 724.1, 724.1b); effects
//!   affecting the same player overwrite each other (CR 724.1a). An effect may give a
//!   player control of themselves (CR 724.9).
//! * "The first player controls the second player during the second player's next turn"
//!   (Cruel Entertainment): the controlling player is a target too.
//! * Word of Command controls a player for a limited duration (CR 724.2), specifies an
//!   action they must take and restricts the mana abilities they may activate meanwhile
//!   (CR 724.7).

use crate::ability::*;
use crate::decision::{Action, Answer, Decision};
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::object::Zone;
use crate::turn::Step;
use crate::types::*;
use smol_str::SmolStr;
use std::collections::BTreeMap;

/// For how long a player-controlling effect gives control of the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlSpan {
    /// "During that player's next turn" (CR 724.1).
    NextTurn,
    /// "During their next combat phase".
    NextCombatPhase,
    /// "Until [this spell] finishes resolving": while that object is on the stack.
    UntilResolved(ObjectId),
    /// "While that spell is resolving".
    WhileResolving(ObjectId),
}

/// A player-controlling effect.
#[derive(Clone, Debug)]
pub struct ControlEffect {
    /// The player who controls `player`.
    pub controller: PlayerId,
    /// The controlled player.
    pub player: PlayerId,
    /// When the effect was created (the last one created wins, CR 724.1a).
    pub timestamp: Timestamp,
    pub span: ControlSpan,
    /// "After that turn, that player takes an extra turn" (Emrakul, the Promised End).
    pub extra_turn_after: bool,
}

/// Player-controlling state, in `Game::player_control`.
#[derive(Clone, Debug, Default)]
pub struct PlayerControlState {
    /// Effects waiting for the affected player's next turn or combat phase (CR 724.1b).
    pub pending: Vec<ControlEffect>,
    /// Effects currently giving control of a player.
    pub active: Vec<ControlEffect>,
    /// While positive, each player makes their own decisions: decisions called for by the
    /// tournament rules (CR 724.5b).
    pub own_decisions: u32,
    /// The player searching their own library right now (for "while they're searching
    /// their libraries").
    pub searching: Vec<PlayerId>,
    /// A player who may activate only mana abilities of lands they control right now
    /// (Word of Command, CR 724.7).
    pub lands_only_mana: Option<PlayerId>,
    /// The card that player is playing then: the mana those abilities produce may be
    /// spent only to play it or to activate other mana abilities of lands they control.
    pub lands_only_card: Option<ObjectId>,
    /// The mana abilities that player has activated then, numbered, and whether any mana
    /// each produced has been spent: they may be activated "only if mana they produce is
    /// spent".
    pub activations: BTreeMap<u32, bool>,
    /// The number of the last such activation.
    pub last_activation: u32,
    /// The activation resolving right now, which the mana added is from (0: none).
    pub current_activation: u32,
}

/// `StaticEffect::Custom` name: "You control your opponents while they're searching
/// their libraries." (Opposition Agent, CR 724.2).
pub const CONTROL_WHILE_SEARCHING: &str = "control opponents while searching";
/// `Effect::Custom` prefix: "player control:<turn|combat>:<target slot>[:extra|:by<slot>]".
pub const CONTROL_EFFECT: &str = "player control:";
/// `Condition::Custom` name: "this spell's additional cost was paid" (an optional
/// additional cost of the spell whose ability this is was paid).
pub const ADDITIONAL_COST_PAID: &str = "this spell's additional cost was paid";
/// `Effect::Custom` prefix of Word of Command's instructions:
/// "word of command:<choose|control|play|play-lands|spell>:<target slot>".
pub const WORD_OF_COMMAND: &str = "word of command:";
/// The card chosen from the controlled player's hand.
pub const CHOSEN: Var = vars::USER + 723;
/// The spell the controlled player cast by playing that card.
pub const PLAYED_SPELL: Var = vars::USER + 724;

/// One of Word of Command's instructions for the player in target slot `slot`.
pub fn word_of_command(step: &str, slot: u8) -> Effect {
    Effect::Custom(SmolStr::new(format!("{WORD_OF_COMMAND}{step}:{slot}")))
}

/// The effect "you control the players in target slot `slot` during their next turn (or,
/// with `NextCombatPhase`, combat phase)".
pub fn control_effect(span: ControlSpan, slot: u8, extra_turn_after: bool) -> Effect {
    let span = match span {
        ControlSpan::NextCombatPhase => "combat",
        _ => "turn",
    };
    let extra = if extra_turn_after { ":extra" } else { "" };
    Effect::Custom(SmolStr::new(format!(
        "{CONTROL_EFFECT}{span}:{slot}{extra}"
    )))
}

/// The effect "the player in target slot `by` controls the player in target slot `slot`
/// during that player's next turn" (Cruel Entertainment).
pub fn control_effect_by(slot: u8, by: u8) -> Effect {
    Effect::Custom(SmolStr::new(format!("{CONTROL_EFFECT}turn:{slot}:by{by}")))
}

/// Parses a [`control_effect`] name: (span, slot, extra turn after).
pub fn parse_control_effect(name: &str) -> Option<(ControlSpan, u8, bool)> {
    let rest = name.strip_prefix(CONTROL_EFFECT)?;
    let mut parts = rest.split(':');
    let span = match parts.next()? {
        "turn" => ControlSpan::NextTurn,
        "combat" => ControlSpan::NextCombatPhase,
        _ => return None,
    };
    let slot = parts.next()?.parse().ok()?;
    let extra = parts.next() == Some("extra");
    Some((span, slot, extra))
}

/// The target slot of the controlling player of a [`control_effect_by`] name (`None`: the
/// ability's controller).
pub fn control_effect_by_slot(name: &str) -> Option<u8> {
    name.strip_prefix(CONTROL_EFFECT)?
        .split(':')
        .find_map(|p| p.strip_prefix("by")?.parse().ok())
}

/// `controller` gains control of `player` during `player`'s next turn or combat phase.
/// With shared team turns (Two-Headed Giant, Archenemy), the first player controls the
/// affected player's team (CR 805.8).
pub fn gain_control(
    g: &mut Game,
    controller: PlayerId,
    player: PlayerId,
    span: ControlSpan,
    extra_turn_after: bool,
) {
    let players = if g.uses_shared_team_turns() {
        g.team_members(player)
    } else {
        vec![player]
    };
    for p in players {
        let timestamp = g.new_timestamp();
        g.log(|_| format!("{controller} will control {p}"));
        g.player_control.pending.push(ControlEffect {
            controller,
            player: p,
            timestamp,
            span,
            extra_turn_after: extra_turn_after && p == player,
        });
    }
}

/// Starts the waiting effects of `span` for the players in `players`: of several
/// effects affecting the same player, the last one created is the one that works
/// (CR 724.1a); the others are overwritten.
fn start(g: &mut Game, players: &[PlayerId], span: ControlSpan) {
    for &p in players {
        let mine: Vec<ControlEffect> = g
            .player_control
            .pending
            .iter()
            .filter(|e| e.player == p && e.span == span)
            .cloned()
            .collect();
        if mine.is_empty() {
            continue;
        }
        g.player_control
            .pending
            .retain(|e| !(e.player == p && e.span == span));
        // "After that turn, that player takes an extra turn.": an effect overwritten by a
        // later one still gives its extra turn (Emrakul, the Promised End ruling: "If
        // multiple players have cast Emrakul and targeted the same player, each
        // ability's effect will create an extra turn.").
        for _ in mine.iter().filter(|e| e.extra_turn_after) {
            g.extra_turns.push(p);
        }
        let e = mine.into_iter().max_by_key(|e| e.timestamp).unwrap();
        g.log(|_| format!("{} controls {p}", e.controller));
        g.player_control.active.retain(|a| a.player != p);
        g.player_control.active.push(e);
    }
}

/// A turn began (hook in `Game::begin_turn`): control effects for the previous turn end
/// ("the effect doesn't end until the beginning of the next turn", CR 724.1), and the
/// waiting effects for the players taking this turn start (a skipped turn never begins,
/// so they keep waiting, CR 724.1b).
pub fn turn_began(g: &mut Game) {
    g.player_control.active.clear();
    let actives = g.active_players();
    start(g, &actives, ControlSpan::NextTurn);
}

/// A step began (hook in `Game::begin_step`): control during a combat phase starts as the
/// player's combat phase begins and ends when it's over.
pub fn step_began(g: &mut Game, step: Step) {
    // A step outside a combat phase, or the first step of another combat phase: the
    // controlled combat phase is over.
    if !step.is_combat() || step == Step::BeginningOfCombat {
        g.player_control
            .active
            .retain(|e| e.span != ControlSpan::NextCombatPhase);
    }
    if step == Step::BeginningOfCombat {
        let actives = g.active_players();
        start(g, &actives, ControlSpan::NextCombatPhase);
    }
}

/// The permanents whose "You control your opponents while they're searching their
/// libraries" applies to `p`, most recently entered last.
fn search_controller(g: &Game, p: PlayerId) -> Option<PlayerId> {
    if !g.player_control.searching.contains(&p) {
        return None;
    }
    g.statics
        .customs
        .iter()
        .filter(|(_, c, n)| {
            n.as_str() == CONTROL_WHILE_SEARCHING
                && g.are_opponents(*c, p)
                && g.player(*c).in_game()
        })
        .max_by_key(|(s, _, _)| g.obj(*s).statics_timestamp())
        .map(|(_, c, _)| *c)
}

/// Whether an active control effect applies now.
fn applies(g: &Game, e: &ControlEffect) -> bool {
    match e.span {
        ControlSpan::NextTurn | ControlSpan::NextCombatPhase => true,
        ControlSpan::UntilResolved(o) => g.is_live(o) && g.obj(o).zone == Zone::Stack,
        ControlSpan::WhileResolving(o) => {
            g.stack.last() == Some(&o) && g.turn.priority.is_none() && g.is_live(o)
        }
    }
}

/// The player who makes `p`'s decisions: the player controlling `p` (CR 724.5), or `p`.
pub fn decider(g: &Game, p: PlayerId) -> PlayerId {
    if g.player_control.own_decisions > 0 {
        return p;
    }
    // Opposition Agent: while they're searching their libraries.
    if let Some(c) = search_controller(g, p) {
        return c;
    }
    g.player_control
        .active
        .iter()
        .filter(|e| e.player == p && g.player(e.controller).in_game() && applies(g, e))
        .max_by_key(|e| e.timestamp)
        .map(|e| e.controller)
        .unwrap_or(p)
}

/// Whether `p` may activate the mana abilities of `source` now: while a player is
/// restricted to mana abilities of lands they control (Word of Command, CR 724.7), other
/// sources can't be used.
pub fn mana_source_allowed(g: &Game, p: PlayerId, source: ObjectId) -> bool {
    match g.player_control.lands_only_mana {
        Some(q) if q == p => {
            let o = g.obj(source);
            o.is(CardType::Land) && o.controller == p
        }
        _ => true,
    }
}

/// The spending restriction (CR 106.6) on mana `p` adds with a mana ability of `src` while
/// they're restricted to the mana abilities of their lands (Word of Command, CR 724.7):
/// that mana "is spent to activate other mana abilities of lands the player controls
/// and/or to play that card", so it can pay only for casting that card (the spell it is
/// now) or for a mana ability of a land they control.
pub fn lands_only_mana_restriction(
    g: &Game,
    p: PlayerId,
    src: ObjectId,
) -> Option<crate::mana::ManaRestriction> {
    use crate::ability::Filter;
    use crate::mana::{ManaRestriction, SpendFilter};
    if g.player_control.lands_only_mana != Some(p) {
        return None;
    }
    let o = g.try_obj(src)?;
    if !(o.is(CardType::Land) && o.controller == p) {
        return None;
    }
    Some(ManaRestriction::AnyOf(vec![
        // The card being played, followed onto the stack: mana its controller has the
        // player add just before it's cast (`choose_lands_to_tap`) pays for the spell
        // that card becomes (CR 400.7).
        ManaRestriction::CastSpell(SpendFilter::new(Filter::Custom(CARD_BEING_PLAYED.into()))),
        ManaRestriction::ActivateManaAbilityOf(SpendFilter::new(Filter::and(vec![
            Filter::Type(CardType::Land),
            Filter::ControlledBy(crate::ability::PlayerRel::You),
        ]))),
    ]))
}

/// `Filter::Custom`: the card Word of Command's player is playing (`lands_only_card`), or
/// the spell it has become.
const CARD_BEING_PLAYED: &str = "word of command:the card being played";

/// A mana ability `p` activated starts resolving: numbers it while each activation's mana
/// must be spent ([`PlayerControlState::activations`]). Returns the number of the one
/// resolving until now, to go back to.
pub fn begin_activation(g: &mut Game, p: PlayerId) -> u32 {
    let pc = &mut g.player_control;
    let outer = pc.current_activation;
    pc.current_activation = 0;
    if pc.lands_only_mana == Some(p) {
        pc.last_activation += 1;
        pc.current_activation = pc.last_activation;
        pc.activations.insert(pc.last_activation, false);
    }
    outer
}

/// Mana made by the numbered activation `activation` was spent.
pub fn note_mana_spent(g: &mut Game, activation: u32) {
    if let Some(spent) = g.player_control.activations.get_mut(&activation) {
        *spent = true;
    }
}

/// For each mana in `p`'s pool, the activation that made it if none of that activation's
/// mana has been spent yet and some must be, 0 otherwise. Empty if there are none.
pub fn unspent_activations(g: &Game, p: PlayerId) -> Vec<u32> {
    let pc = &g.player_control;
    if pc.lands_only_mana != Some(p) {
        return Vec::new();
    }
    let groups: Vec<u32> = g
        .player(p)
        .mana_pool
        .mana
        .iter()
        .map(|m| match pc.activations.get(&m.activation) {
            Some(false) => m.activation,
            _ => 0,
        })
        .collect();
    if groups.iter().all(|a| *a == 0) {
        return Vec::new();
    }
    groups
}

/// `controller` controls `player` for a limited duration, starting now.
fn control_now(g: &mut Game, controller: PlayerId, player: PlayerId, span: ControlSpan) {
    let timestamp = g.new_timestamp();
    g.player_control.active.push(ControlEffect {
        controller,
        player,
        timestamp,
        span,
        extra_turn_after: false,
    });
}

/// Word of Command's instructions (CR 724.2, 724.7): "Look at target opponent's hand and
/// choose a card from it. You control that player until Word of Command finishes
/// resolving. The player plays that card if able. While doing so, the player can activate
/// mana abilities only if they're from lands that player controls [...]. If the chosen
/// card is cast as a spell, you control the player while that spell is resolving."
fn word_of_command_step(g: &mut Game, step: &str, slot: u8, ctx: &mut Ctx) {
    let Some(p) = ctx
        .targets
        .get(slot as usize)
        .and_then(|v| v.iter().find_map(|e| e.player()))
    else {
        return;
    };
    match step {
        "choose" => {
            let hand = g.player(p).hand.clone();
            let chosen = g.ask_objects(
                ctx.controller,
                ctx.source,
                "Choose a card from that player's hand",
                hand,
                1,
                1,
            );
            ctx.set_var(CHOSEN, chosen.into_iter().map(Entity::Object).collect());
        }
        "control" => {
            if let Some(me) = ctx.stack_obj {
                control_now(g, ctx.controller, p, ControlSpan::UntilResolved(me));
            }
        }
        "play" | "play-lands" => {
            let before = g.player_control.lands_only_mana;
            let before_card = g.player_control.lands_only_card;
            let before_activations = std::mem::take(&mut g.player_control.activations);
            if step == "play-lands" {
                g.player_control.lands_only_mana = Some(p);
                g.player_control.lands_only_card = ctx
                    .vars
                    .get(&CHOSEN)
                    .and_then(|v| v.iter().find_map(|e| e.object()));
            }
            // The game before the first land the controller has the player tap, if any, and
            // the activations.
            let taps = match (step, g.player_control.lands_only_card) {
                ("play-lands", Some(card)) => choose_lands_to_tap(g, p, card, ctx),
                _ => None,
            };
            let play = Effect::PlayCard {
                who: PlayerRef::Player(p),
                what: Sel::Var(CHOSEN),
                free: false,
                optional: false,
            };
            g.exec(&play, ctx);
            // "The player plays that card if able": mana abilities the controller had them
            // activate that leave the card unable to be cast are, like those activated while
            // casting a spell that can't be completed, reversed with it (CR 601.2, 734.1:
            // "Each player may also reverse any legal mana abilities that player activated
            // while making the illegal play"), and the card is played with its cost paid
            // automatically. A mana ability may be activated "only if mana they produce is
            // spent" on another land's mana ability or the card: if none of an activation's
            // mana was spent, the play is reversed too, and redone without that activation.
            if let Some((snapshot, mut taps)) = taps {
                let is_spent = |g: &Game, t: &LandTap| {
                    g.player_control
                        .activations
                        .get(&t.activation)
                        .copied()
                        .unwrap_or(false)
                };
                while !(ctx.prev_happened && taps.iter().all(|t| is_spent(g, t))) {
                    // Fewer each time: one of them wasn't spent, or none is kept.
                    if ctx.prev_happened {
                        taps.retain(|t| is_spent(g, t));
                    } else {
                        taps.clear();
                    }
                    g.roll_back(snapshot.clone());
                    let hint = g.mana_hint.replace(vec![]);
                    for t in taps.iter_mut() {
                        t.activation = match g.activate_ability(p, t.land, t.ability) {
                            Ok(_) => g.player_control.last_activation,
                            Err(_) => 0,
                        };
                    }
                    g.mana_hint = hint;
                    g.exec(&play, ctx);
                    if taps.is_empty() {
                        break;
                    }
                }
            }
            g.player_control.activations = before_activations;
            g.player_control.lands_only_mana = before;
            g.player_control.lands_only_card = before_card;
            // The spell it was cast as, if it was.
            let chosen: Vec<ObjectId> = ctx
                .vars
                .get(&CHOSEN)
                .map(|v| v.iter().filter_map(|e| e.object()).collect())
                .unwrap_or_default();
            let spell = chosen
                .iter()
                .map(|c| g.current(*c))
                .find(|s| g.is_live(*s) && g.obj(*s).zone == Zone::Stack);
            if let Some(s) = spell {
                ctx.set_var(PLAYED_SPELL, vec![Entity::Object(s)]);
            }
        }
        "spell" => {
            let spell = ctx
                .vars
                .get(&PLAYED_SPELL)
                .and_then(|v| v.iter().find_map(|e| e.object()));
            if let Some(s) = spell {
                control_now(g, ctx.controller, p, ControlSpan::WhileResolving(s));
            }
        }
        _ => {}
    }
}

/// Word of Command's controller chooses which of the player's lands are tapped to pay for
/// the card, and which of a land's mana abilities is activated (its ruling: "You do get
/// to choose which lands get tapped. You can make them choose an optional mana generating
/// ability of the land that they tap, such as making them tap and sacrifice the land
/// instead of just tap it."). The player has a chance to activate mana abilities as the
/// card is cast (CR 601.2g, 605.3a), and their decisions are made by the player who
/// controls them (CR 724.5): before the card is played, the controller picks lands one at
/// a time (none: the rest is paid automatically, as for any spell, register
/// `automatic-mana-payment`), each activation restricted as Word of Command says
/// (`lands_only_mana_restriction`). A land is played without mana: nothing is asked.
/// Each activation's mana must be spent (one mana of it is enough), so a land isn't offered
/// once the mana of those already tapped is all the card and the other lands' mana abilities
/// could take ([`could_be_spent`]).
/// Returns the game as it was before the first activation, if there was one, and the
/// activations, for reversing them if the card then can't be cast or the mana of some
/// isn't spent (`word_of_command_step`).
fn choose_lands_to_tap(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
    ctx: &Ctx,
) -> Option<(Game, Vec<LandTap>)> {
    if g.obj(card).chars.is_land() {
        return None;
    }
    let most = crate::casting::most_mana_to_cast(g, p, card);
    let mut before_taps: Option<Game> = None;
    let mut taps: Vec<LandTap> = Vec::new();
    let prev_hint = g.mana_hint.replace(vec![]);
    // Each activation taps or sacrifices a land, or uses up an ability: bounded anyway.
    for _ in 0..64 {
        if g.dirty {
            g.recompute();
        }
        let usable = |g: &Game, perm: ObjectId| -> Vec<Ability> {
            g.obj(perm)
                .chars
                .abilities
                .iter()
                .filter(|a| match &a.kind {
                    AbilityKind::Activated(act) => {
                        act.is_mana_ability && g.can_activate(p, perm, a, act)
                    }
                    _ => false,
                })
                .cloned()
                .collect()
        };
        let all: Vec<(ObjectId, Vec<Ability>)> = g
            .permanents()
            .filter(|o| o.controller == p && o.chars.is_land())
            .map(|o| o.id)
            .filter(|l| mana_source_allowed(g, p, *l))
            .map(|l| (l, usable(g, l)))
            .collect();
        // Each land with its abilities whose mana could be spent.
        let mut choices: Vec<(ObjectId, Vec<Ability>)> = all
            .iter()
            .map(|(l, abilities)| {
                let mut v = abilities.clone();
                v.retain(|a| could_be_spent(g, most, *l, a, &all));
                (*l, v)
            })
            .collect();
        choices.retain(|(_, v)| !v.is_empty());
        let lands: Vec<ObjectId> = choices.iter().map(|(l, _)| *l).collect();
        if lands.is_empty() {
            break;
        }
        let Some(land) = g
            .ask_objects(
                p,
                ctx.source,
                "Choose a land to tap for mana (none: pay the rest automatically)",
                lands,
                0,
                1,
            )
            .first()
            .copied()
        else {
            break;
        };
        let Some(i) = choices.iter().position(|(l, _)| *l == land) else {
            break;
        };
        let abilities = choices.swap_remove(i).1;
        let i = if abilities.len() == 1 {
            0
        } else {
            g.ask_option(
                p,
                Some(land),
                "Choose a mana ability to activate",
                abilities.iter().map(|a| a.text.clone()).collect(),
            )
            .min(abilities.len() - 1)
        };
        if before_taps.is_none() {
            let mut snapshot = g.clone();
            snapshot.mana_hint = prev_hint.clone();
            before_taps = Some(snapshot);
        }
        if g.activate_ability(p, land, abilities[i].uid).is_err() {
            break;
        }
        taps.push(LandTap {
            land,
            ability: abilities[i].uid,
            activation: g.player_control.last_activation,
        });
    }
    g.mana_hint = prev_hint;
    before_taps.map(|snapshot| (snapshot, taps))
}

/// A mana ability of a land Word of Command's controller has the player activate.
struct LandTap {
    land: ObjectId,
    ability: u64,
    /// Its number in [`PlayerControlState::activations`].
    activation: u32,
}

/// Whether mana made by activating `a` of `land` could still be spent, along with mana of
/// each activation whose mana hasn't been: on casting the card, which takes `most` mana
/// (`None`: no bound known), or on the other `lands`' mana abilities, each of which takes its
/// cost and leaves one more activation whose mana must be spent. Goes by how much mana,
/// not by its type.
fn could_be_spent(
    g: &Game,
    most: Option<u32>,
    land: ObjectId,
    a: &Ability,
    lands: &[(ObjectId, Vec<Ability>)],
) -> bool {
    let Some(most) = most else {
        return true;
    };
    // Only the card can take mana of the last one activated.
    if most == 0 {
        return false;
    }
    let takes = |a: &Ability| match &a.kind {
        AbilityKind::Activated(act) => {
            act.cost.mana.as_ref().map_or(0, |m| m.symbol_mana()) as usize
        }
        _ => 0,
    };
    let unspent = g
        .player_control
        .activations
        .values()
        .filter(|spent| !**spent)
        .count();
    let others: usize = lands
        .iter()
        .filter(|(l, _)| *l != land)
        .map(|(_, v)| v.iter().map(&takes).max().unwrap_or(0).saturating_sub(1))
        .sum();
    unspent.saturating_sub(takes(a)) < most as usize + others
}

/// Whether `p` is controlled by another player.
pub fn is_controlled(g: &Game, p: PlayerId) -> bool {
    decider(g, p) != p
}

/// The decision as it's presented to the player controlling the player it's for: that
/// player can't be made to concede (CR 724.6), and cards outside the game aren't visible
/// to the controller (CR 724.4).
pub fn for_controller(g: &Game, decision: Decision) -> Decision {
    match decision {
        Decision::Priority { actions } => Decision::Priority {
            actions: actions
                .into_iter()
                .filter(|a| !matches!(a, Action::Concede))
                .collect(),
        },
        Decision::ChooseEntities {
            source,
            prompt,
            candidates,
            min,
            max,
        } => {
            let visible: Vec<Entity> = candidates
                .into_iter()
                .filter(|e| !is_outside_the_game(g, *e))
                .collect();
            let n = visible.len() as u32;
            Decision::ChooseEntities {
                source,
                prompt,
                candidates: visible,
                min: min.min(n),
                max: max.min(n),
            }
        }
        d => d,
    }
}

/// Checks the controller's answer for the controlled player: making them concede isn't
/// allowed (CR 724.6), so such an answer is ignored.
pub fn check_answer(answer: Answer) -> Answer {
    match answer {
        Answer::Action(Action::Concede) => Answer::Default,
        a => a,
    }
}

fn is_outside_the_game(g: &Game, e: Entity) -> bool {
    matches!(e, Entity::Object(o) if matches!(g.obj(o).zone, Zone::Outside(_)))
}

/// Removes the cards outside the game from what `p` may choose while `p` is controlled
/// by another player: "If an effect instructs that player to choose a card from outside
/// the game, you can't have that player choose any card" (CR 724.4).
pub fn visible_choices(g: &Game, p: PlayerId, candidates: &mut Vec<ObjectId>) {
    if is_controlled(g, p) {
        candidates.retain(|o| !matches!(g.obj(*o).zone, Zone::Outside(_)));
    }
}

/// Whether `viewer` may see the object `id`: what a player may look at is also visible
/// to the player controlling them, except cards outside the game (CR 724.4).
pub fn can_see(g: &Game, viewer: PlayerId, id: ObjectId) -> bool {
    if crate::facedown::can_look_at(g, viewer, id) {
        return true;
    }
    if matches!(g.obj(id).zone, Zone::Outside(_)) {
        return g.obj(id).owner == viewer;
    }
    g.players.iter().any(|q| {
        q.id != viewer && decider(g, q.id) == viewer && crate::facedown::can_look_at(g, q.id, id)
    })
}

/// Runs `f` with each player making their own decisions: for decisions called for by the
/// tournament rules, which the controller of a player can't make (CR 724.5b).
pub fn own_decisions<T>(g: &mut Game, f: impl FnOnce(&mut Game) -> T) -> T {
    g.player_control.own_decisions += 1;
    let r = f(g);
    g.player_control.own_decisions -= 1;
    r
}

/// Runs `f` while `p` searches their own library.
pub fn while_searching<T>(g: &mut Game, p: PlayerId, f: impl FnOnce(&mut Game) -> T) -> T {
    g.player_control.searching.push(p);
    let r = f(g);
    g.player_control.searching.pop();
    r
}

/// The names of the optional additional costs the spell `spell`'s own text offers
/// (CR 601.2b).
fn own_optional_costs(g: &Game, spell: ObjectId) -> Vec<SmolStr> {
    g.obj(spell)
        .chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            AbilityKind::Static(s) => match &s.effect {
                StaticEffect::CostModifier(CostModifier {
                    applies_to: CostTarget::ThisSpell,
                    change: CostChange::OptionalAdditionalCost { name, .. },
                    ..
                }) => Some(name.clone()),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

struct PlayerControlRules;

impl KeywordRules for PlayerControlRules {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }

    fn custom_filter(&self, g: &Game, name: &str, id: ObjectId, _ctx: &Ctx) -> Option<bool> {
        (name == CARD_BEING_PLAYED).then(|| {
            g.player_control
                .lands_only_card
                .is_some_and(|c| g.current(c) == id)
        })
    }
    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if let Some(rest) = name.strip_prefix(WORD_OF_COMMAND) {
            if let Some((step, slot)) = rest.split_once(':') {
                if let Ok(slot) = slot.parse::<u8>() {
                    word_of_command_step(g, step, slot, ctx);
                }
            }
            return true;
        }
        let Some((span, slot, extra)) = parse_control_effect(name) else {
            return false;
        };
        let players_in = |slot: u8| -> Vec<PlayerId> {
            ctx.targets
                .get(slot as usize)
                .map(|v| v.iter().filter_map(|e| e.player()).collect())
                .unwrap_or_default()
        };
        let players = players_in(slot);
        // "The first player controls the second player ...": the controller is a target
        // (nobody gains control if that target is no longer legal, CR 608.2b).
        let controller = match control_effect_by_slot(name) {
            Some(by) => match players_in(by).first() {
                Some(c) => *c,
                None => return true,
            },
            None => ctx.controller,
        };
        for p in players {
            gain_control(g, controller, p, span, extra);
        }
        true
    }

    fn added_mana_restriction(
        &self,
        g: &Game,
        p: PlayerId,
        src: ObjectId,
    ) -> Option<crate::mana::ManaRestriction> {
        lands_only_mana_restriction(g, p, src)
    }

    fn custom_condition(&self, g: &Game, name: &str, ctx: &Ctx) -> Option<bool> {
        if name != ADDITIONAL_COST_PAID {
            return None;
        }
        // One of the spell's own optional additional costs ("As an additional cost to
        // cast this spell, you may ...") was paid; alternative costs such as flashback
        // don't count.
        let own = ctx
            .source
            .map(|s| own_optional_costs(g, s))
            .unwrap_or_default();
        let paid = g
            .cast_info(ctx)
            .is_some_and(|c| c.paid.iter().any(|p| own.contains(p)));
        Some(paid)
    }
}

inventory::submit! { KeywordRegistration(&PlayerControlRules) }
