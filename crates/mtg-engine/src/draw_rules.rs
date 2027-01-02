//! Drawing cards (CR 121): limits on the number of cards drawn (CR 121.2b, 121.3), the
//! order in which several players draw (CR 121.2c, 121.2d), and replacement effects that
//! refer to the number of cards drawn (CR 121.2a, 616.1g).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::object::Characteristics;
use crate::object::EventInfo;
use crate::object::ObjKind;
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

/// [`Ctx::nums`] key, set while an instruction is performed after which "If you do, ..." (or "if
/// you don't") comes: what it offers is a cost (CR 118.12), and a cost can't be paid in part
/// (CR 118.3).
const OFFERS_COST: Var = vars::USER + 14_402;

/// Sets [`OFFERS_COST`] for an instruction of a sequence about to be performed, as `next`, the
/// instruction after it, makes it (for the last one, the instruction after the whole sequence:
/// it's left as it was). Returns what to give [`restore_cost_mark`] afterwards.
pub(crate) fn mark_offered_cost(ctx: &mut Ctx, next: Option<&Effect>) -> Option<i64> {
    let before = ctx.nums.get(&OFFERS_COST).copied();
    if let Some(next) = next {
        let asks = |c: &Condition| match c {
            Condition::Not(c) => matches!(**c, Condition::PrevHappened),
            c => matches!(c, Condition::PrevHappened),
        };
        restore_cost_mark(ctx, None);
        if matches!(next, Effect::If { cond, .. } if asks(cond)) {
            as_cost(ctx);
        }
    }
    before
}

/// Puts [`OFFERS_COST`] back as it was before [`mark_offered_cost`].
pub(crate) fn restore_cost_mark(ctx: &mut Ctx, before: Option<i64>) {
    match before {
        Some(v) => ctx.nums.insert(OFFERS_COST, v),
        None => ctx.nums.remove(&OFFERS_COST),
    };
}

/// For [`can_choose`]: what's offered is a cost ([`OFFERS_COST`]).
pub(crate) fn as_cost(ctx: &mut Ctx) {
    ctx.nums.insert(OFFERS_COST, 1);
}

/// Whether the instructions `v` can be performed one after the other ([`can_choose`]), for
/// at least one way to make the choices among them: "attach a Curse attached to you to one
/// of your opponents" needs a Curse that can be attached to one of them.
fn in_order(g: &Game, v: &[Effect], ctx: &Ctx) -> bool {
    let Some((first, rest)) = v.split_first() else {
        return true;
    };
    let gone = something_there(g, first, ctx) == Some(false);
    // (A life gain that's one part of what's offered "simply has no effect", Leyline of
    // Punishment's rulings; nor does the untapping of "you may untap it and remove it from
    // combat", Gustcloak Harrier, for a creature that's untapped already, a counter put on
    // what can't have it, or the transforming of "you may remove those counters and transform
    // it", Primal Amulet, for a Clone of it. What an "if" among them will do isn't known yet.)
    let may_do_nothing = match first {
        Effect::If { .. } => true,
        // ("You may exile it and collect evidence 4. If you do, ...", Lamplight Phoenix: not one
        // without the other.)
        _ if ctx.nums.contains_key(&OFFERS_COST) => false,
        Effect::GainLife { .. } | Effect::Tap { .. } | Effect::Untap { .. } => true,
        Effect::AddCounters { what, .. } => !matches!(what, Sel::Choose { .. }),
        Effect::MoveCounters { .. }
        | Effect::CountersFromAmong { to: Some(_), .. }
        | Effect::PutCountersOf { .. }
        | Effect::PutEventCounters { .. } => true,
        // (Nor what would be done to something that's gone, or can't be changed that way.)
        _ => gone,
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
        // (What an earlier one of these will have found isn't known yet, nor what a player will
        // have chosen otherwise.)
        Effect::Store { var, sel }
            if match sel {
                Sel::Var(v) => !ctx.vars.contains_key(v),
                sel => matches!(sel, Sel::Choose { .. }),
            } =>
        {
            let mut ctx = ctx.clone();
            ctx.vars.remove(var);
            in_order(g, rest, &ctx)
        }
        Effect::Store { var, sel } => with(*var, g.eval_sel(sel, ctx)),
        Effect::Choose {
            who,
            kind: kind @ (ChoiceKind::Opponent | ChoiceKind::Player),
        } => !players_possible(g, who, kind, rest, ctx).is_empty(),
        // What the revealed hand allows isn't known before it's revealed ("you may have
        // target player reveal their hand. If you do, choose a nonland card from it").
        Effect::RevealHand { .. } => true,
        // What a later instruction calls "it" after this one ("exile it, then return it") isn't
        // known yet, but for what's gone.
        _ if ctx.vars.contains_key(&vars::IT) && !crate::trigger_timing::is_bookkeeping(first) => {
            let moves_nothing = something_to_move(g, first, ctx) == Some(false);
            let mut ctx = ctx.clone();
            it_after(&mut ctx, moves_nothing);
            in_order(g, rest, &ctx)
        }
        _ => in_order(g, rest, ctx),
    }
}

/// What the instructions after one call "it", as far as it's known before that one is performed:
/// nothing if that one is to move something that's gone (`moves_nothing`).
pub(crate) fn it_after(ctx: &mut Ctx, moves_nothing: bool) {
    match moves_nothing {
        true => ctx.vars.insert(vars::IT, vec![]),
        false => ctx.vars.remove(&vars::IT),
    };
}

/// Whether the permanent can become untapped: it's tapped (CR 701.26b), and nothing says that
/// it can't (Blossombind ruling). One whose untapping a stun counter replaces still can be
/// untapped, as far as a cost is concerned (CR 122.1d; Stall for Time ruling).
pub(crate) fn could_untap(g: &Game, o: ObjectId) -> bool {
    let x = g.obj(o);
    x.tapped && !x.phased_out && !crate::prohibitions::object_cant(g, o, ObjectAction::Untapped)
}

/// Whether the permanent can be tapped (`tap`; only an untapped one can, CR 701.26a), or can
/// become untapped ([`could_untap`]).
pub(crate) fn could_turn(g: &Game, o: ObjectId, tap: bool) -> bool {
    let x = g.obj(o);
    match tap {
        true => x.zone == Zone::Battlefield && !x.tapped && !x.phased_out,
        false => could_untap(g, o),
    }
}

/// Whether which objects or players `what` is is settled before an instruction about them is
/// carried out ([`settled`]).
pub(crate) fn settled_objects(what: &Sel, ctx: &Ctx) -> bool {
    fn named(what: &Sel, ctx: &Ctx) -> bool {
        match what {
            Sel::Target(_)
            | Sel::This
            | Sel::AttachedTo
            | Sel::TriggerObject
            | Sel::TriggerLki
            | Sel::TriggerOtherObject
            | Sel::TriggerSpell => true,
            Sel::Var(v) => ctx.vars.contains_key(v),
            // "Those cards" (Dawnbreak Reclaimer).
            Sel::Union(v) => v.iter().all(|s| named(s, ctx)),
            // "That card from a graveyard" (Tergrid, God of Fright).
            Sel::All(Filter::And(v)) => {
                (v.iter()).any(|f| matches!(f, Filter::In(s) if named(s, ctx)))
            }
            // The permanent that gives this ability ("you may have it fight Grothama").
            _ => crate::granted_by::is_bound_granter(what),
        }
    }
    named(what, ctx) && ctx.entering.is_none()
}

/// The objects and players an instruction does something to that are still there (or that it can
/// find where the event or an earlier instruction moved them, CR 400.7e, 400.7j), if which those
/// are is settled before it's carried out: a target, this object, one the text spoke of before.
/// (Not for an object that is entering the battlefield, which isn't there yet.)
fn settled(g: &Game, what: &Sel, ctx: &Ctx) -> Option<Vec<Entity>> {
    let named = settled_objects(what, ctx).then(|| g.eval_sel(what, ctx))?;
    let followed = named
        .into_iter()
        .map(|x| g.follow_zone_change_trigger_object(x, ctx))
        .collect();
    let mut there = g.all_present_entities(g.found_after_moves(followed, ctx));
    // (A phased-out permanent is treated as though it doesn't exist, CR 702.26b.)
    there.retain(|x| x.object().is_none_or(|o| !g.obj(o).phased_out));
    Some(there)
}

/// What a card put where `to` says would enter attached to, or the choices for it ("... to the
/// battlefield attached to that creature", "... attached to a creature you control"). `None` if
/// `to` doesn't say so, or if that isn't settled yet.
pub(crate) fn entry_hosts(g: &Game, to: &Destination, ctx: &Ctx) -> Option<Vec<Entity>> {
    match to.attached_to.as_ref()? {
        Sel::Choose { filter, .. } => {
            let there = g.objects_matching(filter, ctx);
            Some(there.into_iter().map(Entity::Object).collect())
        }
        what => settled(g, what, ctx),
    }
}

/// Whether there's still something the instruction `e` to exile, move or destroy would do that to
/// ([`things_to_move`]). `None` if it's another instruction, or if which objects isn't settled yet.
pub(crate) fn something_to_move(g: &Game, e: &Effect, ctx: &Ctx) -> Option<bool> {
    things_to_move(g, e, ctx).map(|there| !there.is_empty())
}

/// What the instruction `e` to exile, move or destroy would still do that to ("you may exile that
/// card from your graveyard", "you may return it to its owner's hand"): not what has left the zone
/// it was in (CR 400.7), unless it can be found where the event, the cost or an earlier
/// instruction moved it (CR 400.7e, 400.7j), nor a token that has left the battlefield (CR 111.8),
/// a permanent that has phased out (CR 702.26b), or an Aura that can't enchant what it would enter
/// attached to, as when that's gone (CR 303.4i). `None` if it's another instruction, or if which
/// objects isn't settled yet.
fn things_to_move(g: &Game, e: &Effect, ctx: &Ctx) -> Option<Vec<ObjectId>> {
    let (what, destroyed) = match e {
        Effect::Exile { what, .. } | Effect::Move { what, .. } => (what, false),
        // (Airbending something is exiling it, CR 701.65a.)
        Effect::KeywordAction {
            action: KeywordAction::Airbend,
            what,
            ..
        } => (what, false),
        Effect::Destroy { what, .. } => (what, true),
        _ => return None,
    };
    let host = match e {
        Effect::Move { to, .. } => entry_hosts(g, to, ctx),
        _ => None,
    };
    let can_enter = |o: ObjectId| {
        let aura = g.obj(o).chars.has_subtype("Aura");
        let can = |to: &Entity| crate::attach::can_enchant(g, o, *to);
        !aura || host.as_ref().is_none_or(|h| h.iter().any(can))
    };
    // (What a melded or merged permanent became is each of its cards, CR 713.8c, 731.3c.)
    let settled = settled_objects(what, ctx)
        || crate::zones::is_source(what)
        || crate::kw::graveyard_order::is_top_card(what);
    let there = (settled && ctx.entering.is_none()).then(|| g.eval_sel(what, ctx))?;
    let found = there.into_iter().filter_map(|x| {
        let now = g.follow_zone_change_trigger_object(x, ctx);
        Some(if now == x {
            vec![x.object()?]
        } else {
            crate::merge::found_objects(g, now.object()?)
        })
    });
    let moved = found.flatten().flat_map(|o| match destroyed {
        true => vec![o],
        false => g.found_to_move(what, o, ctx),
    });
    let able = |o: &ObjectId| {
        let x = g.obj(*o);
        let permanent = x.zone == Zone::Battlefield;
        g.is_live(*o)
            && !x.phased_out
            && (permanent || !destroyed && x.kind != ObjKind::Token)
            && can_enter(*o)
    };
    Some(moved.filter(able).collect())
}

/// Whether the instruction `e` is to put onto the battlefield what can't enter it (an Aura with
/// nothing it could enchant, CR 303.4g; a creature card in a graveyard with Grafdigger's Cage;
/// [`crate::attach::could_be_put`]), which a player can't choose to do (CR 608.2d; register
/// `unenterable-aura-not-chosen`).
pub(crate) fn nothing_can_enter(g: &mut Game, e: &Effect, ctx: &Ctx) -> bool {
    match e {
        Effect::Move { what, to } if to.zone == ZoneKind::Battlefield => {
            if let Sel::Choose { .. } = what {
                let what = crate::attach::only_enterable(g, what, to, ctx);
                let to = to.clone();
                return !can_choose(g, &Effect::Move { what, to }, ctx);
            }
            things_to_move(g, e, ctx).is_some_and(|there| {
                !(there.into_iter()).any(|o| crate::attach::could_be_put(g, o, to, ctx))
            })
        }
        // The same and what is noted about it.
        Effect::Seq(v) => match v.split_first() {
            Some((first, rest)) => {
                rest.iter().all(crate::trigger_timing::is_bookkeeping)
                    && nothing_can_enter(g, first, ctx)
            }
            None => false,
        },
        Effect::TokensJoinCombat { effect, .. } => nothing_can_enter(g, effect, ctx),
        _ => false,
    }
}

/// [`can_choose`] for a "you may" that's about to be asked. Nor is a player asked whether to put
/// onto the battlefield what can't enter it ([`nothing_can_enter`]), or to cast a spell from among
/// cards of which they can cast none now (CR 608.2d, 608.2g).
pub(crate) fn can_offer(g: &mut Game, e: &Effect, ctx: &Ctx) -> bool {
    can_choose(g, e, ctx)
        && !nothing_can_enter(g, e, ctx)
        && match e {
            Effect::CastCard { what, free, .. } => {
                let choices = crate::spell_choice::castable_choices(g, what, *free, true, ctx);
                choices.is_none_or(|v| !v.is_empty())
            }
            _ => true,
        }
}

/// Whether the instruction `e` to change permanents (or control of a spell) can change any: what
/// it speaks of has to be there ("you may attach this Equipment to that creature", "you may have
/// this creature get +4/+0"), both of two that fight or are exchanged (CR 701.12a, 701.14b), and
/// has to be able to change that way: a Clone "can't transform" (CR 701.27d), a double-faced
/// permanent can't be turned face down (CR 712.13), an Equipment can't be attached to what it can't
/// equip (CR 701.3a). One that already transformed since the ability was put onto the stack may be
/// told to transform again: that's ignored (CR 701.27g), but it isn't impossible to choose; nor is
/// an exchange of what one player controls (CR 701.12b; Perplexing Chimera ruling). `None` if it's
/// another instruction, or if which objects isn't settled yet.
pub(crate) fn something_to_change(g: &Game, e: &Effect, ctx: &Ctx) -> Option<bool> {
    let one = |what: &Sel, able: &dyn Fn(ObjectId) -> bool| {
        let there = settled(g, what, ctx)?;
        Some(there.iter().any(|x| x.object().is_none_or(able)))
    };
    let there = |o: ObjectId| matches!(g.obj(o).zone, Zone::Battlefield | Zone::Stack);
    match e {
        Effect::Transform { what }
        | Effect::KeywordAction {
            action: KeywordAction::Convert,
            what,
            ..
        } => one(what, &|o| crate::transform_rules::can_transform(g, o)),
        // (Also a card somewhere else that would get flashback.)
        Effect::Modify { what, .. } => one(what, &|_| true),
        // A suspected permanent can't become suspected again (CR 701.60d).
        Effect::KeywordAction {
            action: KeywordAction::Suspect,
            what,
            ..
        } => one(what, &|o| crate::kwa::suspect_detain::can_suspect(g, o)),
        Effect::TurnFaceDown { what } => one(what, &|o| crate::facedown::can_turn_face_down(g, o)),
        // Not control of what "other players can't gain control of" (Guardian Beast).
        Effect::GainControl { what, who, .. } => {
            let to = g.eval_player(who, ctx);
            let stopped = |o: ObjectId, p: PlayerId| {
                let from = g.obj(o).controller;
                crate::prohibitions::control_gain_prohibited(g, o, from, p)
            };
            one(what, &|o| there(o) && !to.is_some_and(|p| stopped(o, p)))
        }
        Effect::BecomeCopy { what, .. }
        | Effect::BecomeCopyExcept { what, .. }
        | Effect::PhaseOut { what }
        | Effect::RemoveFromCombat { what }
        | Effect::KeywordAction {
            action: KeywordAction::Goad,
            what,
            ..
        } => one(what, &there),
        Effect::Attach { what, to } => {
            let to = settled(g, to, ctx);
            let able = |o: ObjectId| {
                let host = |x: &Entity| crate::attach::can_attach(g, o, *x);
                there(o) && to.as_ref().is_none_or(|v| v.iter().any(host))
            };
            let none = one(what, &able) == Some(false) || to.as_ref().is_some_and(Vec::is_empty);
            none.then_some(false)
        }
        Effect::Fight { a, b } => {
            let able = |o: ObjectId| g.obj(o).zone == Zone::Battlefield && g.obj(o).is_creature();
            let none = one(a, &able) == Some(false) || one(b, &able) == Some(false);
            none.then_some(false)
        }
        Effect::ExchangeControl { a, b } => {
            let objects = |what: &Sel| {
                let there = settled(g, what, ctx)?;
                Some(there.iter().filter_map(|x| x.object()).collect())
            };
            crate::control_change::can_exchange(g, a, b, objects)
        }
        // "You may have it assign no combat damage this turn", "you may have target creature
        // block it this turn if able".
        Effect::AddRestriction { restriction, .. } => {
            let about = match restriction {
                Restriction::AssignsNoCombatDamage(what)
                | Restriction::AssignAsThoughUnblocked { what, .. } => vec![what],
                Restriction::MustBlockAttacker { blocker, attacker } => vec![blocker, attacker],
                _ => return None,
            };
            let gone = |f: &Filter| match f {
                Filter::In(what) => one(what, &there) == Some(false),
                Filter::Source => one(&Sel::This, &there) == Some(false),
                _ => false,
            };
            about.into_iter().any(gone).then_some(false)
        }
        _ => None,
    }
}

/// Whether there's still a card for the instruction `e` to cast or play ("you may cast that card
/// without paying its mana cost"). `None` if it's another instruction, or if which card isn't
/// settled yet.
fn something_to_play(g: &Game, e: &Effect, ctx: &Ctx) -> Option<bool> {
    let (Effect::CastCard { what, .. } | Effect::PlayCard { what, .. }) = e else {
        return None;
    };
    settled(g, what, ctx).map(|there| !there.is_empty())
}

/// Whether the instruction `e` can do what it says to any of the permanents, spells or players it's
/// about: not destroy a permanent with indestructible (CR 702.12b; "Neither of you can choose to
/// destroy a land with indestructible", Burning of Xinye ruling), counter a spell that "can't be
/// countered", copy one that "can't be copied", have a player who "can't lose life" lose some,
/// change or exchange life totals of players who can't come to have the new ones (CR 119.5,
/// 119.7–8), or exile something until a permanent leaves the battlefield that has left already
/// (CR 610.3a–b). `None` if it's another instruction, or if what it's about isn't settled yet.
fn something_it_can_affect(g: &Game, e: &Effect, ctx: &Ctx) -> Option<bool> {
    let any = |what: &Sel, able: &dyn Fn(ObjectId) -> bool| {
        let there = settled_objects(what, ctx).then(|| g.eval_sel(what, ctx))?;
        Some(there.into_iter().filter_map(Entity::object).any(able))
    };
    let any_of = |who: &PlayerRef, able: &dyn Fn(PlayerId) -> bool| {
        let players = g.eval_players(who, ctx);
        Some(players.is_empty() || players.into_iter().any(able))
    };
    match e {
        Effect::Destroy { .. } => {
            let there = things_to_move(g, e, ctx)?;
            let able = |o: &ObjectId| !g.obj(*o).has_keyword(KeywordKind::Indestructible);
            Some(there.iter().any(able))
        }
        // "You may exile target creature until this enchantment leaves the battlefield."
        Effect::ExileUntil { until, .. } => {
            crate::until::source_has_left(g, until, ctx).then_some(false)
        }
        Effect::CounterSpell { what } => {
            let by = crate::event_causes::Cause::of(ctx).obj;
            any(what, &|o| g.could_be_countered(o, by))
        }
        // (Also one that has left the stack, as it last existed there, CR 707.10.)
        Effect::CopySpell { what, .. }
        | Effect::CopySpellExcept { what, .. }
        | Effect::CopySpellRetargeted { what, .. } => any(what, &|o| {
            !crate::rule_statics::cant_be_copied::cant_be_copied(g, o)
        }),
        Effect::LoseLife { who, .. } => any_of(who, &|p| !g.cant_lose_life(p)),
        // "You may have your life total become the number of charge counters on this artifact."
        Effect::SetLife { who, n } => {
            let n = g.eval_value(n, ctx);
            any_of(who, &|p| {
                let life = i64::from(g.player(p).life);
                !(n > life && g.cant_gain_life(p) || n < life && g.cant_lose_life(p))
            })
        }
        Effect::ExchangeLifeTotals { a, b } => {
            let (a, b) = (g.eval_player(a, ctx)?, g.eval_player(b, ctx)?);
            Some(crate::life_totals::can_exchange_life_totals(g, a, b))
        }
        _ => None,
    }
}

/// [`something_it_can_affect`], [`something_to_move`], [`something_to_change`] or
/// [`something_to_play`].
pub(crate) fn something_there(g: &Game, e: &Effect, ctx: &Ctx) -> Option<bool> {
    something_it_can_affect(g, e, ctx)
        .or_else(|| something_to_move(g, e, ctx))
        .or_else(|| something_to_change(g, e, ctx))
        .or_else(|| something_to_play(g, e, ctx))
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
    let there = settled(g, what, ctx)?;
    let mut there = there.into_iter().filter_map(|x| x.object());
    Some(there.any(|o| could_turn(g, o, tap)))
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
    // Nor "you may exile that card from your graveyard" (Containment Construct) or "you may
    // transform Aang, Master of Elements" once it's gone.
    if let Some(there) = something_there(g, e, ctx) {
        return there;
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
        // "You may put an Angel, Demon, or Dragon creature card from your hand onto the
        // battlefield tapped and attacking that opponent" (Kaalia of the Vast).
        Effect::TokensJoinCombat { effect, .. } => can_choose(g, effect, ctx),
        // "You may put a permanent card from your hand onto the battlefield for each free vote"
        // (Selvala's Stampede).
        Effect::Repeat { times, effect } => {
            g.eval_value(times, ctx) > 0 && can_choose(g, effect, ctx)
        }
        // "You may copy the exiled card" (Isochron Scepter): while there is one.
        Effect::CopyCard {
            what: what @ Sel::All(_),
            ..
        } => !g.eval_sel(what, ctx).is_empty(),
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
        // "Its controller may sacrifice it" (Star Athlete): not if it "can't be sacrificed".
        Effect::SacrificeObjects { what } => settled(g, what, ctx).is_none_or(|there| {
            let cause = crate::rule_statics::sacrifice_causes::cause_of(ctx);
            let able = |o: ObjectId| {
                let permanent = g.obj(o).zone == Zone::Battlefield;
                permanent && !g.sacrifice_forbidden(o, cause.as_ref())
            };
            there.iter().filter_map(|x| x.object()).any(able)
        }),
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
