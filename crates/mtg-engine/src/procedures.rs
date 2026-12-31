//! One-shot procedures (`Effect::Procedure`): instructions with a sequence of choices,
//! looks and moves of their own that the rest of the ability language doesn't compose,
//! each compiled from its wording (`oracle/patterns/procedures.rs`) and worded back by
//! `oracle/render/procedures.rs`.
//!
//! Each [`Procedure`] is generalised over its natural parameters (the objects it's about,
//! the numbers in it); the wordings the compiler accepts for it are the ones implemented
//! here faithfully.

use crate::ability::*;
use crate::dice::CoinFlip;
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::Game;
use crate::object::Zone;
use crate::replacement::{EtbInfo, MoveEv};
use crate::types::{CardType, Color, ColorSet, CounterKind, Entity, ObjectId, PlayerId};
use serde::{Deserialize, Serialize};

/// "for each creature chosen before it": the number of objects a
/// [`Procedure::OneAtATime`] chose before the one its instruction is performed for (a
/// number, read with [`Value::Var`]).
pub const CHOSEN_BEFORE: Var = vars::USER + 62_001;

/// The stakes of [`Procedure::DoublingCoinFlips`] stop doubling here (life totals are
/// 32-bit numbers; register `life-totals-and-life-stakes-bounded`).
const MAX_STAKE: u32 = 1 << 30;

/// A one-shot procedure (see the module documentation).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Procedure {
    /// "Simultaneously, all phased-out creatures phase in and all creatures with phasing
    /// phase out." (CR 702.26): both groups are determined first, so a permanent that
    /// phases in doesn't phase out; permanents that phased out indirectly phase in with
    /// what they're attached to. `kind` limits both groups to a card type (none: all
    /// permanents).
    PhaseInAndOut { kind: Option<CardType> },
    /// "[that player] simultaneously untaps each tapped [kinds] they control and taps each
    /// untapped [kinds] they control": the two groups are determined first.
    ToggleTapped {
        who: PlayerRef,
        kinds: Vec<CardType>,
    },
    /// "choose [objects] one at a time until each [object] has been chosen": `chooser`
    /// orders the objects matching `what`; then `each` is performed for each of them in
    /// that order, with `vars::IT` that object and [`CHOSEN_BEFORE`] the number chosen
    /// before it ("Each of those creatures gets +1/+1 until end of turn for each creature
    /// chosen before it.").
    OneAtATime {
        chooser: PlayerRef,
        what: Filter,
        each: Box<Effect>,
    },
    /// "Each player may tap any number of untapped [tap] they control. For each creature
    /// tapped this way, that player chooses up to [per] [save]. Then destroy all [save]
    /// that weren't chosen this way by any player." Each instruction is an action of its
    /// own (CR 608.2e): each player in APNAP order chooses what to tap, and those are
    /// tapped (as the ability resolves); then each player in APNAP order chooses what to
    /// save; then the others are destroyed at once.
    TapToSave { tap: Filter, per: u32, save: Filter },
    /// "Each player reveals their hand, chooses one card of each color from it, then
    /// discards all other [discard] cards.": the players reveal their hands; then each in
    /// APNAP order chooses (CR 608.2e); then they discard at the same time. A multicolored
    /// card may be chosen for each of its colors (register
    /// `one-of-each-quality-may-repeat-an-object`).
    KeepOneOfEachColor { discard: Filter },
    /// "Look at [who]'s hand, the top card of that player's library, and any face-down
    /// creatures they control.": the controller alone sees them (CR 701.20e, 708.5).
    LookAtHandTopAndFaceDown { who: PlayerRef },
    /// "~ deals [amount] damage to target player or planeswalker. That player or that
    /// planeswalker's controller may choose a creature they control and have ~ deal that
    /// damage to it instead." (the target is target 0).
    DamageTheyMayRedirect { amount: Value },
    /// "Flip a coin. If you win the flip, you gain [stake] life and [opponent] loses
    /// [stake] life, and you decide whether to flip again. If you lose the flip, you lose
    /// [stake] life and that opponent gains [stake] life, and that player decides whether
    /// to flip again. Double the life stakes with each flip."
    DoublingCoinFlips { opponent: PlayerRef, stake: u32 },
    /// "Choose a player. They [A]. Choose a second player to [B]. Then choose a third
    /// player to [C].": the controller chooses a different player for each instruction in
    /// turn (any one may be the controller), who performs it; with no player left to
    /// choose, the rest isn't performed (Gluntch's rulings).
    /// Each instruction with its words as printed ("put two +1/+1 counters on a creature
    /// they control"), for the prompt.
    DifferentPlayers(Vec<(String, Effect)>),
    /// "Reveal the top [n] cards of your library. Put one of them into your hand. Then
    /// choose an opponent. They put one on the bottom of your library. Then you put one
    /// into your hand. Then they put one on the bottom of your library. Put the other into
    /// your hand.": alternating picks, the last cards to your hand.
    AlternatingPicks { n: u32 },
    /// "reveal the top [n] cards of your library. For each color pair, choose a card
    /// that's exactly those colors from among them. Put the chosen cards into your hand
    /// and the rest on the bottom of your library in a random order."
    ColorPairPicks { n: u32 },
    /// "Return each Aura card from your graveyard to the battlefield. Only [onto] can be
    /// enchanted this way.": each Aura that could be attached to an object matching
    /// `onto` returns attached to one its controller chooses, all at once; the others
    /// stay (CR 303.4f–g; Retether's rulings).
    ReturnAurasOnto { onto: Filter },
    /// "choose [n] cards in your hand drawn this turn. For each of those cards, pay
    /// [life] life or put the card on top of your library." (with fewer drawn, those).
    PayLifeOrPutBack { n: u32, life: u32 },
    /// "[For each creature your opponents control, create a ... token.] Each of those
    /// tokens fights a different one of those creatures.": the objects matching `prey` are
    /// noted, `create` is performed, and the controller pairs each noted object with a
    /// different one of the tokens it created; the fights happen at the same time (CR
    /// 701.14), and extra tokens fight nothing (Ezuri's Predation's rulings).
    CreateThenFightDifferent { create: Box<Effect>, prey: Filter },
    /// "For each of them, exile the top card of your library, then ~ deals damage equal
    /// to that card's mana value to that permanent or player.": for target group 0, one
    /// at a time (CR 608.2f): in APNAP order of the affected players, and among those of
    /// one player in an order the controller chooses. `vars::IT` is then the exiled
    /// cards.
    ExileTopThenDamageEach,
    /// "search [who]'s library for a card, then that player chooses a card name. If you
    /// searched for a creature card that doesn't have that name, you may put it onto the
    /// battlefield under your control. Then that player shuffles." The search is one for a
    /// quantity of cards: a card is found if there's one to find (CR 701.23d), within what
    /// search effects allow (CR 701.23f).
    SearchThenTheyName { who: PlayerRef },
    /// "Each player shuffles all permanents they own into their library, then reveals that
    /// many cards from the top of their library. Each player puts all [first] cards
    /// revealed this way onto the battlefield, then does the same for [then] cards, then
    /// puts all cards revealed this way that weren't put onto the battlefield on the
    /// bottom of their library." Tokens count but aren't revealed; each group enters at
    /// once; the rest go to the bottom in the order each player chooses (CR 401.4);
    /// abilities wait until it's all done (Warp World's rulings).
    Redeal {
        first: Vec<CardType>,
        then: Vec<CardType>,
    },
    /// "Reverse the game's turn order.": play proceeds the other way around the table
    /// ([`Game::seat_in_turn_order`]); seats don't move; reversing again restores the
    /// original direction (Aeon Engine's rulings).
    ReverseTurnOrder,
    /// "the player with the highest life total wins the game", and with `tie_is_draw` "If
    /// two or more players are tied for highest life total, the game is a draw." (CR
    /// 104.2b, 104.4c). Without it, a tie wins nobody the game.
    HighestLifeTotalWins { tie_is_draw: bool },
    /// "look at the top two cards of your planar deck, put one on the bottom of your
    /// planar deck and the other on top" (CR 901): with fewer than two cards, nothing.
    PlanarTopTwo,
    /// "As ~ enters, you may exile [n] [what] cards from graveyards. If you do, it enters
    /// as a copy of one of those cards with a number of additional [counter] counters on
    /// it equal to the power of the other card." (inside an "as enters" replacement: a copy
    /// effect, applied with the other copy effects, CR 616.1c). Exactly two cards, from
    /// any graveyards; the controller chooses which is copied (The Mimeoplasm's rulings).
    EnterAsCopyOfOneExiled { what: Filter, counter: CounterKind },
    /// "[the copy effect it enters with lasts] until ~ is turned face down": a copy
    /// exception's additional part (CR 707.9e) giving the copy effect the permanent enters
    /// with this duration (`copy_rules::apply_copy_extras`); elsewhere it does nothing.
    CopyEffectLasts(Duration),
    /// "For each of those permanents, choose a different opponent." and, with
    /// `gain_control`, "Each opponent gains control of the permanent for which they were
    /// chosen.": the controller makes every choice, then the control changes happen at the
    /// same time (CR 608.2e–f). With fewer permanents than opponents, some aren't chosen.
    OpponentForEach { what: Sel, gain_control: bool },
    /// "For each player, you may cast a card that player milled this way without paying
    /// its mana cost.": at most one of each player's cards among `from`, one at a time in
    /// the order the caster chooses (CR 608.2g).
    CastOneOfEachPlayers { from: Sel },
}

impl Procedure {
    /// Whether the procedure makes the permanent it's performed for as it enters enter as
    /// a copy (a copy effect, CR 616.1c: applied before the other effects that modify how
    /// it enters).
    pub fn enters_as_copy(&self) -> bool {
        matches!(self, Procedure::EnterAsCopyOfOneExiled { .. })
    }

    /// Whether the procedure only chooses who performs an instruction, or what it's performed
    /// for, again and again: each is an action of its own (`trigger_timing::is_sequencing`).
    /// The others that have steps call [`Game::sequential_step`] between them.
    pub fn is_sequence(&self) -> bool {
        matches!(
            self,
            Procedure::DifferentPlayers(_) | Procedure::CastOneOfEachPlayers { .. }
        )
    }

    /// The zone the cards the procedure leaves as `vars::IT` were moved to ("the exiled
    /// cards"), if it leaves any.
    pub fn moved_cards(&self) -> Option<ZoneKind> {
        match self {
            Procedure::ExileTopThenDamageEach => Some(ZoneKind::Exile),
            _ => None,
        }
    }
}

/// Performs `p`.
pub fn perform(g: &mut Game, p: &Procedure, ctx: &mut Ctx) {
    match p {
        Procedure::PhaseInAndOut { kind } => phase_in_and_out(g, *kind),
        Procedure::ToggleTapped { who, kinds } => toggle_tapped(g, who, kinds, ctx),
        Procedure::OneAtATime {
            chooser,
            what,
            each,
        } => one_at_a_time(g, chooser, what, each, ctx),
        Procedure::TapToSave { tap, per, save } => tap_to_save(g, tap, *per, save, ctx),
        Procedure::KeepOneOfEachColor { discard } => keep_one_of_each_color(g, discard, ctx),
        Procedure::LookAtHandTopAndFaceDown { who } => look_at(g, who, ctx),
        Procedure::DamageTheyMayRedirect { amount } => damage_they_may_redirect(g, amount, ctx),
        Procedure::DoublingCoinFlips { opponent, stake } => {
            doubling_coin_flips(g, opponent, *stake, ctx)
        }
        Procedure::DifferentPlayers(steps) => different_players(g, steps, ctx),
        Procedure::AlternatingPicks { n } => alternating_picks(g, *n, ctx),
        Procedure::ColorPairPicks { n } => color_pair_picks(g, *n, ctx),
        Procedure::ReturnAurasOnto { onto } => return_auras_onto(g, onto, ctx),
        Procedure::PayLifeOrPutBack { n, life } => pay_life_or_put_back(g, *n, *life, ctx),
        Procedure::CreateThenFightDifferent { create, prey } => {
            let prey = g.eval_sel(&Sel::All(prey.clone()), ctx);
            g.exec(create, ctx);
            g.sequential_step();
            fight_different(g, &Sel::Var(vars::CREATED), prey, ctx)
        }
        Procedure::ExileTopThenDamageEach => exile_top_then_damage_each(g, ctx),
        Procedure::SearchThenTheyName { who } => search_then_they_name(g, who, ctx),
        Procedure::Redeal { first, then } => {
            let c = ctx.clone();
            g.atomically(|g| redeal(g, first, then, &c));
        }
        Procedure::ReverseTurnOrder => {
            g.turn_order_reversed = !g.turn_order_reversed;
            g.log(|g| {
                format!(
                    "Turn order reversed: play now proceeds to the {}",
                    if g.turn_order_reversed {
                        "right"
                    } else {
                        "left"
                    }
                )
            });
        }
        Procedure::HighestLifeTotalWins { tie_is_draw } => {
            highest_life_total_wins(g, *tie_is_draw, ctx)
        }
        Procedure::PlanarTopTwo => planar_top_two(g, ctx),
        Procedure::EnterAsCopyOfOneExiled { what, counter } => {
            enter_as_copy_of_one_exiled(g, what, counter, ctx)
        }
        Procedure::OpponentForEach { what, gain_control } => {
            opponent_for_each(g, what, *gain_control, ctx)
        }
        Procedure::CastOneOfEachPlayers { from } => cast_one_of_each_players(g, from, ctx),
        // Applied by `copy_rules::apply_copy_extras`, which knows the copy effect.
        Procedure::CopyEffectLasts(_) => {}
    }
}

fn of_kind(g: &Game, id: ObjectId, kind: Option<CardType>) -> bool {
    kind.is_none_or(|k| crate::kw::phasing::chars_now(g, id).is(k))
}

fn phase_in_and_out(g: &mut Game, kind: Option<CardType>) {
    let out: Vec<ObjectId> = g
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = g.obj(*id);
            !o.phased_out
                && of_kind(g, *id, kind)
                && o.has_keyword(crate::keywords::KeywordKind::Phasing)
        })
        .collect();
    // Those that phased out indirectly phase in with what they're attached to.
    let back: Vec<ObjectId> = g
        .battlefield
        .iter()
        .copied()
        .filter(|id| {
            let o = g.obj(*id);
            o.phased_out && !o.phased_out_indirectly && of_kind(g, *id, kind)
        })
        .collect();
    crate::kw::phasing::phase_out(g, out);
    for id in back {
        crate::kw::phasing::phase_in(g, id);
    }
}

fn toggle_tapped(g: &mut Game, who: &PlayerRef, kinds: &[CardType], ctx: &Ctx) {
    for p in g.eval_players(who, ctx) {
        let mine: Vec<ObjectId> = g
            .permanents_controlled_by(p)
            .into_iter()
            .filter(|id| kinds.iter().any(|k| g.obj(*id).chars.is(*k)))
            .collect();
        let (tapped, untapped): (Vec<ObjectId>, Vec<ObjectId>) =
            mine.into_iter().partition(|id| g.obj(*id).tapped);
        for id in tapped {
            g.untap(id);
        }
        for id in untapped {
            g.tap(id);
        }
    }
}

fn one_at_a_time(g: &mut Game, chooser: &PlayerRef, what: &Filter, each: &Effect, ctx: &mut Ctx) {
    let Some(p) = g.eval_player(chooser, ctx) else {
        return;
    };
    let objs: Vec<ObjectId> = g
        .permanent_ids()
        .into_iter()
        .filter(|id| g.matches(*id, what, ctx))
        .collect();
    let names = objs.iter().map(|c| g.describe(*c)).collect();
    let order = g.ask_order(p, "Choose them one at a time (first chosen first)", names);
    let saved = ctx.vars.get(&vars::IT).cloned();
    for (i, k) in order.into_iter().enumerate() {
        let Some(o) = objs.get(k).copied() else {
            continue;
        };
        ctx.set_var(vars::IT, vec![Entity::Object(o)]);
        ctx.nums.insert(CHOSEN_BEFORE, i as i64);
        g.exec(each, ctx);
    }
    ctx.nums.remove(&CHOSEN_BEFORE);
    match saved {
        Some(v) => ctx.set_var(vars::IT, v),
        None => {
            ctx.vars.remove(&vars::IT);
        }
    }
}

fn tap_to_save(g: &mut Game, tap: &Filter, per: u32, save: &Filter, ctx: &mut Ctx) {
    // CR 608.2e: the choices of what to tap are made in APNAP order, then the tapping
    // happens; then the choices of what to save, in APNAP order; then the destruction.
    let mut to_tap: Vec<(PlayerId, Vec<ObjectId>)> = Vec::new();
    for p in g.apnap() {
        let tappable: Vec<ObjectId> = g
            .permanents_controlled_by(p)
            .into_iter()
            .filter(|o| !g.obj(*o).tapped && g.matches(*o, tap, ctx))
            .collect();
        let n = tappable.len() as u32;
        let chosen = g.ask_objects(p, ctx.source, "Tap any number of them", tappable, 0, n);
        to_tap.push((p, chosen));
    }
    let quotas: Vec<(PlayerId, u32)> = to_tap
        .into_iter()
        .map(|(p, cs)| (p, cs.into_iter().filter(|c| g.tap(*c)).count() as u32))
        .collect();
    g.sequential_step();
    let mut saved: Vec<ObjectId> = Vec::new();
    for (p, tapped) in quotas {
        if tapped == 0 {
            continue;
        }
        let savable: Vec<ObjectId> = g
            .permanent_ids()
            .into_iter()
            .filter(|o| g.matches(*o, save, ctx))
            .collect();
        saved.extend(g.ask_objects(
            p,
            ctx.source,
            "Choose permanents to save",
            savable,
            0,
            per * tapped,
        ));
    }
    let doomed: Vec<ObjectId> = g
        .permanent_ids()
        .into_iter()
        .filter(|o| g.matches(*o, save, ctx) && !saved.contains(o))
        .collect();
    g.destroy_all(doomed, ctx.source, false);
}

fn keep_one_of_each_color(g: &mut Game, discard: &Filter, ctx: &mut Ctx) {
    // CR 608.2e: the players reveal their hands; then each chooses, in APNAP order; then
    // they discard at the same time.
    let hands: Vec<(PlayerId, Vec<ObjectId>)> = g
        .apnap()
        .into_iter()
        .map(|p| (p, g.player(p).hand.clone()))
        .collect();
    for (p, hand) in &hands {
        crate::reveal::reveal(g, *p, hand, ctx.source);
    }
    let mut discards: Vec<(PlayerId, Vec<ObjectId>)> = Vec::new();
    for (p, hand) in hands {
        // A multicolored card may be the one kept for each of its colors (register
        // `one-of-each-quality-may-repeat-an-object`).
        let mut kept: Vec<ObjectId> = Vec::new();
        for c in Color::ALL {
            let of_color: Vec<ObjectId> = hand
                .iter()
                .copied()
                .filter(|id| g.obj(*id).chars.colors.contains(c))
                .collect();
            if of_color.is_empty() {
                continue;
            }
            let chosen = g.ask_objects(
                p,
                ctx.source,
                &format!("Choose a {} card to keep", c.word()),
                of_color,
                1,
                1,
            );
            kept.extend(chosen);
        }
        let rest = hand
            .into_iter()
            .filter(|id| !kept.contains(id) && g.matches(*id, discard, ctx))
            .collect();
        discards.push((p, rest));
    }
    let all: Vec<(PlayerId, ObjectId)> = discards
        .into_iter()
        .flat_map(|(p, cs)| cs.into_iter().map(move |c| (p, c)))
        .collect();
    if !all.is_empty() {
        g.discard_together(&all, ctx.source);
    }
}

fn look_at(g: &mut Game, who: &PlayerRef, ctx: &mut Ctx) {
    let viewer = ctx.controller;
    for p in g.eval_players(who, ctx) {
        let hand = g.player(p).hand.clone();
        let top = g.library_top(p);
        let face_down: Vec<ObjectId> = g
            .permanents_controlled_by(p)
            .into_iter()
            .filter(|id| g.obj(*id).face_down && g.obj(*id).is_creature())
            .collect();
        g.log(|g| {
            let name = |id: ObjectId| {
                g.obj(id)
                    .card
                    .as_ref()
                    .map_or_else(|| g.describe(id), |c| format!("{} {id}", c.name))
            };
            format!(
                "{viewer} looks at {p}'s hand ({}), the top card of their library ({}) and their face-down creatures ({})",
                hand.iter().map(|id| name(*id)).collect::<Vec<_>>().join(", "),
                top.map_or_else(|| "none".to_string(), name),
                face_down.iter().map(|id| name(*id)).collect::<Vec<_>>().join(", ")
            )
        });
    }
}

fn damage_they_may_redirect(g: &mut Game, amount: &Value, ctx: &mut Ctx) {
    let (Some(src), Some(t)) = (
        ctx.source,
        ctx.targets.first().and_then(|v| v.first()).copied(),
    ) else {
        return;
    };
    let x = g.eval_value(amount, ctx).max(0) as u32;
    let chooser = match t {
        Entity::Player(p) => p,
        Entity::Object(o) => g.obj(o).controller,
    };
    let creatures: Vec<ObjectId> = g
        .permanents_controlled_by(chooser)
        .into_iter()
        .filter(|o| g.obj(*o).is_creature())
        .collect();
    let mut to = t;
    if !creatures.is_empty()
        && g.ask_yes_no(
            chooser,
            Some(src),
            "Have a creature you control be dealt the damage instead?",
            false,
        )
    {
        if let Some(c) = g
            .ask_objects(
                chooser,
                Some(src),
                "Choose a creature",
                creatures.clone(),
                1,
                1,
            )
            .first()
            .filter(|c| creatures.contains(c))
        {
            to = Entity::Object(*c);
        }
    }
    if x > 0 {
        g.deal_damage(src, to, x, false);
    }
}

fn doubling_coin_flips(g: &mut Game, opponent: &PlayerRef, stake: u32, ctx: &mut Ctx) {
    let Some(opp) = g.eval_player(opponent, ctx) else {
        return;
    };
    let you = ctx.controller;
    let mut stake = stake.max(1);
    loop {
        crate::dice::flip(g, &CoinFlip::new(), ctx);
        g.sequential_step();
        let won = ctx.nums.get(&crate::dice::WINS).copied().unwrap_or(0) > 0;
        let decider = if won {
            g.gain_life(you, stake);
            g.lose_life(opp, stake);
            you
        } else {
            g.lose_life(you, stake);
            g.gain_life(opp, stake);
            opp
        };
        if g.result.is_some() || !g.player(you).in_game() || !g.player(opp).in_game() {
            break;
        }
        stake = (stake.saturating_mul(2)).min(MAX_STAKE);
        if !g.ask_yes_no(
            decider,
            ctx.source,
            &format!("Flip again for {stake} life?"),
            false,
        ) {
            break;
        }
    }
}

fn different_players(g: &mut Game, steps: &[(String, Effect)], ctx: &mut Ctx) {
    let mut taken: Vec<PlayerId> = Vec::new();
    for (i, (words, e)) in steps.iter().enumerate() {
        let candidates: Vec<Entity> = g
            .players_in_game()
            .into_iter()
            .filter(|p| !taken.contains(p))
            .map(Entity::Player)
            .collect();
        if candidates.is_empty() {
            return;
        }
        let prompt = match i {
            0 => format!("Choose a player: they {words}"),
            1 => format!("Choose a second player to {words}"),
            2 => format!("Choose a third player to {words}"),
            _ => format!("Choose another player to {words}"),
        };
        let chosen = g
            .ask_entities(
                ctx.controller,
                ctx.source,
                &prompt,
                candidates.clone(),
                1,
                1,
            )
            .into_iter()
            .find(|e| candidates.contains(e))
            .or_else(|| candidates.first().copied());
        let Some(Entity::Player(p)) = chosen else {
            return;
        };
        g.log(|_| format!("{} chooses {p}", ctx.controller));
        taken.push(p);
        g.exec(
            &Effect::AsPlayer {
                who: PlayerRef::Player(p),
                effect: Box::new(e.clone()),
            },
            ctx,
        );
    }
}

/// The cards [`Procedure::CastOneOfEachPlayers`] still offers, and the one chosen (or the
/// permanent [`Procedure::OpponentForEach`] is giving away).
const OFFERED: Var = vars::USER + 62_002;
const OFFERED_CHOICE: Var = vars::USER + 62_003;

fn opponent_for_each(g: &mut Game, what: &Sel, gain_control: bool, ctx: &mut Ctx) {
    let you = ctx.controller;
    let permanents = g.resolve_objects(what, ctx);
    let mut left: Vec<PlayerId> = g.opponents(you);
    let mut chosen: Vec<(ObjectId, PlayerId)> = Vec::new();
    for o in permanents {
        if !g.is_live(o) || g.obj(o).zone != Zone::Battlefield {
            continue;
        }
        let prompt = format!("Choose an opponent for {}", g.describe(o));
        let Some(p) = crate::choosing_opponent::pick(g, you, ctx.source, &left, &prompt, false)
        else {
            break;
        };
        g.log(|g| format!("{you} chooses {p} for {}", g.describe(o)));
        left.retain(|q| *q != p);
        chosen.push((o, p));
    }
    if !gain_control {
        return;
    }
    let grants: Vec<_> = chosen
        .into_iter()
        .filter_map(|(o, p)| {
            ctx.set_var(OFFERED, vec![Entity::Object(o)]);
            crate::control_change::plan_gain_control(
                g,
                &Sel::Var(OFFERED),
                &PlayerRef::Player(p),
                &Duration::Permanent,
                ctx,
            )
        })
        .collect();
    ctx.vars.remove(&OFFERED);
    for grant in &grants {
        crate::control_change::apply(g, grant, ctx);
    }
    g.recompute();
}

fn cast_one_of_each_players(g: &mut Game, from: &Sel, ctx: &mut Ctx) {
    let mut left = g.resolve_objects(from, ctx);
    let mut any = false;
    // One spell at a time: which card to cast next is chosen once the last spell is on the
    // stack (it may be a target of the next one).
    while !left.is_empty() {
        ctx.set_var(OFFERED, left.iter().map(|o| Entity::Object(*o)).collect());
        ctx.set_var(OFFERED_CHOICE, Vec::new());
        // Milled cards that went to another public zone than the graveyard can still be
        // found (CR 701.17c).
        let zones = [ZoneKind::Graveyard, ZoneKind::Exile];
        g.exec(
            &Effect::CastCard {
                who: PlayerRef::You,
                what: Sel::Choose {
                    chooser: PlayerRef::You,
                    filter: Filter::and(vec![
                        Filter::In(Box::new(Sel::Var(OFFERED))),
                        Filter::Or(zones.into_iter().map(Filter::InZone).collect()),
                        Filter::not(Filter::Type(CardType::Land)),
                    ]),
                    count: Value::c(1),
                    up_to: true,
                    store: Some(OFFERED_CHOICE),
                },
                free: true,
                optional: false,
            },
            ctx,
        );
        let Some(card) = ctx
            .vars
            .get(&OFFERED_CHOICE)
            .and_then(|v| v.first())
            .and_then(|e| e.object())
        else {
            break;
        };
        if ctx.prev_happened {
            any = true;
            let owner = g.obj(card).owner;
            left.retain(|o| g.obj(*o).owner != owner);
        } else {
            // It couldn't be cast: another of that player's cards may be.
            left.retain(|o| *o != card);
        }
        if g.result.is_some() || !g.player(ctx.controller).in_game() {
            break;
        }
    }
    ctx.vars.remove(&OFFERED);
    ctx.vars.remove(&OFFERED_CHOICE);
    ctx.prev_happened = any;
}

/// The card `c` of a library as the object it is now that others above it may have left (CR
/// 401.6).
fn now(g: &mut Game, c: ObjectId) -> ObjectId {
    if g.dirty {
        g.recompute();
    }
    crate::zones::revealed_again(g, c)
}

/// Moves `c` (still in `you`'s library) into `you`'s hand or onto the bottom of the
/// library.
fn put_from_library(
    g: &mut Game,
    you: PlayerId,
    by: PlayerId,
    c: ObjectId,
    to_hand: bool,
    src: Option<ObjectId>,
) {
    let c = now(g, c);
    if !g.is_live(c) || g.obj(c).zone != Zone::Library(you) {
        return;
    }
    if !to_hand {
        crate::library::put_on_bottom(g, you, &[c]);
        return;
    }
    g.move_object_ev(MoveEv {
        obj: c,
        to: Zone::Hand(you),
        pos: LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(by),
        etb: EtbInfo::default(),
        source: src,
    });
}

fn alternating_picks(g: &mut Game, n: u32, ctx: &mut Ctx) {
    let you = ctx.controller;
    let src = ctx.source;
    let mut cards = crate::library::top_cards(g, you, n);
    crate::reveal::reveal(g, you, &cards, src);
    let opps: Vec<PlayerId> = g.opponents(you);
    let mut opp: Option<PlayerId> = None;
    // You, (choose an opponent), they, you, they; the last card to your hand.
    for (step, to_hand) in [true, false, true, false].into_iter().enumerate() {
        if cards.is_empty() {
            break;
        }
        for c in &mut cards {
            *c = now(g, *c);
        }
        if step == 1 {
            opp = crate::choosing_opponent::pick(g, you, src, &opps, "Choose an opponent", true);
        }
        let who = if to_hand { you } else { opp.unwrap_or(you) };
        let prompt = if to_hand {
            "Put one into your hand"
        } else {
            "Put one on the bottom of their library"
        };
        let c = g
            .ask_objects(who, src, prompt, cards.clone(), 1, 1)
            .first()
            .copied()
            .filter(|c| cards.contains(c))
            .unwrap_or(cards[0]);
        cards.retain(|x| *x != c);
        put_from_library(g, you, who, c, to_hand, src);
    }
    for c in cards {
        put_from_library(g, you, you, c, true, src);
    }
}

fn color_pair_picks(g: &mut Game, n: u32, ctx: &mut Ctx) {
    let you = ctx.controller;
    let src = ctx.source;
    let cards = crate::library::top_cards(g, you, n);
    crate::reveal::reveal(g, you, &cards, src);
    let mut chosen: Vec<ObjectId> = Vec::new();
    for (i, a) in Color::ALL.iter().enumerate() {
        for b in &Color::ALL[i + 1..] {
            let mut pair = ColorSet::NONE;
            pair.insert(*a);
            pair.insert(*b);
            let cands: Vec<ObjectId> = cards
                .iter()
                .copied()
                .filter(|c| !chosen.contains(c) && g.obj(*c).chars.colors == pair)
                .collect();
            if let Some(c) = g
                .ask_objects(
                    you,
                    src,
                    &format!("Choose a card that's exactly {} and {}", a.word(), b.word()),
                    cands.clone(),
                    1,
                    1,
                )
                .first()
                .filter(|c| cands.contains(c))
            {
                chosen.push(*c);
            }
        }
    }
    let moves: Vec<MoveEv> = chosen
        .iter()
        .map(|c| MoveEv {
            obj: *c,
            to: Zone::Hand(you),
            pos: LibraryPosition::Top,
            cause: MoveCause::Effect,
            by: Some(you),
            etb: EtbInfo::default(),
            source: src,
        })
        .collect();
    // The rest on the bottom in a random order, at the same time.
    let rest: Vec<ObjectId> = cards.into_iter().filter(|c| !chosen.contains(c)).collect();
    let rest = crate::library::Arrangement {
        library: you,
        cards: crate::library::random_order(g, you, &rest),
        pos: LibraryPosition::Bottom,
    };
    g.move_objects_arranging(moves, vec![rest]);
}

fn return_auras_onto(g: &mut Game, onto: &Filter, ctx: &mut Ctx) {
    let you = ctx.controller;
    let auras: Vec<ObjectId> = g
        .player(you)
        .graveyard
        .iter()
        .copied()
        .filter(|c| g.obj(*c).chars.has_subtype("Aura"))
        .collect();
    // Whether each can be attached is checked before any of them return.
    let hosts: Vec<ObjectId> = g
        .permanent_ids()
        .into_iter()
        .filter(|o| g.matches(*o, onto, ctx))
        .collect();
    let mut moves = Vec::new();
    for a in auras {
        let ok: Vec<ObjectId> = hosts
            .iter()
            .copied()
            .filter(|c| crate::attach::can_attach(g, a, Entity::Object(*c)))
            .collect();
        let prompt = format!("Choose what {} enchants", g.describe(a));
        let Some(c) = g
            .ask_objects(you, ctx.source, &prompt, ok.clone(), 1, 1)
            .first()
            .copied()
            .filter(|c| ok.contains(c))
            .or_else(|| ok.first().copied())
        else {
            continue;
        };
        moves.push(MoveEv {
            obj: a,
            to: Zone::Battlefield,
            pos: LibraryPosition::Top,
            cause: MoveCause::Return,
            by: Some(you),
            etb: EtbInfo {
                controller: Some(you),
                attach_to: Some(Entity::Object(c)),
                attach_specified: true,
                ..Default::default()
            },
            source: ctx.source,
        });
    }
    if !moves.is_empty() {
        g.move_objects(moves);
    }
}

fn pay_life_or_put_back(g: &mut Game, n: u32, life: u32, ctx: &mut Ctx) {
    let you = ctx.controller;
    let src = ctx.source;
    let drawn: Vec<ObjectId> = g
        .turn_events
        .iter()
        .chain(g.events.iter())
        .filter_map(|e| match e {
            Event::Drew { player, card, .. } if *player == you => Some(*card),
            _ => None,
        })
        .filter(|c| g.is_live(*c) && g.obj(*c).zone == Zone::Hand(you))
        .collect();
    let k = (drawn.len() as u32).min(n);
    let chosen = g.ask_objects(
        you,
        src,
        &format!("Choose {n} cards drawn this turn"),
        drawn,
        k,
        k,
    );
    // What happens to each is decided first; then it happens at the same time (CR 608.2f: an
    // action taken on several objects is processed simultaneously): the life paid for several
    // of them is one payment, and the cards put back go on top together, so their owner
    // arranges them (CR 401.4; asked by `move_objects`).
    let (mut kept, mut back) = (Vec::new(), Vec::new());
    for c in chosen {
        let opts = vec![
            "Put it on top of your library".to_string(),
            format!("Pay {life} life"),
        ];
        let prompt = format!("{}: put it back or pay {life} life?", g.describe(c));
        let total = life * (kept.len() as u32 + 1);
        let pay = g.can_pay_life(you, total) && g.ask_option(you, Some(c), &prompt, opts) == 1;
        if pay {
            kept.push(c);
        } else {
            back.push(c);
        }
    }
    if !kept.is_empty() && !g.pay_life(you, life * kept.len() as u32) {
        back.append(&mut kept);
    }
    let moves: Vec<MoveEv> = back
        .into_iter()
        .map(|c| MoveEv {
            obj: c,
            to: Zone::Library(you),
            pos: LibraryPosition::Top,
            cause: MoveCause::Effect,
            by: Some(you),
            etb: EtbInfo::default(),
            source: src,
        })
        .collect();
    if !moves.is_empty() {
        g.move_objects(moves);
    }
}

fn on_battlefield_creature(g: &Game, id: ObjectId) -> bool {
    g.is_live(id) && g.obj(id).zone == Zone::Battlefield && g.obj(id).is_creature()
}

fn fight_different(g: &mut Game, fighters: &Sel, prey: Vec<Entity>, ctx: &mut Ctx) {
    let prey: Vec<ObjectId> = prey.into_iter().filter_map(Entity::object).collect();
    let mut fighters: Vec<ObjectId> = g
        .eval_sel(fighters, ctx)
        .into_iter()
        .filter_map(Entity::object)
        .collect();
    // The controller chooses which fights which (Ezuri's Predation's ruling: "You choose
    // which Beast is fighting which creature an opponent controls."). With fewer fighters
    // than creatures (a replacement effect created fewer), each fighter is given its
    // creature, so the controller also chooses which creatures go unfought; otherwise each
    // creature is given its fighter, and the extra fighters don't fight.
    let mut pairs = Vec::new();
    if fighters.len() < prey.len() {
        let mut prey = prey;
        for t in fighters {
            if prey.is_empty() {
                break;
            }
            let pick = g.ask_objects(
                ctx.controller,
                ctx.source,
                &format!("Choose what {} fights", g.describe(t)),
                prey.clone(),
                1,
                1,
            );
            let c = pick
                .first()
                .copied()
                .filter(|c| prey.contains(c))
                .unwrap_or(prey[0]);
            prey.retain(|x| *x != c);
            pairs.push((t, c));
        }
    } else {
        for c in prey {
            if fighters.is_empty() {
                break;
            }
            let pick = g.ask_objects(
                ctx.controller,
                ctx.source,
                &format!("Choose what fights {}", g.describe(c)),
                fighters.clone(),
                1,
                1,
            );
            let t = pick
                .first()
                .copied()
                .filter(|t| fighters.contains(t))
                .unwrap_or(fighters[0]);
            fighters.retain(|x| *x != t);
            pairs.push((t, c));
        }
    }
    // CR 701.14a-b: each deals damage equal to its power to the other, all at once; a
    // fight with a creature that isn't on the battlefield deals no damage, and neither
    // fights.
    let mut events = Vec::new();
    let mut fought = Vec::new();
    for (t, c) in pairs {
        if !on_battlefield_creature(g, t) || !on_battlefield_creature(g, c) {
            continue;
        }
        fought.extend([t, c]);
        let (pt, pc) = (
            g.obj(t).power().max(0) as u32,
            g.obj(c).power().max(0) as u32,
        );
        if pt > 0 {
            events.push((t, Entity::Object(c), pt));
        }
        if pc > 0 {
            events.push((c, Entity::Object(t), pc));
        }
    }
    if !events.is_empty() {
        g.deal_damage_batch(events, false);
    }
    g.emit_fought(&fought);
    note_fought(ctx, fought);
}

/// Records that `fighters` fought during the resolution, for "a creature that fought this
/// way": with those that fought earlier in it.
pub fn note_fought(ctx: &mut Ctx, fighters: Vec<ObjectId>) {
    let mut all = ctx.vars.get(&vars::FOUGHT).cloned().unwrap_or_default();
    for f in fighters.into_iter().map(Entity::Object) {
        if !all.contains(&f) {
            all.push(f);
        }
    }
    ctx.set_var(vars::FOUGHT, all);
}

fn exile_top_then_damage_each(g: &mut Game, ctx: &mut Ctx) {
    let mut remaining: Vec<Entity> = ctx.targets.first().cloned().unwrap_or_default();
    // Illegal targets aren't affected (CR 608.2b).
    remaining.retain(|e| match e {
        Entity::Player(p) => g.player(*p).in_game(),
        Entity::Object(o) => g.is_live(*o) && g.obj(*o).zone == Zone::Battlefield,
    });
    let mut exiled = Vec::new();
    let order = g.apnap();
    // The player a target affects: itself, or the permanent's controller.
    let affected = |g: &Game, e: &Entity| -> usize {
        let p = match e {
            Entity::Player(p) => *p,
            Entity::Object(o) => g.obj(*o).controller,
        };
        order.iter().position(|q| *q == p).unwrap_or(usize::MAX)
    };
    while !remaining.is_empty() {
        // APNAP order first (the first player in it with a remaining target) ...
        let first = remaining.iter().map(|e| affected(g, e)).min().unwrap_or(0);
        let options: Vec<Entity> = remaining
            .iter()
            .copied()
            .filter(|e| affected(g, e) == first)
            .collect();
        // ... then the target considered next among those: chosen by the controller.
        let next = if options.len() == 1 {
            options[0]
        } else {
            g.ask_entities(
                ctx.controller,
                ctx.source,
                "Choose the next target",
                options.clone(),
                1,
                1,
            )
            .first()
            .copied()
            .filter(|e| options.contains(e))
            .unwrap_or(options[0])
        };
        remaining.retain(|e| *e != next);
        g.exec(
            &Effect::Exile {
                what: Sel::TopOfLibrary(PlayerRef::You, Value::c(1)),
                face_down: false,
                link: false,
            },
            ctx,
        );
        let card = ctx
            .vars
            .get(&vars::IT)
            .and_then(|v| v.first())
            .and_then(|e| e.object());
        let Some(card) = card else {
            continue;
        };
        exiled.push(Entity::Object(card));
        g.sequential_step();
        let mv = g.mana_value_of(card);
        if let Some(src) = ctx.source {
            if mv > 0 {
                g.deal_damage(src, next, mv, false);
                g.sequential_step();
            }
        }
    }
    // "the exiled cards".
    ctx.set_var(vars::IT, exiled);
}

fn search_then_they_name(g: &mut Game, who: &PlayerRef, ctx: &mut Ctx) {
    let Some(them) = g.eval_player(who, ctx) else {
        return;
    };
    let you = ctx.controller;
    let src = ctx.source;
    // CR 701.23: search that player's library for a card (any card, hidden): a quantity
    // of cards, found if there's one (CR 701.23d), within what search effects allow (a
    // player who can't search finds nothing; a search of the top cards only, 701.23f).
    let found = crate::library::search(g, you, them, &Filter::Card, 1, ctx);
    let named = match g.ask(
        them,
        crate::decision::Decision::NameCard {
            source: src,
            prompt: "Choose a card name".into(),
        },
    ) {
        crate::decision::Answer::Text(t) if crate::choices::valid_card_name(t.trim(), None) => {
            Some(t.trim().to_string())
        }
        _ => None,
    };
    if let Some(c) = found.first().copied() {
        let o = g.obj(c);
        let creature = o.chars.is_creature();
        let has_name = named.as_deref().is_some_and(|n| o.chars.has_name(n));
        if creature
            && !has_name
            && g.obj(c).zone == Zone::Library(them)
            && g.ask_yes_no(
                you,
                src,
                "Put it onto the battlefield under your control?",
                true,
            )
        {
            g.move_object_ev(MoveEv {
                obj: c,
                to: Zone::Battlefield,
                pos: LibraryPosition::Top,
                cause: MoveCause::Search,
                by: Some(you),
                etb: EtbInfo {
                    controller: Some(you),
                    ..Default::default()
                },
                source: src,
            });
        }
    }
    g.shuffle_library(them);
}

fn onto_battlefield(g: &mut Game, cards: &[(PlayerId, ObjectId)], ctx: &Ctx) {
    let moves: Vec<MoveEv> = cards
        .iter()
        .filter(|(p, c)| g.player(*p).library.contains(c))
        .map(|(p, c)| MoveEv {
            obj: *c,
            to: Zone::Battlefield,
            pos: LibraryPosition::Top,
            cause: MoveCause::Effect,
            by: Some(*p),
            etb: EtbInfo {
                controller: Some(*p),
                ..Default::default()
            },
            source: ctx.source,
        })
        .collect();
    if !moves.is_empty() {
        g.move_objects(moves);
    }
}

fn redeal(g: &mut Game, first: &[CardType], then: &[CardType], ctx: &Ctx) {
    let players: Vec<PlayerId> = g.apnap();
    // 1) Each player counts the permanents they own.
    let counts: Vec<(PlayerId, u32)> = players
        .iter()
        .map(|p| (*p, g.permanents().filter(|o| o.owner == *p).count() as u32))
        .collect();
    // 2) Each player shuffles them into their library.
    let perms: Vec<ObjectId> = g.permanents().map(|o| o.id).collect();
    crate::shuffle_rules::shuffle_into(g, &perms, Vec::new(), ctx, None);
    // 3) Each player reveals that many cards.
    let mut revealed: Vec<(PlayerId, Vec<ObjectId>)> = Vec::new();
    for (p, n) in counts {
        let cards = crate::library::top_cards(g, p, n);
        crate::reveal::reveal(g, p, &cards, ctx.source);
        revealed.push((p, cards));
    }
    let of_types = |g: &Game, types: &[CardType]| -> Vec<(PlayerId, ObjectId)> {
        revealed
            .iter()
            .flat_map(|(p, cs)| cs.iter().map(move |c| (*p, *c)))
            .filter(|(_, c)| types.iter().any(|t| g.obj(*c).chars.is(*t)))
            .collect()
    };
    // 4) The first group, at the same time; 5) then the second.
    let a = of_types(g, first);
    onto_battlefield(g, &a, ctx);
    let b = of_types(g, then);
    onto_battlefield(g, &b, ctx);
    // 6) The rest go to the bottom, in any order (CR 401.4: each player orders their own).
    for (p, cs) in &revealed {
        let rest: Vec<ObjectId> = cs
            .iter()
            .copied()
            .filter(|c| g.player(*p).library.contains(c))
            .collect();
        let names = rest
            .iter()
            .map(|c| g.obj(*c).chars.name.to_string())
            .collect();
        // Listed top first: the last one ends up at the very bottom.
        let mut order: Vec<ObjectId> = g
            .ask_order(
                *p,
                "Order the cards to put on the bottom (top first)",
                names,
            )
            .into_iter()
            .map(|i| rest[i])
            .collect();
        order.reverse();
        crate::library::put_on_bottom(g, *p, &order);
    }
}

fn highest_life_total_wins(g: &mut Game, tie_is_draw: bool, ctx: &Ctx) {
    let players = g.players_in_game();
    let Some(best) = players.iter().map(|p| g.player(*p).life).max() else {
        return;
    };
    let top: Vec<PlayerId> = players
        .into_iter()
        .filter(|p| g.player(*p).life == best)
        .collect();
    if top.len() == 1 {
        g.players_win(&top);
    } else if tie_is_draw {
        // CR 104.4c: an effect states that the game is a draw.
        g.game_is_a_draw(ctx.controller);
    }
}

fn planar_top_two(g: &mut Game, ctx: &Ctx) {
    let p = ctx.controller;
    let top: Vec<ObjectId> = crate::planechase::planar_deck(g, p)
        .into_iter()
        .take(2)
        .collect();
    if top.len() < 2 {
        return;
    }
    let ans = g.ask_objects(
        p,
        ctx.source,
        "Put a card on the bottom of your planar deck",
        top.clone(),
        1,
        1,
    );
    // Default: keep the top card on top.
    let bottom = ans
        .first()
        .copied()
        .filter(|o| top.contains(o))
        .unwrap_or(top[1]);
    // The planar deck is the face-down planar cards of the command zone, top first.
    g.command.retain(|c| *c != bottom);
    g.command.push(bottom);
    g.dirty = true;
}

fn enter_as_copy_of_one_exiled(g: &mut Game, what: &Filter, counter: &CounterKind, ctx: &mut Ctx) {
    let you = ctx.controller;
    // CR 614.13a: the card that will become the permanent, and the other objects entering
    // or leaving a zone with it, can't be chosen (The Mimeoplasm put onto the battlefield
    // from a graveyard can't exile itself).
    let cands: Vec<ObjectId> = g
        .players
        .iter()
        .flat_map(|p| p.graveyard.iter().copied())
        .filter(|c| !crate::zones::changing_zones_with_entering(g, *c) && g.matches(*c, what, ctx))
        .collect();
    // Exactly two (The Mimeoplasm's rulings): with fewer, none.
    if cands.len() < 2 || !g.ask_yes_no(you, ctx.source, "Exile two cards from graveyards?", true) {
        return;
    }
    let two = g.ask_objects(you, ctx.source, "Choose two cards", cands.clone(), 2, 2);
    let two: Vec<ObjectId> = if two.len() == 2 && two.iter().all(|c| cands.contains(c)) {
        two
    } else {
        cands[..2].to_vec()
    };
    let moves = two
        .iter()
        .map(|c| MoveEv {
            obj: *c,
            to: Zone::Exile,
            pos: LibraryPosition::Top,
            cause: MoveCause::Exile,
            by: Some(you),
            etb: EtbInfo::default(),
            source: ctx.source,
        })
        .collect();
    // (They're exiled as the permanent enters, `entry_actions.rs`; until then they're the
    // cards in the graveyards.)
    let exiled: Vec<ObjectId> = g.move_objects(moves).into_iter().flatten().collect();
    if exiled.len() != 2 {
        return;
    }
    if g.dirty {
        g.recompute();
    }
    let copy = g
        .ask_objects(
            you,
            ctx.source,
            "Choose the card to copy",
            exiled.clone(),
            1,
            1,
        )
        .first()
        .copied()
        .filter(|c| exiled.contains(c))
        .unwrap_or(exiled[0]);
    let other = exiled.into_iter().find(|c| *c != copy).unwrap_or(copy);
    let power = g.obj(other).power();
    // The counters go with the copy effect, as an exception's do: a copy effect applied after it
    // undoes them (CR 707.9e; register `enters-with-if-it-copied-lost-to-a-later-copy-effect`).
    let counters = crate::copy_rules::CopyExtra {
        ctx: Ctx::new(ctx.source, you),
        only_if: None,
        mods: vec![],
        effect: Effect::EnterWithCounters {
            kind: counter.clone(),
            n: Value::Const(power),
        },
    };
    if let Some(em) = ctx.entering.as_mut() {
        em.copy_of = Some(copy);
        em.copy_extras.push(counters);
    }
}
