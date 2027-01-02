//! Evaluation of the ability language: [`Filter`], [`PlayerFilter`], [`Value`],
//! [`Condition`], [`Sel`], and [`PlayerRef`] against the game state, relative to a
//! [`Ctx`] (the source, its controller, chosen targets, variables, trigger event).

use crate::ability::*;
use crate::game::Game;
use crate::object::*;
use crate::types::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;

/// How many times over an instruction was carried out ([`Ctx::reflexive_times`]).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TimesDone {
    pub times: u32,
    /// The tokens it created each time, if it created them more than once: "that token" of each
    /// of the reflexive abilities is the one created that time (`tokens::times_created`).
    pub tokens: Vec<Vec<Entity>>,
}

/// Context for evaluating and resolving abilities.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Ctx {
    /// The object whose ability this is (or the spell itself).
    pub source: Option<ObjectId>,
    pub controller: PlayerId,
    /// The resolving stack object, if any.
    pub stack_obj: Option<ObjectId>,
    /// Target slots of the current mode (legal targets only during resolution).
    pub targets: Vec<Vec<Entity>>,
    pub divided: Vec<Vec<u32>>,
    pub x: i32,
    /// X was defined by the resolving ability's text ([`Effect::SetX`], e.g. "ward {X},
    /// where X is ...", CR 702.21b), so no player chooses it when a cost with X is paid.
    #[serde(default)]
    pub x_defined: bool,
    pub vars: BTreeMap<Var, Vec<Entity>>,
    /// While an "if" about the cards a melded or merged permanent became is carried out for
    /// some of them ("If it's a Spirit, put a +1/+1 counter on it"): the others, which "it"
    /// doesn't mean meanwhile (`merge::if_for_each`; CR 713.8c, 731.3c).
    #[serde(default)]
    pub left_out: Vec<ObjectId>,
    pub nums: BTreeMap<Var, i64>,
    /// Each player's own running totals ([`Effect::AddToPlayerTally`],
    /// [`Value::PlayerTally`]): (variable, player, total).
    #[serde(default)]
    pub tallies: Vec<(Var, PlayerId, i64)>,
    pub event: Option<EventInfo>,
    /// The permanents immediately before the trigger event, while the intervening "if" of
    /// an ability that looks back in time is checked as it triggers (CR 603.10,
    /// 603.4; see `Game::lookback_battlefield`): conditions about the battlefield see
    /// these instead of the permanents now.
    #[serde(skip)]
    pub battlefield_before: Option<std::sync::Arc<Vec<ObjectId>>>,
    /// For what's done instead of one of several simultaneous events: the objects, by
    /// number, that the event's other parts have put where they are. It's one event (CR
    /// 614.6), so it doesn't find them there: Nefarious Lich's "exile that many cards from
    /// your graveyard instead" doesn't find a card milled instead of other damage
    /// (`Game::carry_out_instead`). A triggered ability it creates resolves once the event is
    /// over, and finds them.
    #[serde(skip)]
    pub arrived_meanwhile: Option<std::ops::Range<u32>>,
    /// Current player in a "for each player" loop.
    pub iter_player: Option<PlayerId>,
    /// Whether the last instruction was done, as "If [a player] [does, doesn't, or can't]"
    /// asks (`Condition::PrevHappened`): whether the player chose to do it, or started to,
    /// "regardless of what events actually occurred" (CR 118.12). A move, tokens or
    /// counters a replacement effect changed (Containment Priest exiling the card instead)
    /// were still done; an action that couldn't start (no card to move, a "can't" effect)
    /// wasn't.
    pub prev_happened: bool,
    /// `prev_happened` holds only because the action was started: a replacement effect made
    /// its event another one, so "When you do", which triggers on the event itself (CR
    /// 603.12, Ajani, Nacatl Avenger's ruling), didn't happen. Cleared by every other
    /// instruction (`Game::exec`).
    #[serde(default)]
    pub only_started: bool,
    /// Whether an optional action this resolution offered ("you may [action]", "you may pay
    /// [cost]") was taken, `None` if it offered none: the action "Do this only once each
    /// turn" is about (CR 603.2h), whatever the instructions after it did
    /// (`once_each_turn::offered`).
    #[serde(default)]
    pub offer_taken: Option<bool>,
    /// While an ability with "Do this only once each turn" resolves: the action it offers.
    #[serde(default)]
    pub once_action: Option<crate::once_each_turn::OnceAction>,
    /// Whether an instruction carried out since this was last cleared was done (or records
    /// nothing about it), as `prev_happened` said right after it: one of the instructions of
    /// "you may [A], then [B]" being done is enough for the action to have been taken.
    #[serde(default)]
    pub any_done: bool,
    /// Whether the previous "you may" was taken (`Condition::PrevChosen`).
    #[serde(default)]
    pub prev_chosen: bool,
    /// The number of the last instruction that set one (`Value::Prev`): read with
    /// [`Ctx::prev_value`], set with [`Ctx::set_prev_value`] (private, so every write sets
    /// `prev_value_set`).
    prev_value: i64,
    /// Whether an instruction set `prev_value` ("that many", "the life lost this way") since
    /// this was last cleared: an "each player" instruction clears it as each player's part
    /// begins, so a part that sets the number to the value it already had still counts
    /// (`simultaneous::Frames`). Set by [`Ctx::set_prev_value`].
    #[serde(default)]
    pub prev_value_set: bool,
    /// How many times the event of a reflexive triggered ability that follows happened,
    /// set by an instruction that can happen "several times over": putting N counters on
    /// one object puts N counters once for every N counters put (a replacement such as
    /// Doubling Season's putting more; Craig Boone, Novac Guard ruling; CR 603.12a).
    /// Cleared by every other instruction.
    #[serde(default)]
    pub reflexive_times: Option<TimesDone>,
    pub prev_affected: Vec<Entity>,
    pub cast: Option<CastInfo>,
    pub ability_uid: u64,
    pub link: u16,
    /// Source characteristics as last known (for abilities whose source left).
    pub source_lki: Option<Box<Characteristics>>,
    /// Filters are evaluated without regard to ranges of influence: the caller applies
    /// the limited range of influence option itself (CR 801.13b).
    #[serde(default)]
    pub ignore_range: bool,
    /// Chosen opponent ("choose an opponent").
    pub chosen_player: Option<PlayerId>,
    /// For a delayed or reflexive triggered ability: what the abilities linked to it had
    /// chosen for its source as it was created ("Choose a color. Whenever this creature
    /// becomes blocked by a creature of that color this turn, destroy that creature."). What
    /// another resolution chooses for that source later isn't what it refers to (CR 607.2d,
    /// 608.2h); what it chooses itself as it resolves is ([`crate::choices::make_choice`]).
    /// See [`crate::choices::keep_for_later`].
    #[serde(default)]
    pub choices_then: Option<Box<Choices>>,
    /// Set while an "as this enters" replacement effect is being applied: modifications
    /// to how the permanent enters made by [`Effect::EnterTapped`] and
    /// [`Effect::EnterWithCounters`] (CR 614.1c, 614.12).
    pub entering: Option<EntryMods>,
    /// For a reflexive triggered ability (CR 603.12): the printed ability that created it,
    /// which is what "this ability" in its text refers to ("When you do, ~ becomes a copy
    /// of ..., except it has this ability", CR 707.9a).
    #[serde(default)]
    pub reflexive_parent: Option<Box<crate::ability::Ability>>,
    /// While another player performs part of the resolving spell or ability
    /// ([`crate::ability::Effect::AsPlayer`]): that spell's or ability's controller, who
    /// controls the delayed and reflexive triggered abilities it creates (CR 603.7d–e).
    #[serde(default)]
    pub resolving_controller: Option<PlayerId>,
    /// The spell or ability the effects performed with this context are attributed to,
    /// when it isn't the context's own: a replacement effect's modified event is caused by
    /// what caused the event it replaced (CR 614.6; umbra armor, CR 702.89a). See
    /// [`crate::event_causes::Cause::of`].
    #[serde(default)]
    pub cause: Option<crate::event_causes::Cause>,
    /// For an effect a replacement effect deferred until after the event ("draw that many
    /// cards instead", run after the rest of the event, CR 121.7): the replacement effects
    /// already applied to the event it replaced, which don't apply again to the events it
    /// causes (CR 614.5).
    #[serde(skip)]
    pub repl_applied: Vec<crate::replacement::ReplKey>,
    /// The effects performed with this context are paying a cost that isn't part of an effect
    /// (CR 118, 602.2b; [`Ctx::cost_is_part_of_an_effect`]): counters they put aren't put by an
    /// effect ([`crate::events::CounterOrigin::Cost`]), nor are the tokens they create an
    /// effect's (CR 614.16).
    #[serde(default)]
    pub paying_cost: bool,
    /// The costs paid with this context are those of casting a spell or activating an
    /// ability (CR 601.2g–h, 602.2b), not a cost a resolving spell or ability asks for:
    /// what they're paid for (see `rule_statics::payment`).
    #[serde(default)]
    pub cost_of: Option<crate::rule_statics::payment::CostOf>,
    /// A card being considered for casting: it will be on the stack as its targets are
    /// chosen, its legality checked and its cost determined (CR 601.2a, 601.2c, 601.2e,
    /// 601.2f), so it isn't a legal target where it is now, nor among the cards of the zone
    /// it's cast from: Proft, Sinister Mastermind in a graveyard needs seven *other* cards
    /// there.
    #[serde(default)]
    pub casting_card: Option<ObjectId>,
    /// The characteristics `casting_card` would have as the spell it's considered as (CR
    /// 601.3e), set while judging what that spell could target: a white Adventure of a blue
    /// card is a white instant spell for protection and "can't be the target of ..." (see
    /// `target_rules::source_is`).
    #[serde(skip)]
    pub casting_as: Option<Arc<Characteristics>>,
    /// The targets judged are those of an activated ability that's only considered for
    /// activation, so it isn't on the stack yet (CR 602.2a-b): "can't be the target of
    /// activated abilities" (see `target_rules::is_spell_or_activated`).
    #[serde(skip)]
    pub activating: bool,
    /// Filters are evaluated to judge a target's legality, as it's chosen (CR 601.2c,
    /// 603.3d), changed (CR 115.7, 707.10c-e) or rechecked (CR 608.2b): a requirement
    /// about the target's current state ("Equipment attached to that creature") isn't
    /// met through what it was attached to before its host left (CR 608.2h is about
    /// effects, not targets). Set by `Game::is_legal_target` and
    /// `Game::legal_target_candidates` on their own copy of the context.
    #[serde(default)]
    pub target_legality: bool,
    /// The cost a resolving spell or ability asks for had {X} in it before X was replaced
    /// by its value (`mana_abilities::bind_x_for_payment`): mana that may be spent only
    /// on costs that contain {X} can pay it (CR 107.3; Elementalist's Palette's rulings).
    #[serde(default)]
    pub cost_has_x: bool,
}

/// Modifications to how a permanent enters, collected while applying an "as this
/// enters" replacement effect (CR 614.1c).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EntryMods {
    pub tapped: bool,
    pub counters: Vec<(CounterKind, u32)>,
    /// Counters it enters with that a player other than its controller puts on it
    /// (CR 122.6a: tribute's chosen opponent, CR 702.104a).
    #[serde(default)]
    pub counters_by: Vec<(CounterKind, u32, PlayerId)>,
    /// Enters prepared (CR 723.3a).
    pub prepared: bool,
    /// Exceptions to a copy effect it enters with (CR 707.9b).
    pub copy_exceptions: Vec<Modification>,
    /// Exceptions to a copy effect that are additional effects, conditional, or linked
    /// triggered abilities (CR 707.9e–707.9g).
    #[serde(default)]
    pub copy_extras: Vec<crate::copy_rules::CopyExtra>,
    /// Effects on the permanent performed as it's put onto the battlefield
    /// ([`Effect::OnEntry`]).
    pub on_entry: Vec<Effect>,
    /// Modifications to its copiable values ([`Effect::EnterAs`], CR 707.2).
    pub copiable: Vec<Modification>,
    /// It enters as a copy of this object (CR 707.9), chosen by the effect.
    #[serde(default)]
    pub copy_of: Option<ObjectId>,
    /// It enters attached to this object or player, chosen by the effect ("As ~ enters,
    /// choose a creature you control it could be attached to. If you do, it enters
    /// attached to that creature.", CR 301.5b, 303.4f).
    #[serde(default)]
    pub attach_to: Option<Entity>,
    /// It's put into its owner's graveyard instead of onto the battlefield ("If you can't,
    /// put ~ into its owner's graveyard instead of onto the battlefield", CR 614.1c).
    #[serde(default)]
    pub graveyard_instead: bool,
}

/// 1 if the card whose casting is considered ([`Ctx::casting_card`]) is in `zone`, a zone
/// whose cards are counted without it.
fn being_cast_from(g: &Game, ctx: &Ctx, zone: Zone) -> i64 {
    i64::from(ctx.casting_card.is_some_and(|c| {
        // (It may have been taken off the zone's list already, see `card_gone.rs`.)
        g.obj(c).zone == zone && g.zone_objects(zone).contains(&c)
    }))
}

impl Ctx {
    pub fn new(source: Option<ObjectId>, controller: PlayerId) -> Ctx {
        Ctx {
            source,
            controller,
            ..Default::default()
        }
    }
    /// Whether a cost paid in this context is part of the effect of a spell or ability: one a
    /// resolving spell or ability asks for ("If you do", "unless", cumulative upkeep; CR
    /// 118.12), or a permanent as it enters. An effect does what paying it does (CR 614.16;
    /// register `a-cost-a-resolving-ability-asks-for-is-part-of-its-effect`). The costs of
    /// casting a spell, activating an ability ([`Ctx::cost_of`]), taking a special action,
    /// attacking and blocking aren't part of an effect.
    pub fn cost_is_part_of_an_effect(&self) -> bool {
        self.cost_of.is_none() && (self.stack_obj.is_some() || self.entering.is_some())
    }
    /// Records an action whose event a replacement effect can change: `event` (its event
    /// happened as called for) and `started` (it could begin, CR 118.12; see
    /// `prev_happened`).
    pub fn set_done(&mut self, event: bool, started: bool) {
        self.prev_happened = event || started;
        self.only_started = started && !event;
    }
    /// An instruction's number ("that many", "the life lost this way", CR 608.2c): sets
    /// `prev_value` and notes that it was set (`prev_value_set`).
    pub fn set_prev_value(&mut self, n: i64) {
        self.prev_value = n;
        self.prev_value_set = true;
    }
    /// The number of the last instruction that set one ("that many", CR 608.2c).
    pub fn prev_value(&self) -> i64 {
        self.prev_value
    }
    /// Puts back a number saved earlier without counting it as set (an "each player"
    /// part's own view, `simultaneous::Frames::enter`).
    pub(crate) fn restore_prev_value(&mut self, n: i64) {
        self.prev_value = n;
    }
    pub fn for_object(g: &Game, id: ObjectId) -> Ctx {
        Ctx::new(Some(id), g.obj(id).controller)
    }
    pub fn set_var(&mut self, v: Var, e: Vec<Entity>) {
        // The cards a dig put somewhere are "put ... this way" only until another
        // instruction acts on other objects (`dig_steps::DUG_PLACED`).
        if v == vars::IT {
            let placed = crate::dig_steps::DUG_PLACED;
            if self
                .vars
                .get(&placed)
                .is_some_and(|p| !e.iter().all(|x| p.contains(x)))
            {
                self.vars.remove(&placed);
            }
        }
        self.vars.insert(v, e);
    }
    /// `p`'s running total under `var` (0 if none).
    pub fn tally(&self, var: Var, p: PlayerId) -> i64 {
        self.tallies
            .iter()
            .find(|(v, q, _)| *v == var && *q == p)
            .map_or(0, |(_, _, n)| *n)
    }
    /// Sets `p`'s total under `var` to `n`.
    pub fn set_tally(&mut self, var: Var, p: PlayerId, n: i64) {
        self.tallies.retain(|(v, q, _)| !(*v == var && *q == p));
        self.tallies.push((var, p, n));
    }
    /// Adds `n` to `p`'s running total under `var`.
    pub fn add_tally(&mut self, var: Var, p: PlayerId, n: i64) {
        match self
            .tallies
            .iter_mut()
            .find(|(v, q, _)| *v == var && *q == p)
        {
            Some(t) => t.2 += n,
            None => self.tallies.push((var, p, n)),
        }
    }
    pub fn var_objects(&self, v: Var) -> Vec<ObjectId> {
        self.vars
            .get(&v)
            .map(|e| e.iter().filter_map(|x| x.object()).collect())
            .unwrap_or_default()
    }
}

/// Read access to (possibly interim) characteristics — lets filters be evaluated both
/// against final characteristics and against partially-applied layer state.
pub trait View {
    fn chars<'a>(&'a self, g: &'a Game, id: ObjectId) -> &'a Characteristics;
    fn controller(&self, g: &Game, id: ObjectId) -> PlayerId;
    /// The controller an object is treated as having regardless of its zone (an object
    /// about to enter the battlefield, CR 614.12).
    fn controller_override(&self, _id: ObjectId) -> Option<PlayerId> {
        None
    }
    /// Whether the object is face down (CR 708.2).
    fn face_down(&self, g: &Game, id: ObjectId) -> bool {
        g.obj(id).face_down
    }
    /// The zone the object is treated as being in. A permanent that left the battlefield is
    /// seen as it last existed there, also one that left the game with its owner, which is in
    /// no zone now (CR 603.6c, 603.10a, 800.4a).
    fn zone(&self, g: &Game, id: ObjectId) -> Zone {
        let o = g.obj(id);
        match o.zone {
            Zone::Nowhere if o.left_battlefield.is_some() => Zone::Battlefield,
            z => z,
        }
    }
}

/// The normal view: an object's computed characteristics.
pub struct Current;

impl View for Current {
    fn chars<'a>(&'a self, g: &'a Game, id: ObjectId) -> &'a Characteristics {
        &g.obj(id).chars
    }
    fn controller(&self, g: &Game, id: ObjectId) -> PlayerId {
        g.obj(id).controller
    }
}

/// An attacking creature as it was declared as an attacker (see
/// `Event::AttackersDeclared::as_declared`, CR 608.2i).
pub struct AsDeclared<'c> {
    pub id: ObjectId,
    pub chars: &'c Characteristics,
    pub controller: PlayerId,
}

impl View for AsDeclared<'_> {
    fn chars<'a>(&'a self, g: &'a Game, id: ObjectId) -> &'a Characteristics {
        if id == self.id {
            self.chars
        } else {
            &g.obj(id).chars
        }
    }
    fn controller(&self, g: &Game, id: ObjectId) -> PlayerId {
        if id == self.id {
            self.controller
        } else {
            g.obj(id).controller
        }
    }
}

/// A permanent as it entered the battlefield (see `TurnHistory::permanents_entered`).
struct AsEntered<'c> {
    id: ObjectId,
    chars: &'c Characteristics,
    face_down: bool,
    controller: PlayerId,
}

impl View for AsEntered<'_> {
    fn chars<'a>(&'a self, g: &'a Game, id: ObjectId) -> &'a Characteristics {
        if id == self.id {
            self.chars
        } else {
            &g.obj(id).chars
        }
    }
    fn controller(&self, g: &Game, id: ObjectId) -> PlayerId {
        if id == self.id {
            self.controller
        } else {
            g.obj(id).controller
        }
    }
    fn face_down(&self, g: &Game, id: ObjectId) -> bool {
        if id == self.id {
            self.face_down
        } else {
            g.obj(id).face_down
        }
    }
    /// As it entered, it was on the battlefield (even if it has since left the game with its
    /// owner, CR 800.4a, which leaves no object behind on the battlefield).
    fn zone(&self, g: &Game, id: ObjectId) -> Zone {
        if id == self.id {
            Zone::Battlefield
        } else {
            g.obj(id).zone
        }
    }
}

impl Game {
    // ------------------------------------------------------------------
    // Players
    // ------------------------------------------------------------------

    pub fn player_rel_matches(&self, rel: PlayerRel, p: PlayerId, ctx: &Ctx) -> bool {
        match rel {
            // CR 901.12c: "you" of a plane in Two-Headed Giant is the whole team.
            PlayerRel::You => p == ctx.controller || crate::planechase::is_you(self, p, ctx),
            PlayerRel::Opponent => self.are_opponents(ctx.controller, p),
            PlayerRel::Any => true,
            PlayerRel::NotYou => p != ctx.controller,
            PlayerRel::Target(slot) => ctx
                .targets
                .get(slot as usize)
                .is_some_and(|v| v.contains(&Entity::Player(p))),
            PlayerRel::TargetOrController(slot) => {
                ctx.targets.get(slot as usize).is_some_and(|v| {
                    v.iter().any(|e| match e {
                        Entity::Player(q) => *q == p,
                        Entity::Object(o) => self.obj(*o).controller == p,
                    })
                })
            }
            PlayerRel::TriggerPlayer => ctx.event.as_ref().and_then(|e| e.player) == Some(p),
            PlayerRel::Defending => self.is_defending_player(p, ctx),
            // Each player of the active team (CR 805.4a), or the one the ability's controller
            // chose as "the active player" (CR 805.9).
            PlayerRel::Active => ctx
                .vars
                .get(&crate::teams::ACTIVE_PLAYER_VAR)
                .and_then(|v| v.iter().find_map(|e| e.player()))
                .map_or_else(|| self.is_active_player(p), |q| q == p),
            PlayerRel::Teammate => {
                p != ctx.controller && self.player(p).team == self.player(ctx.controller).team
            }
            PlayerRel::Iterated => ctx.iter_player == Some(p),
            PlayerRel::Chosen => self.chosen_player_of_source(ctx) == Some(p),
            PlayerRel::Var(v) => ctx
                .vars
                .get(&v)
                .is_some_and(|e| e.contains(&Entity::Player(p))),
            PlayerRel::Player(q) => p == q,
        }
    }

    /// Choices made for the ability's source ("the chosen color", CR 607.2d): those made
    /// by the abilities linked to the one being evaluated. An ability with an explicit
    /// link (including abilities acquired from another object or through a copy effect)
    /// sees only its linked choices (CR 607.5a); an unlinked ability (link 0) whose
    /// linked abilities made no choice sees the choices made by any of the source's
    /// abilities. A delayed or reflexive ability sees those there were as it was created
    /// ([`Ctx::choices_then`]).
    pub fn source_choices<'a>(&'a self, ctx: &'a Ctx) -> Option<&'a Choices> {
        match self.linked_choice(ctx) {
            Some(c) => Some(c),
            None if ctx.link == 0 => ctx.source.map(|s| &self.obj(s).choices),
            None => None,
        }
    }

    /// The number chosen, paid or noted for the source by the linked ability (CR 607.2e,
    /// 607.2g), or else by any of its abilities.
    pub fn chosen_number(&self, ctx: &Ctx) -> Option<i32> {
        let linked = self.linked_choice(ctx).and_then(|c| c.number);
        match (linked, &ctx.choices_then) {
            (None, None) => ctx.source.and_then(|s| self.obj(s).choices.number),
            _ => linked,
        }
    }

    /// The player chosen for the source ("choose an opponent"), or the one chosen during
    /// the current resolution.
    pub fn chosen_player_of_source(&self, ctx: &Ctx) -> Option<PlayerId> {
        ctx.chosen_player
            .or_else(|| self.source_choices(ctx).and_then(|c| c.player))
    }

    pub fn player_filter_matches(&self, f: &PlayerFilter, p: PlayerId, ctx: &Ctx) -> bool {
        // CR 801.10, 801.11: not players outside the controller's range of influence.
        if !ctx.ignore_range
            && crate::multiplayer::range::option_used(self)
            && !crate::multiplayer::range::sees_player(self, ctx.controller, ctx.source, p)
        {
            return false;
        }
        match f {
            PlayerFilter::Any => true,
            PlayerFilter::Is(q) => p == *q,
            PlayerFilter::You | PlayerFilter::Controller => p == ctx.controller,
            PlayerFilter::Opponent => self.are_opponents(ctx.controller, p),
            PlayerFilter::NotYou => p != ctx.controller,
            PlayerFilter::DealtDamageThisTurn => self
                .history
                .damage_dealt_to_players
                .get(&p)
                .is_some_and(|d| *d > 0),
            PlayerFilter::Life(cmp, v) => {
                cmp.eval(self.player(p).life as i64, self.eval_value(v, ctx))
            }
            PlayerFilter::HandSize(cmp, v) => {
                // (Of a player who has left the game, as they left it, CR 800.4i.)
                let n = match self.player(p).in_game() {
                    true => self.player(p).hand.len(),
                    false => crate::multiplayer::zone_size(self, p, ZoneKind::Hand),
                };
                let n = n as i64 - being_cast_from(self, ctx, Zone::Hand(p));
                cmp.eval(n, self.eval_value(v, ctx))
            }
            // Only cards count: a token in a graveyard isn't a card (CR 108.2b).
            PlayerFilter::GraveyardSize(cmp, v) => cmp.eval(
                crate::multiplayer::zone_size(self, p, ZoneKind::Graveyard) as i64
                    - being_cast_from(self, ctx, Zone::Graveyard(p)),
                self.eval_value(v, ctx),
            ),
            PlayerFilter::Monarch => self.monarch == Some(p),
            PlayerFilter::Controls(f, cmp, v) => {
                let n = match crate::multiplayer::departed::permanents(self, p) {
                    Some(had) => had.iter().filter(|o| self.matches(**o, f, ctx)).count(),
                    None => self
                        .permanents()
                        .filter(|o| o.controller == p && self.matches(o.id, f, ctx))
                        .count(),
                };
                cmp.eval(n as i64, self.eval_value(v, ctx))
            }
            // CR 810.10a: a Two-Headed Giant team's poison counters.
            PlayerFilter::Counters(k, cmp, v) => cmp.eval(
                crate::multiplayer::two_headed::player_counter(self, p, k) as i64,
                self.eval_value(v, ctx),
            ),
            PlayerFilter::Defending => self.is_defending_player(p, ctx),
            // A player whose turn it is ("during their own turns", "it's that player's
            // turn"): with shared team turns, each player on the active team (CR 805.4a,
            // 805.9: "all of the active players").
            PlayerFilter::Active => self.is_active_player(p),
            PlayerFilter::AttackedThisTurn => self.history.attacking_players.contains(&p),
            PlayerFilter::CastSpellThisTurn => {
                self.history.spells_cast.iter().any(|(q, _)| *q == p)
            }
            PlayerFilter::AttackRelation {
                attacking,
                other,
                past,
                planeswalkers,
                this_combat,
            } => {
                // (attacking player, attacked player, attacked directly) pairs.
                let pairs: Vec<(PlayerId, PlayerId, bool)> = if *past {
                    self.history
                        .attacks
                        .iter()
                        .filter(|a| !this_combat || a.combat == self.turn.combat_phases)
                        .map(|a| (a, matches!(a.target, Entity::Player(_))))
                        // A battle isn't a player or a planeswalker of theirs.
                        .filter(|(a, direct)| *direct || a.planeswalker)
                        // Whoever attacked with the creature, whoever controls it now
                        // (CR 608.2i).
                        .map(|(a, direct)| (a.by, a.defender, direct))
                        .collect()
                } else {
                    self.combat
                        .as_ref()
                        .map(|c| {
                            c.attackers
                                .iter()
                                .filter_map(|a| {
                                    let t = a.target?;
                                    let dp = crate::combat::entity_defender(self, t);
                                    let pw = matches!(t, Entity::Object(o)
                                        if self.obj(o).is(CardType::Planeswalker));
                                    let direct = matches!(t, Entity::Player(_));
                                    (direct || pw).then_some((
                                        self.obj(a.id).controller,
                                        dp,
                                        direct,
                                    ))
                                })
                                .collect()
                        })
                        .unwrap_or_default()
                };
                pairs.iter().any(|(a, d, direct)| {
                    (*direct || *planeswalkers)
                        && if *attacking {
                            *a == p && self.player_filter_matches(other, *d, ctx)
                        } else {
                            *d == p && self.player_filter_matches(other, *a, ctx)
                        }
                })
            }
            PlayerFilter::HasInitiative => self.initiative == Some(p),
            // CR 810.10d: poisoned if the team has a poison counter.
            PlayerFilter::Poisoned => {
                crate::multiplayer::two_headed::player_counter(self, p, counters::POISON) > 0
            }
            PlayerFilter::MaxSpeed => self.player(p).speed.unwrap_or(0) >= 4,
            PlayerFilter::ChosenPlayers => self
                .source_choices(ctx)
                .is_some_and(|ch| ch.players.contains(&p)),
            PlayerFilter::ChoseNumber(c, v) => {
                let n = self.eval_value(v, ctx);
                crate::choices::number_chosen_by(self, ctx, p).is_some_and(|x| c.eval(x, n))
            }
            PlayerFilter::Chose(w) => self
                .source_choices(ctx)
                .is_some_and(|ch| crate::choices::player_choice_matches(ch, p, w)),
            PlayerFilter::VotedLikeYou(like) => crate::kwa::vote::voted_like(self, ctx, p, *like),
            // Twice the life total against the starting life total: no rounding.
            PlayerFilter::HalfStartingLife(cmp) => cmp.eval(
                2 * self.player(p).life as i64,
                crate::life_totals::starting_life(self, p) as i64,
            ),
            PlayerFilter::LessThanHalfStartingLife => {
                2 * self.player(p).life < crate::life_totals::starting_life(self, p)
            }
            PlayerFilter::AsChosen(f) => self.player_filter_matches(f, p, ctx),
            PlayerFilter::OpponentOf(r) => self
                .eval_players(r, ctx)
                .into_iter()
                .any(|q| self.are_opponents(q, p)),
            PlayerFilter::FirstDrawInDrawStep => {
                crate::draw_rules::next_draw_is_first_in_draw_step(self, p)
            }
            PlayerFilter::History(c) => {
                let mut c2 = ctx.clone();
                c2.iter_player = Some(p);
                self.eval_cond(c, &c2)
            }
            PlayerFilter::Ref(r) => self.eval_players(r, ctx).contains(&p),
            PlayerFilter::And(v) => v.iter().all(|x| self.player_filter_matches(x, p, ctx)),
            PlayerFilter::Or(v) => v.iter().any(|x| self.player_filter_matches(x, p, ctx)),
            PlayerFilter::Not(x) => !self.player_filter_matches(x, p, ctx),
        }
    }

    /// Resolves a [`PlayerRef`] to players (in APNAP order where there are several). With
    /// the limited range of influence option, a spell or ability doesn't see or affect
    /// players outside its controller's range (CR 801.10, 801.11).
    pub fn eval_players(&self, r: &PlayerRef, ctx: &Ctx) -> Vec<PlayerId> {
        let mut v = self.eval_players_unranged(r, ctx);
        if crate::multiplayer::range::option_used(self) && !matches!(r, PlayerRef::You) {
            v.retain(|p| {
                crate::multiplayer::range::sees_player(self, ctx.controller, ctx.source, *p)
            });
        }
        v
    }

    /// [`Game::eval_players`] regardless of ranges of influence.
    pub(crate) fn eval_players_unranged(&self, r: &PlayerRef, ctx: &Ctx) -> Vec<PlayerId> {
        let apnap = self.apnap();
        match r {
            PlayerRef::Player(p) => {
                if self.player(*p).in_game() {
                    vec![*p]
                } else {
                    vec![]
                }
            }
            PlayerRef::You => {
                crate::planechase::you_players(self, ctx).unwrap_or_else(|| vec![ctx.controller])
            }
            PlayerRef::EachOpponent => apnap
                .into_iter()
                .filter(|p| self.are_opponents(ctx.controller, *p))
                .collect(),
            PlayerRef::EachPlayer => apnap,
            PlayerRef::EachOtherPlayer => {
                apnap.into_iter().filter(|p| *p != ctx.controller).collect()
            }
            PlayerRef::Target(slot) => ctx
                .targets
                .get(*slot as usize)
                .map(|v| v.iter().filter_map(|e| e.player()).collect())
                .unwrap_or_default(),
            PlayerRef::ControllerOf(sel) => {
                let mut v: Vec<PlayerId> = self
                    .info_sel(sel, ctx)
                    .into_iter()
                    .filter_map(|e| match e {
                        Entity::Object(o) => Some(self.obj(o).controller),
                        Entity::Player(p) => Some(p),
                    })
                    .collect();
                // "~'s controller sacrifices it and draws a card" in an ability granted by
                // ~ (Hold for Ransom): once the named object has left the battlefield, its
                // last known controller (CR 608.2h).
                if v.is_empty() {
                    if let Sel::All(Filter::Objects(ids)) = &**sel {
                        v = ids.iter().map(|o| self.obj(*o).controller).collect();
                    }
                }
                v.dedup();
                v
            }
            // "That player" of "Whenever a creature an opponent controls enters, ...": the
            // opponent the trigger condition named, as it triggered
            // (`that-opponent-fixed-as-it-triggers`).
            PlayerRef::ControllerAsTriggered(sel) => {
                let e = ctx.event.as_ref();
                let recorded = match sel.as_ref() {
                    Sel::TriggerObject => e.and_then(|e| e.object_controller),
                    Sel::TriggerOtherObject => e.and_then(|e| e.other_controller),
                    // A triggered ability's own source: its controller as the ability
                    // triggered is the ability's controller (CR 603.3a).
                    Sel::This
                        if ctx.stack_obj.is_some_and(|s| {
                            self.objects.get(s.0 as usize).is_some_and(|o| {
                                matches!(
                                    o.stack.as_ref().map(|si| &si.kind),
                                    Some(crate::object::StackKind::Triggered { .. })
                                )
                            })
                        }) =>
                    {
                        Some(ctx.controller)
                    }
                    _ => None,
                };
                match recorded {
                    Some(p) => vec![p],
                    None => self.eval_players_unranged(&PlayerRef::ControllerOf(sel.clone()), ctx),
                }
            }
            PlayerRef::OwnerOf(sel) => {
                let mut v: Vec<PlayerId> = self
                    .info_sel(sel, ctx)
                    .into_iter()
                    .filter_map(|e| match e {
                        Entity::Object(o) => Some(self.obj(o).owner),
                        Entity::Player(p) => Some(p),
                    })
                    .collect();
                v.dedup();
                v
            }
            PlayerRef::TriggerPlayer => ctx
                .event
                .as_ref()
                .and_then(|e| e.player)
                .into_iter()
                .collect(),
            PlayerRef::TriggerMover => ctx
                .event
                .as_ref()
                .and_then(|e| e.caused_by.or(e.player))
                .into_iter()
                .collect(),
            PlayerRef::TriggerPlayers => ctx
                .event
                .as_ref()
                .map(|e| e.players.clone())
                .unwrap_or_default(),
            // CR 805.9: with shared team turns, the active player the ability's controller
            // chose as its effect began to apply; until then (what it can target, whether it
            // can be cast), any of them.
            PlayerRef::ActivePlayer => ctx
                .vars
                .get(&crate::teams::ACTIVE_PLAYER_VAR)
                .and_then(|v| v.iter().find_map(|e| e.player()))
                .map_or_else(|| self.active_players(), |p| vec![p]),
            // CR 506.2, 805.10c: the attacking player chosen as the effect began to apply,
            // or the one the ability's blocking creature determines.
            PlayerRef::AttackingPlayer => ctx
                .vars
                .get(&crate::teams::ATTACKING_PLAYER_VAR)
                .and_then(|v| v.iter().find_map(|e| e.player()))
                .or_else(|| {
                    crate::teams::attacking_player_candidates(self, ctx)
                        .first()
                        .copied()
                })
                .into_iter()
                .collect(),
            PlayerRef::DefendingPlayer => self.defending_player_for(ctx).into_iter().collect(),
            PlayerRef::ChosenPlayer(v) | PlayerRef::Var(v) => ctx
                .vars
                .get(v)
                .map(|e| e.iter().filter_map(|x| x.player()).collect())
                .unwrap_or_default(),
            PlayerRef::Each(f) => apnap
                .into_iter()
                .filter(|p| self.player_filter_matches(f, *p, ctx))
                .collect(),
            PlayerRef::Owner => ctx.source.map(|s| self.obj(s).owner).into_iter().collect(),
            PlayerRef::Iterated => ctx.iter_player.into_iter().collect(),
            // The trigger grammar's working mark: never in a compiled ability, names no one.
            PlayerRef::NoSinglePlayer => Vec::new(),
            PlayerRef::ChosenOpponent => self
                .chosen_player_of_source(ctx)
                .filter(|p| self.player(*p).in_game())
                .into_iter()
                .collect(),
            PlayerRef::Monarch => self.monarch.into_iter().collect(),
            PlayerRef::LinkedNoted => crate::linked_notes::players(self, ctx),
            PlayerRef::Seat { of, side, opponent } => {
                let mut v = Vec::new();
                for p in self.eval_players_unranged(of, ctx) {
                    if let Some(q) = crate::seats::seat_of(self, p, *side, *opponent, ctx.source) {
                        if !v.contains(&q) {
                            v.push(q);
                        }
                    }
                }
                v
            }
        }
    }

    pub fn eval_player(&self, r: &PlayerRef, ctx: &Ctx) -> Option<PlayerId> {
        self.eval_players(r, ctx).into_iter().next()
    }

    // ------------------------------------------------------------------
    // Objects
    // ------------------------------------------------------------------

    /// Whether object `id` matches `f`, using current characteristics. With the limited
    /// range of influence option, a spell or ability doesn't see or affect objects outside
    /// its controller's range (CR 801.10, 801.11).
    pub fn matches(&self, id: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
        self.matches_view(&Current, id, f, ctx)
            && (ctx.ignore_range
                || !crate::multiplayer::range::option_used(self)
                || crate::multiplayer::range::sees_object(self, ctx.controller, ctx.source, id))
    }

    /// Controller for filter purposes: objects outside the battlefield and stack have no
    /// controller (CR 108.4a); we treat their owner as controller for "you control" checks
    /// only where the filter is about a zone the player owns.
    fn filter_controller(&self, view: &dyn View, id: ObjectId) -> PlayerId {
        if let Some(p) = view.controller_override(id) {
            return p;
        }
        let o = self.obj(id);
        match view.zone(self, id) {
            // Objects in the command zone have controllers too (CR 109.4c–g).
            Zone::Battlefield | Zone::Stack | Zone::Command => view.controller(self, id),
            _ => o.owner,
        }
    }

    /// Whether the permanent `id` matched `f` as it entered the battlefield this turn,
    /// under the control it entered under, and that player (see
    /// `TurnHistory::permanents_entered`): "if an artifact entered the battlefield under
    /// your control this turn" looks at the event, not at what the permanent is now (it
    /// may have changed, left, or come under another player's control since). `None` if
    /// it didn't enter this turn.
    pub fn matched_as_entered(
        &self,
        id: ObjectId,
        f: &Filter,
        ctx: &Ctx,
    ) -> Option<(bool, PlayerId)> {
        let e = self
            .history
            .permanents_entered
            .iter()
            .rev()
            .find(|e| e.id == id)?;
        let o = self.obj(id);
        let (chars, face_down) = match &e.as_entered {
            Some((c, fd)) => (&**c, *fd),
            None => (&o.chars, o.face_down),
        };
        let view = AsEntered {
            id,
            chars,
            face_down,
            controller: e.controller,
        };
        Some((self.matches_view(&view, id, f, ctx), e.controller))
    }

    pub fn matches_view(&self, view: &dyn View, id: ObjectId, f: &Filter, ctx: &Ctx) -> bool {
        let o = self.obj(id);
        if crate::discard_rules::is_undefined(self, id) {
            return crate::discard_rules::undefined_matches(self, view, id, f, ctx) == Some(true);
        }
        let c = view.chars(self, id);
        match f {
            Filter::Any => true,
            Filter::And(v) => v.iter().all(|x| {
                // "The first [quality] spell you cast each turn": the other parts are the
                // quality.
                if crate::kw::first_spell_each_turn::is_marker(x) {
                    return crate::kw::first_spell_each_turn::is_first(self, id, v, ctx);
                }
                self.matches_view(view, id, x, ctx)
            }),
            Filter::Or(v) => v.iter().any(|x| self.matches_view(view, id, x, ctx)),
            Filter::Not(x) => !self.matches_view(view, id, x, ctx),
            Filter::Type(t) => c.card_types.contains(*t),
            Filter::Supertype(s) => c.supertypes.contains(*s),
            Filter::Subtype(s) => c.has_subtype(s),
            Filter::Color(col) => c.colors.contains(*col),
            Filter::ExactColors(cs) => c.colors == *cs,
            Filter::Colorless => c.colors.is_colorless(),
            Filter::Multicolored => c.colors.is_multicolored(),
            Filter::Monocolored => c.colors.is_monocolored(),
            Filter::Permanent => view.zone(self, id) == Zone::Battlefield,
            Filter::PermanentCard => c.card_types.has_permanent_type(),
            Filter::Spell | Filter::SpellOnStack => o.is_spell(),
            Filter::Token => o.kind == ObjKind::Token,
            Filter::Card => o.kind == ObjKind::Card,
            Filter::Copy => matches!(o.kind, ObjKind::CardCopy | ObjKind::SpellCopy),
            Filter::ControlledBy(rel) => {
                self.player_rel_matches(*rel, self.filter_controller(view, id), ctx)
            }
            Filter::OwnedBy(rel) => self.player_rel_matches(*rel, o.owner, ctx),
            Filter::ControllerMatches(pf) => {
                self.player_filter_matches(pf, self.filter_controller(view, id), ctx)
            }
            Filter::ControlledByPlayer(r) => self
                .eval_players(r, ctx)
                .contains(&self.filter_controller(view, id)),
            Filter::OwnedByPlayer(r) => self.eval_players(r, ctx).contains(&o.owner),
            Filter::AttachedToAnyOf(sel) => {
                let hosts = self.eval_sel(sel, ctx);
                // CR 608.2h: attached to an object that has left the battlefield means
                // attached to it as it last existed there (it became unattached then).
                let left = |e: &Entity| matches!(e, Entity::Object(h) if !self.is_live(*h));
                o.attached_to.is_some_and(|e| hosts.contains(&e))
                    || (!ctx.target_legality
                        && o.attached_to.is_none()
                        && o.last_attached_to
                            .is_some_and(|e| left(&e) && hosts.contains(&e)))
            }
            Filter::InZone(z) => o.zone.kind() == Some(*z),
            // Only permanents have status (CR 110.5d).
            Filter::Tapped => view.zone(self, id) == Zone::Battlefield && o.tapped,
            Filter::Untapped => view.zone(self, id) == Zone::Battlefield && !o.tapped,
            // A permanent that left the battlefield: as it last existed there (CR 608.2h).
            Filter::Attacking
            | Filter::Blocking
            | Filter::Blocked
            | Filter::Enchanted
            | Filter::Equipped
                if o.left_battlefield.is_some() =>
            {
                let Some(l) = o.left_battlefield.as_deref() else {
                    return false;
                };
                match f {
                    Filter::Attacking => l.attacking,
                    Filter::Blocking => l.blocking,
                    Filter::Blocked => l.blocked,
                    Filter::Enchanted => l.enchanted,
                    _ => l.equipped,
                }
            }
            Filter::Attacking => self.is_attacking(id),
            Filter::Blocking => self.is_blocking(id),
            Filter::Blocked => self.combat.as_ref().is_some_and(|cb| cb.is_blocked(id)),
            // CR 509.1h: attackers are neither blocked nor unblocked until blockers are declared.
            Filter::Unblocked => self.combat.as_ref().is_some_and(|cb| cb.is_unblocked(id)),
            // A creature that left the battlefield: as it last existed there (CR 608.2h).
            Filter::AttackingAlone | Filter::BlockingAlone | Filter::AttackingPlayerAlone
                if o.left_battlefield.is_some() =>
            {
                o.left_battlefield
                    .as_deref()
                    .is_some_and(|l| l.alone.matches(f))
            }
            Filter::AttackingAlone
            | Filter::BlockingAlone
            | Filter::AttackingPlayerAlone
            | Filter::HadToAttack => crate::combat::combat_filter(self, f, id),
            // The player only: a creature attacking a planeswalker that player controls
            // or a battle they protect isn't attacking them (CR 506.2, 508.1b).
            Filter::AttackingPlayer(rel) => self
                .combat
                .as_ref()
                .and_then(|cb| cb.attack_target(id))
                .is_some_and(|t| match t {
                    Entity::Player(p) => self.player_rel_matches(*rel, p, ctx),
                    Entity::Object(_) => false,
                }),
            Filter::AttackingOwner { permanents } => self
                .combat
                .as_ref()
                .and_then(|cb| cb.attack_target(id))
                .is_some_and(|t| match t {
                    Entity::Player(p) => p == o.owner,
                    Entity::Object(x) => *permanents && self.obj(x).controller == o.owner,
                }),
            Filter::CouldAttackThisTurn => self.history.could_attack.contains(&id),
            Filter::TappedToPayForAbilitiesOf(sel) => {
                let sources = self.eval_sel_objects(sel, ctx);
                self.history
                    .tapped_for_costs
                    .iter()
                    .any(|(s, t)| *t == id && sources.contains(s))
            }
            Filter::BandedWith(sel) => self
                .eval_sel_objects(sel, ctx)
                .into_iter()
                .any(|o| crate::kw::banding::band_mates(self, o).contains(&id)),
            Filter::AttackingObject(of) => self
                .combat
                .as_ref()
                .and_then(|cb| cb.attack_target(id))
                .is_some_and(|t| match t {
                    Entity::Object(o) => self.matches(o, of, ctx),
                    Entity::Player(_) => false,
                }),
            Filter::BlockingSource => ctx.source.is_some_and(|s| {
                self.combat
                    .as_ref()
                    .is_some_and(|cb| cb.blockers_of(s).contains(&id) || self.left_block(id, s))
            }),
            Filter::BlockedBySource => ctx.source.is_some_and(|s| {
                self.combat
                    .as_ref()
                    .is_some_and(|cb| cb.blockers_of(id).contains(&s) || self.left_block(s, id))
            }),
            Filter::ControlledSinceTurnBegan => {
                let o = self.obj(id);
                !o.summoning_sick || o.control_since < self.history.began_at
            }
            Filter::BlockRelation { rel, other, when } => {
                let others = self.eval_sel_objects(other, ctx);
                crate::kw::block_history::block_relation(self, id, *rel, &others, *when)
            }
            Filter::BlockingAnyOf(sel) => self.combat.as_ref().is_some_and(|cb| {
                // Once the object has left the battlefield, the creatures that were
                // blocking it ("{B}, Sacrifice ~: Destroy target creature blocking it").
                self.eval_sel_objects(sel, ctx)
                    .into_iter()
                    .any(|a| cb.blockers_of(a).contains(&id) || self.left_block(id, a))
            }),
            Filter::TargetOf(sel) => self.eval_sel_objects(sel, ctx).into_iter().any(|s| {
                self.obj(s).stack.as_ref().is_some_and(|si| {
                    si.chosen.iter().any(|cm| {
                        cm.targets
                            .iter()
                            .flatten()
                            .any(|t| *t == Entity::Object(id))
                    })
                })
            }),
            Filter::Power(cmp, v) => c
                .power
                .is_some_and(|p| cmp.eval(p as i64, self.eval_value(v, ctx))),
            Filter::Toughness(cmp, v) => c
                .toughness
                .is_some_and(|t| cmp.eval(t as i64, self.eval_value(v, ctx))),
            // CR 208.4b: compared with its power after layers 7a-7b only.
            Filter::PowerVsBase(cmp) => match (c.power, o.base_pt.0) {
                (Some(p), Some(b)) => cmp.eval(p as i64, b as i64),
                _ => false,
            },
            Filter::ManaValue(cmp, v) => {
                // Uses the viewed characteristics' mana cost (CR 601.3e), with X on the
                // stack (CR 107.3f) as in `mana_value_of`.
                let mv = crate::mana_value::mana_value_with(self, id, c);
                cmp.eval(mv as i64, self.eval_value(v, ctx))
            }
            Filter::Loyalty(cmp, v) => cmp.eval(o.loyalty() as i64, self.eval_value(v, ctx)),
            Filter::Named(n) => {
                c.has_name(n) || crate::counts_as_named::counts_as_named(self, id, n, ctx)
            }
            Filter::SameNameAs(sel) => {
                self.eval_sel(sel, ctx)
                    .iter()
                    .filter_map(|e| e.object())
                    .any(|x| c.shares_name_with(&self.obj(x).chars))
                    || crate::counts_as_named::counts_as_named_like(self, id, sel, ctx)
            }
            Filter::DifferentNameFrom(sel) => {
                let others = self.eval_sel_objects(sel, ctx);
                crate::names::has_different_name(c, others.iter().map(|x| &self.obj(*x).chars))
            }
            Filter::NameOriginallyPrintedIn(set) => {
                crate::names::has_name_originally_printed_in(c, set)
            }
            Filter::SharesCreatureType(sel) => self
                .eval_sel(sel, ctx)
                .iter()
                .filter_map(|e| e.object())
                .any(|x| {
                    let other = &self.obj(x).chars;
                    let every = crate::kw::changeling::every_creature_type;
                    let any_type = |x: &Characteristics| {
                        every(x) || x.subtypes.iter().any(|s| is_creature_type(s))
                    };
                    c.subtypes
                        .iter()
                        .any(|s| is_creature_type(s) && other.has_subtype(s))
                        || (every(c) && any_type(other))
                        || (every(other) && any_type(c))
                }),
            Filter::SharesCardType(sel) => self
                .eval_sel(sel, ctx)
                .iter()
                .filter_map(|e| e.object())
                .any(|x| self.obj(x).chars.card_types.intersects(c.card_types)),
            Filter::SharesColor(sel) => self
                .eval_sel(sel, ctx)
                .iter()
                .filter_map(|e| e.object())
                .any(|x| self.obj(x).chars.colors.intersects(c.colors)),
            Filter::SharesManaValue(sel) => {
                let mv = crate::mana_value::mana_value_with(self, id, c);
                self.eval_sel(sel, ctx)
                    .iter()
                    .filter_map(|e| e.object())
                    .any(|x| crate::mana_value::mana_value_with(self, x, &self.obj(x).chars) == mv)
            }
            Filter::CouldProduceManaTypeOf(sel) => {
                let types: Vec<crate::mana::ManaType> = self
                    .eval_sel(sel, ctx)
                    .iter()
                    .filter_map(|e| e.object())
                    .flat_map(|x| crate::mana_abilities::could_produce(self, x))
                    .collect();
                !types.is_empty()
                    && crate::mana_abilities::could_produce(self, id)
                        .iter()
                        .any(|t| types.contains(t))
            }
            Filter::HasAbilityText(t) => c.abilities.iter().any(|a| a.text == t.as_str()),
            Filter::HasKeyword(k) => c.has_keyword(*k),
            Filter::HasCounter(k) => match k {
                Some(k) => o.counter(k) > 0,
                None => o.counters.values().any(|n| *n > 0),
            },
            Filter::CounterCount(k, cmp, v) => {
                let n = match k {
                    Some(k) => o.counter(k),
                    None => o.counters.values().sum(),
                };
                cmp.eval(n as i64, self.eval_value(v, ctx))
            }
            Filter::HasAbilities => !c.has_no_abilities(),
            Filter::Source => ctx.source == Some(id),
            // "Another": not the source, nor the card it became after it left, or any of the
            // cards ("When ~ dies, return another target artifact card from your graveyard").
            Filter::Other => ctx.source.is_none_or(|s| {
                // The source's card where it went is the source; a permanent it came back as
                // is another one (CR 400.7).
                let back = |o: ObjectId| self.obj(o).zone == Zone::Battlefield;
                s != id
                    && (self.current(s) != id || back(s) && back(id))
                    && !crate::merge::is_card_of(self, s, id)
            }),
            Filter::In(sel) => self.eval_sel(sel, ctx).contains(&Entity::Object(id)),
            // CR 400.7c, 609.7a: a chosen permanent spell is also the permanent it becomes as
            // it resolves (not the card of a countered one that Desertion puts onto the
            // battlefield, nor of one that's cast again).
            Filter::Objects(v) => v.iter().any(|x| *x == id || self.is_permanent_of(id, *x)),
            Filter::AttachedToSource => ctx.source.is_some_and(|s| {
                let src = self.obj(s);
                src.attached_to == Some(Entity::Object(id))
                    // A permanent that left the battlefield with the source attached to it:
                    // the source became unattached as it left (CR 701.3d), but "whenever
                    // equipped creature dies" looks back to it (603.10a).
                    || (src.attached_to.is_none()
                        && src.last_attached_to == Some(Entity::Object(id))
                        && !self.is_live(id))
            }),
            Filter::Attached => o.attached_to.is_some(),
            Filter::AttachedTo(sel) => o
                .attached_to
                .is_some_and(|h| self.eval_sel(sel, ctx).contains(&h)),
            Filter::CanBeAttachedBy(sel) => self
                .eval_sel(sel, ctx)
                .iter()
                .filter_map(|e| e.object())
                .all(|a| crate::attach::can_attach(self, a, Entity::Object(id))),
            Filter::CouldAttachTo(sel) => {
                let to = self.eval_sel(sel, ctx);
                !to.is_empty()
                    && to.iter().all(|e| match e {
                        // An object that has left the battlefield: as it last existed there.
                        Entity::Object(t)
                            if !self.is_live(*t) && self.obj(*t).zone == Zone::Battlefield =>
                        {
                            crate::attach::could_have_enchanted(self, id, *t)
                        }
                        _ => crate::attach::can_attach(self, id, *e),
                    })
            }
            Filter::Enchanted => self
                .attachments_of(Entity::Object(id))
                .iter()
                .any(|a| self.obj(*a).chars.has_subtype("Aura")),
            Filter::Equipped => self
                .attachments_of(Entity::Object(id))
                .iter()
                .any(|a| self.obj(*a).chars.has_subtype("Equipment")),
            Filter::EnteredThisTurn => {
                o.zone == Zone::Battlefield && o.entered_turn == self.turn.number
            }
            Filter::DealtDamageThisTurn => self.history.objects_dealt_damage.contains(&id),
            Filter::Historic => {
                c.card_types.contains(CardType::Artifact)
                    || c.is_legendary()
                    || c.has_subtype("Saga")
            }
            Filter::FaceDown => view.face_down(self, id),
            Filter::HasX => c.mana_cost.as_ref().is_some_and(|m| m.has_x()),
            Filter::HasPhyrexianMana => c
                .mana_cost
                .as_ref()
                .is_some_and(|m| m.symbols.iter().any(|s| s.is_phyrexian())),
            Filter::Commander => o.is_commander,
            // CR 700.9: counters, being equipped (by anyone's Equipment), or being
            // enchanted by an Aura its controller controls.
            Filter::Modified => {
                // A permanent that left the battlefield: as it last existed there, with the
                // permanents attached to it then (CR 608.2h).
                let attached = match o.left_battlefield.as_deref() {
                    Some(l) => l.attachments.clone(),
                    _ => self.attachments_of(Entity::Object(id)),
                };
                o.counters.values().any(|n| *n > 0)
                    || attached.iter().any(|a| {
                        let ao = self.obj(*a);
                        ao.chars.has_subtype("Equipment")
                            || (ao.controller == o.controller && ao.chars.has_subtype("Aura"))
                    })
            }
            Filter::DiedThisTurn => o
                .prev
                .is_some_and(|p| self.history.creatures_died.contains(&p)),
            Filter::AttackedThisTurn => self.history.attackers.contains(&id),
            Filter::AttackedThisCombat => self
                .combat
                .as_ref()
                .is_some_and(|c| c.declared_attackers.iter().any(|(a, _)| *a == id)),
            Filter::LinkedChosenColor => self
                .linked_choice(ctx)
                .and_then(|ch| ch.color)
                .is_some_and(|col| c.colors.contains(col)),
            Filter::ManaValueOfChosenQuality => {
                let mv = crate::mana_value::mana_value_with(self, id, c);
                match self
                    .linked_choice(ctx)
                    .and_then(|ch| ch.text.clone())
                    .as_deref()
                {
                    Some("odd") => mv % 2 == 1,
                    Some("even") => mv % 2 == 0,
                    _ => false,
                }
            }
            Filter::LinkedChosenCreatureType => self
                .linked_choice(ctx)
                .and_then(|ch| ch.creature_type.clone())
                .is_some_and(|t| c.has_subtype(&t)),
            // CR 607.2d: references to a choice made for the source; an undefined choice
            // matches nothing (CR 607.5a).
            Filter::ChosenColor => self
                .source_choices(ctx)
                .and_then(|ch| ch.color)
                .is_some_and(|col| c.colors.contains(col)),
            // "the chosen type" is whichever type the linked ability chose.
            Filter::ChosenType => self
                .source_choices(ctx)
                .and_then(crate::choices::chosen_type)
                .is_some_and(|f| self.matches_view(view, id, &f, ctx)),
            // CR 201.4g, 709.4a: an object has the chosen name if one of its names is it.
            Filter::ChosenName => self
                .source_choices(ctx)
                .is_some_and(|ch| ch.chosen_names().iter().any(|n| c.has_name(n))),
            // A prepared permanent (CR 723.3a), or a spell cast as a prepare spell or a
            // copy of one (CR 723.3d).
            Filter::Prepared => {
                (o.zone == Zone::Battlefield && o.prepared.is_some())
                    || crate::designations::is_prepare_spell(self, id)
            }
            Filter::ChosenCardType => self
                .source_choices(ctx)
                .and_then(|ch| ch.card_type)
                .is_some_and(|t| c.card_types.contains(t)),
            Filter::StackTargets(tf) => crate::target_rules::stack_targets_match(self, id, tf, ctx),
            Filter::HasSticker(kind) => crate::stickers::has_sticker(self, id, *kind),
            Filter::Targets(inner) => {
                o.zone == Zone::Stack
                    && o.stack.as_ref().is_some_and(|si| {
                        si.chosen.iter().any(|cm| {
                            cm.targets.iter().flatten().any(|t| match t {
                                // CR 115.9b: a target that left its zone is ignored.
                                Entity::Object(x) => {
                                    self.is_live(*x)
                                        && crate::target_rules::described_object(
                                            self, *x, inner, ctx,
                                        )
                                }
                                Entity::Player(_) => false,
                            })
                        })
                    })
            }
            Filter::CastBy(rel) => {
                o.zone == Zone::Stack && o.stack.as_ref().is_some_and(|si| si.cast.was_cast) && {
                    // The caster (this turn's record; otherwise its owner, who
                    // normally cast it).
                    let caster = self
                        .history
                        .spells_cast
                        .iter()
                        .rev()
                        .find(|(_, s)| *s == id)
                        .map_or(o.owner, |(p, _)| *p);
                    self.player_rel_matches(*rel, caster, ctx)
                }
            }
            // "From your hand", "from their hand": the caster's own hand.
            Filter::CastFrom(z) => {
                o.zone == Zone::Stack
                    && o.stack.as_ref().is_some_and(|si| {
                        si.cast.was_cast
                            && si.cast.from == Some(*z)
                            && (si.cast.from_hand_of.is_none()
                                || si.cast.from_hand_of == si.cast.by)
                    })
            }
            Filter::DealtDamageThisTurnBy(sel) => self
                .eval_sel_objects(sel, ctx)
                .into_iter()
                .any(|s| self.history.damage_by_source.contains(&(s, id))),
            Filter::CastWithCost(name) => {
                o.zone == Zone::Stack
                    && o.stack
                        .as_ref()
                        .is_some_and(|si| si.cast.paid.iter().any(|p| p == name))
            }
            Filter::AbilityFrom(inner) => match o.stack.as_deref().map(|si| &si.kind) {
                Some(StackKind::Activated { source, .. } | StackKind::Triggered { source, .. }) => {
                    !crate::monarch_initiative::is_sourceless(self, *source)
                        && self.matches_view(view, *source, inner, ctx)
                }
                _ => false,
            },
            Filter::ValueCmp(lhs, cmp, rhs) => {
                crate::relational::value_cmp(self, id, lhs, *cmp, rhs, ctx)
            }
            Filter::History(cond) => crate::relational::history_holds(self, id, cond, ctx),
            Filter::AsChosen(f) => self.matches(id, f, ctx),
            // Checked by whatever chooses the objects together (`relational.rs`).
            Filter::Together(_) => true,
            Filter::Custom(name) => crate::custom::viewed_filter(self, name, id, c, ctx)
                .unwrap_or_else(|| crate::custom::custom_filter(self, name, id, ctx)),
        }
    }

    /// The choices made by the abilities linked to the ability being evaluated (its
    /// source's choices for `ctx.link`, or those it was created with), if any (CR 607.2d,
    /// 607.5a).
    pub fn linked_choice<'a>(&'a self, ctx: &'a Ctx) -> Option<&'a Choices> {
        if ctx.choices_then.is_some() {
            return ctx.choices_then.as_deref();
        }
        let s = ctx.source?;
        self.obj(s).linked_choices.get(&ctx.link)
    }

    /// Mana value of an object (CR 202.3), accounting for X on the stack (CR 107.3f),
    /// face-down status, transformed and melded permanents (CR 202.3a-c).
    pub fn mana_value_of(&self, id: ObjectId) -> u32 {
        crate::mana_value::mana_value_with(self, id, &self.obj(id).chars)
    }

    /// Objects that are attached to the given entity. An Aura, Equipment or Fortification
    /// that phased out by itself stays attached (it phases in attached, CR 702.26i) but is
    /// treated as though it doesn't exist (CR 702.26b): it isn't among them, so the object
    /// isn't enchanted or equipped by it meanwhile.
    pub fn attachments_of(&self, e: Entity) -> Vec<ObjectId> {
        self.battlefield
            .iter()
            .copied()
            .filter(|a| self.obj(*a).attached_to == Some(e) && !self.obj(*a).phased_out)
            .collect()
    }

    /// For counting permanents "attached to" an object that has left the battlefield, or
    /// phased out (CR 702.26b), and for an instruction done "for each" of them: the ones
    /// attached to it as it last existed there (CR 608.2h) that the battlefield doesn't show.
    /// One that has left the battlefield too (an Aura put into a graveyard as a state-based
    /// action, CR 704.5m: a new object, CR 400.7) is judged as it last existed; one attached
    /// to another object since is judged as it is. One still unattached on the battlefield is
    /// among [`Game::objects_matching`] already (`Filter::AttachedToAnyOf` follows its
    /// `last_attached_to`), and one that was unattached before the object left isn't among
    /// those it records.
    pub(crate) fn left_attachments_matching(&self, f: &Filter, ctx: &Ctx) -> Vec<ObjectId> {
        // Target legality looks at what is attached now, as `Filter::AttachedToAnyOf`.
        if ctx.target_legality || f.zone().is_some_and(|z| z != ZoneKind::Battlefield) {
            return vec![];
        }
        let host = |x: &Filter| matches!(x, Filter::AttachedToAnyOf(_));
        // The host selection, and the rest of the filter.
        let (sel, rest) = match f {
            Filter::AttachedToAnyOf(s) => (s, Filter::Any),
            Filter::And(v) if v.iter().filter(|x| host(x)).count() == 1 => {
                let Some(Filter::AttachedToAnyOf(s)) = v.iter().find(|x| host(x)) else {
                    return vec![];
                };
                (
                    s,
                    Filter::And(v.iter().filter(|x| !host(x)).cloned().collect()),
                )
            }
            _ => return vec![],
        };
        let mut seen: Vec<ObjectId> = Vec::new();
        for h in self.eval_sel(sel, ctx).iter().filter_map(|e| e.object()) {
            // (As it last existed: it may have left the game while phased out, CR 702.26k.)
            let phased_out = self.obj(h).phased_out;
            if self.is_live(h) && !phased_out {
                continue;
            }
            let Some(l) = self.obj(h).left_battlefield.as_deref() else {
                continue;
            };
            for a in &l.attachments {
                // Still on the battlefield: counted there unless attached to another
                // object since; phased out, it's treated as though it doesn't exist (CR
                // 702.26b), unless `h` phased out with it.
                let ob = self.obj(*a);
                if self.is_live(*a)
                    && if ob.phased_out {
                        !phased_out
                    } else {
                        self.matches(*a, f, ctx)
                    }
                {
                    continue;
                }
                if !seen.contains(a) && self.matches(*a, &rest, ctx) {
                    seen.push(*a);
                }
            }
        }
        seen
    }

    /// For counting the cards discarded or revealed "this way": the ones that have moved on
    /// since (returned by dredge while the same ability resolves, cycled with a reflexive
    /// ability on the stack), each as it last existed. The count looks back at what was done
    /// and nothing is done to them, so they needn't still be where they were (CR 608.2i). The
    /// others are among [`Game::objects_matching`].
    fn moved_on_since(&self, f: &Filter, ctx: &Ctx) -> Vec<ObjectId> {
        const DONE_THIS_WAY: [Var; 2] = [
            crate::discard_rules::DISCARDED,
            crate::kw::reveal_from_hand::REVEALED,
        ];
        let done = |x: &Filter| match x {
            Filter::In(s) if matches!(**s, Sel::Var(v) if DONE_THIS_WAY.contains(&v)) => {
                Some((**s).clone())
            }
            _ => None,
        };
        let sel = match f {
            Filter::And(v) if f.zone().is_none() => v.iter().find_map(done),
            f => done(f),
        };
        let Some(sel) = sel else {
            return vec![];
        };
        let mut gone = self.eval_sel_objects(&sel, ctx);
        // (What stands for a card discarded into a hidden zone is counted already.)
        gone.retain(|o| !self.is_live(*o) && self.obj(*o).stand_in.is_none());
        gone.retain(|o| self.matches(*o, f, ctx));
        gone
    }

    /// Enumerates objects matching a filter in the filter's zone (battlefield by default).
    /// Phased-out permanents are excluded (CR 702.26b).
    pub fn objects_matching(&self, f: &Filter, ctx: &Ctx) -> Vec<ObjectId> {
        let mut out = self.objects_matching_anywhere(f, ctx);
        // A card whose casting is being considered is judged as on the stack (CR 601.2a):
        // it isn't among the cards in the zone it's cast from ("This spell costs {1} less
        // to cast for each historic card in your graveyard", The Capitoline Triad cast
        // from the graveyard).
        if let Some(c) = ctx.casting_card {
            out.retain(|id| *id != c);
        }
        out
    }

    fn objects_matching_anywhere(&self, f: &Filter, ctx: &Ctx) -> Vec<ObjectId> {
        // Objects among a selection ("a land card milled this way") are wherever they are.
        if f.zone().is_none() {
            let within = |f: &Filter| match f {
                Filter::In(sel) => Some(sel.clone()),
                _ => None,
            };
            let sel = match f {
                Filter::And(v) => v.iter().find_map(within),
                other => within(other),
            };
            // Particular objects (an ability bound to the object granting it, "if ~ is
            // exiled", `granted_by`) are wherever they are too.
            let listed = match f {
                Filter::Objects(v) => Some(v),
                Filter::And(v) => v.iter().find_map(|f| match f {
                    Filter::Objects(v) => Some(v),
                    _ => None,
                }),
                _ => None,
            };
            if let (None, Some(ids)) = (&sel, listed) {
                // (A permanent spell's object is also the permanent it became, CR 609.7a.)
                let mut out: Vec<ObjectId> = Vec::new();
                for id in ids.iter().flat_map(|x| [*x, self.current(*x)]) {
                    if !out.contains(&id) && self.is_live(id) && self.matches(id, f, ctx) {
                        out.push(id);
                    }
                }
                return out;
            }
            if let Some(sel) = sel {
                // (What stands for a card discarded into a hidden zone counts as that card.)
                let there = |id: &ObjectId| self.is_live(*id) || self.obj(*id).stand_in.is_some();
                return self
                    .eval_sel_objects(&sel, ctx)
                    .into_iter()
                    .filter(|id| there(id) && self.matches(*id, f, ctx))
                    .collect();
            }
        }
        let there = |id: &ObjectId| {
            let new = ctx.arrived_meanwhile.as_ref();
            new.is_none_or(|new| !new.contains(&id.0))
        };
        // "All cards from target player's hand and graveyard": several zones.
        if f.zone().is_none() {
            if let Some(mut zones) = alternative_zones(f) {
                let mut seen = Vec::new();
                zones.retain(|z| {
                    let new = !seen.contains(z);
                    seen.push(*z);
                    new
                });
                return zones
                    .into_iter()
                    .flat_map(|z| self.objects_in_zone_kind(z))
                    .filter(|id| there(id) && self.matches(*id, f, ctx))
                    .collect();
            }
        }
        let zone = f.zone().unwrap_or(ZoneKind::Battlefield);
        let ids = match (&ctx.battlefield_before, zone) {
            (Some(before), ZoneKind::Battlefield) => before.to_vec(),
            _ => self.objects_in_zone_kind(zone),
        };
        ids.into_iter()
            .filter(|id| there(id) && self.matches(*id, f, ctx))
            .collect()
    }

    /// All object ids in every zone of the given kind.
    pub fn objects_in_zone_kind(&self, z: ZoneKind) -> Vec<ObjectId> {
        match z {
            ZoneKind::Battlefield => self.permanent_ids(),
            ZoneKind::Stack => self.stack.clone(),
            ZoneKind::Exile => self.exile.clone(),
            ZoneKind::Command => self.command.clone(),
            ZoneKind::Ante => self.ante.clone(),
            ZoneKind::Hand => self
                .players
                .iter()
                .flat_map(|p| p.hand.iter().copied())
                .collect(),
            ZoneKind::Graveyard => self
                .players
                .iter()
                .flat_map(|p| p.graveyard.iter().copied())
                .collect(),
            ZoneKind::Library => self
                .players
                .iter()
                .flat_map(|p| p.library.iter().copied())
                .collect(),
            ZoneKind::Outside => self
                .players
                .iter()
                .flat_map(|p| p.sideboard.iter().copied())
                .collect(),
        }
    }

    // ------------------------------------------------------------------
    // Selections
    // ------------------------------------------------------------------

    /// What an ability that triggered on `o` being discarded finds as that card: `o`, or, if
    /// madness exiled it and then put it into a public zone, the object it is there (CR
    /// 400.7k).
    fn discarded_now(&self, o: ObjectId) -> ObjectId {
        if self.is_live(o) {
            return o;
        }
        crate::kw::madness::found_after_madness(self, o).unwrap_or(o)
    }

    /// Evaluates a selection without making choices (Sel::Choose returns the stored var
    /// or nothing; use `resolve_sel` during resolution to make choices).
    pub fn eval_sel(&self, sel: &Sel, ctx: &Ctx) -> Vec<Entity> {
        let mut out = self.eval_sel_anywhere(sel, ctx);
        // What another object counts doesn't include a card considered for casting, which is
        // on the stack by then (CR 601.2a), in the zone it's cast from ("any of the exiled
        // cards' colors").
        if let Some(c) = ctx.casting_card.filter(|c| ctx.source != Some(*c)) {
            out.retain(|e| *e != Entity::Object(c));
        }
        out
    }

    fn eval_sel_anywhere(&self, sel: &Sel, ctx: &Ctx) -> Vec<Entity> {
        match sel {
            Sel::None => vec![],
            Sel::This => ctx.source.map(Entity::Object).into_iter().collect(),
            Sel::Target(slot) => ctx.targets.get(*slot as usize).cloned().unwrap_or_default(),
            // One chosen for several instances of the word "target" (CR 115.3) is one of
            // "the permanents this spell targets".
            Sel::AllTargets => {
                let mut all: Vec<Entity> = Vec::new();
                for e in ctx.targets.iter().flatten() {
                    if !all.contains(e) {
                        all.push(*e);
                    }
                }
                all
            }
            // CR 731.3c: an effect that finds the new object a merged permanent became
            // finds all of them.
            // (A card revealed on top of its library again is still the one stored, CR 401.6.)
            Sel::Var(v) => {
                let mut stored = ctx.vars.get(v).cloned().unwrap_or_default();
                for e in &mut stored {
                    if let Entity::Object(o) = e {
                        *o = crate::zones::revealed_again(self, *o);
                    }
                }
                stored.retain(|e| crate::merge::is_meant(e, ctx));
                stored
            }
            Sel::EventsDuring(w, cond) => crate::history_query::objects_during(self, w, cond, ctx)
                .into_iter()
                .map(Entity::Object)
                .collect(),
            Sel::Last(inner) => self
                .eval_sel(inner, ctx)
                .into_iter()
                .last()
                .into_iter()
                .collect(),
            Sel::SplicedOnto(spells) => {
                let spells: Vec<ObjectId> = self.eval_sel_objects(spells, ctx);
                crate::splice::spliced_onto(self, &spells)
                    .into_iter()
                    .map(Entity::Object)
                    .collect()
            }
            Sel::ThisTurn(cond) => {
                crate::kw::value_results::event_objects_this_turn(self, cond, ctx)
                    .into_iter()
                    .map(Entity::Object)
                    .collect()
            }
            Sel::Before(inner) => {
                let before = self.eval_sel(inner, ctx).into_iter().map(|e| match e {
                    // (A milled card that a replacement effect revealed and put into a
                    // hidden zone is already as it last existed: `Effect::Mill`.)
                    Entity::Object(o)
                        if matches!(self.obj(o).zone, Zone::Library(_)) && !self.is_live(o) =>
                    {
                        e
                    }
                    Entity::Object(o) => Entity::Object(self.obj(o).prev.unwrap_or(o)),
                    p => p,
                });
                crate::merge::once_each(self, before.collect())
            }
            // "If a creature dealt damage by ~ this turn died, put that card onto the
            // battlefield".
            Sel::Matching(inner, Filter::InZone(z))
                if matches!(**inner, Sel::ThisTurn(_)) && *z != ZoneKind::Battlefield =>
            {
                let moved = self.eval_sel_objects(inner, ctx);
                crate::merge::found_where_put(self, moved, *z)
                    .into_iter()
                    .map(Entity::Object)
                    .collect()
            }
            Sel::Matching(inner, f) => self
                .eval_sel(inner, ctx)
                .into_iter()
                .filter(|e| match e {
                    Entity::Object(o) => self.matches(*o, f, ctx),
                    Entity::Player(_) => false,
                })
                .collect(),
            // CR 603.6: an ability can't find an object that went to a zone hidden from its
            // controller (a library, or another player's hand).
            Sel::TriggerObject => ctx
                .event
                .as_ref()
                .and_then(|e| e.object)
                .map(|o| self.discarded_now(o))
                // CR 713.8c, 731.3c: the new object a melded or merged permanent became
                // as it left the battlefield is each of its cards.
                .map(|o| crate::merge::found_by_trigger(self, o, ctx))
                .into_iter()
                .flatten()
                .filter(|o| match self.obj(*o).zone {
                    // A card revealed in a library is known (CR 701.20a: it stays revealed
                    // while the triggered ability that triggered on its reveal waits or
                    // is on the stack; "Whenever you reveal a card ... this way, you may
                    // exile it").
                    Zone::Library(_) => crate::reveal::is_revealed(self, *o),
                    Zone::Hand(p) => p == ctx.controller,
                    _ => true,
                })
                .map(Entity::Object)
                .filter(|e| crate::merge::is_meant(e, ctx))
                .collect(),
            // Last known information: a melded or merged permanent's own, not its cards'
            // (an effect that follows it to its new zone finds all of them, see
            // `Game::resolve_sel`).
            Sel::TriggerLki => ctx
                .event
                .as_ref()
                .and_then(|e| e.lki.or(e.object))
                .map(Entity::Object)
                .into_iter()
                .collect(),
            Sel::TriggerOtherObject => ctx
                .event
                .as_ref()
                .and_then(|e| e.other)
                .map(Entity::Object)
                .into_iter()
                .collect(),
            Sel::TriggerObjects => ctx
                .event
                .as_ref()
                .map(|e| {
                    let now = e.objects.iter().map(|o| self.discarded_now(*o));
                    now.map(Entity::Object).collect()
                })
                .unwrap_or_default(),
            Sel::TriggerPlayer => ctx
                .event
                .as_ref()
                .and_then(|e| e.player)
                .map(Entity::Player)
                .into_iter()
                .collect(),
            Sel::TriggerSpellTargets => ctx
                .event
                .as_ref()
                .map(|e| e.spell_targets.clone())
                .unwrap_or_default(),
            Sel::TriggerSpell => ctx
                .event
                .as_ref()
                .and_then(|e| e.spell)
                .map(Entity::Object)
                .into_iter()
                .collect(),
            Sel::AttachedTo => {
                // While a target's legality is checked, the "equipped creature" an
                // ability's targeting restriction names is the one the source was
                // attached to when the ability was put onto the stack: information about
                // the source used while announcing an ability is checked then
                // (CR 113.7a), so an Equipment moved in response doesn't make the target
                // illegal (Plasma Caster). The effect itself reads the attachment as it
                // is when it resolves.
                let recorded = if ctx.target_legality {
                    ctx.stack_obj
                        .and_then(|so| self.objects.get(so.0 as usize))
                        .and_then(|o| o.stack.as_ref())
                        .and_then(|s| s.source_attached_to)
                } else {
                    None
                };
                // A source that has left the battlefield: what it was last attached to
                // ("use the power of the creature it was last enchanting", Bind the
                // Monster's ruling; it became unattached as that creature left, 701.3d).
                // The same for the spell or ability whose earlier instruction moved that
                // object ("destroy enchanted land and ~ deals 2 damage to that land's
                // controller": that land as it last existed, 608.2c, 608.2h).
                // And while the game looks back to just before that creature left (603.10a:
                // "Whenever a creature dealt damage by equipped creature this turn dies",
                // Scythe of the Wretched, as both die at once).
                let there_before = |h: &Entity| match (h, &ctx.battlefield_before) {
                    (Entity::Object(h), Some(b)) => b.contains(h),
                    _ => false,
                };
                let attached = |s: ObjectId| {
                    let o = self.obj(s);
                    o.attached_to.or_else(|| {
                        o.last_attached_to.filter(|h| {
                            !self.is_live(s)
                                || there_before(h)
                                || ctx.stack_obj.is_some() && o.unattached_while == ctx.stack_obj
                        })
                    })
                };
                recorded
                    .or_else(|| ctx.source.and_then(attached))
                    .into_iter()
                    .collect()
            }
            Sel::AttachedAsItLeft(s) => {
                let mut out: Vec<Entity> = Vec::new();
                for e in self.eval_sel(s, ctx) {
                    let Some(o) = e.object() else { continue };
                    let Some(l) = self.obj(o).left_battlefield.as_deref() else {
                        continue;
                    };
                    for a in &l.attachments {
                        if !out.contains(&Entity::Object(*a)) {
                            out.push(Entity::Object(*a));
                        }
                    }
                }
                out
            }
            Sel::HostOf(s) => {
                let mut out: Vec<Entity> = Vec::new();
                for e in self.eval_sel(s, ctx) {
                    let host = e.object().and_then(|o| self.obj(o).attached_to);
                    if let Some(h) = host.filter(|h| !out.contains(h)) {
                        out.push(h);
                    }
                }
                out
            }
            Sel::AttachedToThis => ctx
                .source
                .map(|s| {
                    self.attachments_of(Entity::Object(s))
                        .into_iter()
                        .map(Entity::Object)
                        .collect()
                })
                .unwrap_or_default(),
            Sel::All(f) => self
                .objects_matching(f, ctx)
                .into_iter()
                .map(Entity::Object)
                .collect(),
            Sel::Players(r) => self
                .eval_players(r, ctx)
                .into_iter()
                .map(Entity::Player)
                .collect(),
            Sel::Choose { store, .. } | Sel::AtRandom { store, .. } => store
                .and_then(|v| ctx.vars.get(&v).cloned())
                .unwrap_or_default(),
            Sel::ExiledWithCardsNamed(name) => self
                .named_exiles
                .iter()
                .filter(|(p, n, _)| *p == ctx.controller && n == name)
                .map(|(_, _, o)| self.current(*o))
                .filter(|o| self.is_live(*o) && self.obj(*o).zone == Zone::Exile)
                .map(Entity::Object)
                .collect(),
            Sel::CreatorLinked => ctx
                .source
                .and_then(|s| self.obj(s).created_by)
                .map(|(c, link)| {
                    self.obj(c)
                        .linked
                        .get(&link)
                        .map(|v| v.iter().map(|o| Entity::Object(self.current(*o))).collect())
                        .unwrap_or_default()
                })
                .unwrap_or_default(),
            // CR 607.2a, 400.7: a linked object that has since changed zones is a new
            // object the link no longer finds ("If it returns to exile later in the turn,
            // you can't play it again").
            // An emblem's "cards exiled with ~": those exiled with the object that
            // created it, or with the permanent that object became as it entered (an
            // emblem created "as ~ enters"; Tibalt, Cosmic Impostor's ruling: "even after
            // that Tibalt leaves the battlefield").
            Sel::Linked
                if ctx.source.is_some_and(|s| {
                    self.obj(s).kind == crate::object::ObjKind::Emblem
                        && self.obj(s).created_by.is_some()
                }) =>
            {
                let mut v: Vec<Entity> = Vec::new();
                let creator = ctx.source.and_then(|s| self.obj(s).created_by);
                let chain = creator.map(|(c, _)| [Some(c), self.obj(c).next]);
                let link = creator.map_or(0, |(_, l)| l);
                for o in chain.into_iter().flatten().flatten() {
                    if let Some(l) = self.obj(o).linked.get(&link) {
                        v.extend(
                            l.iter()
                                .filter(|x| self.obj(**x).next.is_none())
                                .map(|x| Entity::Object(*x)),
                        );
                    }
                }
                v
            }
            // In timestamp order (CR 613.7d: the order they came to their zone; 713.8b: the
            // cards of a melded permanent exiled in the order its controller chose): "the
            // last creature card exiled with it".
            Sel::Linked => ctx
                .source
                .map(|s| {
                    self.obj(s)
                        .linked
                        .get(&ctx.link)
                        .map(|v| {
                            let mut v: Vec<ObjectId> = v
                                .iter()
                                .copied()
                                .filter(|o| self.obj(*o).next.is_none())
                                .collect();
                            v.sort_by_key(|o| self.obj(*o).timestamp);
                            v.into_iter().map(Entity::Object).collect()
                        })
                        .unwrap_or_default()
                })
                .unwrap_or_default(),
            Sel::TopOfGraveyard(r) => self
                .eval_player(r, ctx)
                .and_then(|p| self.player(p).graveyard.last().copied())
                .map(Entity::Object)
                .into_iter()
                .collect(),
            // CR 607.1, 607.2e (see `linked_notes.rs`).
            Sel::LinkedNoted => crate::linked_notes::entities(self, ctx),
            Sel::NotedCard => crate::linked_notes::noted_card(self, ctx),
            Sel::LinkedNotedLastKnown => crate::linked_notes::noted(self, ctx)
                .into_iter()
                .filter(|e| matches!(e, Entity::Object(_)))
                .collect(),
            Sel::TopOfLibrary(r, n) => {
                let k = self.eval_value(n, ctx).max(0) as usize;
                self.eval_players(r, ctx)
                    .into_iter()
                    .flat_map(|p| crate::library::top_cards(self, p, k as u32))
                    .map(Entity::Object)
                    .collect()
            }
            Sel::BottomOfLibrary(r, n) => {
                let k = self.eval_value(n, ctx).max(0) as usize;
                self.eval_players(r, ctx)
                    .into_iter()
                    .flat_map(|p| {
                        self.player(p)
                            .library
                            .iter()
                            .take(k)
                            .copied()
                            .collect::<Vec<_>>()
                    })
                    .map(Entity::Object)
                    .collect()
            }
            Sel::Union(v) => {
                let mut out: Vec<Entity> = Vec::new();
                for s in v {
                    for e in self.eval_sel(s, ctx) {
                        if !out.contains(&e) {
                            out.push(e);
                        }
                    }
                }
                out
            }
        }
    }

    /// The objects or players a value needs information from (CR 608.2h): those `sel`
    /// finds, except that the object a trigger event was about ("that Saga's mana value"),
    /// when it has gone to a zone hidden from the ability's controller and can't be found
    /// (`Sel::TriggerObject`, CR 400.7), is read as it last existed (`Sel::TriggerLki`):
    /// "if it's no longer in that zone ... the effect uses the object's last known
    /// information". So is an object the effect itself has moved from a public zone to a
    /// hidden one ([`crate::zones::moved_to_hidden_lki`]), and each of the permanents a "one
    /// or more" event had leave the battlefield ([`Game::as_they_left`]).
    ///
    /// Without last known information (an event about a card in a hidden zone, such as a
    /// card an opponent drew), the event's object is read only if it was in a public zone
    /// as it last existed, or is revealed (an opponent's hand revealed by Telepathy, CR
    /// 701.20a: a card revealed stays revealed while the ability its reveal triggered
    /// waits): a card that was never public isn't looked at (CR 400.2).
    pub fn info_sel(&self, sel: &Sel, ctx: &Ctx) -> Vec<Entity> {
        // CR 731.3c, 713.8c: a merged or melded permanent that left was one object, and its
        // last known information is that object's (CR 608.2h), not each of its cards' too.
        if let Some(one) = self.left_permanent_named(sel, ctx) {
            return vec![Entity::Object(one)];
        }
        if matches!(sel, Sel::This) {
            if let Some(aura) = crate::zones::aura_as_it_was(ctx) {
                return vec![Entity::Object(aura)];
            }
        }
        let mut found = self.info_sel_now(sel, ctx);
        if matches!(sel, Sel::TriggerObjects) {
            found = self.as_they_left(found, ctx);
        }
        if !ctx.vars.contains_key(&crate::zones::MOVED_TO_HIDDEN) {
            return found;
        }
        let mut out: Vec<Entity> = Vec::new();
        for e in found {
            // (The cards of a merged permanent were one object, CR 731.3c.)
            let e = crate::zones::moved_to_hidden_lki(self, e, ctx);
            if !out.contains(&e) {
                out.push(e);
            }
        }
        out
    }

    /// The objects of a "one or more" trigger event for information about them: a permanent
    /// that left the battlefield as it last existed there ("the total power of those
    /// creatures", CR 603.10a, 608.2h), once if it was several cards (CR 731.3c), unless the
    /// ability saw its card in the zone it went to.
    fn as_they_left(&self, found: Vec<Entity>, ctx: &Ctx) -> Vec<Entity> {
        let Some(event) = ctx.event.as_ref().filter(|e| e.lki.is_some()) else {
            return found;
        };
        let mut out: Vec<Entity> = Vec::new();
        for e in found {
            let left = e
                .object()
                .filter(|o| !event.seen_in_new_zone.contains(o))
                .and_then(|o| self.obj(o).prev)
                .filter(|p| self.obj(*p).zone == Zone::Battlefield);
            let e = left.map_or(e, Entity::Object);
            if !out.contains(&e) {
                out.push(e);
            }
        }
        out
    }

    /// The merged or melded permanent `sel` names that has left the battlefield, when `sel`
    /// finds that permanent itself through its last known information (the creature an
    /// "instead" exiled) and so also each of the objects its cards became
    /// ([`crate::merge::found_objects`]).
    fn left_permanent_named(&self, sel: &Sel, ctx: &Ctx) -> Option<ObjectId> {
        if !matches!(sel, Sel::TriggerObject) {
            return None;
        }
        let o = ctx.event.as_ref()?.object?;
        (self.obj(o).zone == Zone::Battlefield
            && !self.is_live(o)
            && crate::merge::found_objects(self, o).len() > 1)
            .then_some(o)
    }

    /// The objects of [`Game::info_sel`] without what the effect moved to a hidden zone
    /// taken as it last existed: to count them ("for each card returned this way").
    fn info_sel_now(&self, sel: &Sel, ctx: &Ctx) -> Vec<Entity> {
        let mut found = self.eval_sel(sel, ctx);
        if let Sel::All(f) = sel {
            // CR 800.4i: what a player who has left the game had.
            let had = crate::multiplayer::departed::objects(self, f, ctx);
            found.extend(had.into_iter().map(Entity::Object));
        }
        if found.is_empty() && matches!(sel, Sel::TriggerObject) {
            let Some(e) = ctx.event.as_ref() else {
                return found;
            };
            let known = |o: &ObjectId| {
                self.obj(*o).zone.is_public() || crate::reveal::is_revealed(self, *o)
            };
            return e
                .lki
                .or_else(|| e.object.filter(known))
                .map(Entity::Object)
                .into_iter()
                .collect();
        }
        found
    }

    /// The objects of [`Game::info_sel`] whose own values can be read: "the total mana value of
    /// those cards" gets none from a milled card that isn't in a public zone (CR 701.17c,
    /// [`crate::zones::milled_out_of_sight`]).
    pub fn info_sel_objects(&self, sel: &Sel, ctx: &Ctx) -> Vec<ObjectId> {
        self.info_sel(sel, ctx)
            .into_iter()
            .filter_map(|e| e.object())
            .filter(|o| !crate::zones::milled_out_of_sight(self, *o))
            .collect()
    }

    pub fn eval_sel_objects(&self, sel: &Sel, ctx: &Ctx) -> Vec<ObjectId> {
        self.eval_sel(sel, ctx)
            .into_iter()
            .filter_map(|e| e.object())
            .collect()
    }

    // ------------------------------------------------------------------
    // Values
    // ------------------------------------------------------------------

    /// Whether a value is a characteristic of one object the text refers to, and there's no
    /// such object. The characteristics of a group ("the total power of creatures you
    /// control") are summed, 0 for an empty one.
    fn of_no_object(&self, v: &Value, ctx: &Ctx) -> bool {
        match v {
            Value::PowerOf(s) | Value::ToughnessOf(s) | Value::ManaValueOf(s) => {
                !matches!(**s, Sel::All(_) | Sel::Union(_) | Sel::Matching(..))
                    && self.info_sel_objects(s, ctx).is_empty()
            }
            _ => false,
        }
    }

    pub fn eval_value(&self, v: &Value, ctx: &Ctx) -> i64 {
        match v {
            Value::Const(n) => *n as i64,
            Value::X => ctx.x as i64,
            Value::Count(f) => crate::relational::count(self, f, ctx).unwrap_or_else(|| {
                (self.objects_matching(f, ctx).len()
                    + self.left_attachments_matching(f, ctx).len()
                    + self.moved_on_since(f, ctx).len()
                    + crate::multiplayer::departed::objects(self, f, ctx).len())
                    as i64
            }),
            Value::CountSel(s) => {
                crate::merge::count_moved(self, s, &self.info_sel_now(s, ctx), ctx) as i64
            }
            Value::CountPlayers(f) => crate::aggregates::count_players(self, f, ctx),
            Value::PowerOf(s) => self
                .info_sel_objects(s, ctx)
                .iter()
                .map(|o| {
                    self.obj(crate::zones::exiled_card_lki(self, s, *o, ctx))
                        .power() as i64
                })
                .sum(),
            // CR 607.3: several objects ("the total toughness of creatures you control")
            // give several answers, which are summed.
            Value::ToughnessOf(s) => self
                .info_sel_objects(s, ctx)
                .iter()
                .map(|o| {
                    self.obj(crate::zones::exiled_card_lki(self, s, *o, ctx))
                        .toughness() as i64
                })
                .sum(),
            // CR 607.3: several objects give several answers, which are summed.
            Value::ManaValueOf(s) => self
                .info_sel_objects(s, ctx)
                .iter()
                .map(|o| self.mana_value_of(*o) as i64)
                .sum(),
            Value::LoyaltyOf(s) => self
                .info_sel_objects(s, ctx)
                .first()
                .map_or(0, |o| self.obj(*o).loyalty() as i64),
            Value::CountersOn(s, k) => self
                .info_sel(s, ctx)
                .iter()
                .map(|e| match e {
                    Entity::Object(o) => match k {
                        Some(k) => self.obj(*o).counter(k) as i64,
                        None => self.obj(*o).counters.values().map(|n| *n as i64).sum(),
                    },
                    Entity::Player(p) => match k {
                        Some(k) => self.player(*p).counter(k) as i64,
                        None => self.player(*p).counters.values().map(|n| *n as i64).sum(),
                    },
                })
                .sum(),
            // CR 810.10a: a Two-Headed Giant team's poison counters.
            Value::PlayerCounters(r, k) => self.eval_player(r, ctx).map_or(0, |p| {
                crate::multiplayer::two_headed::player_counter(self, p, k) as i64
            }),
            Value::LifeTotal(r) => self
                .eval_player(r, ctx)
                .map_or(0, |p| self.player(p).life as i64),
            // "Your starting life total": the variant's (CR 119.1a-e).
            Value::StartingLife => crate::life_totals::starting_life(self, ctx.controller) as i64,
            Value::AsTurnBegan(..) => crate::turn_start::value(self, v, ctx),
            // CR 800.4i: for a player who left the game, as last known.
            Value::HandSize(r) => self.eval_player(r, ctx).map_or(0, |p| {
                crate::multiplayer::zone_size(self, p, ZoneKind::Hand) as i64
                    - being_cast_from(self, ctx, Zone::Hand(p))
            }),
            Value::LibrarySize(r) => self.eval_player(r, ctx).map_or(0, |p| {
                crate::multiplayer::zone_size(self, p, ZoneKind::Library) as i64
                    - being_cast_from(self, ctx, Zone::Library(p))
            }),
            Value::GraveyardSize(r) => self.eval_player(r, ctx).map_or(0, |p| {
                crate::multiplayer::zone_size(self, p, ZoneKind::Graveyard) as i64
                    - being_cast_from(self, ctx, Zone::Graveyard(p))
            }),
            Value::CardsInGraveyard(r, f) => self.eval_player(r, ctx).map_or(0, |p| {
                if let Some(cards) = crate::multiplayer::departed::graveyard(self, p) {
                    return cards.filter(|o| self.matches(*o, f, ctx)).count() as i64;
                }
                self.player(p)
                    .graveyard
                    .iter()
                    .filter(|o| ctx.casting_card != Some(**o) && self.matches(**o, f, ctx))
                    .count() as i64
            }),
            Value::EventAmount => ctx.event.as_ref().map_or(0, |e| e.amount as i64),
            Value::Prev => ctx.prev_value(),
            Value::Var(v) => ctx.nums.get(v).copied().unwrap_or(0),
            Value::PlayerTally { var, who } => self
                .eval_players_unranged(who, ctx)
                .into_iter()
                .map(|p| ctx.tally(*var, p))
                .sum(),
            Value::Devotion(colors) => {
                let mut n = 0i64;
                // An object about to enter is on the battlefield only hypothetically (CR
                // 614.12): it isn't a permanent yet, so its mana cost doesn't count.
                for o in self
                    .permanents()
                    .filter(|o| o.controller == ctx.controller && !self.entering.contains(&o.id))
                {
                    if let Some(mc) = &o.chars.mana_cost {
                        n += mc
                            .symbols
                            .iter()
                            .filter(|s| s.colors().intersects(*colors))
                            .count() as i64;
                    }
                }
                if !colors.is_colorless() {
                    n += crate::game_terms::devotion_bonus(self, ctx.controller);
                }
                n
            }
            Value::Domain => {
                let mut types = std::collections::BTreeSet::new();
                for o in self
                    .permanents()
                    .filter(|o| o.controller == ctx.controller && o.chars.is_land())
                {
                    for s in &o.chars.subtypes {
                        if is_basic_land_type(s) {
                            types.insert(s.clone());
                        }
                    }
                }
                types.len() as i64
            }
            Value::StormCount => {
                let this = ctx.stack_obj.or(ctx.source);
                let n = self.history.spells_cast.len() as i64;
                if this.is_some_and(|s| self.history.spells_cast.iter().any(|(_, x)| *x == s)) {
                    n - 1
                } else {
                    n
                }
            }
            Value::CardsDrawnThisTurn(r) => self.eval_player(r, ctx).map_or(0, |p| {
                self.history.cards_drawn.get(&p).copied().unwrap_or(0) as i64
            }),
            Value::LifeGainedThisTurn(r) => self.eval_player(r, ctx).map_or(0, |p| {
                self.history.life_gained.get(&p).copied().unwrap_or(0) as i64
            }),
            Value::LifeLostThisTurn(r) => self.eval_player(r, ctx).map_or(0, |p| {
                self.history.life_lost.get(&p).copied().unwrap_or(0) as i64
            }),
            Value::CreaturesDiedThisTurn => self.history.creatures_died.len() as i64,
            // Each permanent as it entered: these conditions look at past events, not at
            // what the permanent is now (it may have changed or left since).
            Value::PermanentsEnteredThisTurn(r, f) => self.eval_player(r, ctx).map_or(0, |p| {
                self.history
                    .permanents_entered
                    .iter()
                    .filter(|e| {
                        e.controller == p
                            && match &e.as_entered {
                                Some((chars, face_down)) => {
                                    let view = AsEntered {
                                        id: e.id,
                                        chars,
                                        face_down: *face_down,
                                        controller: e.controller,
                                    };
                                    self.matches_view(&view, e.id, f, ctx)
                                }
                                None => self.matches_view(&Current, e.id, f, ctx),
                            }
                    })
                    .count() as i64
            }),
            // Summed over the players ("spells your opponents cast this turn").
            Value::SpellsCastThisTurn(r, f) => {
                let ps = self.eval_players(r, ctx);
                self.history
                    .spells_cast
                    .iter()
                    .filter(|(q, s)| ps.contains(q) && self.matches_view(&Current, *s, f, ctx))
                    .count() as i64
            }
            Value::SpellsCastThisTurnManaValue(r, f) => {
                let ps = self.eval_players(r, ctx);
                self.history
                    .spells_cast
                    .iter()
                    .filter(|(q, s)| ps.contains(q) && self.matches_view(&Current, *s, f, ctx))
                    .map(|(_, s)| self.mana_value_of(*s) as i64)
                    .sum()
            }
            Value::TimesResolvedThisTurn => ctx
                .source
                .map(|s| {
                    self.obj(s)
                        .triggers_this_turn
                        .get(
                            &(crate::ability_origin::counted_as(ctx.ability_uid)
                                | crate::triggers::turn_keys::RESOLVED),
                        )
                        .copied()
                        .unwrap_or(0) as i64
                })
                .unwrap_or(0),
            Value::CardTypesAmong(f) => {
                let mut set = CardTypeSet::NONE;
                for o in self.objects_matching(f, ctx) {
                    set = set.union(self.obj(o).chars.card_types);
                }
                set.count() as i64
            }
            Value::ClassLevel => ctx
                .source
                .map_or(1, |s| self.obj(s).class_level.max(1) as i64),
            Value::XOf(s) => self
                .info_sel_objects(s, ctx)
                .first()
                .map_or(0, |o| crate::object::x_value_of(self.obj(*o)) as i64),
            Value::ColorPairsAmong(f) => {
                let mut pairs: Vec<ColorSet> = Vec::new();
                for o in self.objects_matching(f, ctx) {
                    let c = self.obj(o).chars.colors;
                    if c.is_color_pair() && !pairs.contains(&c) {
                        pairs.push(c);
                    }
                }
                pairs.len() as i64
            }
            Value::ColorsAmong(f) => {
                let mut set = ColorSet::NONE;
                for o in self.objects_matching(f, ctx) {
                    set = set.union(self.obj(o).chars.colors);
                }
                set.count() as i64
            }
            Value::Extreme(of, sel, greatest) => {
                crate::relational::extreme(self, of, sel, *greatest, ctx)
            }
            Value::OfChosen { filter, of, store } => {
                crate::chosen_object_value::eval(self, filter, of, *store, ctx)
            }
            Value::GreatestPower(f) => self
                .objects_matching(f, ctx)
                .iter()
                .map(|o| self.obj(*o).power() as i64)
                .max()
                .unwrap_or(0),
            Value::BasePowerOf(s) => self
                .info_sel_objects(s, ctx)
                .first()
                .and_then(|o| self.obj(*o).base_pt.0)
                .unwrap_or(0) as i64,
            Value::DistinctNames(f) => {
                let objs = self.objects_matching(f, ctx);
                crate::names::distinct_name_count(objs.iter().map(|o| &self.obj(*o).chars)) as i64
            }
            Value::LargestSameNameGroup(f) => {
                let objs = self.objects_matching(f, ctx);
                crate::names::largest_same_name_group(objs.iter().map(|o| &self.obj(*o).chars))
                    as i64
            }
            Value::ManaValuesAmong(f) => {
                let objs = self.objects_matching(f, ctx);
                let mvs: std::collections::BTreeSet<u32> =
                    objs.iter().map(|o| self.mana_value_of(*o)).collect();
                mvs.len() as i64
            }
            Value::GreatestManaValue(f) => self
                .objects_matching(f, ctx)
                .iter()
                .map(|o| self.mana_value_of(*o) as i64)
                .max()
                .unwrap_or(0),
            Value::ColorsSpent => self.cast_info(ctx).map_or(0, |c| {
                let mut s = ColorSet::NONE;
                for m in &c.mana_spent {
                    if let Some(col) = m.color() {
                        s.insert(col);
                    }
                }
                s.count() as i64
            }),
            Value::ManaSpent => self.cast_info(ctx).map_or(0, |c| c.mana_spent.len() as i64),
            Value::Chosen => self.chosen_number(ctx).unwrap_or(0) as i64,
            Value::TimesKicked => self.cast_info(ctx).map_or(0, |c| c.times_kicked as i64),
            Value::Speed(r) => self
                .eval_player(r, ctx)
                .and_then(|p| self.player(p).speed)
                .unwrap_or(0) as i64,
            Value::TurnsTaken(r) => self
                .eval_player(r, ctx)
                .map_or(0, |p| self.player(p).turns_taken as i64),
            Value::Aggregate(op, stat, sel) => {
                crate::aggregates::aggregate(self, *op, stat, sel, ctx)
            }
            Value::DistinctAmong(what, sel) => {
                crate::aggregates::distinct_among(self, *what, sel, ctx)
            }
            Value::OverPlayers(op, f, v) => crate::aggregates::over_players(self, *op, f, v, ctx),
            Value::Sum(v) => (v.iter())
                .map(|x| self.eval_value(x, ctx))
                .fold(0, i64::saturating_add),
            Value::Diff(a, b) => (self.eval_value(a, ctx)).saturating_sub(self.eval_value(b, ctx)),
            Value::Mul(a, b) => (self.eval_value(a, ctx)).saturating_mul(self.eval_value(b, ctx)),
            Value::Div(a, d, up) => {
                let n = self.eval_value(a, ctx);
                let d = *d as i64;
                if *up {
                    (n + d - 1).div_euclid(d)
                } else {
                    n.div_euclid(d)
                }
            }
            Value::DivBy(a, d) => {
                let d = self.eval_value(d, ctx);
                if d <= 0 {
                    0
                } else {
                    self.eval_value(a, ctx).div_euclid(d)
                }
            }
            Value::Min(a, b) => self.eval_value(a, ctx).min(self.eval_value(b, ctx)),
            Value::Max(a, b) => self.eval_value(a, ctx).max(self.eval_value(b, ctx)),
            Value::Pow(a, b) => {
                let base = self.eval_value(a, ctx);
                let exp = self.eval_value(b, ctx).clamp(0, 64) as u32;
                let cap = if base < 0 && exp % 2 == 1 {
                    -POW_CAP
                } else {
                    POW_CAP
                };
                base.checked_pow(exp)
                    .map_or(cap, |v| v.clamp(-POW_CAP, POW_CAP))
            }
            Value::If(c, a, b) => {
                if self.eval_cond(c, ctx) {
                    self.eval_value(a, ctx)
                } else {
                    self.eval_value(b, ctx)
                }
            }
            Value::Custom(name) => crate::custom::custom_value(self, name, ctx),
            Value::EventsDuring(w, cond, tally) => {
                crate::history_query::events_during(self, w, cond, *tally, ctx)
            }
            Value::EventsThisTurn(cond, tally) => {
                crate::kw::value_results::events_this_turn(self, cond, *tally, ctx)
            }
        }
    }

    /// How the spell was cast, for "if it was kicked", "if you cast it", "mana spent to
    /// cast it" (CR 607.2i): the resolving spell's own information, or, for an ability of
    /// a permanent (including a triggered ability checking its intervening "if", CR 603.4),
    /// the spell that became that permanent (CR 400.7d).
    pub fn cast_info<'a>(&'a self, ctx: &'a Ctx) -> Option<&'a CastInfo> {
        let resolving_ability = ctx
            .stack_obj
            .is_some_and(|s| self.obj(s).kind == ObjKind::StackAbility);
        let own = if resolving_ability {
            None
        } else {
            ctx.cast.as_ref()
        };
        if let Some(c) = own.filter(|c| c.was_cast) {
            return Some(c);
        }
        ctx.source
            .and_then(|s| {
                let o = self.obj(s);
                // A spell on the stack ("when you cast ~, if it was kicked") keeps its
                // cast information in its stack info.
                o.cast
                    .as_deref()
                    .or_else(|| o.stack.as_ref().map(|si| &si.cast))
            })
            .or(own)
    }

    // ------------------------------------------------------------------
    // Conditions
    // ------------------------------------------------------------------

    pub fn eval_cond(&self, c: &Condition, ctx: &Ctx) -> bool {
        match c {
            Condition::Always => true,
            Condition::Never => false,
            Condition::Not(x) => crate::discard_rules::one_doesnt_match(self, x, ctx)
                .unwrap_or_else(|| !self.eval_cond(x, ctx)),
            Condition::And(v) => v.iter().all(|x| self.eval_cond(x, ctx)),
            Condition::Or(v) => v.iter().any(|x| self.eval_cond(x, ctx)),
            Condition::Compare(a, cmp, b) => {
                // "If the card's mana value is 1 or less" (Soul Search), with no card: no
                // object has the characteristic, so nothing the condition says is true.
                if self.of_no_object(a, ctx) || self.of_no_object(b, ctx) {
                    return false;
                }
                cmp.eval(self.eval_value(a, ctx), self.eval_value(b, ctx))
            }
            Condition::Exists(f) => {
                !self.objects_matching(f, ctx).is_empty()
                    || !crate::multiplayer::departed::objects(self, f, ctx).is_empty()
            }
            Condition::SelNonEmpty(s) => !self.eval_sel(s, ctx).is_empty(),
            Condition::SelMatches(s, f) => {
                let mut objs = self.eval_sel_objects(s, ctx);
                // "As long as the top card of your library is black": not a card that isn't
                // revealed yet (CR 401.5).
                if matches!(s, Sel::TopOfLibrary(..)) {
                    objs.retain(|o| !crate::zones::top_not_revealed_yet(self, *o));
                }
                // "If it's on the battlefield" (Animate Dead): a source that has since
                // moved to another zone is a new object there (CR 400.7), so the object
                // the ability is from isn't in any zone now. The same for one of several
                // zones ("if ~ is in your graveyard or on the battlefield").
                if matches!(s, Sel::This)
                    && (f.zone().is_some() || alternative_zones(f).is_some())
                    && objs.iter().any(|o| !self.is_live(*o))
                {
                    return false;
                }
                !objs.is_empty() && objs.iter().all(|o| self.matches(*o, f, ctx))
            }
            Condition::PlayerMatches(r, f) => self
                .eval_players(r, ctx)
                .into_iter()
                .any(|p| self.player_filter_matches(f, p, ctx)),
            Condition::YourTurn => self.is_active_player(ctx.controller),
            Condition::NotYourTurn => !self.is_active_player(ctx.controller),
            // For a permanent's abilities, how the permanent was cast (CR 607.2i).
            Condition::CostPaid(name) => self
                .cast_info(ctx)
                .is_some_and(|c| c.paid.iter().any(|p| p == name)),
            Condition::WasCast => self.cast_info(ctx).is_some_and(|c| c.was_cast),
            Condition::ByYou(c) => {
                // The part that says which object was cast.
                fn about(c: &Condition) -> Option<&Condition> {
                    match c {
                        Condition::SelMatches(..) => Some(c),
                        Condition::And(v) | Condition::Or(v) => v.iter().find_map(about),
                        Condition::Not(c) => about(c),
                        _ => None,
                    }
                }
                // "From your hand" (graveyard, library): not from an opponent's.
                fn from_yours(g: &Game, c: &Condition, ctx: &Ctx) -> bool {
                    match c {
                        Condition::CastFrom(ZoneKind::Hand) => g
                            .cast_info(ctx)
                            .is_some_and(|i| i.from_hand_of == Some(ctx.controller)),
                        Condition::CastFrom(ZoneKind::Graveyard | ZoneKind::Library) => {
                            ctx.source.is_some_and(|s| g.obj(s).owner == ctx.controller)
                        }
                        Condition::And(v) => v.iter().all(|c| from_yours(g, c, ctx)),
                        _ => true,
                    }
                }
                let you = |i: Option<&CastInfo>| i.is_some_and(|i| i.by == Some(ctx.controller));
                let by_you = match about(c).unwrap_or(c) {
                    Condition::SelMatches(sel, _) => self
                        .eval_sel_objects(sel, ctx)
                        .into_iter()
                        .all(|o| you(crate::kw::cast_history::object_cast(self, o))),
                    _ => you(self.cast_info(ctx)),
                };
                by_you && from_yours(self, c, ctx) && self.eval_cond(c, ctx)
            }
            Condition::PrevHappened => ctx.prev_happened,
            Condition::PutThisWay(_) => ctx.prev_happened && !ctx.only_started,
            Condition::PrevChosen => ctx.prev_chosen,
            Condition::PrevAffectedAny => !ctx.prev_affected.is_empty(),
            // "From your hand" isn't from an opponent's.
            Condition::CastFrom(z) => self.cast_info(ctx).is_some_and(|c| {
                c.was_cast
                    && c.from == Some(*z)
                    && c.from_hand_of.is_none_or(|p| p == ctx.controller)
            }),
            Condition::Phase(p) => match p {
                PhaseCond::Combat => self.turn.step.is_combat(),
                PhaseCond::MainPhase => self.turn.step.is_main(),
                PhaseCond::Upkeep => self.turn.step == crate::turn::Step::Upkeep,
                PhaseCond::DeclareAttackers => {
                    self.turn.step == crate::turn::Step::DeclareAttackers
                }
                PhaseCond::EndStep => self.turn.step == crate::turn::Step::End,
                PhaseCond::DrawStep => self.turn.step == crate::turn::Step::Draw,
            },
            Condition::ChosenWord(w) => self
                .linked_choice(ctx)
                .and_then(|c| c.text.as_deref())
                .is_some_and(|t| t == w.as_str()),
            Condition::AllTriggerConditionsThisTurn(conds) => conds.iter().all(|c| {
                self.turn_events.iter().chain(self.events.iter()).any(|ev| {
                    // Counters put on a permanent: as it was then.
                    crate::event_causes::happened_this_turn(self, c, ctx, ev)
                        .unwrap_or_else(|| !self.trigger_matches_ctx(c, ctx, ev).is_empty())
                })
            }),
            // CR 702.131: including a blessing a permanent's ascend ability gives now.
            Condition::CitysBlessing => crate::kw::ascend::has_citys_blessing(self, ctx.controller),
            Condition::IsMonarch => self.monarch == Some(ctx.controller),
            Condition::HasInitiative => self.initiative == Some(ctx.controller),
            Condition::IsDay => self.day == Some(true),
            Condition::IsNight => self.day == Some(false),
            Condition::MaxSpeed => self.player(ctx.controller).speed.unwrap_or(0) >= 4,
            Condition::CombatTiming(t) => crate::combat::combat_timing_ok(self, *t),
            Condition::Chose(w) => self
                .source_choices(ctx)
                .and_then(|ch| ch.text.as_ref())
                .is_some_and(|t| t.eq_ignore_ascii_case(w)),
            Condition::Custom(name) => crate::custom::custom_condition(self, name, ctx),
        }
    }
}

/// The zones of a filter that requires one of several zones (`Or` of `InZone`s, possibly
/// inside an `And`).
pub(crate) fn alternative_zones(f: &Filter) -> Option<Vec<ZoneKind>> {
    match f {
        // "a nonland card from their hand or a card from their graveyard": each
        // alternative's zone.
        Filter::Or(v) if !v.is_empty() => v.iter().map(|x| x.zone()).collect(),
        Filter::And(v) => v.iter().find_map(alternative_zones),
        _ => None,
    }
}

/// Like [`alternative_zones`], but an alternative that names no zone stands for the
/// battlefield when another alternative names one ("Noble creatures you control and Lesson
/// spells you control have lifelink": the battlefield and the stack; CR 109.2).
pub(crate) fn alternative_zones_or_battlefield(f: &Filter) -> Option<Vec<ZoneKind>> {
    match f {
        Filter::Or(v) if v.iter().any(|x| x.zone().is_some()) => Some(
            v.iter()
                .map(|x| x.zone().unwrap_or(ZoneKind::Battlefield))
                .collect(),
        ),
        Filter::And(v) => v.iter().find_map(alternative_zones_or_battlefield),
        _ => None,
    }
}

impl Game {
    /// For the alternatives of [`alternative_zones_or_battlefield`]: whether `id` matches
    /// an alternative of the zone it's in, each alternative in its own zone and one that
    /// names no zone on the battlefield (CR 109.2): a Noble creature spell isn't one of
    /// "Noble creatures you control and Lesson spells you control".
    pub(crate) fn matches_alternative_of_its_zone(
        &self,
        id: ObjectId,
        f: &Filter,
        ctx: &Ctx,
    ) -> bool {
        match f {
            Filter::Or(v) if v.iter().any(|x| x.zone().is_some()) => {
                let here = self.obj(id).zone.kind();
                v.iter().any(|x| {
                    here == Some(x.zone().unwrap_or(ZoneKind::Battlefield))
                        && self.matches(id, x, ctx)
                })
            }
            Filter::And(v) => v
                .iter()
                .all(|x| self.matches_alternative_of_its_zone(id, x, ctx)),
            _ => true,
        }
    }
}

impl Game {
    /// Whether `gone`, a permanent that has left the battlefield (or phased out, CR 702.26b)
    /// during this combat, was part of the block of `blocker` and `attacker` as it last
    /// existed there (CR 113.7a, 608.2h): "target creature blocking or blocked by it" after
    /// the source left.
    pub fn left_combat_pair(&self, gone: ObjectId, blocker: ObjectId, attacker: ObjectId) -> bool {
        (!self.is_live(gone) || crate::kw::phasing::is_phased_out(self, gone))
            && self
                .obj(gone)
                .left_battlefield
                .as_ref()
                .is_some_and(|l| l.blocks.contains(&(blocker, attacker)))
    }

    /// Whether `blocker` was blocking `attacker` as either of them that has left the
    /// battlefield during this combat last existed there (CR 603.10a, 608.2h): the
    /// attacker, for "target creature blocking it" after it left; the blocker, for "a
    /// creature blocking ~ dies" (Baneclaw Marauder), looking back in time whether or not
    /// ~ left too.
    pub fn left_block(&self, blocker: ObjectId, attacker: ObjectId) -> bool {
        self.left_combat_pair(attacker, blocker, attacker)
            || self.left_combat_pair(blocker, blocker, attacker)
    }
}
