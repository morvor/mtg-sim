//! Drawing cards (CR 121): limits on the number of cards drawn (CR 121.2b, 121.3), the
//! order in which several players draw (CR 121.2c, 121.2d), and replacement effects that
//! refer to the number of cards drawn (CR 121.2a, 616.1g).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::object::Characteristics;
use crate::object::EventInfo;
use crate::object::Zone;
use crate::replacement::ReplKey;
use crate::types::*;

/// The cards a draw instruction drew, including those drawn because a replacement effect
/// replaced one of its draws ("draw two cards instead"): "each opponent who drew a card
/// this way" counts a player whose draw was replaced so (Cut a Deal rulings). A player drew
/// this way those of the cards they own: a card another player drew instead ("that player
/// skips that draw and you draw a card") is the other player's. The instruction's own
/// draws, on which its later instructions act, are `vars::REVEALED` (CR 614.11b).
pub const DRAWN_THIS_WAY: Var = vars::USER + 6061;

/// "For each card drawn this way", "the number of cards drawn this way": how many cards the
/// latest draw instruction drew, whoever drew them (interpretation
/// `cards-drawn-this-way-whoever-drew-them`).
pub fn drawn_this_way() -> Value {
    Value::CountSel(Box::new(Sel::Var(DRAWN_THIS_WAY)))
}

/// "The number of cards they drew this way", "if you don't draw a card this way": how many of
/// the cards the latest draw instruction drew were drawn by `who`.
pub fn drew_this_way(who: PlayerRel) -> Value {
    Value::CountSel(Box::new(Sel::Matching(
        Box::new(Sel::Var(DRAWN_THIS_WAY)),
        Filter::OwnedBy(who),
    )))
}

/// Whose draws `v` counts, if it's [`drew_this_way`].
pub fn as_drew_this_way(v: &Value) -> Option<PlayerRel> {
    let Value::CountSel(s) = v else { return None };
    match s.as_ref() {
        Sel::Matching(drawn, Filter::OwnedBy(who)) => {
            matches!(drawn.as_ref(), Sel::Var(v) if *v == DRAWN_THIS_WAY).then_some(*who)
        }
        _ => None,
    }
}

/// Whether an instruction only starts the record of the cards drawn this way afresh, before one
/// that may not draw any: nothing a card says.
pub(crate) fn starts_afresh(e: &Effect) -> bool {
    matches!(e, Effect::Store { var, sel: Sel::None } if *var == DRAWN_THIS_WAY)
}

/// How many more cards `p` may draw this turn because of effects that say a player can't
/// draw more than N cards each turn (or can't draw cards at all). `None`: no limit.
pub fn draws_left(g: &Game, p: PlayerId) -> Option<u32> {
    let drawn = g.history.cards_drawn.get(&p).copied().unwrap_or(0);
    let limit = |r: &Restriction, ctx: &Ctx| match r {
        Restriction::MaxDrawsPerTurn(pf, n) if g.player_filter_matches(pf, p, ctx) => Some(*n),
        _ => None,
    };
    g.statics
        .restrictions
        .iter()
        .filter_map(|(s, c, r)| limit(r, &Ctx::new(Some(*s), *c)))
        .chain(
            g.rule_effects
                .iter()
                .filter_map(|e| limit(&e.restriction, &Ctx::new(e.source, e.controller))),
        )
        .min()
        .map(|n| n.saturating_sub(drawn))
}

/// The order in which players perform their draws when several players are instructed to
/// draw: the active player first, then each other player in turn order (CR 121.2c). With
/// shared team turns, each player on the active team draws first (CR 121.2d, 805.6a).
pub fn draw_order(g: &Game, mut players: Vec<PlayerId>) -> Vec<PlayerId> {
    let apnap = g.apnap();
    let active_team = g.player(g.turn.active).team;
    let shared = crate::combat::shared_team_turns(g);
    players.sort_by_key(|p| {
        let team_rank = if shared && g.player(*p).team != active_team {
            1
        } else {
            0
        };
        (
            team_rank,
            apnap.iter().position(|x| x == p).unwrap_or(usize::MAX),
        )
    });
    players.dedup();
    players
}

/// How many times each player is named in "you and [player] each draw ..." (a group of
/// players each named by "you" or by a reference: "you and that player", "you and the
/// controller of those creatures"). A player named twice is given one instruction to do it
/// twice over: to draw twice that many cards ("you and that player each draw that many
/// cards" when that player is you: Diviner Spirit ruling), or to gain twice that much life
/// as one event (Angel of Destiny ruling); interpretation `player-named-twice-draws-twice`.
/// `None` for any other group of players ("each player"), each of whom is named once.
pub fn times_named(g: &Game, who: &PlayerRef, ctx: &Ctx) -> Option<Vec<(PlayerId, u32)>> {
    let PlayerRef::Each(PlayerFilter::Or(fs)) = who else {
        return None;
    };
    let mut out: Vec<(PlayerId, u32)> = Vec::new();
    for f in fs {
        let r = match f {
            PlayerFilter::You => PlayerRef::You,
            PlayerFilter::Ref(r) => (**r).clone(),
            _ => return None,
        };
        for p in g.eval_players(&r, ctx) {
            match out.iter_mut().find(|(q, _)| *q == p) {
                Some((_, n)) => *n += 1,
                None => out.push((p, 1)),
            }
        }
    }
    Some(out)
}

/// How many times `p` is named, from [`times_named`]'s result (once if it isn't a group of
/// single players).
pub fn times_of(times: &Option<Vec<(PlayerId, u32)>>, p: PlayerId) -> u32 {
    times
        .as_ref()
        .and_then(|v| v.iter().find(|(q, _)| *q == p))
        .map_or(1, |(_, t)| *t)
}

/// Whether an effect instructs a player to draw cards.
pub fn draws_cards(e: &Effect) -> bool {
    match e {
        Effect::Draw { .. } => true,
        Effect::Seq(v) => v.iter().any(draws_cards),
        Effect::If {
            then, otherwise, ..
        } => draws_cards(then) || draws_cards(otherwise),
        Effect::RepeatProcess { body } => draws_cards(body),
        Effect::May { effect, .. }
        | Effect::Repeat { effect, .. }
        | Effect::AsPlayer { effect, .. } => draws_cards(effect),
        Effect::ForEach { effect, .. }
        | Effect::ForEachPlayer { effect, .. }
        | Effect::InTurnOrder { effect, .. } => draws_cards(effect),
        _ => false,
    }
}

/// The instructions of `e` before the first one that draws cards, if there are any, and the
/// rest (CR 121.7: an event's parts that aren't card draws happen before the card draws a
/// replacement effect makes).
pub fn split_at_draws(e: Effect) -> (Option<Effect>, Effect) {
    let Effect::Seq(mut v) = e else {
        return (None, e);
    };
    let Some(i) = v.iter().position(draws_cards) else {
        return (None, Effect::Seq(v));
    };
    let mut rest = v.split_off(i);
    let (first, inner) = split_at_draws(std::mem::replace(&mut rest[0], Effect::Noop));
    rest[0] = inner;
    v.extend(first);
    ((!v.is_empty()).then_some(Effect::Seq(v)), Effect::Seq(rest))
}

/// What an instruction to do something to one or more objects does it to (for `Attach`,
/// what's attached and what to).
fn acted_on(e: &Effect) -> [Option<&Sel>; 2] {
    match e {
        Effect::Move { what, .. }
        | Effect::Exile { what, .. }
        | Effect::Store { sel: what, .. }
        | Effect::AddCounters { what, .. }
        | Effect::RemoveCounters { what, .. }
        | Effect::TurnFaceUp { what }
        | Effect::PutSticker { what, .. }
        | Effect::CopyCard { what, .. }
        | Effect::CreateTokenCopy { of: what, .. }
        | Effect::BecomeCopy { of: what, .. }
        | Effect::BecomeCopyExcept { of: what, .. } => [Some(what), None],
        Effect::Attach { what, to } => [Some(what), Some(to)],
        _ => [None, None],
    }
}

/// The players a "you may" leaves its first choice of a player to ([`possible_first_choice`]),
/// for the effect that asks for it (`choices::choose`).
pub const PLAYERS_LEFT: Var = vars::USER + 6062;

/// The instructions `e` of a "you may" the player chose to do, whose first choice (of an
/// object or a player) offers only what the rest can be done with, as a player can't choose
/// an impossible option (CR 608.2d): an Equipment some Samurai can have attached
/// (Gilgamesh, Master-at-Arms), an opponent some Curse can be attached to (Lynde, Cheerful
/// Tormentor). None when there's no such choice to narrow; players are left in
/// [`PLAYERS_LEFT`].
pub(crate) fn possible_first_choice(g: &Game, e: &Effect, ctx: &mut Ctx) -> Option<Effect> {
    let Effect::Seq(v) = e else {
        return None;
    };
    let (first, rest) = v.split_first()?;
    match first {
        Effect::Store {
            var,
            sel:
                Sel::Choose {
                    chooser,
                    filter,
                    count: count @ Value::Const(1),
                    up_to: false,
                    store,
                },
        } => {
            let all = g.objects_matching(filter, ctx);
            let left: Vec<ObjectId> = (all.iter().copied())
                .filter(|o| {
                    let mut ctx = ctx.clone();
                    ctx.vars.insert(*var, vec![Entity::Object(*o)]);
                    in_order(g, rest, &ctx)
                })
                .collect();
            if left.is_empty() || left.len() == all.len() {
                return None;
            }
            let mut v = v.clone();
            v[0] = Effect::Store {
                var: *var,
                sel: Sel::Choose {
                    chooser: chooser.clone(),
                    filter: Filter::and(vec![filter.clone(), Filter::Objects(left)]),
                    count: count.clone(),
                    up_to: false,
                    store: *store,
                },
            };
            Some(Effect::Seq(v))
        }
        Effect::Choose {
            who,
            kind: kind @ (ChoiceKind::Opponent | ChoiceKind::Player),
        } => {
            let left = players_possible(g, who, kind, rest, ctx);
            ctx.vars
                .insert(PLAYERS_LEFT, left.into_iter().map(Entity::Player).collect());
            None
        }
        _ => None,
    }
}

/// The players that can be chosen (`Effect::Choose` of `who` and `kind`) for the
/// instructions `rest` to be possible.
fn players_possible(
    g: &Game,
    who: &PlayerRef,
    kind: &ChoiceKind,
    rest: &[Effect],
    ctx: &Ctx,
) -> Vec<PlayerId> {
    let chooser = g.eval_player(who, ctx).unwrap_or(ctx.controller);
    let among = match kind {
        ChoiceKind::Opponent => g.opponents(chooser),
        _ => g.players_in_game(),
    };
    let possible = |p: &PlayerId| {
        let mut ctx = ctx.clone();
        ctx.chosen_player = Some(*p);
        in_order(g, rest, &ctx)
    };
    among.into_iter().filter(possible).collect()
}

/// Whether the instructions `v` can be performed one after the other ([`can_choose`]), for
/// at least one way to make the choices among them: "attach a Curse attached to you to one
/// of your opponents" needs a Curse that can be attached to one of them.
fn in_order(g: &Game, v: &[Effect], ctx: &Ctx) -> bool {
    let Some((first, rest)) = v.split_first() else {
        return true;
    };
    // (A life gain that's one part of what's offered "simply has no effect", Leyline of
    // Punishment's rulings; nor does the untapping of "you may untap it and remove it from
    // combat", Gustcloak Harrier, for a creature that's untapped already, a counter put on
    // what can't have it, or the transforming of "you may remove those counters and transform
    // it", Primal Amulet, for a copy of it. What an "if" among them will do isn't known yet.)
    let may_do_nothing = match first {
        Effect::GainLife { .. }
        | Effect::Tap { .. }
        | Effect::Untap { .. }
        | Effect::Transform { .. }
        | Effect::KeywordAction {
            action: KeywordAction::Convert,
            ..
        }
        | Effect::If { .. } => true,
        Effect::AddCounters { what, .. } => !matches!(what, Sel::Choose { .. }),
        Effect::MoveCounters { .. }
        | Effect::PutCountersOf { .. }
        | Effect::PutEventCounters { .. } => true,
        _ => false,
    };
    if !may_do_nothing && !can_choose(g, first, ctx) {
        return false;
    }
    // What the later instructions call "it" or "them".
    let with = |var: Var, found: Vec<Entity>| {
        let mut ctx = ctx.clone();
        ctx.vars.insert(var, found);
        in_order(g, rest, &ctx)
    };
    match first {
        Effect::Store {
            var,
            sel:
                Sel::Choose {
                    filter,
                    count: Value::Const(1),
                    up_to: false,
                    ..
                },
        } => g
            .objects_matching(filter, ctx)
            .into_iter()
            .any(|o| with(*var, vec![Entity::Object(o)])),
        Effect::Store { var, sel } if !matches!(sel, Sel::Choose { .. }) => {
            with(*var, g.eval_sel(sel, ctx))
        }
        Effect::Choose {
            who,
            kind: kind @ (ChoiceKind::Opponent | ChoiceKind::Player),
        } => !players_possible(g, who, kind, rest, ctx).is_empty(),
        // What the revealed hand allows isn't known before it's revealed ("you may have
        // target player reveal their hand. If you do, choose a nonland card from it").
        Effect::RevealHand { .. } => true,
        _ => in_order(g, rest, ctx),
    }
}

/// Whether the permanent can become untapped: it's tapped (CR 701.26b), and nothing says that
/// it can't (Blossombind ruling). One whose untapping a stun counter replaces still can be
/// untapped, as far as a cost is concerned (CR 122.1d; Stall for Time ruling).
pub(crate) fn could_untap(g: &Game, o: ObjectId) -> bool {
    let x = g.obj(o);
    x.tapped && !x.phased_out && !crate::prohibitions::object_cant(g, o, ObjectAction::Untapped)
}

/// The objects and players an instruction does something to that are still there (or that it can
/// find where the event or an earlier instruction moved them, CR 400.7e, 400.7j), if which those
/// are is settled before it's carried out: a target, this object, one the text spoke of before.
/// (Not for an object that is entering the battlefield, which isn't there yet.)
fn settled(g: &Game, what: &Sel, ctx: &Ctx) -> Option<Vec<Entity>> {
    let named = matches!(
        what,
        Sel::Target(_) | Sel::This | Sel::AttachedTo | Sel::TriggerObject | Sel::TriggerOtherObject
    ) || matches!(what, Sel::Var(v) if ctx.vars.contains_key(v));
    let named = (named && ctx.entering.is_none()).then(|| g.eval_sel(what, ctx))?;
    let followed = named
        .into_iter()
        .map(|x| g.follow_zone_change_trigger_object(x, ctx))
        .collect();
    Some(g.all_present_entities(g.found_after_moves(followed, ctx)))
}

/// Whether the instruction `e` to tap or untap certain permanents ("tap or untap target
/// permanent", "untap this creature") can be carried out for any of them: only an untapped
/// permanent can be tapped, and only a tapped one untapped (CR 701.26a–b; [`could_untap`]).
/// `None` if it's another instruction, or if which permanents isn't settled yet.
pub(crate) fn can_tap_or_untap(g: &Game, e: &Effect, ctx: &Ctx) -> Option<bool> {
    let (what, tap) = match e {
        Effect::Tap { what } => (what, true),
        Effect::Untap { what } => (what, false),
        _ => return None,
    };
    let able = |o: ObjectId| match tap {
        true => {
            let x = g.obj(o);
            x.zone == Zone::Battlefield && !x.tapped && !x.phased_out
        }
        false => could_untap(g, o),
    };
    let there = settled(g, what, ctx)?;
    Some(there.into_iter().filter_map(|x| x.object()).any(able))
}

/// Whether the instruction to transform or convert `what` would do that to any of them
/// ([`crate::transform_rules::would_transform`]). `None` if which permanents isn't settled yet.
pub(crate) fn can_transform_any(g: &Game, what: &Sel, ctx: &Ctx) -> Option<bool> {
    let able = |o: ObjectId| crate::transform_rules::would_transform(g, o, ctx);
    let there = settled(g, what, ctx)?;
    Some(there.into_iter().filter_map(|x| x.object()).any(able))
}

/// Whether the instruction `e` to put or move counters onto certain objects or players can put
/// one on any of them: not on one that "can't have counters put on it" (Blossombind, Solemnity), and
/// none can be moved from an object that has none or is gone (CR 122.5). `None` if it's another
/// instruction, or if which objects isn't settled yet.
pub(crate) fn can_put_counters(g: &Game, e: &Effect, ctx: &Ctx) -> Option<bool> {
    let able = |x: &Entity, kind: &str| !crate::counter_rules::counters_prevented_on(g, *x, kind);
    // Of that kind, or of the kinds on the object the instruction speaks of.
    let kinds = |kind: &Option<CounterKind>, on: Option<ObjectId>| -> Option<Vec<CounterKind>> {
        if kind.is_some() {
            return Some(kind.iter().cloned().collect());
        }
        let there = g.obj(on?).counters.iter().filter(|(_, n)| **n > 0);
        Some(there.map(|(k, _)| k.clone()).collect())
    };
    match e {
        Effect::AddCounters { what, kind, .. }
        | Effect::DistributeCounters {
            among: what, kind, ..
        } => {
            let on = match what {
                // "On each creature you control", if there are any.
                Sel::All(_) => Some(g.eval_sel(what, ctx)).filter(|v| !v.is_empty()),
                _ => settled(g, what, ctx),
            };
            Some(on?.iter().any(|x| able(x, kind)))
        }
        // "You may move a +1/+1 counter from this creature onto it" (graft).
        Effect::MoveCounters { from, to, kind, n } => {
            let (from, to) = (settled(g, from, ctx)?, settled(g, to, ctx)?);
            let from = from.first().and_then(|x| x.object());
            let (Some(from), Some(&to)) = (from, to.first()) else {
                return Some(false);
            };
            let can = |k: &CounterKind| crate::counter_rules::can_move_counter(g, from, to, k);
            let kinds = kinds(kind, Some(from))?;
            // "You may move all counters from The Ozolith onto target creature": all or none
            // of them, so each kind must be movable (its ruling; register
            // `moving-all-counters-needs-each-to-be-movable`).
            let all = kind.is_none() && n.is_none();
            Some(match all {
                true => !kinds.is_empty() && kinds.iter().all(can),
                false => kinds.iter().any(can),
            })
        }
        // "You may put its +1/+1 counters on target artifact creature" (modular).
        Effect::PutCountersOf { from, to, kind } => {
            let from = g.eval_sel(from, ctx).into_iter().find_map(|x| x.object());
            let (kinds, to) = (kinds(kind, from)?, settled(g, to, ctx)?);
            Some(to.iter().any(|x| kinds.iter().any(|k| able(x, k))))
        }
        // "You may put the same number and kind of counters on Captain Marvel."
        Effect::PutEventCounters { to, .. } => {
            let (kinds, to) = (&ctx.event.as_ref()?.counters, settled(g, to, ctx)?);
            Some(to.iter().any(|x| kinds.iter().any(|(k, _)| able(x, k))))
        }
        // "You may get {E}{E}" (Synth Eradicator).
        Effect::AddPlayerCounters { who, kind, .. } => {
            let players = g.eval_players(who, ctx);
            Some(players.into_iter().any(|p| able(&Entity::Player(p), kind)))
        }
        // "You may distribute five +1/+1 counters among any number of target creatures" (Jugan).
        Effect::Custom(name) => crate::counter_rules::divided_counters_possible(g, name, ctx),
        _ => None,
    }
}

/// Whether a player may choose to have `e` performed (a "you may draw" choice, or a cost
/// that includes drawing cards): not if it would have a player draw more cards than an
/// effect lets them draw — including any card at all for a player who can't draw cards
/// (CR 121.2b, 121.3, 121.3a). A player with no cards in their library may still choose
/// to draw (CR 121.3). The same goes for the other actions a player can't choose unless
/// they can perform them in full (CR 118.3, 118.12, 608.2d): milling, discarding,
/// sacrificing, exiling or moving chosen cards, beholding, putting or removing counters.
pub fn can_choose(g: &Game, e: &Effect, ctx: &Ctx) -> bool {
    // Doing something to N objects the player chooses ("put two cards your opponents own
    // from exile into their owners' graveyards", "put a -1/-1 counter on a creature you
    // control", "turn a face-down creature you control face up") needs N to choose from: as
    // a permanent enters, not those entering or leaving with it (CR 614.13a).
    let free = |o: &ObjectId| !crate::zones::changing_zones_with_entering(g, *o);
    let enough = |s: &Sel| match s {
        Sel::Choose {
            filter,
            count,
            up_to: false,
            ..
        } => {
            let there = g.objects_matching(filter, ctx);
            there.iter().filter(|o| free(o)).count() as i64 >= g.eval_value(count, ctx)
        }
        _ => true,
    };
    if !acted_on(e).into_iter().flatten().all(enough) {
        return false;
    }
    // "You may put a +1/+1 counter on this creature" (Algae Gharial) isn't offered if it can't
    // have counters put on it ("that player can't choose to do so", Blossombind ruling).
    if let Some(able) = can_put_counters(g, e, ctx) {
        return able;
    }
    match e {
        Effect::Draw { who, n } => {
            let n = g.eval_value(n, ctx).max(0) as u32;
            n == 0
                || g.eval_players(who, ctx)
                    .into_iter()
                    .all(|p| draws_left(g, p).is_none_or(|left| n <= left))
        }
        // "You may move any number of +1/+1 counters from this creature onto other creatures":
        // while there's one of them for which something can be done.
        Effect::ForEach {
            sel: sel @ Sel::All(_),
            var,
            effect,
        } => {
            let there = g.eval_sel(sel, ctx);
            let able = |x: &Entity| {
                let mut ctx = ctx.clone();
                ctx.vars.insert(*var, vec![*x]);
                !crate::impossible_options::impossible(g, effect, &ctx)
            };
            there.is_empty() || there.iter().any(able)
        }
        // (Nor a series in which there's nothing that can be done.)
        Effect::Seq(v) => in_order(g, v, ctx) && !crate::impossible_options::impossible(g, e, ctx),
        Effect::ChooseOne { options, .. } => options.iter().any(|(label, e)| {
            can_choose(g, e, ctx) && !crate::impossible_options::is_impossible(g, label, e, ctx)
        }),
        // What is offered as things are now: "put a doom counter on this artifact or remove one
        // from it" is a choice only while it has one (Lavabrink Floodgates), and "you may destroy
        // target creature if it's tapped" offers nothing for an untapped one ("the ability does
        // nothing", Deathbringer Liege ruling).
        Effect::If {
            cond,
            then,
            otherwise,
        } => match g.eval_cond(cond, ctx) {
            true => can_choose(g, then, ctx),
            false => !matches!(**otherwise, Effect::Noop) && can_choose(g, otherwise, ctx),
        },
        // CR 608.2d: a player can't choose an impossible option. "You may look at (reveal)
        // the top card of your library" with no card there can't be chosen, so "if you do"
        // is false (Counterbalance with an empty library).
        Effect::Dig { who, n, .. } => {
            let n = g.eval_value(n, ctx).max(0) as usize;
            n == 0
                || g.eval_players(who, ctx)
                    .into_iter()
                    .all(|p| !g.player(p).library.is_empty())
        }
        // Nor "you may exile the top card of your library" with no card there (Dance with
        // Calamity's "as many times as you choose").
        Effect::Exile {
            what: Sel::TopOfLibrary(who, n),
            ..
        } => {
            g.eval_value(n, ctx) <= 0
                || g.eval_player(who, ctx)
                    .is_none_or(|p| !g.player(p).library.is_empty())
        }
        // CR 701.17b: a player can't choose to mill more cards than their library has.
        Effect::Mill { who, n } => {
            let n = g.eval_value(n, ctx).max(0) as usize;
            g.eval_players(who, ctx)
                .into_iter()
                .all(|p| g.player(p).library.len() >= n)
        }
        // CR 701.4a: beholding needs enough [quality] cards in hand or permanents.
        Effect::KeywordAction {
            action: KeywordAction::Behold,
            who,
            what,
            n,
        } => {
            let n = g.eval_value(n, ctx).max(1) as u32;
            let quality = crate::behold::quality(what);
            g.eval_players(who, ctx)
                .into_iter()
                .all(|p| crate::behold::can_behold(g, p, &quality, n, ctx))
        }
        // Keyword actions a player is unable to perform (e.g. CR 701.68b).
        Effect::KeywordAction { .. } | Effect::KeywordActionEx(_) => {
            crate::kwa::can_choose(g, e, ctx).unwrap_or(true)
        }
        // Named to be sacrificed: enough permanents that player can sacrifice (CR 701.21a).
        Effect::Sacrifice { who, filter, count } => {
            let n = g.eval_value(count, ctx);
            let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
            g.eval_players(who, ctx).into_iter().all(|p| {
                let mut pctx = ctx.clone();
                pctx.iter_player = Some(p);
                g.objects_matching(filter, &pctx)
                    .into_iter()
                    .filter(|o| {
                        g.obj(*o).controller == p
                            && !g.sacrifice_forbidden(*o, cause.as_ref())
                            && free(o)
                    })
                    .count() as i64
                    >= n
            })
        }
        // CR 608.2d, 119.7: "you may gain that much life" is impossible for a player who can't
        // gain life, so "if you do" is false (Skyfisher Spider with Leyline of Punishment).
        Effect::GainLife { who, .. } => {
            let players = g.eval_players(who, ctx);
            players.is_empty() || players.into_iter().any(|p| !g.cant_gain_life(p))
        }
        // "You may sacrifice ~" (or the Equipment that gives the ability, Trickster's
        // Talisman): while it's still there, under that player's control.
        Effect::SacrificeObjects { what }
            if matches!(
                what,
                Sel::This | Sel::TriggerObject | Sel::TriggerOtherObject
            ) || crate::granted_by::is_bound_granter(what) =>
        {
            crate::cost_effects::payable(g, e, ctx).unwrap_or(true)
        }
        // "You may have defending player activate a mana ability of each land they control":
        // not if none of their lands has one that can be activated (CR 118.3).
        Effect::ActivateManaAbilities { who, filter } => {
            crate::mana_abilities::can_activate_one_of_each(g, who, filter, ctx)
        }
        // "You may untap all lands you control. If you do, ..." (Innocuous Researcher): not
        // if every one of them is already untapped (CR 701.26b), or can't become untapped.
        Effect::Untap { what: Sel::All(f) } => {
            let there = g.objects_matching(f, ctx);
            there.is_empty() || there.into_iter().any(|o| could_untap(g, o))
        }
        // The same of a single permanent: "you may untap target creature" (Beacon Hawk), "you
        // may untap this creature" (Nettle Sentinel).
        Effect::Tap { .. } | Effect::Untap { .. } => can_tap_or_untap(g, e, ctx).unwrap_or(true),
        // "You may transform it": not a permanent that can't, such as one with daybound (Nick
        // Fury, Agent of S.H.I.E.L.D.) or a copy of a double-faced card on a card with one face.
        Effect::Transform { what } => can_transform_any(g, what, ctx).unwrap_or(true),
        // "You may discard two cards" / "you may discard a creature card": enough such
        // cards in hand (CR 701.9a: only cards can be discarded).
        Effect::Discard {
            who,
            n: n @ Value::Const(_),
            random: false,
            filter,
        } => {
            let n = g.eval_value(n, ctx);
            g.eval_players(who, ctx).into_iter().all(|p| {
                g.player(p)
                    .hand
                    .iter()
                    .filter(|c| g.obj(**c).is_card() && g.matches(**c, filter, ctx) && free(c))
                    .count() as i64
                    >= n
            })
        }
        // "You may remove two +1/+1 counters from it. If you do, ...": the removal is a cost
        // (CR 118.12) that can't be paid in part (CR 118.3): each object or player must
        // have that many such counters, and an object that has left its zone has none
        // (CR 400.7; Verazol, the Split Current rulings). "Remove all [kind] counters"
        // (`i32::MAX`, see `counter_grammar::remove_effect`) is however many there are.
        Effect::RemoveCounters { what, kind, n } => {
            let all = matches!(n, Value::Const(i32::MAX));
            let n = g.eval_value(n, ctx).max(0) as u32;
            let count = |x: Entity| -> u32 {
                let there = crate::counter_rules::removable_counters(g, x, kind.as_ref());
                there.iter().map(|(_, n)| n).sum()
            };
            // (Of "a permanent you control", one with that many.)
            let each = if all { 1 } else { n.max(1) };
            enough(&crate::counter_rules::removable_choice(
                g,
                what,
                kind.as_ref(),
                each,
            )) && (g.eval_sel(what, ctx).into_iter())
                .all(|x| x.object().is_none_or(|o| g.is_live(o)) && (all || count(x) >= n))
        }
        // "You may remove three quest counters from among permanents you control": with that many
        // there. (Moved onto something, CR 122.5: with one that can be.)
        Effect::CountersFromAmong {
            from,
            to,
            kind,
            min,
            each_missing_kind: false,
            ..
        } => {
            let known = |what: &Sel| match what {
                Sel::All(_) => Some(g.eval_sel(what, ctx)),
                _ => settled(g, what, ctx),
            };
            let Some(from) = known(from) else {
                return true;
            };
            let to = match to.as_ref().map(known) {
                None => None,
                Some(None) => return true,
                Some(Some(there)) => match there.first() {
                    Some(to) => Some(*to),
                    None => return false,
                },
            };
            let there = crate::kw::counter_groups::to_take(g, &from, to, kind.as_ref());
            let n: i64 = there.iter().map(|(_, _, n)| i64::from(*n)).sum();
            n >= g.eval_value(min, ctx) && (to.is_none() || n > 0)
        }
        // Named effects a keyword implements (e.g. exiling craft materials, CR 702.167a).
        Effect::Custom(name) => crate::kw::custom_effect_possible(g, name, ctx).unwrap_or(true),
        // "You may search ...": a player who can't search the library can't choose to (so
        // they don't shuffle either, CR 118.12b).
        Effect::Search { who, whose, .. } => {
            let mut searchers = g.eval_players(who, ctx);
            if searchers.is_empty() {
                searchers.push(ctx.controller);
            }
            searchers.into_iter().any(|p| {
                let mut c = ctx.clone();
                c.iter_player = Some(p);
                let owner = g.eval_player(whose, &c).unwrap_or(p);
                crate::search_rules::can_search(g, p, owner, ctx)
            })
        }
        Effect::SearchCards(spec) => crate::search_rules::possible(g, spec, ctx),
        _ => true,
    }
}

/// CR 121.2a, 616.1g: an instruction to draw several cards can be modified by replacement
/// effects that refer to the number of cards drawn ("If an opponent would draw two or
/// more cards, ..."); this happens before any of the individual draws. Returns the cards
/// drawn by the instruction if such an effect replaced it.
pub fn replace_multiple_draws(g: &mut Game, p: PlayerId, n: u32) -> Option<Vec<ObjectId>> {
    if n < 1 {
        return None;
    }
    if g.dirty {
        g.recompute();
    }
    let applied: Vec<ReplKey> = g.repl_context.last().cloned().unwrap_or_default();
    // Each with its words for a player.
    let mut cands: Vec<(ReplKey, Option<ObjectId>, PlayerId, ReplacementDef, String)> = Vec::new();
    for (s, c, _, a, d) in &g.statics.replacements {
        let text = crate::prompts::ability(&g.obj(*s).chars.name, &a.text);
        cands.push((ReplKey::Static(*s, a.uid), Some(*s), *c, d.clone(), text));
    }
    for inst in &g.replacements {
        if inst.uses != Some(0) {
            let name = inst
                .source
                .map_or("".into(), |s| g.obj(s).chars.name.clone());
            cands.push((
                ReplKey::Instance(inst.id),
                inst.source,
                inst.controller,
                inst.def.clone(),
                format!("{name} (effect #{})", inst.id),
            ));
        }
    }
    cands.retain(|(key, s, c, d, _)| match &d.event {
        ReplacementEvent::DrawCards { who, min } => {
            !applied.contains(key)
                && n >= *min
                && g.player_filter_matches(who, p, &Ctx::new(*s, *c))
        }
        _ => false,
    });
    if cands.is_empty() {
        return None;
    }
    // The affected player chooses which one applies (CR 616.1).
    let i = if cands.len() == 1 {
        0
    } else {
        let texts = cands.iter().map(|c| (&*c.4, c.1, c.2));
        let options = crate::prompts::told_apart(&texts.collect::<Vec<_>>());
        g.ask_option(p, None, "Choose which effect replaces the draws", options)
    };
    if crate::replace_log::enabled() {
        let shown = (cands.iter())
            .map(
                |(key, source, controller, def, text)| crate::replace_log::CandSnap {
                    key: crate::replace_log::key_name(*key),
                    source: source.map(|s| s.0),
                    controller: controller.0,
                    text: text.clone(),
                    class: crate::replacement::ANY_CLASS,
                    optional: def.optional,
                    ..Default::default()
                },
            )
            .collect();
        crate::replace_log::draws_replaced(p, n, shown, i, cands.len() > 1);
    }
    let (key, source, controller, def, text) = cands.swap_remove(i);
    if def.optional && !g.ask_yes_no(controller, source, &format!("Apply: {text}?"), true) {
        crate::replace_log::declined();
        return None;
    }
    if let ReplKey::Instance(id) = key {
        if let Some(inst) = g.replacements.iter_mut().find(|r| r.id == id) {
            if let Some(u) = inst.uses.as_mut() {
                *u = u.saturating_sub(1);
            }
        }
    }
    match def.action {
        ReplacementAction::Prevent => Some(vec![]),
        // "you draw that many cards plus one instead" (Quantum Riddler): the instruction
        // draws more cards; this effect doesn't apply to it again (CR 614.5).
        ReplacementAction::Add(v) => {
            let extra = g.eval_value(&v, &Ctx::new(source, controller)).max(0) as u32;
            let mut ctx_applied = applied;
            ctx_applied.push(key);
            g.repl_context.push(ctx_applied);
            let out = g.draw_cards(p, n + extra);
            g.repl_context.pop();
            Some(out)
        }
        ReplacementAction::Instead(effect) => {
            let mut ctx = Ctx::new(source, controller);
            ctx.event = Some(EventInfo {
                player: Some(p),
                amount: n as i32,
                ..Default::default()
            });
            let mut ctx_applied = applied;
            ctx_applied.push(key);
            g.repl_context.push(ctx_applied);
            crate::reveal::until_done(g, |g| g.exec(&effect, &mut ctx));
            g.repl_context.pop();
            Some(vec![])
        }
        _ => None,
    }
}

/// A card was drawn (CR 121.1). While a spell is being cast or an ability activated, the
/// card is kept face down until that's done: it has no characteristics, and effects that
/// let the player reveal it as it's drawn wait until then (CR 121.8).
pub fn card_drawn(g: &mut Game, p: PlayerId, card: ObjectId, nth: u32) {
    record_draw_step_draw(g, p, card);
    if g.special.casting > 0 {
        g.special.drawn_while_casting.push(card);
        g.special.deferred_draws.push((p, card, nth));
        return;
    }
    crate::kw::after_draw(g, p, card, nth);
}

/// A spell became cast or an ability became activated (CR 601.2i, 602.2e): cards drawn
/// meanwhile are no longer hidden, and deferred "as you draw it" reveals happen now
/// (CR 121.8).
pub fn finish_casting(g: &mut Game) {
    g.special.casting = g.special.casting.saturating_sub(1);
    if g.special.casting > 0 {
        return;
    }
    g.special.drawn_while_casting.clear();
    for (p, card, nth) in std::mem::take(&mut g.special.deferred_draws) {
        if g.is_live(card) {
            crate::kw::after_draw(g, p, card, nth);
        }
    }
    crate::zones::reveal_new_tops(g);
}

/// A view in which one object has no characteristics.
struct NoCharacteristics(ObjectId);

fn empty_characteristics() -> &'static Characteristics {
    static EMPTY: std::sync::OnceLock<Characteristics> = std::sync::OnceLock::new();
    EMPTY.get_or_init(Characteristics::default)
}

impl crate::eval::View for NoCharacteristics {
    fn chars<'a>(&'a self, g: &'a Game, id: ObjectId) -> &'a Characteristics {
        if id == self.0 {
            empty_characteristics()
        } else {
            &g.obj(id).chars
        }
    }
    fn controller(&self, g: &Game, id: ObjectId) -> PlayerId {
        g.obj(id).controller
    }
}

/// Whether `card` may be used to pay a cost that needs a card matching `filter`: a card
/// drawn while the spell is being cast is considered to have no characteristics, so it
/// can't pay a cost that requires specific characteristics (CR 121.8).
pub fn usable_for_cost(g: &Game, card: ObjectId, filter: &Filter, ctx: &Ctx) -> bool {
    if !g.special.drawn_while_casting.contains(&card) {
        return g.matches(card, filter, ctx);
    }
    g.matches_view(&NoCharacteristics(card), card, filter, ctx)
}

/// The draw step `p` is in, if it's one of their draw steps (CR 504.1: the active player
/// draws; with shared team turns, each player on the active team, CR 805.4b), as its index
/// in `TurnState::step_log`.
fn own_draw_step(g: &Game, p: PlayerId) -> Option<usize> {
    (g.turn.step == crate::turn::Step::Draw
        && g.turn.step_log.last() == Some(&crate::turn::Step::Draw)
        && g.active_players().contains(&p))
    .then(|| g.turn.step_log.len() - 1)
}

/// Records a card `p` drew, if they drew it during one of their draw steps.
fn record_draw_step_draw(g: &mut Game, p: PlayerId, card: ObjectId) {
    if let Some(step) = own_draw_step(g, p) {
        g.history.draw_step_draws.push((p, step, card));
    }
}

/// Whether the card `p` would draw now would be the first one they draw in this draw step:
/// it's one of their draw steps and they haven't drawn a card in it yet. A draw that was
/// replaced (CR 614.6, 614.11) drew no card, so it doesn't count.
pub fn next_draw_is_first_in_draw_step(g: &Game, p: PlayerId) -> bool {
    own_draw_step(g, p).is_some_and(|step| {
        !g.history
            .draw_step_draws
            .iter()
            .any(|(q, s, _)| *q == p && *s == step)
    })
}

/// Whether `card`, a card just drawn, was the first card its drawer drew in one of their
/// draw steps.
pub fn was_first_draw_in_draw_step(g: &Game, card: ObjectId) -> bool {
    let draws = &g.history.draw_step_draws;
    draws
        .iter()
        .find(|(_, _, c)| *c == card)
        .is_some_and(|(p, s, _)| {
            draws
                .iter()
                .find(|(q, t, _)| q == p && t == s)
                .is_some_and(|(_, _, first)| *first == card)
        })
}
