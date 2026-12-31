//! Zone rules (CR 400–408) that the primitive zone moves and the layer system consult:
//!
//! * objects go to their owner's library, hand, or graveyard (CR 400.3);
//! * cards that can't leave the command zone (CR 400.4b);
//! * the owner arranges cards put into a library position or a graveyard at the same time
//!   (CR 401.4, 404.3);
//! * a face-up object in the command zone turned face down becomes a new object (CR 400.9);
//! * cards outside the game are affected only by their own characteristic-defining
//!   abilities (CR 400.11c);
//! * a moving object's own replacement abilities apply to the move (CR 400.6);
//! * effects find what a cost moved (CR 400.7j) and grants follow a land played with a
//!   permission (CR 400.7i);
//! * playing with the top card of a library revealed, or looking at it (CR 401.5, 401.6);
//! * objects put onto the stack at the same time (CR 405.3);
//! * who may look at face-down cards in exile, and choosing them by pile (CR 406.3,
//!   406.4).

use crate::ability::*;
use crate::eval::Ctx;
use crate::events::{Event, LookbackSnapshot, MoveCause};
use crate::game::{ContinuousEffect, Game, PlayerEffect, ReplacementInstance, RuleEffect};
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::replacement::{MoveEv, ReplEvent, ReplKey};
use crate::types::*;
use serde::{Deserialize, Serialize};
use smol_str::SmolStr;
use std::sync::Arc;

/// Per-game zone bookkeeping.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ZoneState {
    /// Face-down cards in exile and the players allowed to look at them (CR 406.3). A
    /// permission ends when the card leaves exile, as it becomes a new object.
    pub may_look: Vec<(ObjectId, PlayerId)>,
    /// The top card of each library that is currently revealed because of an effect
    /// (CR 401.5).
    pub revealed_top: Vec<(PlayerId, ObjectId)>,
    /// Library cards that were revealed as the top card and then stopped being revealed
    /// (CR 401.6).
    pub unrevealed: Vec<ObjectId>,
    /// Library cards that became new objects as they were revealed on top again (CR 401.6):
    /// each as the object it was before ([`revealed_again`]).
    #[serde(default)]
    pub revealed_again: Vec<ObjectId>,
    /// The top card of each library its owner may currently look at because of an effect
    /// ("you may look at the top card of your library any time", CR 401.5).
    pub looked_top: Vec<(PlayerId, ObjectId)>,
    /// The top cards of other players' libraries a player may currently look at because
    /// of an effect, as (viewer, card) ("you may look at the top card of their library
    /// any time", CR 401.5).
    #[serde(default)]
    pub looked_top_by: Vec<(PlayerId, ObjectId)>,
    /// How many special actions are being taken right now (CR 401.5).
    #[serde(default)]
    pub special_actions: u32,
    /// How many moves of objects at the same time are being performed right now, one object
    /// after the other (or other things done together, [`at_the_same_time`]): the states in
    /// between don't exist, so no card is revealed on top of a library in one of them.
    #[serde(default)]
    pub moving_together: u32,
    /// The continuous effects that say what permanents being put onto the battlefield are as
    /// they enter (CR 611.2e), and what the permanent has to be for it, until everything
    /// entering with them has: then that, and the types they can have, are looked at
    /// (`subtype_gain::lock_as_entered`).
    #[serde(default)]
    pub entered_as: Vec<(u32, Option<Filter>)>,
    /// Face-down cards in exile and the pile each was put in: cards exiled face down at
    /// the same time by the same source form a pile (CR 406.4).
    #[serde(default)]
    pub piles: Vec<(ObjectId, u32)>,
    #[serde(default)]
    pub next_pile: u32,
    /// What's to be done as the objects of the move being performed enter the battlefield
    /// ("as this enters, you may sacrifice ...", devour, CR 702.82a), or instead of one's
    /// entering ("If this land would enter, sacrifice two untapped lands instead"), all
    /// together once every entering object's replacement effects have been applied (see
    /// [`crate::entry_actions`] and [`Game::move_objects`]).
    #[serde(skip)]
    pub entry_actions: Vec<crate::entry_actions::EntryAction>,
    /// The object entering whose "as this enters" or "instead" effect is being applied: what
    /// that says to do is recorded in [`Self::entry_actions`], not done yet.
    #[serde(skip)]
    pub recording_entry: Option<crate::entry_actions::EntryRecording>,
    /// The objects of the move being performed that were to leave their zone without entering
    /// the battlefield: effects modifying how others of its objects, or one of these that is
    /// put onto the battlefield instead (Loxodon Smiter, discarded), enter can't choose them
    /// (CR 614.13a; see [`changing_zones_with_entering`]).
    #[serde(default)]
    pub leaving_together: Vec<ObjectId>,
    /// Life and energy chosen to be paid as the objects of the move being performed enter
    /// the battlefield at the same time ("as this land enters, you may pay 2 life"). They're
    /// paid once every entering object's replacement effects have been applied (CR 614.12b;
    /// see [`crate::entry_costs`]).
    #[serde(default)]
    pub entry_payments: Vec<crate::entry_costs::EntryPayment>,
    /// While the objects of a move are entering the battlefield: the limited-use
    /// replacement effects (`ReplacementInstance::uses`) used up by one of them. Such an
    /// effect is used once for all the objects entering at the same time ("the next time
    /// one or more creatures enter this turn, they ..."), so it still applies to the others
    /// (see [`Game::move_objects`]).
    #[serde(skip)]
    pub entry_batch_uses: Option<Vec<u32>>,
    /// While the events of a simultaneous batch (zone changes, [`Game::move_objects`];
    /// damage, [`Game::deal_damage_batch`]; destructions, [`Game::destroy_all_by`] and the
    /// state-based actions' check) are offered to the replacement effects: the static
    /// replacement abilities that existed as the batch was proposed (CR 614.4), and only
    /// those. One whose source an earlier event's replacement moved meanwhile still applies
    /// to the batch's other events (Kalitas, Traitor of Ghet exiling another Kalitas
    /// instead of its dying, the other's effect still applies to the creatures dying at the
    /// same time); one whose source those instructions put onto the battlefield doesn't.
    /// With them, the "can't" effects that existed then (CR 614.17a).
    /// See [`Game::open_batch_statics`].
    #[serde(skip)]
    pub batch_statics: Option<EventStatics>,
    /// While the zone changes of a batch are performed that has something done instead of
    /// some of its events afterwards: the game as it was before it, as in
    /// [`EventStatics::before`] (see [`Game::as_before_batch`]).
    #[serde(skip)]
    pub performing_before: Option<Arc<BeforeBatch>>,
    /// While an instruction that moves objects to several places is performed
    /// (`Effect::OneMove`): the moves so far, all to be done together.
    #[serde(skip)]
    pub one_move: Option<crate::one_move::OneMove>,
    /// While damage events dealt at the same time are being replaced (see
    /// [`Game::deal_damage_batch`]): the limited-use replacement effects used up by one of
    /// them. "The next time damage would be dealt ..." applies to all the damage dealt at
    /// once, from one or several sources to one or several recipients (Glarecaster rulings;
    /// CR 615.8: "the next instance of damage").
    #[serde(skip)]
    pub damage_batch_uses: Option<Vec<u32>>,
    /// While damage dealt at the same time as other damage is being replaced: which effect
    /// was chosen for all of it.
    #[serde(skip)]
    pub damage_together: Option<crate::damage_together::Round>,
    /// While zone changes, destructions or damage events that happen at the same time are
    /// being replaced: what the effects applied to them have happen instead of one
    /// ("sacrifice that many permanents instead", Dralnu, Lich Lord; "remove all damage from
    /// it and destroy this Aura", umbra armor), or with the exile of an object that would
    /// have died ("instead exile it and you gain 2 life"). It's part of the same event (CR
    /// 510.2, 614.6, 704.3), so it's carried out right after the others, which aren't
    /// affected by it: Whip of Erebos, sacrificed for Dralnu, still gives the creatures
    /// dealing that damage lifelink (see [`Game::do_waiting_instead`]).
    #[serde(skip)]
    pub instead_waiting: Option<Vec<Instead>>,
    /// While the results of damage events dealt at the same time are being applied (see
    /// [`Game::deal_damage_batch`]): the players that damage is dealt to as though its
    /// source had infect (`game_rules::damage_as_though_infect`), determined once, before
    /// any of it is dealt, so that one of them bringing a life total to 0 or less doesn't
    /// change how the rest is dealt (register
    /// `as-though-infect-checked-once-for-simultaneous-damage`).
    #[serde(skip)]
    pub damage_batch_as_infect: Option<Vec<PlayerId>>,
    /// While the card of a countered spell is put onto the battlefield: the spell, as it was
    /// (see `Game::countered_card_enters_as_a_new_object`).
    #[serde(skip)]
    pub countered_spell: Option<Box<crate::object::GameObject>>,
    /// The zone moves of the state-based actions being performed while replaced losses of
    /// the game are applied (CR 704.3; see [`contradictory_moves`]).
    #[serde(skip)]
    pub sba_moves: Vec<MoveEv>,
    /// The objects of [`Self::sba_moves`] whose controller chose the state-based action's
    /// move over the replacement's (so they were destroyed, sacrificed, ...).
    #[serde(skip)]
    pub sba_moves_chosen: Vec<ObjectId>,
    /// While permanents are destroyed at the same time (by a check of state-based actions,
    /// `Game::check_sbas`, or by an effect, [`Game::destroy_all_by`]): the permanents
    /// regenerated instead, whose regeneration (CR 701.19a) happens with the zone changes of
    /// the others, after them (one event: CR 614.6, 704.3).
    #[serde(skip)]
    pub regenerated_instead: Option<Vec<ObjectId>>,
    /// During a state-based action check: the bestowed Auras the check found attached to
    /// an illegal object or player (one still there), which become unattached and cease to
    /// be bestowed with the check's other actions (CR 702.103f, 704.3).
    #[serde(skip)]
    pub sba_unbestow: Vec<ObjectId>,
}

/// CR 400.6: a state-based action and another effect would move the same object at the
/// same time (lethal damage, and an "if you would lose the game, instead exile this
/// creature" replacement of a simultaneous loss): its controller, or its owner if it has
/// none, chooses which to apply.
pub(crate) fn contradictory_moves(g: &mut Game, moves: Vec<MoveEv>) -> Vec<MoveEv> {
    if g.zones.sba_moves.is_empty() {
        return moves;
    }
    moves
        .into_iter()
        .map(|m| {
            let Some(i) = g.zones.sba_moves.iter().position(|s| s.obj == m.obj) else {
                return m;
            };
            let sba = g.zones.sba_moves.remove(i);
            let sba_to = owners_zone(g, sba.obj, sba.to);
            if sba_to == m.to {
                return m;
            }
            let o = g.obj(m.obj);
            let who = match o.zone {
                Zone::Battlefield | Zone::Stack => o.controller,
                _ => o.owner,
            };
            let q = format!(
                "{}: {} rather than {} (state-based action)?",
                o.chars.name,
                crate::prompts::moved_to(m.to),
                crate::prompts::moved_to(sba_to)
            );
            if g.ask_yes_no(who, Some(m.obj), &q, true) {
                m
            } else {
                g.zones.sba_moves_chosen.push(m.obj);
                MoveEv { to: sba_to, ..sba }
            }
        })
        .collect()
}

/// `Event::Custom` name: the top card of a player's library became revealed (CR 401.5).
pub const TOP_REVEALED: &str = "top card revealed";
/// `Event::Custom` names, emitted after a card is put into a library (`player`) at a
/// position other than shuffled in (`obj`, the card in the library; `amount`, for
/// [`PUT_FROM_TOP`], its position from the top, 1 for the top): every player knows where
/// it went (Tolarian Contempt's ruling, 2023-05-12: "Every player gets to know whether a
/// card is going to the top or bottom of any library."), though not which card, unless
/// they could see it (CR 401.4: the order of several cards put there at once isn't
/// revealed).
pub const PUT_ON_TOP: &str = "put on top of a library";
pub const PUT_ON_BOTTOM: &str = "put on the bottom of a library";
pub const PUT_FROM_TOP: &str = "put into a library from the top";

/// Whether `id` is entering the battlefield, or leaving a zone, in the move whose entering
/// permanents' replacement effects are being applied, or is to be sacrificed, exiled, ... as
/// one of them enters (devour, [`ZoneState::entry_actions`]): such an effect can't choose it
/// among the objects that will also change zones (CR 614.13a: "While applying an effect
/// that modifies how a permanent enters the battlefield, you may have to choose a number of
/// objects that will also change zones. You can’t choose the object that will become that
/// permanent or any other object entering or leaving any zone at the same time that object
/// is entering."). An "as enters" effect that moves nothing it chooses (a counter put on a
/// permanent, a host to enter attached to) runs with the leaving objects cleared (see
/// [`crate::entry_replacement_order::moves_objects`]); entering objects can't be chosen by any.
pub fn changing_zones_with_entering(g: &Game, id: ObjectId) -> bool {
    g.entering.contains(&id)
        || (!g.entering.is_empty() && g.zones.leaving_together.contains(&id))
        || g.zones.claimed_by_entry(id)
}

/// The [`PUT_ON_TOP`]-style event for a card put into `p`'s library at `pos`.
pub fn library_position_event(p: PlayerId, obj: ObjectId, pos: LibraryPosition) -> Option<Event> {
    let (name, amount) = match pos {
        LibraryPosition::Top => (PUT_ON_TOP, 1),
        LibraryPosition::Bottom | LibraryPosition::BottomRandom => (PUT_ON_BOTTOM, 0),
        LibraryPosition::FromTop(n) => (PUT_FROM_TOP, n as i32 + 1),
        LibraryPosition::Shuffled => return None,
    };
    Some(Event::Custom {
        name: name.into(),
        player: Some(p),
        obj: Some(obj),
        amount,
    })
}
/// `Effect::Custom` name: the controller may look at the face-down exiled cards the
/// preceding part of the effect exiled ("it") for as long as they remain exiled (CR 406.3).
pub const MAY_LOOK_AT_EXILED: &str = "zones:may look at exiled";

// ---------------------------------------------------------------------------
// Moving objects
// ---------------------------------------------------------------------------

/// CR 400.3: an object that would go to a library, graveyard, or hand other than its
/// owner's goes to its owner's corresponding zone.
pub fn owners_zone(g: &Game, obj: ObjectId, to: Zone) -> Zone {
    let owner = g.obj(obj).owner;
    match to {
        Zone::Library(_) => Zone::Library(owner),
        Zone::Hand(_) => Zone::Hand(owner),
        Zone::Graveyard(_) => Zone::Graveyard(owner),
        z => z,
    }
}

/// CR 400.6: an object moving to a public zone where its owner will be able to look at it
/// is looked at for abilities that would affect the move: its own replacement abilities
/// for zone changes apply wherever they function, even in a hidden zone (e.g. "If ~ would
/// be put into a graveyard from anywhere, ..."). Returns (source, controller, ability,
/// replacement) entries like the collected static replacement effects.
pub fn own_move_replacements(
    g: &Game,
    m: &MoveEv,
) -> Vec<(ObjectId, PlayerId, Ability, ReplacementDef)> {
    let o = g.obj(m.obj);
    if !m.to.is_public() || m.etb.face_down.is_some() || o.face_down {
        return vec![];
    }
    // Objects without a controller are affected on behalf of their owner.
    let controller = match o.zone {
        Zone::Battlefield | Zone::Stack => o.controller,
        _ => o.owner,
    };
    let ctx = Ctx::new(Some(m.obj), controller);
    o.chars
        .abilities
        .iter()
        .filter_map(|a| match &a.kind {
            AbilityKind::Static(s)
                if g.ability_functions(o, s.zone, s.is_cda)
                    && s.condition.as_ref().is_none_or(|c| g.eval_cond(c, &ctx)) =>
            {
                match &s.effect {
                    StaticEffect::Replacement(d)
                        if matches!(
                            &d.event,
                            ReplacementEvent::ZoneChange {
                                filter: Filter::Source,
                                ..
                            }
                        ) =>
                    {
                        Some((m.obj, controller, a.clone(), d.clone()))
                    }
                    _ => None,
                }
            }
            _ => None,
        })
        .collect()
}

/// The objects that paying the cost of the spell or ability being resolved moved to a
/// public zone, as the new objects they became there (CR 400.7j); a card it milled that was
/// revealed and put into a hidden zone instead, as it last existed.
pub const COST_MOVED: Var = vars::USER + 130;
/// The ability's source, as the new object it became in a public zone, when a cost part
/// about the source itself moved it there ("Sacrifice ~", "Discard this card", "Exile ~
/// from your hand"). Instructions about the source follow it there only then: "Discard
/// two cards, Sacrifice Plague Reaver: ... Return Plague Reaver to the battlefield ..."
/// returns it from the graveyard, but "{1}, Sacrifice a creature: Exile Ghost Council of
/// Orzhova. ..." paid by sacrificing Ghost Council itself leaves it in the graveyard, and
/// "Sacrifice a creature: Put a +1/+1 counter on ~" paid with ~ puts the counter on nothing
/// (CR 400.7j; their rulings; interpretation `cost-moved-source-found-only-by-own-cost`).
/// References to what the cost moved as such ([`COST_MOVED`]: "the sacrificed card") find
/// it whatever the cost's wording.
pub const COST_MOVED_SELF: Var = vars::USER + 133;
/// The cards an exile cost of the spell or ability being resolved exiled, as the new
/// objects they became in exile ("the exiled card", CR 400.7j). Other objects the cost
/// moved (sacrificed permanents, discarded cards) aren't among them.
pub const COST_EXILED: Var = vars::USER + 131;
/// The permanents an exile cost of the spell or ability being resolved exiled, as they last
/// existed on the battlefield: "the exiled creature's mana value" (Food Chain) is the
/// creature's (CR 608.2h), not that of the card or cards it became ("the exiled creature, not
/// the exiled card", Curie, Emergent Intelligence's ruling).
pub const COST_EXILED_PERMANENTS: Var = vars::USER + 134;
/// "The exiled card" exiled from a graveyard, for its power or toughness: the card as it
/// last existed in the graveyard (CR 608.2h, 113.7a; the rulings of Dread Defiler, Scour
/// the Desert, Young Deathclaws and Ritual of the Returned; interpretation
/// `exiled-card-power-as-it-last-existed-in-the-graveyard`). Applies to a selection that
/// names the card a cost exiled ([`COST_EXILED`], "the exiled card"), for an object in
/// exile that the cost or the effect itself exiled (in [`COST_EXILED`] or the effect's
/// `vars::IT`) from a graveyard. Any other object is itself.
pub fn exiled_card_lki(g: &Game, sel: &Sel, o: ObjectId, ctx: &Ctx) -> ObjectId {
    let names_exiled = match sel {
        Sel::Var(v) => *v == COST_EXILED,
        Sel::Union(v) => v
            .iter()
            .any(|s| matches!(s, Sel::Var(v) if *v == COST_EXILED)),
        _ => false,
    };
    if !names_exiled {
        return o;
    }
    let ob = g.obj(o);
    let just_exiled = [COST_EXILED, vars::IT].iter().any(|v| {
        ctx.vars
            .get(v)
            .is_some_and(|es| es.contains(&Entity::Object(o)))
    });
    match ob.prev {
        Some(prev)
            if ob.zone == Zone::Exile
                && just_exiled
                && matches!(g.obj(prev).zone, Zone::Graveyard(_)) =>
        {
            prev
        }
        _ => o,
    }
}

/// The objects the effect being resolved has moved from a public zone to a hidden one, as
/// the new objects they became, wherever they went ([`note_moved_to_hidden`]).
pub const MOVED_TO_HIDDEN: Var = vars::USER + 43501;

/// Records what an instruction moved from a public zone to a hidden zone: a later
/// instruction that requires information from it uses its last known information ("return
/// another creature you control to its owner's hand, then put a number of +1/+1 counters
/// equal to that creature's power on ~", CR 608.2h; read by [`moved_to_hidden_lki`]).
///
/// `to_hidden`: whether the instruction puts them into a hidden zone. If it does, one that
/// goes to a public zone instead (a commander its owner puts into the command zone, CR
/// 903.9b; an unearthed creature, exiled) isn't in "the public zone it was expected to be
/// in" either, so its last known information is used too.
pub fn note_moved_to_hidden(g: &Game, ctx: &mut Ctx, moved: &[ObjectId], to_hidden: bool) {
    let noted: Vec<Entity> = moved
        .iter()
        .filter(|o| {
            let from = g.obj(**o).prev.map(|p| g.obj(p).zone);
            (to_hidden || !g.obj(**o).zone.is_public()) && from.is_some_and(|z| z.is_public())
        })
        .map(|o| Entity::Object(*o))
        .collect();
    if !noted.is_empty() {
        ctx.vars.entry(MOVED_TO_HIDDEN).or_default().extend(noted);
    }
}

/// `e` as information is read from it (CR 608.2h): an object the effect being resolved has
/// moved from a public zone to a hidden zone, as it last existed in the public zone it left.
pub fn moved_to_hidden_lki(g: &Game, e: Entity, ctx: &Ctx) -> Entity {
    let moved = ctx
        .vars
        .get(&MOVED_TO_HIDDEN)
        .is_some_and(|v| v.contains(&e));
    e.object()
        .filter(|_| moved)
        .and_then(|o| g.obj(o).prev)
        .map_or(e, Entity::Object)
}

/// The cards revealed from a hand to pay the cost of the spell or ability being resolved
/// ("the revealed card"): as they are in the hand, or as they last existed there.
pub const COST_REVEALED: Var = vars::USER + 7522;

/// CR 400.7j: if the cost of a spell or ability causes an object to move to a public zone,
/// the spell or ability's effects can find that object. Records, for the objects used to
/// pay the cost, the new objects they became in public zones ([`COST_MOVED`]; the source,
/// when a cost part about the source itself moved it, also [`COST_MOVED_SELF`]), and the
/// cards the exile cost exiled ([`COST_EXILED`]).
pub fn record_cost_moved(
    g: &Game,
    paid: &crate::casting::PaidCost,
    vars: &mut std::collections::BTreeMap<Var, Vec<Entity>>,
) {
    let now_in = |o: &ObjectId, public: &dyn Fn(Zone) -> bool| {
        let now = g.current(*o);
        (now != *o && g.is_live(now) && public(g.obj(now).zone)).then_some(Entity::Object(now))
    };
    // Each of its cards if it was a melded or merged permanent (CR 713.8c, 731.3c), which may
    // be in different zones (a commander put into the command zone instead, CR 903.9c).
    let cards_in = |o: &ObjectId, zone: &dyn Fn(Zone) -> bool| -> Vec<Entity> {
        let mut cards = crate::merge::current_objects(g, *o);
        cards.retain(|c| c != o && g.is_live(*c) && zone(g.obj(*c).zone));
        cards.into_iter().map(Entity::Object).collect()
    };
    // (A card milled as a cost that a replacement effect revealed and put into a hidden
    // zone is recorded as it last existed: `Game::mill_seen`, the only library cards a cost
    // moves to a hidden zone.)
    let unfindable = |o: &ObjectId| {
        let now = g.current(*o);
        (now != *o && matches!(g.obj(*o).zone, Zone::Library(_)) && !g.obj(now).zone.is_public())
            .then_some(Entity::Object(*o))
    };
    let moved: Vec<Entity> = paid
        .objects
        .iter()
        .flat_map(|o| match unfindable(o) {
            Some(gone) => vec![gone],
            None => cards_in(o, &|z| z.is_public()),
        })
        .collect();
    if !moved.is_empty() {
        vars.insert(COST_MOVED, moved);
    }
    let moved_self: Vec<Entity> = paid
        .moved_self
        .iter()
        .flat_map(|o| cards_in(o, &|z| z.is_public()))
        .collect();
    if !moved_self.is_empty() {
        vars.insert(COST_MOVED_SELF, moved_self);
    }
    // Cards discarded to pay the cost ("the discarded card"): cards that left a hand
    // other than by an exile cost, wherever the discard put them. In a public zone (a
    // graveyard, or exile for a card with madness, CR 702.35a) the effect finds the object
    // the card became (CR 400.7j); put into a hidden zone instead (Darksteel Colossus,
    // shuffled into its owner's library) it can't be found there, and the card as it last
    // existed is used (CR 608.2h). Nahiri's Wrath's ruling: "the mana values of the
    // discarded cards in whatever zone they were put into as a result of being discarded".
    let discarded: Vec<Entity> = paid
        .objects
        .iter()
        .filter(|o| matches!(g.obj(**o).zone, Zone::Hand(_)) && !paid.exiled.contains(o))
        .filter(|o| g.current(**o) != **o)
        .map(|o| now_in(o, &|z| z.is_public()).unwrap_or(Entity::Object(*o)))
        .collect();
    if !discarded.is_empty() {
        vars.insert(crate::discard_rules::DISCARDED, discarded);
    }
    // Cards revealed from a hand to pay the cost ("the revealed card", CR 701.20a), as
    // they are (they stay in the hand).
    let revealed: Vec<Entity> = paid
        .objects
        .iter()
        .filter(|o| g.is_live(**o) && matches!(g.obj(**o).zone, Zone::Hand(_)))
        .map(|o| Entity::Object(*o))
        .collect();
    if !revealed.is_empty() {
        vars.insert(COST_REVEALED, revealed);
    }
    // Permanents a "tap an untapped [permanent]" cost tapped ("the power of the creature
    // tapped this way").
    if !paid.tapped.is_empty() {
        vars.insert(
            vars::TAPPED,
            paid.tapped.iter().map(|o| Entity::Object(*o)).collect(),
        );
    }
    let mut exiled: Vec<Entity> = paid
        .exiled
        .iter()
        .flat_map(|o| cards_in(o, &|z| z == Zone::Exile))
        .collect();
    // Cards an action in the cost exiled ("Exile the top card of your library", Storm
    // Elemental): recorded as they are in exile.
    let by_action: Vec<Entity> = paid
        .objects
        .iter()
        .filter(|o| g.is_live(**o) && g.obj(**o).zone == Zone::Exile)
        .map(|o| Entity::Object(*o))
        .filter(|e| !exiled.contains(e))
        .collect();
    exiled.extend(by_action);
    if !exiled.is_empty() {
        vars.insert(COST_EXILED, exiled);
        let permanents = paid.exiled.iter().filter(|o| {
            g.obj(**o).zone == Zone::Battlefield && !cards_in(o, &|z| z == Zone::Exile).is_empty()
        });
        let permanents: Vec<Entity> = permanents.map(|o| Entity::Object(*o)).collect();
        vars.insert(COST_EXILED_PERMANENTS, permanents);
    }
    // Permanents a "return [a permanent] to its owner's hand" cost returned ("unless that
    // land had a nonbasic land type"), as they last existed on the battlefield (CR 608.2h: the
    // card in the hand is hidden and a new object), though their owner may have put a commander
    // into the command zone instead (CR 903.9b): the cost was paid all the same (CR 118.11).
    let returned: Vec<Entity> = paid
        .objects
        .iter()
        .filter(|o| g.obj(**o).zone == Zone::Battlefield && !g.is_live(**o))
        .filter(|o| !paid.sacrificed.contains(o) && !paid.exiled.contains(o))
        .map(|o| Entity::Object(*o))
        .collect();
    if !returned.is_empty() {
        vars.insert(COST_RETURNED, returned);
    }
    if !paid.unattached.is_empty() {
        vars.insert(
            COST_UNATTACHED,
            paid.unattached
                .iter()
                .filter(|(o, _)| g.is_live(*o))
                .map(|(o, _)| Entity::Object(*o))
                .collect(),
        );
        vars.insert(
            COST_UNATTACHED_FROM,
            paid.unattached.iter().filter_map(|(_, h)| *h).collect(),
        );
    }
}

/// The permanents an unattach instruction unattached, and what each was attached to.
pub const UNATTACHED: Var = vars::USER + 14_560;
pub const UNATTACHED_FROM: Var = vars::USER + 14_563;
/// The permanents a cost of the ability being resolved unattached ("Unattach an Equipment
/// from ~: ... that Equipment's mana value", CR 400.7j), if they're still the same objects.
pub const COST_UNATTACHED: Var = vars::USER + 14_561;
/// What those permanents were attached to as the cost was paid ("unless it was unattached
/// from a Ninja"), as they last existed.
pub const COST_UNATTACHED_FROM: Var = vars::USER + 14_562;

/// The permanents a cost of the spell or ability being resolved returned to a hand, as
/// they last existed on the battlefield ("that land", CR 608.2h).
pub const COST_RETURNED: Var = vars::USER + 132;

/// The objects an instruction about the source itself (`Sel::This`: "exile it", "~")
/// moved while the spell or ability resolves, as the new objects they became. A target
/// isn't such an object even if it was the source's card: "When ~ dies, exile it, then
/// return up to two target ... cards from your graveyard" (Celestial Gatekeeper) doesn't
/// return ~ when it was one of the targets (CR 400.7, 608.2b).
pub const SOURCE_MOVED: Var = vars::USER + 18301;

/// The objects an instruction choosing them as it resolves (`Sel::Choose`: "you may exile
/// a creature card from your graveyard") moved, as the new objects they became. A target
/// isn't found as such an object either: Master Skald's "you may exile a creature card
/// from your graveyard. If you do, return target artifact or enchantment card from your
/// graveyard to your hand" doesn't return its target when the exiled card was the target
/// (its ruling; CR 400.7, 608.2b).
pub const CHOSEN_MOVED: Var = vars::USER + 18302;

/// How many objects the game had had as the spell or ability being performed began to resolve (for
/// a delayed or reflexive triggered ability, as the one that created it did): what its
/// instructions move becomes objects numbered from there on ([`finds_moved`]).
pub const RESOLVING_FROM: Var = vars::USER + 18303;

/// Notes in `ctx`, the context the spell or ability that begins to resolve is performed with, that
/// it does so now ([`RESOLVING_FROM`]).
pub(crate) fn note_resolving(g: &Game, ctx: &mut Ctx) {
    let now = g.objects.len() as i64;
    ctx.nums.entry(RESOLVING_FROM).or_insert(now);
}

/// Whether the effect performed with `ctx` finds `new`, what an object became as it was put into
/// a public zone, as that object (CR 400.7): an instruction of it, or of the effect that created
/// it, or its cost put it there (CR 400.7j), or the event the ability triggered on (CR 400.7e),
/// or the madness ability of a discarded card (CR 400.7k).
pub(crate) fn finds_moved(g: &Game, new: ObjectId, ctx: &Ctx) -> bool {
    let from = ctx.nums.get(&RESOLVING_FROM);
    if from.is_none_or(|n| i64::from(new.0) >= *n) {
        return true;
    }
    let costs = [COST_MOVED, COST_MOVED_SELF];
    let mut by_cost = costs.iter().filter_map(|v| ctx.vars.get(v)).flatten();
    if by_cost.any(|e| *e == Entity::Object(new)) {
        return true;
    }
    // (Each of the cards a melded or merged permanent became, CR 713.8c, 731.3c.)
    let is_new = |o: &ObjectId| {
        let cards = g.merges.left_together.get(o);
        *o == new || cards.is_some_and(|v| v.contains(&new))
    };
    let events = ctx.event.iter();
    let mut about = events.flat_map(|e| e.object.iter().chain(&e.other).chain(&e.objects));
    about.any(is_new) || crate::special_actions::was_marked(g, new, KeywordKind::Madness)
}

/// Records that the instruction about `what` moved `moved` (see [`SOURCE_MOVED`]): `~`,
/// or the card itself by the filter for its own card ("return this card from your
/// graveyard to the battlefield"); and what an instruction choosing objects moved
/// ([`CHOSEN_MOVED`]).
pub fn note_source_moved(ctx: &mut Ctx, what: &Sel, moved: &[ObjectId]) {
    if matches!(what, Sel::Choose { .. }) && !moved.is_empty() {
        ctx.vars
            .entry(CHOSEN_MOVED)
            .or_default()
            .extend(moved.iter().map(|o| Entity::Object(*o)));
    }
    fn own_card(f: &Filter) -> bool {
        match f {
            Filter::Custom(n) => n == crate::kw::hand_graveyard_actions::SOURCE_OR_NEXT,
            Filter::And(v) => v.iter().any(own_card),
            _ => false,
        }
    }
    let about_source = match what {
        Sel::This => true,
        Sel::All(f) => own_card(f),
        _ => false,
    };
    if about_source && !moved.is_empty() {
        ctx.vars
            .entry(SOURCE_MOVED)
            .or_default()
            .extend(moved.iter().map(|o| Entity::Object(*o)));
    }
}

/// Whether `found`, which [`Game::all_found_after_move`] found for an object `what` selected,
/// isn't what `what` means: `what` is a target and `found` is what an instruction about the
/// source, or one choosing objects, moved. Then the target is the object that moved, which is
/// gone (CR 400.7).
pub fn target_is_gone(ctx: &Ctx, what: &Sel, found: ObjectId) -> bool {
    let found = Entity::Object(found);
    let moved = [SOURCE_MOVED, CHOSEN_MOVED];
    let mut moved = moved.iter().filter_map(|var| ctx.vars.get(var));
    matches!(what, Sel::Target(_)) && moved.any(|v| v.contains(&found))
}

/// Whether a cost exiles cards other than its source ("Exile a creature card from your
/// graveyard", "Exile the top card of your library").
pub fn cost_exiles_a_card(cost: &Cost) -> bool {
    cost.parts.iter().any(|p| match p {
        CostPart::Exile { .. } => true,
        // "Exile a creature card from your graveyard and pay its mana cost",
        // "Exile one or more other artifacts you control ..." (`cost_sets.rs`).
        CostPart::AndPayItsManaCost(_) | CostPart::AnyNumberOf { .. } => {
            cost_exiles_a_card(&Cost::free().with(match p {
                CostPart::AndPayItsManaCost(i) | CostPart::AnyNumberOf { part: i, .. } => {
                    (**i).clone()
                }
                _ => CostPart::Tap,
            }))
        }
        // "Exile the top card of your library" (an action as a cost).
        CostPart::Effect(e) => {
            matches!(&**e, Effect::Move { to, .. } if to.zone == ZoneKind::Exile)
        }
        _ => false,
    })
}

/// For an activated ability whose cost exiles cards from a zone, its effect text with "the
/// exiled card" turned into "that card", which then refers to [`COST_EXILED`] (CR 400.7j).
/// `None` if the cost exiles no such card or the text doesn't refer to it.
pub fn cost_exiled_text(cost: &Cost, effect: &str) -> Option<String> {
    if !cost_exiles_a_card(cost) {
        return None;
    }
    // (Plural "the exiled cards" is kept as written, see below.)
    let mut text = effect.replace("the exiled cards", "\u{1}");
    let mut changed = false;
    for (from, to) in [
        ("the exiled card", "that card"),
        ("The exiled card", "That card"),
        ("the exiled creature", "that creature"),
    ] {
        if text.contains(from) {
            text = text.replace(from, to);
            changed = true;
        }
    }
    // "An opponent chooses one of the exiled cards." (Coin of Fate): the cards are what
    // "it" refers to (`oracle/patterns/choices_4.rs`).
    if text.contains('\u{1}') {
        text = text.replace('\u{1}', "the exiled cards");
        changed = true;
    }
    // "Exile any number of black cards from your graveyard ...: Copy those exiled cards."
    // (Baron Helmut Zemo): the cards the cost exiled; also "Copy those cards.", the first
    // instruction's object before the effect names anything else.
    let first_object_is_those_cards = text
        .split_once(' ')
        .is_some_and(|(verb, r)| !verb.contains(',') && r.starts_with("those cards"));
    if !changed && (text.contains("those exiled cards") || first_object_is_those_cards) {
        changed = true;
    }
    // "Exile a face-down permanent you control face up: You may play that card this
    // turn." (Primordial Mist): "that card", before the effect names anything else.
    if !changed
        && (text.starts_with("You may play that card")
            || text.starts_with("You may cast that card"))
    {
        changed = true;
    }
    // "Exile a creature card from your graveyard [and pay its mana cost]: Create a token
    // that's a copy of that card." (Back from the Brink): the one card the cost exiled, in
    // the first instruction, before the effect names anything else.
    let one_card = cost.parts.iter().any(|p| {
        matches!(
            p,
            CostPart::Exile {
                count: Value::Const(1),
                zone: ZoneKind::Graveyard | ZoneKind::Hand,
                ..
            }
        ) || matches!(p, CostPart::AndPayItsManaCost(_))
    });
    if !changed && one_card {
        let first = text.split(". ").next().unwrap_or(&text);
        if first.contains("that card") && !first.contains(" target ") {
            changed = true;
        }
    }
    changed.then_some(text)
}

/// What "that creature" of [`cost_exiled_text`] is: the permanent itself where a
/// characteristic of "the exiled creature" is asked for, else what it became in exile.
pub fn cost_exiled_referent(effect: &str) -> Var {
    match effect.contains("the exiled creature's ") {
        true => COST_EXILED_PERMANENTS,
        false => COST_EXILED,
    }
}

/// The card types of cards that can't leave the command zone (CR 400.4b).
const COMMAND_ONLY: [CardType; 5] = [
    CardType::Conspiracy,
    CardType::Phenomenon,
    CardType::Plane,
    CardType::Scheme,
    CardType::Vanguard,
];

/// Whether an object is a conspiracy, phenomenon, plane, scheme, or vanguard card (by its
/// card, even while face down).
pub fn is_command_only(o: &GameObject) -> bool {
    let chars = o.card.as_ref().map(|c| &c.front().chars).unwrap_or(&o.base);
    COMMAND_ONLY.iter().any(|t| chars.card_types.contains(*t))
}

/// Zone changes that the zone rules forbid: the object stays where it is.
pub fn move_forbidden(g: &Game, mv: &MoveEv) -> bool {
    let o = g.obj(mv.obj);
    // CR 400.4b: a conspiracy, phenomenon, plane, scheme, or vanguard card that would
    // leave the command zone remains there. (Leaving the game along with its owner,
    // CR 800.4a, isn't a zone change.)
    if o.zone == Zone::Command
        && !matches!(mv.to, Zone::Command | Zone::Nowhere)
        && is_command_only(o)
    {
        return true;
    }
    // CR 903.11: bringing cards into a Commander game from outside it.
    crate::ante::move_forbidden(g, mv) || crate::commander_rules::outside_game_move_forbidden(g, mv)
}

/// Whether the rules keep `card`, outside the game, from being brought into it by an effect
/// that lets a player play it, as they'd keep it from being moved: only rules, special
/// actions, and effects that specifically say so bring cards into a Commander game
/// (CR 903.11), not "You may play a card you own from outside the game" (Wish).
pub fn kept_outside(g: &Game, card: ObjectId) -> bool {
    matches!(g.obj(card).zone, Zone::Outside(_))
        && g.move_forbidden(&MoveEv {
            obj: card,
            to: Zone::Stack,
            pos: LibraryPosition::Top,
            cause: MoveCause::Effect,
            by: None,
            etb: Default::default(),
            source: Some(card),
        })
}

/// CR 401.4, 404.3: cards put into the same library position, or into the same
/// graveyard, at the same time: their owner arranges them in any order — or, for cards an
/// effect puts into a library "in any order", the player it instructs
/// ([`crate::replacement::EtbInfo::arranged_by`]). `finals` are the
/// final (replaced) events of a simultaneous move, in the order they'll be performed;
/// the moves of each such group are reordered as the owner chooses.
pub fn order_simultaneous(g: &mut Game, finals: &mut [(usize, ReplEvent)]) {
    // Groups of (destination, position) with the indices of their moves.
    let mut groups: Vec<((Zone, Option<LibraryPosition>), Vec<usize>)> = Vec::new();
    for (i, (_, e)) in finals.iter().enumerate() {
        let ReplEvent::Move(m) = e else {
            continue;
        };
        if g.obj(m.obj).kind != ObjKind::Card {
            continue;
        }
        let key = match m.to {
            Zone::Graveyard(_) => (m.to, None),
            Zone::Library(_)
                if !matches!(m.pos, LibraryPosition::Shuffled) && !m.etb.then_shuffled =>
            {
                (m.to, Some(m.pos))
            }
            _ => continue,
        };
        match groups.iter_mut().find(|(k, _)| *k == key) {
            Some((_, v)) => v.push(i),
            None => groups.push((key, vec![i])),
        }
    }
    for ((zone, pos), slots) in groups {
        if slots.len() < 2 {
            continue;
        }
        let owner = match zone {
            Zone::Library(p) | Zone::Graveyard(p) => p,
            _ => continue,
        };
        let events: Vec<(usize, ReplEvent)> = slots.iter().map(|i| finals[*i].clone()).collect();
        // "In any order": the player the effect instructs arranges them (Misinformation's
        // ruling: the card's instruction overrides 401.4, CR 101.1), when all of them were
        // put there by that instruction.
        let arrangers: Vec<Option<PlayerId>> = events
            .iter()
            .map(|(_, e)| match e {
                ReplEvent::Move(m) => m.etb.arranged_by,
                _ => None,
            })
            .collect();
        let chooser = match arrangers.first() {
            Some(Some(p))
                if matches!(zone, Zone::Library(_)) && arrangers.iter().all(|a| *a == Some(*p)) =>
            {
                *p
            }
            _ => owner,
        };
        if pos == Some(LibraryPosition::BottomRandom) {
            // "In a random order": nobody chooses.
            let all: Vec<usize> = (0..slots.len()).collect();
            let order = crate::library::random_order(g, owner, &all);
            for (k, i) in slots.iter().enumerate() {
                finals[*i] = events[order[k]].clone();
            }
            continue;
        }
        let names: Vec<String> = slots
            .iter()
            .map(|i| match &finals[*i].1 {
                ReplEvent::Move(m) => g.describe(m.obj),
                _ => String::new(),
            })
            .collect();
        let what = match zone {
            Zone::Library(_) if chooser != owner => "their library",
            Zone::Library(_) => "your library",
            _ => "your graveyard",
        };
        let order = g.ask_order(
            chooser,
            &format!("Order the cards being put into {what} (in the order they're put there)"),
            names,
        );
        for (k, i) in slots.iter().enumerate() {
            finals[*i] = events[order[k]].clone();
        }
    }
}

/// After a face-down deck kept in the command zone (an Attraction, planar or scheme deck)
/// is shuffled: its cards, at `slots` of the command zone, become new objects in their new
/// order. Their ids were given as the decks were made, in the decks' order, so other
/// players could tell from them which card is where (CR 400.2, 406.3; 103.3a: these decks
/// are shuffled and hidden like libraries).
pub fn renumber_shuffled_deck(g: &mut Game, slots: &[usize]) {
    for i in slots {
        let old = g.command[*i];
        let new = g.create_incarnation(old, Zone::Command);
        g.objects[new.0 as usize].face_down = true;
        g.command[*i] = new;
    }
    g.dirty = true;
}

/// CR 400.9: a face-up object in the command zone that's turned face down becomes a new
/// object; it's put at the end of the command zone's order (the bottom of its deck).
/// Returns the object it is now.
pub fn turn_face_down_in_command(g: &mut Game, id: ObjectId) -> ObjectId {
    let new = if g.obj(id).face_down {
        id
    } else {
        let new = g.create_incarnation(id, Zone::Command);
        g.objects[new.0 as usize].face_down = true;
        new
    };
    g.command.retain(|x| *x != id);
    g.command.push(new);
    g.dirty = true;
    new
}

/// CR 400.7i, 611.3d: a land played with a permission from a static ability that also
/// grants abilities to what's played that way ("you may play lands from your graveyard ...
/// it gains ...") — the grant applies to the new object the land card became on the
/// battlefield. `card` is the land card before it was played, `land` the permanent.
pub fn land_played(g: &mut Game, p: PlayerId, card: ObjectId, land: ObjectId) {
    let Some(from) = g.obj(card).zone.kind() else {
        return;
    };
    // (A land play a replacement effect sent to another zone made no permanent to grant
    // anything to.)
    if !g.is_live(land) || g.obj(land).zone != Zone::Battlefield {
        return;
    }
    let mut grants: Vec<(ObjectId, PlayerId, Vec<Modification>)> = Vec::new();
    for id in g.live_objects() {
        let o = g.obj(id);
        for a in &o.chars.abilities {
            let AbilityKind::Static(s) = &a.kind else {
                continue;
            };
            let StaticEffect::CastGrant { zone, what, mods } = &s.effect else {
                continue;
            };
            if *zone != from || o.controller != p || !g.ability_functions(o, s.zone, s.is_cda) {
                continue;
            }
            let ctx = Ctx::new(Some(id), o.controller);
            if s.condition.as_ref().is_some_and(|c| !g.eval_cond(c, &ctx)) {
                continue;
            }
            if g.matches(land, what, &ctx) {
                grants.push((id, o.controller, mods.clone()));
            }
        }
    }
    let turn = g.turn.number;
    for (source, controller, mods) in grants {
        let id = g.new_effect_id();
        let timestamp = g.new_timestamp();
        g.effects.push(crate::game::ContinuousEffect {
            id,
            source: Some(source),
            controller,
            timestamp,
            // With no duration stated, it lasts for the game (CR 611.3d).
            duration: Duration::Permanent,
            affected: crate::game::Affected::Objects(vec![land]),
            mods,
            layer1: None,
            created_turn: turn,
        });
    }
    g.dirty = true;
}

// ---------------------------------------------------------------------------
// Outside the game (CR 400.11)
// ---------------------------------------------------------------------------

/// CR 400.11c: cards outside the game can't be affected by spells or abilities, except
/// for characteristic-defining abilities printed on them. Their characteristics are
/// their printed ones as modified by those abilities only.
pub fn outside_game_characteristics(g: &mut Game) {
    let outside: Vec<ObjectId> = g
        .players
        .iter()
        .flat_map(|p| p.sideboard.iter().copied())
        .collect();
    for id in outside {
        let o = g.obj(id);
        let mut c = o.base.clone();
        // Including those its keywords stand for (devoid's, CR 702.114a).
        let derived: Vec<Ability> =
            if crate::keyword_impls::derives_ability_functioning_everywhere(&o.base.abilities) {
                crate::keyword_impls::derived_by_keyword(&o.base)
                    .into_iter()
                    .map(|(_, a)| a)
                    .collect()
            } else {
                vec![]
            };
        let cdas: Vec<Modification> = o
            .base
            .abilities
            .iter()
            .chain(derived.iter())
            .filter_map(|a| match &a.kind {
                AbilityKind::Static(s) if s.is_cda => match &s.effect {
                    StaticEffect::Continuous {
                        affected: Filter::Source,
                        mods,
                    } => Some(mods.clone()),
                    _ => None,
                },
                _ => None,
            })
            .flatten()
            .collect();
        let ctx = Ctx::new(Some(id), o.owner);
        for m in &cdas {
            crate::layers::apply_mod(&mut c, m, g, &ctx, id);
        }
        g.objects[id.0 as usize].chars = c;
    }
}

// ---------------------------------------------------------------------------
// Revealed top cards (CR 401.5, 401.6)
// ---------------------------------------------------------------------------

/// Whether an effect makes `p` play with the top card of their library revealed.
fn reveals_top(g: &Game, p: PlayerId) -> bool {
    g.statics.other.iter().any(|(src, ctl, e)| match e {
        StaticEffect::RevealTopCard(rel) => {
            g.player_rel_matches(*rel, p, &Ctx::new(Some(*src), *ctl))
        }
        _ => false,
    })
}

/// `PlayerModification::Custom` name of "until end of turn, you may look at the top card
/// of your library any time" (a resolved effect's).
pub const LOOK_AT_TOP_CARD: &str = "may look at the top card of their library any time";

/// Whether an effect lets `p` look at the top card of their library any time.
fn looks_at_top(g: &Game, p: PlayerId) -> bool {
    g.statics.other.iter().any(|(src, ctl, e)| match e {
        StaticEffect::LookAtTopCard(rel) => {
            g.player_rel_matches(*rel, p, &Ctx::new(Some(*src), *ctl))
        }
        _ => false,
    }) || g
        .player(p)
        .has_mod(|m| matches!(m, PlayerModification::Custom(n) if n == LOOK_AT_TOP_CARD))
}

/// The players whose library's top card an effect lets `viewer` look at any time
/// ("you may look at the top card of their library any time", CR 401.5), other than
/// `viewer`.
fn looks_at_others_top(g: &Game, viewer: PlayerId) -> Vec<PlayerId> {
    let mut out = Vec::new();
    for m in &g.player(viewer).mods {
        if let PlayerModification::LookAtTopCardOf(PlayerRef::Player(q)) = m {
            if *q != viewer && !out.contains(q) {
                out.push(*q);
            }
        }
    }
    out
}

/// The card on top of `p`'s library that's revealed because of an effect, if any. (One no
/// longer on top isn't, even before [`update_revealed_tops`] can bring the new top card up
/// to date, CR 401.5.)
pub fn revealed_top(g: &Game, p: PlayerId) -> Option<ObjectId> {
    last_revealed_top(g, p).filter(|id| g.library_top(p) == Some(*id))
}

/// The card last revealed as the top card of `p`'s library, wherever it is now: once other
/// cards have been put into the library to be shuffled, it needn't be on top, but it's among
/// those shuffled, and was revealed (`reveal::revealed_in_library`, CR 701.20d).
pub(crate) fn last_revealed_top(g: &Game, p: PlayerId) -> Option<ObjectId> {
    g.zones
        .revealed_top
        .iter()
        .find(|(q, _)| *q == p)
        .map(|(_, id)| *id)
}

/// Whether `id` is the top card of a library played with its top card revealed, but isn't
/// revealed yet ([`tops_wait`]): it became the top card while a spell is being cast, an
/// ability activated or a special action taken (CR 401.5). Meanwhile it gives no abilities
/// (Conspicuous Snoop's ruling, `ability_grants.rs`) and conditions on the library's top card
/// don't see it (register `top-card-conditions-read-an-unrevealed-card`).
pub fn top_not_revealed_yet(g: &Game, id: ObjectId) -> bool {
    if !tops_wait(g) {
        return false;
    }
    let Zone::Library(p) = g.obj(id).zone else {
        return false;
    };
    reveals_top(g, p) && revealed_top(g, p) != Some(id)
}

/// Whether a new top card of a library isn't revealed yet: while a spell is being cast, an
/// ability activated or a special action taken (CR 401.5), and until all the objects that
/// move at the same time have moved ([`ZoneState::moving_together`]).
fn tops_wait(g: &Game) -> bool {
    g.special.casting > 0 || g.zones.special_actions > 0 || g.zones.moving_together > 0
}

/// Does what happens at the same time though it's done in steps (what's done instead of some
/// of several simultaneous events, [`Game::do_waiting_instead`]; shuffling cards into a
/// library, `shuffle_rules::shuffle_into`): a card that's on top of a library only between two
/// of the steps isn't revealed ([`ZoneState::moving_together`]), and what a permanent put onto
/// the battlefield is as it enters waits for the last ([`ZoneState::entered_as`]).
pub(crate) fn at_the_same_time<R>(g: &mut Game, steps: impl FnOnce(&mut Game) -> R) -> R {
    g.zones.moving_together += 1;
    let done = steps(g);
    g.zones.moving_together -= 1;
    if g.zones.moving_together == 0 {
        crate::subtype_gain::lock_as_entered(g);
    }
    g.dirty |= has_top_to_reveal(g);
    done
}

/// Whether [`update_revealed_tops`] has a new top card to reveal: what depends on the top
/// card ([`top_not_revealed_yet`]) is then to be computed again.
fn has_top_to_reveal(g: &Game) -> bool {
    g.player_ids()
        .into_iter()
        .any(|p| reveals_top(g, p) && g.library_top(p) != revealed_top(g, p))
}

/// Whether `viewer` may look at the card `id` in a library: it's the revealed top card
/// (anyone), or its owner may look at the top card of their library (CR 401.5). Other
/// cards in libraries can't be looked at (CR 401.2): one that was on top until another
/// card was put above it included, even while the new top card can't be looked at yet
/// (as a spell is being cast).
pub fn can_see_in_library(g: &Game, viewer: PlayerId, id: ObjectId) -> bool {
    let Zone::Library(owner) = g.obj(id).zone else {
        return false;
    };
    if !g.is_live(id) || g.library_top(owner) != Some(id) {
        return false;
    }
    revealed_top(g, owner) == Some(id)
        || (viewer == owner && g.zones.looked_top.contains(&(owner, id)))
        || g.zones.looked_top_by.contains(&(viewer, id))
}

/// Runs a special action (CR 116): while it's being taken, a new top card of a library
/// isn't revealed and can't be looked at (CR 401.5).
pub fn during_special_action<T>(g: &mut Game, f: impl FnOnce(&mut Game) -> T) -> T {
    g.zones.special_actions += 1;
    let r = f(g);
    g.zones.special_actions = g.zones.special_actions.saturating_sub(1);
    if g.zones.special_actions == 0 {
        reveal_new_tops(g);
    }
    r
}

/// A spell became cast, an ability activated or a special action was finished: a new top
/// card of a library is revealed now (CR 401.5).
pub(crate) fn reveal_new_tops(g: &mut Game) {
    g.dirty |= has_top_to_reveal(g);
    if g.dirty {
        g.recompute();
    }
    update_revealed_tops(g);
}

/// Brings the revealed (and looked-at) top cards of libraries up to date. While a spell
/// is being cast, an ability activated, or a special action taken, a new top card isn't
/// revealed and can't be looked at until that's finished (CR 401.5); nor is a card that's on
/// top only until the rest of the objects moving at the same time have moved. A card that
/// stopped being revealed for any length of time and is revealed again becomes a new object
/// (CR 401.6).
pub fn update_revealed_tops(g: &mut Game) {
    if tops_wait(g) {
        return;
    }
    // Other players' top cards a player may look at (CR 401.5).
    let mut by = Vec::new();
    for viewer in g.player_ids() {
        for q in looks_at_others_top(g, viewer) {
            if let Some(t) = g.library_top(q) {
                by.push((viewer, t));
            }
        }
    }
    g.zones.looked_top_by = by;
    for p in g.player_ids() {
        let lib_top = g.library_top(p);
        let looked = if looks_at_top(g, p) { lib_top } else { None };
        g.zones.looked_top.retain(|(q, _)| *q != p);
        if let Some(t) = looked {
            g.zones.looked_top.push((p, t));
        }
        let top = if reveals_top(g, p) { lib_top } else { None };
        let prev = last_revealed_top(g, p);
        if prev == top {
            continue;
        }
        if let Some(prev) = prev {
            if g.is_live(prev) && matches!(g.obj(prev).zone, Zone::Library(_)) {
                g.zones.unrevealed.push(prev);
            }
        }
        g.zones.revealed_top.retain(|(q, _)| *q != p);
        let Some(mut top) = top else {
            continue;
        };
        if let Some(i) = g.zones.unrevealed.iter().position(|x| *x == top) {
            g.zones.unrevealed.remove(i);
            let new = g.create_incarnation(top, Zone::Library(p));
            g.zones.revealed_again.push(top);
            if let Some(slot) = g.players[p.idx()].library.iter_mut().find(|x| **x == top) {
                *slot = new;
            }
            for (_, t) in g.zones.looked_top.iter_mut().filter(|(_, t)| *t == top) {
                *t = new;
            }
            for (_, t) in g.zones.looked_top_by.iter_mut().filter(|(_, t)| *t == top) {
                *t = new;
            }
            g.dirty = true;
            top = new;
        }
        g.zones.revealed_top.push((p, top));
        g.log(|g| format!("{p} reveals {} on top of their library", g.describe(top)));
        g.emit(Event::Custom {
            name: SmolStr::new(TOP_REVEALED),
            player: Some(p),
            obj: Some(top),
            amount: 0,
        });
    }
    // Cards no longer in a library don't need tracking.
    let live: Vec<ObjectId> = g
        .zones
        .unrevealed
        .iter()
        .copied()
        .filter(|id| g.is_live(*id) && matches!(g.obj(*id).zone, Zone::Library(_)))
        .collect();
    g.zones.unrevealed = live;
    let mut again = std::mem::take(&mut g.zones.revealed_again);
    again.retain(|id| matches!(g.obj(g.current(*id)).zone, Zone::Library(_)));
    g.zones.revealed_again = again;
}

/// The object the card `o` is now, if all that happened to it is that it was revealed as the
/// top card of its library again (CR 401.6): it hasn't moved, so an instruction about it
/// ("the rest") still finds it. Not once it was shuffled or reordered (CR 701.20d).
pub(crate) fn revealed_again(g: &Game, mut o: ObjectId) -> ObjectId {
    while let Some(next) = g
        .obj(o)
        .next
        .filter(|_| g.zones.revealed_again.contains(&o))
    {
        o = next;
    }
    o
}

/// A library was shuffled: its revealed top card stops being revealed (CR 401.6), and no
/// player can look at a card of it any more, the one that was on top included (CR 401.2,
/// 701.20d, 701.20e). Whether they can look at the new top card is up to
/// [`update_revealed_tops`]: not while a spell is being cast (CR 401.5).
pub fn library_shuffled(g: &mut Game, p: PlayerId) {
    let in_library = |id: ObjectId| g.obj(id).zone == Zone::Library(p);
    let by: Vec<(PlayerId, ObjectId)> = g
        .zones
        .looked_top_by
        .iter()
        .copied()
        .filter(|(_, t)| !in_library(*t))
        .collect();
    g.zones.looked_top_by = by;
    g.zones.looked_top.retain(|(q, _)| *q != p);
    if let Some(top) = last_revealed_top(g, p) {
        g.zones.revealed_top.retain(|(q, _)| *q != p);
        if g.is_live(top) {
            g.zones.unrevealed.push(top);
        }
    }
}

// ---------------------------------------------------------------------------
// The order of a graveyard (CR 404.1, 404.2)
// ---------------------------------------------------------------------------

/// `Filter::Custom`: a card above the source in the graveyard the source is in — put into
/// that graveyard later (CR 404.1: cards are put on top of it).
pub const ABOVE_SOURCE_IN_GRAVEYARD: &str = "zones:above ~ in its graveyard";
/// `Filter::Custom`: the card directly above the source in its graveyard.
pub const DIRECTLY_ABOVE_SOURCE_IN_GRAVEYARD: &str = "zones:directly above ~ in its graveyard";
/// `Filter::Custom`: the object is still in its zone — not the last known information of
/// an object that has since moved (CR 400.7).
pub const STILL_THERE: &str = "zones:still in its zone";

/// The filters above; `None` for other names.
pub fn custom_filter(g: &Game, name: &str, id: ObjectId, ctx: &Ctx) -> Option<bool> {
    let directly = match name {
        ABOVE_SOURCE_IN_GRAVEYARD => false,
        DIRECTLY_ABOVE_SOURCE_IN_GRAVEYARD => true,
        STILL_THERE => return Some(g.is_live(id)),
        _ => return None,
    };
    let Some(src) = ctx.source.filter(|s| g.is_live(*s)) else {
        return Some(false);
    };
    let Zone::Graveyard(p) = g.obj(src).zone else {
        return Some(false);
    };
    // A graveyard lists its cards bottom first.
    let gy = &g.player(p).graveyard;
    let (Some(i), Some(j)) = (
        gy.iter().position(|o| *o == src),
        gy.iter().position(|o| *o == id),
    ) else {
        return Some(false);
    };
    Some(if directly { j == i + 1 } else { j > i })
}

// ---------------------------------------------------------------------------
// Face-down cards in exile (CR 406.3)
// ---------------------------------------------------------------------------

/// Whether `p` may look at the face-down card `id` in exile (CR 406.3), or at the
/// face-down permanent `id` they don't control, having been allowed to look at it ("look
/// at target face-down creature").
pub fn may_look(g: &Game, p: PlayerId, id: ObjectId) -> bool {
    g.is_live(id)
        && matches!(
            g.obj(id).zone,
            Zone::Exile | Zone::Battlefield | Zone::Hand(_)
        )
        && (g.zones.may_look.iter().any(|(o, q)| *o == id && *q == p)
            || crate::kw::look_face_down::may_look(g, p, id))
}

/// CR 406.3: a player who looked at cards (searching for them, or looking at the top
/// cards of a library) and then exiled them face down may continue to look at them.
pub fn looked_then_exiled(g: &mut Game, p: PlayerId, objs: &[ObjectId]) {
    for o in objs {
        if g.is_live(*o) && g.obj(*o).zone == Zone::Exile && g.obj(*o).face_down {
            allow_look(g, p, *o);
        }
    }
}

/// Lets `p` look at a face-down card in exile until it leaves exile (CR 406.3), at a
/// face-down permanent while it remains on the battlefield, or at a card in another
/// player's hand they looked at while it remains there ("Look at a card at random in
/// target player's hand", `kw/look_at_random.rs`).
pub fn allow_look(g: &mut Game, p: PlayerId, id: ObjectId) {
    if !g.zones.may_look.contains(&(id, p)) {
        g.zones.may_look.push((id, p));
    }
    // Permissions for objects that have left the zone are gone for good.
    let live: Vec<(ObjectId, PlayerId)> = g
        .zones
        .may_look
        .iter()
        .copied()
        .filter(|(o, _)| {
            g.is_live(*o)
                && matches!(
                    g.obj(*o).zone,
                    Zone::Exile | Zone::Battlefield | Zone::Hand(_)
                )
        })
        .collect();
    g.zones.may_look = live;
}

// ---------------------------------------------------------------------------
// The stack (CR 405.3)
// ---------------------------------------------------------------------------

/// `Effect::Custom`: each player other than the controller of the spell that triggered
/// the ability copies that spell ("each other player copies that spell").
pub const EACH_OTHER_PLAYER_COPIES: &str = "zones:each other player copies that spell";
/// As [`EACH_OTHER_PLAYER_COPIES`], and "each of those players may choose new targets for
/// their copy".
pub const EACH_OTHER_PLAYER_COPIES_NEW_TARGETS: &str =
    "zones:each other player copies that spell with new targets";

/// CR 405.3: objects an effect puts onto the stack at the same time — the ids of the last
/// objects put on top of the stack — are ordered with the active player's lowest, then
/// each other player's in APNAP order; a player with more than one of them chooses their
/// relative order.
pub fn order_simultaneous_stack_objects(g: &mut Game, ids: &[ObjectId]) {
    if ids.len() < 2 {
        return;
    }
    let n = g.stack.len();
    let k = ids.len();
    if n < k || g.stack[n - k..].iter().any(|x| !ids.contains(x)) {
        return;
    }
    let mut ordered: Vec<ObjectId> = Vec::with_capacity(k);
    for p in g.apnap() {
        let mine: Vec<ObjectId> = g.stack[n - k..]
            .iter()
            .copied()
            .filter(|id| g.obj(*id).controller == p)
            .collect();
        let names = mine.iter().map(|id| g.describe(*id)).collect();
        let order = g.ask_order(
            p,
            "Order your objects put onto the stack at the same time (lowest first)",
            names,
        );
        ordered.extend(order.into_iter().map(|i| mine[i]));
    }
    if ordered.len() == k {
        g.stack.truncate(n - k);
        g.stack.extend(ordered);
    }
}

/// "Each other player copies that spell. [Each of those players may choose new targets for
/// their copy.]" The copies are put onto the stack at the same time (CR 405.3).
fn each_other_player_copies(g: &mut Game, ctx: &mut Ctx, new_targets: bool) {
    let spells: Vec<ObjectId> = g
        .eval_sel(&Sel::TriggerSpell, ctx)
        .into_iter()
        .filter_map(|e| e.object())
        .collect();
    for spell in spells {
        let caster = g.obj(spell).controller;
        let players: Vec<PlayerId> = g
            .apnap()
            .into_iter()
            .filter(|p| *p != caster && g.player(*p).in_game())
            .collect();
        let copies: Vec<ObjectId> = players
            .into_iter()
            .flat_map(|p| {
                let Some(c) = crate::copy::copy_spell_quiet(g, spell, p) else {
                    return vec![];
                };
                let mut v = vec![c];
                v.extend(crate::copy::additional_copies(g, spell, p));
                v
            })
            .collect();
        order_simultaneous_stack_objects(g, &copies);
        let before: Vec<Vec<Entity>> = copies
            .iter()
            .map(|c| crate::copy::chosen_targets(g, *c))
            .collect();
        if new_targets {
            for c in &copies {
                if !crate::copy::has_chosen_targets(g, *c) {
                    continue;
                }
                let p = g.obj(*c).controller;
                if g.ask_yes_no(p, Some(*c), "Choose new targets for the copy?", false)
                    && crate::target_rules::change_targets(g, p, *c, TargetChange::ChooseNew, None)
                {
                    // CR 707.10c: its controller chose new targets for it.
                    crate::kw::put_onto_stack::report_new_targets(g, p, *c);
                }
            }
        }
        for (c, b) in copies.iter().zip(&before) {
            crate::copy::announce_unchanged_targets(g, *c, b);
        }
    }
}

/// CR 406.4: cards exiled face down at the same time (`exiled`: the new objects and the
/// source that exiled each) are kept in piles by how they were exiled.
pub fn face_down_exiled(g: &mut Game, exiled: Vec<(ObjectId, Option<ObjectId>)>) {
    if exiled.is_empty() {
        return;
    }
    let mut groups: Vec<(Option<ObjectId>, u32)> = Vec::new();
    for (o, src) in exiled {
        let pile = match groups.iter().find(|(s, _)| *s == src) {
            Some((_, p)) => *p,
            None => {
                let p = g.zones.next_pile;
                g.zones.next_pile += 1;
                groups.push((src, p));
                p
            }
        };
        g.zones.piles.push((o, pile));
    }
    let live: Vec<(ObjectId, u32)> = g
        .zones
        .piles
        .iter()
        .copied()
        .filter(|(o, _)| g.is_live(*o) && g.obj(*o).zone == Zone::Exile && g.obj(*o).face_down)
        .collect();
    g.zones.piles = live;
}

/// The pile a face-down exiled card is in (CR 406.4). A card with no recorded pile is a
/// pile of its own.
fn pile_of(g: &Game, id: ObjectId) -> (bool, u32) {
    match g.zones.piles.iter().find(|(o, _)| *o == id) {
        Some((_, p)) => (true, *p),
        None => (false, id.0),
    }
}

/// CR 406.4: a player instructed to choose exiled cards may choose a specific face-down
/// card only if they may look at it; otherwise they choose a pile of face-down exiled
/// cards, and a card is chosen at random from within that pile. Asks `p` to choose
/// between `min` and `max` of `cands` on those terms.
pub fn choose_objects(
    g: &mut Game,
    p: PlayerId,
    source: Option<ObjectId>,
    prompt: &str,
    cands: Vec<ObjectId>,
    min: u32,
    max: u32,
) -> Vec<ObjectId> {
    choose_objects_together(g, p, source, prompt, cands, min, (max, max))
}

/// [`choose_objects`] of objects that must go together (`Game::ask_entities_together`).
pub fn choose_objects_together(
    g: &mut Game,
    p: PlayerId,
    source: Option<ObjectId>,
    prompt: &str,
    cands: Vec<ObjectId>,
    min: u32,
    most_and_max: (u32, u32),
) -> Vec<ObjectId> {
    let hidden = |g: &Game, id: ObjectId| {
        let o = g.obj(id);
        o.zone == Zone::Exile && o.face_down && !may_look(g, p, id)
    };
    if !cands.iter().any(|c| hidden(g, *c)) {
        return g.ask_objects_together(p, source, prompt, cands, min, most_and_max);
    }
    // Each pile is offered once, represented by one of its cards.
    let mut offered: Vec<ObjectId> = Vec::new();
    let mut piles: Vec<(ObjectId, (bool, u32), Vec<ObjectId>)> = Vec::new();
    for c in cands {
        if !hidden(g, c) {
            offered.push(c);
            continue;
        }
        let key = pile_of(g, c);
        match piles.iter_mut().find(|(_, k, _)| *k == key) {
            Some((_, _, members)) => members.push(c),
            None => {
                piles.push((c, key, vec![c]));
                offered.push(c);
            }
        }
    }
    let min = min.min(offered.len() as u32);
    let chosen = g.ask_objects_together(p, source, prompt, offered, min, most_and_max);
    let mut out = Vec::new();
    for c in chosen {
        match piles.iter_mut().find(|(r, _, _)| *r == c) {
            Some((_, _, members)) if !members.is_empty() => {
                use rand::Rng;
                let i = g.rng.gen_range(0..members.len());
                out.push(members.remove(i));
            }
            _ => out.push(c),
        }
    }
    out
}

/// Performs a zone-related `Effect::Custom`, if `name` is one.
pub fn custom_effect(g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
    if crate::ante::custom_effect(g, name, ctx) {
        return true;
    }
    if name == EACH_OTHER_PLAYER_COPIES || name == EACH_OTHER_PLAYER_COPIES_NEW_TARGETS {
        each_other_player_copies(g, ctx, name == EACH_OTHER_PLAYER_COPIES_NEW_TARGETS);
        return true;
    }
    if name != MAY_LOOK_AT_EXILED {
        return false;
    }
    let objs: Vec<ObjectId> = ctx
        .vars
        .get(&vars::IT)
        .map(|v| v.iter().filter_map(|e| e.object()).collect())
        .unwrap_or_default();
    for o in objs {
        // Face-down cards in exile; face-down permanents ("look at target face-down
        // creature").
        if matches!(g.obj(o).zone, Zone::Exile | Zone::Battlefield) && g.obj(o).face_down {
            allow_look(g, ctx.controller, o);
        }
    }
    true
}

/// A static replacement ability as [`EventStatics`] keeps it: its source, the source's
/// controller, its timestamp, the ability and its definition.
pub type BatchStatic = (ObjectId, PlayerId, Timestamp, Ability, ReplacementDef);

/// The effects of static abilities that existed as events were proposed, kept while those
/// events are replaced: "Replacement effects must exist before the appropriate event
/// occurs" (CR 614.4), and so must "can't" effects, which "follow similar rules" (CR
/// 614.17, 614.17a). See [`ZoneState::batch_statics`].
#[derive(Clone, Debug, Default)]
pub struct EventStatics {
    pub replacements: Vec<BatchStatic>,
    /// The "can't" effects: their source, its controller, and what can't happen.
    pub restrictions: Vec<(ObjectId, PlayerId, Restriction)>,
    /// Once something has been done instead of one of a batch's events and the rest haven't
    /// happened yet: the game as it was before all of it.
    pub before: Option<Arc<BeforeBatch>>,
}

/// The game as it was before a batch of events part of which has happened.
#[derive(Debug)]
pub struct BeforeBatch {
    /// What the abilities that look back in time see (CR 603.10a).
    pub lookback: Arc<LookbackSnapshot>,
    /// The permanents: one that leaves in the rest of the batch last existed on the
    /// battlefield like this (CR 608.2h), with this status (`GameObject::left_battlefield`).
    permanents: Vec<(GameObject, LeftBattlefield)>,
    /// The effects of resolved spells and abilities.
    effects: Vec<ContinuousEffect>,
    rule_effects: Vec<RuleEffect>,
    player_effects: Vec<PlayerEffect>,
    replacements: Vec<ReplacementInstance>,
    /// How many objects there had been: those the batch has put somewhere since are
    /// numbered from this ([`crate::eval::Ctx::arrived_meanwhile`]).
    pub(crate) objects: u32,
}

impl BeforeBatch {
    pub fn permanent(&self, id: ObjectId) -> Option<&(GameObject, LeftBattlefield)> {
        self.permanents.iter().find(|(o, _)| o.id == id)
    }
}

/// What an effect has happen instead of an event ([`Game::carry_out_instead`]), as it
/// applies or once the events that happen at the same time have happened
/// ([`ZoneState::instead_waiting`]).
#[derive(Clone, Debug)]
pub struct Instead {
    pub ctx: Ctx,
    /// What's part of the event.
    pub effect: Option<Effect>,
    /// Card draws, and what comes after them, happen after the event (CR 121.7).
    pub after: Option<Effect>,
    /// The effects applied to the event it replaces so far (CR 614.5).
    pub applied: Vec<ReplKey>,
    /// That event's record in the replacement log.
    pub log: Option<u64>,
}

/// Adds the effects of `before` that lasted for as long as something was so, and have ended, to
/// `now` again.
fn restore_ended<T: Clone>(now: &mut Vec<T>, before: &[T], of: fn(&T) -> (u32, &Duration)) {
    for e in before {
        let (id, duration) = of(e);
        let lasted = matches!(
            duration,
            Duration::WhileSourceOnBattlefield
                | Duration::UntilSourceLeavesBattlefield
                | Duration::WhileYouControlSource
                | Duration::WhileCondition(_)
        );
        if lasted && now.iter().all(|x| of(x).0 != id) {
            now.push(e.clone());
        }
    }
}

impl Game {
    /// CR 614.4: a simultaneous batch of events is about to be offered to the replacement
    /// effects. The static replacement abilities that exist now are the ones that apply to
    /// all its events ([`ZoneState::batch_statics`], read by the pipeline's candidates):
    /// also once what's done instead of some of them has moved their source (register
    /// `replacing-instructions-run-as-the-effect-applies`), and not those of a permanent
    /// that puts onto the battlefield. A batch whose events are part of an enclosing
    /// batch's (what's done instead of one of its events, the zone changes destructions
    /// become) happens at the same time as it (CR 614.6): the enclosing batch's are the
    /// ones that apply to it, so the effect of a permanent put onto the battlefield instead
    /// of an earlier event doesn't apply to these either. `simultaneous`: the batch
    /// has two or more events (with one, nothing changes unless it's part of an enclosing
    /// batch, or an effect replaces it with several things, `Game::exec_replacing`). Returns
    /// the enclosing batch's, which the caller gives to [`Game::close_batch_statics`] once its
    /// events are performed.
    ///
    /// The "can't" effects that exist now are kept too ([`Game::cant_effects`]).
    pub(crate) fn open_batch_statics(&mut self, simultaneous: bool) -> Option<EventStatics> {
        let prev = self.zones.batch_statics.take();
        if simultaneous || prev.is_some() {
            if self.dirty {
                self.recompute();
            }
            self.zones.batch_statics = Some(match &prev {
                Some(enclosing) => enclosing.clone(),
                None => EventStatics {
                    replacements: self.statics.replacements.clone(),
                    restrictions: self.statics.restrictions.clone(),
                    before: None,
                },
            });
        }
        prev
    }

    /// The batch [`Game::open_batch_statics`] opened is done; `outer` is what that returned.
    pub(crate) fn close_batch_statics(&mut self, outer: Option<EventStatics>) {
        let closed = std::mem::replace(&mut self.zones.batch_statics, outer);
        // (The continuous effects of what left in it end now, `Game::as_before_batch`.)
        self.dirty |= closed.as_ref().is_some_and(|b| b.before.is_some());
        // What was done in it was part of the enclosing batch.
        if let (Some(outer), Some(closed)) = (&mut self.zones.batch_statics, closed) {
            if outer.before.is_none() {
                outer.before = closed.before;
            }
        }
    }

    /// Something is about to be done instead of one event of a simultaneous batch: what
    /// leaves after that leaves as it is now, before any of the batch (CR 608.2h), and the
    /// abilities that look back in time (CR 603.10a) see the game as it is now. Blood Artist,
    /// shuffled into a library for Lich's Mirror, sees the creatures that die in the same
    /// check, and Ascendant Evincar still gives them -1/-1.
    pub(crate) fn keep_before(&mut self) {
        if !matches!(&self.zones.batch_statics, Some(b) if b.before.is_none()) {
            return;
        }
        if self.dirty {
            self.recompute();
        }
        let permanents = self
            .permanents()
            .map(|o| (o.clone(), self.battlefield_status(o.id)));
        let before = Arc::new(BeforeBatch {
            permanents: permanents.collect(),
            lookback: Arc::new(self.lookback_snapshot()),
            effects: self.effects.clone(),
            rule_effects: self.rule_effects.clone(),
            player_effects: self.player_effects.clone(),
            replacements: self.replacements.clone(),
            objects: self.objects.len() as u32,
        });
        if let Some(b) = &mut self.zones.batch_statics {
            b.before = Some(before);
        }
    }

    /// Runs `f`, which works out the characteristics of objects, the continuous effects of
    /// static abilities and which effects have ended. While part of a batch of events has
    /// happened and the rest hasn't ([`Game::keep_before`]), that's done as though the
    /// permanents that left in it were still there, and what lasts for as long as one is
    /// there hasn't ended: the effects that exist are those that existed before the event
    /// (CR 614.4, 614.12: "continuous effects that already exist and would apply to the
    /// permanent", 614.17a), so nothing in the event sees it half done (register
    /// `replacing-instructions-run-as-the-effect-applies`). The Zombie created for Kalitas,
    /// Traitor of Ghet as Conspiracy leaves too is still of the type Conspiracy named, a
    /// creature Suncleanser cleansed still can't have counters put on it as the Suncleanser
    /// dies in that event, and a creature held through a Control Magic sacrificed for Dralnu,
    /// Lich Lord can be sacrificed too.
    pub(crate) fn as_before_batch<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let kept = self.zones.batch_statics.as_ref();
        let Some(before) = kept
            .and_then(|b| b.before.clone())
            .or_else(|| self.zones.performing_before.clone())
        else {
            return f(self);
        };
        let left: Vec<GameObject> = (before.permanents.iter())
            .filter(|(o, _)| !self.battlefield.contains(&o.id))
            .map(|(o, _)| o.clone())
            .collect();
        // What ended as one of them left, before this was noted.
        restore_ended(&mut self.effects, &before.effects, |e| (e.id, &e.duration));
        restore_ended(&mut self.rule_effects, &before.rule_effects, |e| {
            (e.id, &e.duration)
        });
        restore_ended(&mut self.player_effects, &before.player_effects, |e| {
            (e.id, &e.duration)
        });
        restore_ended(&mut self.replacements, &before.replacements, |e| {
            (e.id, &e.duration)
        });
        let ids: Vec<ObjectId> = left.iter().map(|o| o.id).collect();
        let gone: Vec<GameObject> = (left.into_iter())
            .map(|o| {
                let i = o.id.0 as usize;
                std::mem::replace(&mut self.objects[i], o)
            })
            .collect();
        self.battlefield.extend(&ids);
        let r = f(self);
        self.battlefield.retain(|id| !ids.contains(id));
        for o in gone {
            let i = o.id.0 as usize;
            self.objects[i] = o;
        }
        r
    }

    /// Does what replaces some events of a simultaneous batch (CR 614.6), its other events
    /// having happened. It's all one event: for the abilities that trigger once for one or
    /// more objects (CR 603.2c: two Zombies created for Kalitas, Traitor of Ghet as two
    /// creatures would die), for those that look back, and for the effects that apply to it
    /// (`self.zones.batch_statics`, as they were before the batch). What follows it (CR
    /// 121.7, 615.5) waits for the caller's `run_post_replacement_effects`.
    ///
    /// The players who lose the game in it do so once the rest of it is done
    /// ([`Game::losing_last`]): the cards milled for Szadek, Lord of Secrets, or exiled for
    /// Crumbling Sanctuary, are those on top of the library before the event, also when Lich's
    /// Mirror has that library shuffled in it.
    pub(crate) fn do_waiting_instead(&mut self, waiting: Vec<Instead>) {
        if waiting.is_empty() {
            return;
        }
        self.batch_hold += 1;
        self.atomically(|g| {
            at_the_same_time(g, |g| {
                g.losing_last(|g| {
                    for instead in waiting {
                        g.keep_before();
                        if g.dirty {
                            g.recompute();
                        }
                        let outer = crate::replace_log::instead_of(instead.log);
                        g.carry_out_instead(instead);
                        crate::replace_log::instead_of(outer);
                    }
                })
            })
        });
        self.batch_hold -= 1;
    }

    /// The "can't" effects of static abilities that apply to an event. They must exist
    /// before it (CR 614.17a), so for the events of a simultaneous batch, and for all that's
    /// done instead of one event, they're those that existed as it was proposed
    /// ([`Game::open_batch_statics`]), whatever has left or arrived in it since: Giant
    /// Cindermaw's "Players can't gain life", exiled for The Darkness Crystal's "instead
    /// exile it and you gain 2 life".
    pub(crate) fn cant_effects(&self) -> &[(ObjectId, PlayerId, Restriction)] {
        match &self.zones.batch_statics {
            Some(batch) => &batch.restrictions,
            None => &self.statics.restrictions,
        }
    }
}
