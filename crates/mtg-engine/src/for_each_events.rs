//! One "for each" instruction, one event: the tokens, counters and life one instruction
//! creates, puts or gains "for each" of several objects or players are one creation, one
//! putting of counters on each object and one life gain for each player, however the
//! compiler shaped the instruction (register `for-each-tokens-counters-life-one-event`,
//! extending `copy-for-each-one-copy-event` by analogy; engine-gaps G32).
//!
//! Wurmquake's ruling (2023-02-04): "... then you create a number of tokens equal to the
//! number of opponents with three of more poison counters and they enter the battlefield at
//! the same time." Tempting Contract's (2021-04-16): "... Then you create your Treasure
//! tokens all at the same time." Suffer the Past's (2010-06-15): "Suffer the Past’s effect
//! causes a single life-gain event, not a number of separate ones." So a replacement effect
//! that adds to "one or more" tokens or counters, or to life gained (Xorn, Peregrin Took,
//! Hardened Scales, Heron of Hope), applies once to the whole instruction, as it does to
//! "create N tokens".
//!
//! The shapes:
//! * `Effect::CreateToken` with a count ("For each land you control, create a Treasure
//!   token.", Brass's Bounty) is already one creation;
//! * `Effect::Repeat` of a single creation, counter placement or life gain ("For each
//!   opponent, you create a 2/1 ... token", Endless Ranks of HYDRA; Wurmquake's "for each
//!   opponent ..., you create another one of those tokens"): performed once with the
//!   amount multiplied ([`repeat_as_one`]);
//! * `Effect::ForEachPlayer` and `Effect::ForEach`, performed for each player or object
//!   (`simultaneous.rs`): the creations, counters and life gains of all of them are
//!   combined ([`merge_creations`] in `Game::create_tokens_in_groups`; the counter and life
//!   plans in `simultaneous::perform_plans`).
//!
//! The same for cards drawn: "For each opponent who can't, you draw a card." (Refurbished
//! Familiar) is one instruction to draw that many cards, so an effect that refers to the
//! number of cards drawn (Alms Collector, Quantum Riddler) sees them all (CR 121.2a). Alms
//! Collector's ruling (2017-08-25): "To determine whether a player is instructed to draw
//! multiple once or instructed multiple times to draw one card, count how many times the word
//! “draw” is used." ([`repeat_as_one`]; `simultaneous::combine_draws`). And for damage a
//! repeated part deals ("For each flip you lose, ~ deals 2 damage to you.", Yusri, Fortune's
//! Flame): Culmination of Studies's ruling (2021-04-16), "If multiple red cards are exiled,
//! all of the damage is dealt as a single event." ([`repeat_as_one`]).
//!
//! And for cards a repeated part has a player choose or find: "For each Redhorn Pass vote,
//! search your library for a basic land card and put it onto the battlefield tapped." is one
//! search for all of them (CR 701.23h), and "For each Mines of Moria vote, return a card from
//! your graveyard to your hand." (Travel Through Caradhras) returns them together (CR 608.2f),
//! as "You may put a permanent card from your hand onto the battlefield for each free vote."
//! (Selvala's Stampede) and "Exile a card from your graveyard for each 1 damage prevented
//! this way." (Immortal Coil) move theirs ([`repeat_as_one`]).
//!
//! What stays several events: what different players do (each player is a different "you":
//! "each player creates a token", the opponents' part of a tempting offer; but the counters
//! they put on one object at once are one event with a part for each, `counters_together`),
//! separate instructions ("create a token. Then create ..."), a keyword action done several times
//! (investigate twice: sequential, Tamiyo Meets the Story Circle's ruling), and each part's
//! own tokens when a later instruction of the part refers to them ("For each opponent,
//! create two 3/3 ... tokens with flying that attack that opponent this turn if able. They
//! gain haste until end of turn.", Furygale Flocking): those are told apart by the part they
//! belong to, as tokens created attacking each opponent are (Adeline, myriad: "If myriad
//! creates more than one token for any given player (due to an effect such as the one
//! Doubling Season creates), ..."), so each part's tokens are a creation of their own, made
//! at the same time as the others' (`simultaneous::Instruction::tokens_apart`), and a
//! doubling effect doubles each opponent's two.
//!
//! Tokens of different kinds (a token copy of each of several creatures: one event to the
//! rules, but the replacement pipeline's creation event carries one kind of token) are
//! replaced kind by kind, an effect that adds a fixed number of tokens applying once
//! (`Game::replace_later_token_kind`). A part performed for each player made of several instructions ("For
//! each opponent who does, you draw a card and you create a 1/1 white Rabbit creature
//! token.", Tempt with Bunnies; Seize the Spotlight's "For each player who chose fortune,
//! you draw a card and create a Treasure token.") is compiled as instructions each
//! performed for all of them (`followup_each_player::independent_instructions`), so the
//! tokens are one creation.

use crate::ability::{vars, ChoiceKind, CostPart, Effect, Filter, Sel, Value};
use crate::casting::Illegal;
use crate::eval::Ctx;
use crate::game::Game;
use crate::replacement::TokenCreate;
use crate::types::*;

/// `effect` repeated `times` times as one instruction, if it's a single creation of
/// tokens, putting of counters or dealing of damage (on or to what no one chooses), life gain
/// or draw, or a move of chosen or found cards (and a note of what it did): the same action
/// with the amount multiplied.
/// (`Effect::Repeat` also carries "Repeat the following process X times." (Torment of
/// Hailfire), whose repetitions are separate events; no card compiles that around one of these
/// alone.)
pub(crate) fn repeat_as_one(effect: &Effect, times: i64) -> Option<Effect> {
    if times < 2 {
        return None;
    }
    let mul = |v: &Value| Value::Mul(Box::new(Value::Const(times as i32)), Box::new(v.clone()));
    match effect {
        Effect::CreateToken {
            spec,
            count,
            controller,
            tapped,
            attacking,
        } => Some(Effect::CreateToken {
            spec: spec.clone(),
            count: mul(count),
            controller: controller.clone(),
            tapped: *tapped,
            attacking: *attacking,
        }),
        Effect::GainLife { who, n } => Some(Effect::GainLife {
            who: who.clone(),
            n: mul(n),
        }),
        Effect::Draw { who, n } => Some(Effect::Draw {
            who: who.clone(),
            n: mul(n),
        }),
        Effect::DealDamage { source, amount, to }
            if ![source, to]
                .into_iter()
                .any(crate::simultaneous::has_choice) =>
        {
            Some(Effect::DealDamage {
                source: source.clone(),
                amount: mul(amount),
                to: to.clone(),
            })
        }
        Effect::AddCounters { what, kind, n } if !crate::simultaneous::has_choice(what) => {
            Some(Effect::AddCounters {
                what: what.clone(),
                kind: kind.clone(),
                n: mul(n),
            })
        }
        // Searching a library again before it's shuffled continues the same search, for all
        // those cards (CR 701.23h).
        Effect::Search { shuffle: false, .. }
        | Effect::Move {
            what: Sel::Choose { .. },
            ..
        }
        | Effect::Exile {
            what: Sel::Choose { .. },
            ..
        } => {
            let mut all = effect.clone();
            if let Effect::Search { count: n, .. }
            | Effect::Move {
                what: Sel::Choose { count: n, .. },
                ..
            }
            | Effect::Exile {
                what: Sel::Choose { count: n, .. },
                ..
            } = &mut all
            {
                *n = mul(n);
            }
            Some(all)
        }
        // A part that also notes what it did, for later instructions: noted once, all of it.
        Effect::Seq(v) => {
            let (first, notes) = v.split_first()?;
            let note = |e: &Effect| {
                matches!(
                    e,
                    Effect::Store {
                        sel: Sel::Var(_),
                        ..
                    }
                )
            };
            if !notes.iter().all(note) {
                return None;
            }
            let mut all = vec![repeat_as_one(first, times)?];
            all.extend_from_slice(notes);
            Some(Effect::Seq(all))
        }
        _ => None,
    }
}

/// "For each card you put on top of your library, you draw a card and you lose 3 life."
/// (Starving Revenant): a part of several plain actions, repeated for each of several objects
/// or players, is each action in turn done once for all of them, as a part performed for each
/// of several players is (`simultaneous::combine_draws`; decided for Tempt with Bunnies,
/// register `for-each-tokens-counters-life-one-event`): all the cards drawn, then all the
/// life lost. Suffer the Past's "For each card exiled this way, that player loses 1 life and
/// you gain 1 life." is one life gain, not several, by its ruling (2010-06-15). Not "Repeat
/// the following process X times.", whose times aren't a count of objects or players.
pub(crate) fn each_action_once(times: &Value, effect: &Effect, n: i64) -> Option<Effect> {
    let (Value::Count(_) | Value::CountSel(_) | Value::CountPlayers(_), Effect::Seq(parts)) =
        (times, effect)
    else {
        return None;
    };
    let mut all = Vec::with_capacity(parts.len());
    for part in parts {
        all.push(match part {
            Effect::Draw { .. } | Effect::GainLife { .. } | Effect::CreateToken { .. } => {
                repeat_as_one(part, n)?
            }
            Effect::LoseLife { who, n: life } if n >= 2 => Effect::LoseLife {
                who: who.clone(),
                n: Value::Mul(Box::new(Value::Const(n as i32)), Box::new(life.clone())),
            },
            _ => return None,
        });
    }
    Some(Effect::Seq(all))
}

/// One creation of tokens for [`Game::create_tokens_in_groups`](crate::game::Game): the
/// controller, the tokens, how many, the source, and which of the batch's entries it
/// combines (index and count).
pub(crate) type Creation = (
    PlayerId,
    TokenCreate,
    u32,
    Option<ObjectId>,
    Vec<(usize, u32)>,
);

/// Combines the entries of a batch of token creations made by one instruction that create
/// the same tokens for the same player from the same source into one creation (the count
/// summed), keeping the batch's order of first appearance. Only entries of the same group
/// (`groups[i]`, 0 if missing) are combined: a part of a "for each" whose tokens a later
/// instruction refers to has a group of its own (`simultaneous::Instruction::tokens_apart`).
pub(crate) fn merge_creations(
    batch: Vec<(PlayerId, TokenCreate, u32, Option<ObjectId>)>,
    groups: &[usize],
) -> Vec<Creation> {
    let mut out: Vec<Creation> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    for (i, (controller, spec, count, source)) in batch.into_iter().enumerate() {
        let group = groups.get(i).copied().unwrap_or(0);
        let key = format!("{group}|{}", creation_key(controller, &spec, source));
        match keys.iter().position(|k| *k == key) {
            Some(j) => {
                out[j].2 = out[j].2.saturating_add(count);
                out[j].4.push((i, count));
            }
            None => {
                keys.push(key);
                out.push((controller, spec, count, source, vec![(i, count)]));
            }
        }
    }
    out
}

/// What makes two creations the same: the player, the source and every part of the tokens.
fn creation_key(controller: PlayerId, spec: &TokenCreate, source: Option<ObjectId>) -> String {
    format!(
        "{controller:?}|{source:?}|{:?}|{:?}|{}|{:?}|{:?}|{:?}",
        spec.chars,
        spec.card.as_ref().map(|c| c.name.clone()),
        spec.tapped,
        spec.attacking,
        spec.copy_of,
        spec.copy_exceptions,
    )
}

/// Which entry of a combined creation each of its `made` tokens is credited to: each entry
/// gets as many as it asked for, in order, and the first one any more (the replacement
/// effects' additional tokens).
pub(crate) fn credit(parts: &[(usize, u32)], made: usize) -> Vec<usize> {
    let mut out = Vec::with_capacity(made);
    for (i, n) in parts {
        for _ in 0..*n {
            if out.len() < made {
                out.push(*i);
            }
        }
    }
    let first = parts.first().map_or(0, |p| p.0);
    while out.len() < made {
        out.push(first);
    }
    out
}

/// "Create a 1/1 green Snake creature token, a 2/2 green Wolf creature token, and a 3/3
/// green Elephant creature token." (Bestial Menace): one instruction naming several kinds
/// of tokens, which the compiler splits into one creation effect per kind (a sequence made
/// only of creations, `trigger_timing::creates_tokens_together`). It's one creation, as
/// "create N tokens" is (register `for-each-tokens-counters-life-one-event`): an effect
/// that adds a number of tokens to a creation applies once (Peregrin Took: one Food, not
/// three), and the tokens enter at the same time (CR 608.2f; `Game::create_tokens_together`).
/// Performs `v` that way if each part is a plain creation (not attacking, not attached, not
/// a copy) for the same player; returns false (doing nothing) otherwise.
pub(crate) fn create_kinds_together(g: &mut Game, v: &[Effect], ctx: &mut Ctx) -> bool {
    if !crate::trigger_timing::creates_tokens_together(v) {
        return false;
    }
    // Each part: the token, how many, its controller and whether it enters tapped.
    let mut parts = Vec::new();
    for e in v {
        let (spec, count, controller, tapped) = match e {
            Effect::CreateToken {
                spec,
                count,
                controller,
                tapped,
                attacking: false,
            } => (spec.clone(), count, controller, *tapped),
            Effect::CreateTokenWithPT {
                spec,
                power,
                toughness,
                count,
                controller,
                tapped,
                attacking: false,
            } => {
                // CR 107.3c: the numbers are determined as the tokens are created.
                let mut spec = spec.clone();
                spec.power = Some(g.eval_value(power, ctx) as i32);
                spec.toughness = Some(g.eval_value(toughness, ctx) as i32);
                (spec, count, controller, *tapped)
            }
            _ => return false,
        };
        let players = g.eval_players(controller, ctx);
        let [p] = players.as_slice() else {
            return false;
        };
        parts.push((spec, count, *p, tapped));
    }
    // One player's. Separate "create" instructions ("Create two 1/1 blue Fish creature tokens
    // and create two tapped Treasure tokens.", Frost Fair Lure Fish) are compiled apart, the
    // second in a sequence of its own (`oracle::effects::parse_clause`), so they never come
    // here as one sequence.
    if parts.windows(2).any(|w| w[0].2 != w[1].2) {
        return false;
    }
    let mut batch = Vec::new();
    for (spec, count, p, tapped) in &parts {
        let n = crate::token_limit::amount_created(g, count, ctx);
        let tc = TokenCreate {
            chars: crate::tokens::token_characteristics_in(g, spec, ctx),
            card: crate::tokens::predefined_card(spec),
            tapped: *tapped,
            attacking: None,
            copy_of: None,
            copy_exceptions: vec![],
        };
        batch.push((*p, tc, n, ctx.source));
    }
    let created: Vec<ObjectId> = g
        .create_tokens_together(batch)
        .into_iter()
        .flatten()
        .collect();
    g.link_to_creator(ctx, &created);
    ctx.set_prev_value(created.len() as i64);
    ctx.prev_happened = !created.is_empty();
    ctx.reflexive_times = None;
    ctx.set_var(
        vars::CREATED,
        created.into_iter().map(Entity::Object).collect(),
    );
    true
}

/// "Put a +1/+1 counter and a lifelink counter on it", "put a +1/+1 counter on that creature
/// and a +1/+1 counter on ~", "for each color, put a +1/+1 counter on a Dragon you control of
/// that color" (Call the Spirit Dragons): one instruction naming several kinds of counters
/// or several objects, which the compiler splits into one effect for each
/// (`trigger_timing::puts_counters_together`), performed as one ([`put_counters`]). Returns
/// false (doing nothing) if `v` isn't one.
pub(crate) fn put_counters_together(g: &mut Game, v: &[Effect], ctx: &mut Ctx) -> bool {
    let one = crate::trigger_timing::puts_counters_together(v);
    if one {
        put_counters(g, v, ctx);
    }
    one
}

/// What each of several age counters has done for an opponent or a creature chosen for it
/// (CR 702.24a: "each choice is made separately for each age counter"), if that's what the parts
/// of one instruction of a cost are: "An opponent gains 1 life" (Wall of Shards), "Have an opponent
/// create a 1/1 red Survivor creature token" (Varchild's War-Riders), "Put a +1/+1 counter on a
/// creature an opponent controls" (Sheltering Ancient).
pub(crate) fn chosen_for_each(parts: &[&CostPart]) -> Option<Vec<Effect>> {
    let action = |c: &&CostPart| match c {
        CostPart::Effect(e) => match &**e {
            Effect::AddCounters { .. } => Some((**e).clone()),
            Effect::Seq(v) => match &v[..] {
                [Effect::Choose {
                    kind: ChoiceKind::Opponent,
                    ..
                }, act] => repeat_as_one(act, 2).map(|_| (**e).clone()),
                _ => None,
            },
            _ => None,
        },
        _ => None,
    };
    let actions: Vec<Effect> = parts.iter().map(action).collect::<Option<_>>()?;
    let said = |e: &Effect| format!("{e:?}");
    let alike = actions.windows(2).all(|w| said(&w[0]) == said(&w[1]));
    alike.then_some(actions)
}

/// `p` pays with the `actions` of [`chosen_for_each`]: all the choices are made, then what one
/// player or creature gets is one creation of tokens, one life gain or one putting of counters
/// (register `cost-for-each-age-counter-is-one-event`).
pub(crate) fn pay_for_those_chosen(
    g: &mut Game,
    p: PlayerId,
    actions: &[Effect],
    ctx: &Ctx,
) -> Result<(), Illegal> {
    // The player paying performs the actions, as a cost ("you" is that player); a cumulative
    // upkeep is part of an effect too.
    let mut ctx = ctx.clone();
    ctx.controller = p;
    ctx.paying_cost = !ctx.cost_is_part_of_an_effect();
    let Some(Effect::Seq(one)) = actions.first() else {
        let asking = crate::prompts::begin(g, &actions[0], &ctx);
        put_counters(g, actions, &mut ctx);
        g.asking = asking;
        return Ok(());
    };
    let (choice, act) = (&one[0], &one[1]);
    let mut chosen: Vec<(PlayerId, i64)> = Vec::new();
    for e in actions {
        let asking = crate::prompts::follow(g, choice, std::iter::once(act), &ctx);
        crate::cost_effects::note_able_opponents(g, e, &mut ctx);
        g.exec(choice, &mut ctx);
        g.asking = asking;
        let Some(q) = ctx.chosen_player else {
            return Err(Illegal("no opponent to choose".into()));
        };
        match chosen.iter_mut().find(|(r, _)| *r == q) {
            Some((_, n)) => *n += 1,
            None => chosen.push((q, 1)),
        }
    }
    for (q, n) in chosen {
        ctx.chosen_player = Some(q);
        // CR 119.7: a cost that has a player gain life can't be paid if they can't.
        if !crate::life_totals::cost_life_gain_possible(g, act, &ctx) {
            return Err(Illegal("that player can't gain life".into()));
        }
        let all = repeat_as_one(act, n);
        g.exec(all.as_ref().unwrap_or(act), &mut ctx);
    }
    Ok(())
}

/// Performs one instruction to put counters, made of the [`Effect::AddCounters`] of `v`:
/// what gets them is found, and chosen, first (CR 608.2d, 608.2f), then all are put,
/// those of one kind on one object or player as one event: a Dragon chosen for two colors
/// gets two counters, to which Hardened Scales adds one.
pub(crate) fn put_counters(g: &mut Game, v: &[Effect], ctx: &mut Ctx) {
    let mut puts: Vec<(Entity, &CounterKind, u32)> = Vec::new();
    let mut among_them = false;
    for e in v {
        let Effect::AddCounters { what, kind, n } = e else {
            continue;
        };
        let k = g.eval_value(n, ctx).max(0) as u32;
        // A choice offers only what can have the counters (Agitator Ant's ruling).
        let chosen = crate::kw::counter_choice::chosen_for_counters(what, kind);
        let on = g.resolve_sel(&chosen, ctx);
        for t in g.found_after_moves(on, ctx) {
            // An object that has left its zone is a new object (CR 400.7): nothing is put on
            // it, so "if you do" sees no counters put (Thought Gorger).
            let Some(t) = g.present_entity(t) else {
                continue;
            };
            match puts.iter_mut().find(|(o, c, _)| *o == t && *c == kind) {
                Some((_, _, m)) => *m = m.saturating_add(k),
                None => puts.push((t, kind, k)),
            }
        }
        among_them |= matches!(what, Sel::Choose { filter: Filter::In(s), .. }
            if matches!(**s, Sel::Var(v) if v == vars::IT));
    }
    let how = crate::event_causes::CounterPut::of(ctx);
    let (mut placed, mut started) = (0, false);
    let mut got: Vec<Entity> = Vec::new();
    for (t, kind, k) in &puts {
        // "If you do" holds even if a replacement effect leaves no counter to put (half of one
        // rounded down, Vorinclex; CR 118.12), but not for what can't have them (Solemnity).
        started |= g.can_put_counters(*t, kind, *k, how);
        let n = g.put_counters(*t, kind, *k, how);
        if n > 0 && !got.contains(t) {
            got.push(*t);
        }
        placed += n;
    }
    // "If you put two or more +1/+1 counters on creatures this way": all of them, as many as
    // were put after replacement effects.
    ctx.nums
        .insert(crate::kw::counters_put_this_way::HOW_MANY, placed.into());
    // "Put a coin counter on this artifact. When you do, ..." (CR 603.12): whether any counter
    // was put.
    ctx.set_done(placed > 0, started);
    // "Put two quest counters on ~. When you do, ...": four put on it (Doubling Season) is
    // putting two quest counters twice, so the reflexive ability triggers twice (Craig Boone,
    // Novac Guard ruling; CR 603.12a).
    ctx.reflexive_times = match got.as_slice() {
        [t] => {
            let asked: u32 = puts.iter().filter(|p| p.0 == *t).map(|p| p.2).sum();
            let times = placed.checked_div(asked);
            times.map(|times| crate::eval::TimesDone {
                times,
                ..Default::default()
            })
        }
        _ => None,
    };
    // "Put a quest counter on this enchantment. When you do, if it has four or more quest
    // counters on it, ..." (Earthbender Ascension): "it" is what got the counters. A choice
    // among "them" ("Put a deathtouch counter on either of them. Then put a menace counter on
    // either of them.") leaves "them" as it was.
    if !got.is_empty() && !among_them {
        ctx.set_var(vars::IT, got);
    }
}
