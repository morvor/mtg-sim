//! Replacement and prevention effects (CR 614–616).
//!
//! Events that can be replaced are first proposed as a [`ReplEvent`]. The pipeline
//! repeatedly finds applicable replacement effects, lets the affected player choose one
//! (respecting the ordering of CR 616.1a–e), applies it, and repeats on the modified
//! event(s) until none apply. Each effect gets only one opportunity per event (CR 614.5).

use crate::ability::*;
use crate::card::CardDef;
use crate::decision::{Answer, Decision};
use crate::entry_actions::EntryRecording;
use crate::eval::Ctx;
use crate::events::MoveCause;
use crate::game::*;
use crate::keywords::KeywordKind;
use crate::object::*;
use crate::replace_log::NoReturn;
use crate::types::*;
use crate::zones::Instead;
use std::rc::Rc;
use std::sync::Arc;

/// Modifications to how a permanent enters the battlefield (CR 614.1c–d, 614.12).
#[derive(Clone, Debug, Default)]
pub struct EtbInfo {
    pub tapped: bool,
    /// A card put into a library "in any order": the player the effect instructs, who
    /// arranges the cards put into the same position at the same time instead of their
    /// owner (see [`crate::ability::Destination::arranged_by`], `zones::order_simultaneous`).
    pub arranged_by: Option<PlayerId>,
    /// A card put into a library that's shuffled right after ("shuffle your graveyard into
    /// your library", CR 701.24): there's no order to arrange (`zones::order_simultaneous`).
    pub then_shuffled: bool,
    /// Cards exiled with the entering object while it entered ("As this creature enters,
    /// exile a creature card from your graveyard"): linked to the permanent's abilities
    /// (CR 607.2b, 614.12), by link id.
    pub exiled_as_it_entered: Vec<(u16, ObjectId)>,
    pub counters: Vec<(CounterKind, u32)>,
    /// Counters it enters with that the effect has a player other than its controller put
    /// on it (CR 122.6a: tribute's chosen opponent, CR 702.104a).
    pub counters_by: Vec<(CounterKind, u32, PlayerId)>,
    /// Whether every effect on the counters it enters with has been applied, those that
    /// modify how many are put and the rules' own (loyalty, defense, lore) included
    /// (`entering_counters.rs`): they're put on it as they are. (A move that didn't go
    /// through the replacement pipeline hasn't.)
    pub counters_settled: bool,
    pub controller: Option<PlayerId>,
    /// Enters as a copy of this object's copiable values (CR 707.9).
    pub copy_of: Option<ObjectId>,
    pub copy_exceptions: Vec<Modification>,
    /// The exceptions the entering permanent's own "enter as a copy of ..., except ..."
    /// abilities added (as self-replacement effects applied before the copy is chosen, CR
    /// 707.9b) since the last copy choice: exceptions of the copy effect the next
    /// enter-as-copy replacement creates, and only of it (CR 707.9). They become
    /// `copy_exceptions` when that replacement chooses something to copy — replacing the
    /// exceptions of a copy effect it would have entered with (e.g. an embalmed token
    /// copy, CR 702.128b; CR 707.9e) — and are dropped if it chooses nothing (a token copy
    /// of a Clone-like creature keeps only its own copy effect's exceptions).
    pub own_copy_exceptions: Vec<Modification>,
    /// Parts of the copy effect's exception that are additional effects, conditional, or
    /// linked triggered abilities (CR 707.9e–707.9g).
    pub copy_extras: Vec<crate::copy_rules::CopyExtra>,
    /// Like `own_copy_exceptions`, for `copy_extras` (CR 707.9e–707.9g).
    pub own_copy_extras: Vec<crate::copy_rules::CopyExtra>,
    /// Of `counters`, those that go with the copy effect it enters with (`copy_extras`, once
    /// they're applied), as many as the effects on their number applied since have made of them: a
    /// later copy effect takes them away ([`EtbInfo::undo_what_goes_with_the_copy`]).
    pub copy_counters: Vec<(CounterKind, u32)>,
    /// The copiable values of `copy_of` as they were when the copy was determined: as the
    /// token was created ("create a token that's a copy of", CR 111.10, 707.2c), or as the
    /// object to copy was chosen. Effects applied as it enters ("as this enters, turn all
    /// other nontoken creatures face down") don't change what it copies.
    pub copy_values: Option<(ObjectId, Box<Characteristics>)>,
    /// The id of the copy effect it enters with, given as the copy is determined: the
    /// characteristics it would have on the battlefield, which the replacement effects
    /// that apply as it enters are looked up from (CR 614.12), have the abilities it will
    /// have, links included (abilities a copy effect gives are linked per copy effect,
    /// CR 607.5, 707.7).
    pub copy_effect: Option<u32>,
    /// Continuous effects that apply to it before the copy effect it enters with
    /// (`copy_of`), in the order they apply: the copy effects it was to enter with before a
    /// later "enter as a copy" replacement chose something else to copy (Body Double entering
    /// as a copy of Vesuvan Shapeshifter, whose own ability has it enter as a copy of another
    /// creature), what its "as this enters" abilities had done to it by then (Cursed Mirror
    /// becoming a copy of a creature, which Essence of the Wild then has enter as a copy of
    /// itself, CR 616.2) and the `copiable_mods` it had by then. They're created too, with
    /// earlier timestamps, so they apply again if the later one ends (CR 613.2a, 707.2; a
    /// face-down Body Double is then a face-down Vesuvan Shapeshifter). For a double-faced
    /// token copy, what makes it a copy: the changes to both its faces (CR 707.8a;
    /// `copy_rules::face_effects`). See [`EtbInfo::entry_effects`].
    pub before_copy: Vec<ContinuousEffect>,
    /// Modifications to its copiable values from "as this enters" abilities that set
    /// power and toughness (CR 707.2), applied after any copy effect it enters with.
    pub copiable_mods: Vec<Modification>,
    pub face_down: Option<KeywordKind>,
    /// The way it's put onto the battlefield face down when that isn't a keyword
    /// ("Cloak", "Manifest", `kwa::manifest`): its face-down characteristics are that way's
    /// (a cloaked permanent has ward {2}, CR 701.58a) from the moment it enters, also as it
    /// would exist there (CR 614.12). `None`: `face_down`'s name.
    pub face_down_way: Option<smol_str::SmolStr>,
    pub transformed: bool,
    pub attacking: Option<Entity>,
    pub blocking: Option<ObjectId>,
    pub attach_to: Option<Entity>,
    /// The effect putting it onto the battlefield says what it enters attached to, even
    /// if that object or player is undefined (`attach_to` is then `None`, CR 301.5e,
    /// 303.4i). Unset with no `attach_to`, an Aura's controller chooses (CR 303.4f).
    pub attach_specified: bool,
    /// The objects and players the effect says it enters attached to, if there are several:
    /// one can only be attached to one of them, which its controller chooses (CR 301.5c,
    /// 303.4d; `attach::entry_attachment`, which then sets `attach_to`).
    pub attach_options: Vec<Entity>,
    /// Effects to perform right after it is put onto the battlefield, before its
    /// zone-change event is emitted: (source ability ctx, effect). ("As this enters"
    /// replacement effects run earlier, while the replacement applies; see
    /// [`ReplacementAction::AsEnters`].)
    pub as_enters: Vec<(Ctx, Effect)>,
    /// Continuous effects its "as this enters" replacement effects created while it
    /// entered ("As this artifact enters, you may have it become a copy of any creature on
    /// the battlefield until end of turn", Cursed Mirror), held here until it's put onto
    /// the battlefield: they apply to the permanent it becomes, whatever zone it enters
    /// from (a card put onto the battlefield from a graveyard, a token being created; CR
    /// 614.1c, 614.12), and to nothing if it doesn't enter.
    pub as_enters_effects: Vec<ContinuousEffect>,
    /// Cast info carried from the stack.
    pub cast: Option<CastInfo>,
    /// Face to put onto the battlefield (for MDFCs played/cast as back face).
    pub face: Option<FaceState>,
    /// For a move to exile caused by a replacement effect: the effect's source, which the
    /// object is "exiled with" (CR 607.2b, 614.14), with [`EtbInfo::link`]. The move's
    /// [`MoveEv::source`] stays what caused the move: a discard a spell causes is still
    /// that spell's doing once a replacement effect exiles the card (CR 614.6).
    pub exiled_with: Option<ObjectId>,
    /// For a move into a library a replacement effect shuffles it into: the player who
    /// follows the modified event's instruction, the controller of that effect, unless its
    /// text names another ("reveal ~ and shuffle it into its owner's library instead": for
    /// a static ability, the controller of the object it's on, CR 109.5, or its owner if it
    /// has no controller, CR 108.4a; register `shuffle-instead-shuffled-by-the-owner`).
    pub shuffled_by: Option<PlayerId>,
    /// For a move into a library a replacement effect has its owner shuffle it into with
    /// the other objects of the event ("their owners shuffle them into their libraries
    /// instead", Don't Blink; `shuffle_rules::owners_shuffle_once`).
    pub owners_shuffle: bool,
    /// For a move into a library an effect shuffles it into together with an object put
    /// there just before (the other components of a merged permanent, CR 731.3; the other
    /// objects with [`EtbInfo::owners_shuffle`]): that is one shuffle.
    pub shuffled_along: bool,
    /// A library an effect would have shuffled it into, had another effect not moved it
    /// somewhere else (a commander put into the command zone instead, CR 903.9b), and the
    /// player who shuffles that library all the same (CR 701.24c).
    pub still_shuffled: Option<(PlayerId, PlayerId)>,
    /// For a move to exile caused by a replacement effect: the link id of the ability
    /// whose replacement effect exiles the object, so the object is "exiled with" that
    /// ability's source (CR 607.2b, 614.14).
    pub link: Option<u16>,
    /// A continuous effect of the resolving spell or ability that puts the permanent onto
    /// the battlefield and says it "is" something. It applies as the permanent enters (CR
    /// 611.2e), with a later timestamp than the permanent's own static abilities (CR 613.7n).
    pub with_mods: Option<EntersAs>,
}

/// What the resolving spell or ability putting a permanent onto the battlefield says it "is"
/// ([`EtbInfo::with_mods`]).
#[derive(Clone, Debug)]
pub struct EntersAs {
    pub source: Option<ObjectId>,
    pub controller: PlayerId,
    pub mods: Vec<Modification>,
    /// What the permanent has to be as it enters for it ([`Destination::with_mods_if`]).
    pub only_if: Option<Filter>,
}

impl EtbInfo {
    /// Before a later "enter as a copy" replacement gives it the copy effect it enters with:
    /// what has applied to its copiable values so far applies before that one (see
    /// [`EtbInfo::before_copy`]). Those effects have their ids from now on: of effects with one
    /// timestamp, the ones made first apply first.
    fn keep_earlier_copy(&mut self, g: &mut Game, obj: ObjectId) {
        self.undo_what_goes_with_the_copy();
        let controller = g.obj(obj).controller;
        let effects = self.entry_effects(g, obj, obj, controller);
        self.before_copy = effects.into_iter().map(|(e, _)| e).collect();
        for e in self.before_copy.iter_mut().filter(|e| e.id == 0) {
            e.id = g.new_effect_id();
        }
        self.as_enters_effects.clear();
        self.copiable_mods.clear();
    }

    /// Another copy effect is applied to it after the one it was to enter with: that one's
    /// additional effects don't happen, the counters it had the permanent enter with included, and
    /// the triggered abilities linked to it don't trigger (CR 707.9e, 707.9g; register
    /// `enters-with-if-it-copied-lost-to-a-later-copy-effect`).
    fn undo_what_goes_with_the_copy(&mut self) {
        for (kind, mut n) in std::mem::take(&mut self.copy_counters) {
            for (_, on_it) in self.counters.iter_mut().filter(|c| c.0 == kind) {
                let gone = n.min(*on_it);
                *on_it -= gone;
                n -= gone;
            }
        }
        self.counters.retain(|c| c.1 > 0);
        self.copy_extras.retain_mut(|x| x.only_what_it_copies());
    }

    /// It enters as a copy: the value of X chosen for the spell it was isn't that of the
    /// abilities the copy effect gives it, which is 0 (CR 107.3j; Altered Ego copying Gadwick,
    /// the Wizened: register `x-of-a-copiers-spell-isnt-a-copied-abilitys-x`).
    fn copied_abilities_have_no_x(&mut self) {
        if let Some(cast) = &mut self.cast {
            cast.x = None;
        }
    }

    /// The continuous effects copy effects and "as this enters" abilities have it enter with,
    /// for the permanent `obj` that `moved` becomes, in the order they apply (CR 613.2a,
    /// 613.7), each with whether it's later than the permanent itself (rather than having its
    /// timestamp): those before the copy effect it enters with ([`EtbInfo::before_copy`]);
    /// that one; then what its "as this enters" abilities created after it (a token copy of
    /// Cursed Mirror becomes a copy of the creature it chose). The modifications those made
    /// to its copiable values are part of the copy effect it enters with, or apply after it if
    /// it's to end, or after the copy effect they came after (Cursed Mirror becoming a copy of
    /// Primal Clay has the power and toughness chosen for it, Primal Clay's ruling). An effect
    /// with id 0 has none yet.
    pub(crate) fn entry_effects(
        &self,
        g: &Game,
        moved: ObjectId,
        obj: ObjectId,
        controller: PlayerId,
    ) -> Vec<(ContinuousEffect, bool)> {
        let layer1 = |id: u32, layer1: Layer1| ContinuousEffect {
            id,
            source: Some(obj),
            controller,
            timestamp: 0,
            duration: Duration::Permanent,
            affected: Affected::Objects(vec![obj]),
            mods: vec![],
            layer1: Some(layer1),
            created_turn: g.turn.number,
        };
        let onto_it = |e: &ContinuousEffect| {
            let mut e = e.clone();
            e.affected = Affected::Objects(vec![obj]);
            if e.source == Some(moved) {
                e.source = Some(obj);
            }
            e
        };
        let mut out: Vec<(ContinuousEffect, bool)> = Vec::new();
        for e in &self.before_copy {
            let mut e = onto_it(e);
            e.controller = controller;
            out.push((e, false));
        }
        let copied_since = self.as_enters_effects.iter().any(|e| e.layer1.is_some());
        // They outlast a copy effect that ends (register
        // `as-enters-choice-outlasts-the-copy-effect`: Vesuvan Shapeshifter, a copy until it's
        // turned face down).
        let copy_ends = self.copy_extras.iter().any(|x| x.limits_duration());
        let (with_copy, after) = if copied_since || copy_ends {
            (Vec::new(), self.copiable_mods.clone())
        } else {
            (self.copiable_mods.clone(), Vec::new())
        };
        if let Some(src) = self.copy_of {
            let copy = Layer1::Copy {
                values: Box::new(self.copied_values(g, src).clone()),
                exceptions: self
                    .copy_exceptions
                    .iter()
                    .cloned()
                    .chain(with_copy)
                    .collect(),
            };
            out.push((layer1(self.copy_effect.unwrap_or(0), copy), false));
        } else if !with_copy.is_empty() {
            // CR 707.2, 613.2a: an "as this enters" ability that sets power and toughness
            // modifies its copiable values (its own, when it isn't a copy).
            out.push((layer1(0, Layer1::Copiable(with_copy)), false));
        }
        out.extend(self.as_enters_effects.iter().map(|e| (onto_it(e), true)));
        if !after.is_empty() {
            out.push((layer1(0, Layer1::Copiable(after)), true));
        }
        out
    }

    /// How it enters when an effect of its own, or of what it copies, replaces its entering and
    /// puts it onto the battlefield after all ("If this land would enter, sacrifice two untapped
    /// lands instead. If you do, put this land onto the battlefield.", Lotus Vale, or Vesuva
    /// copying it): as was settled before that effect was applied, by the instruction putting
    /// it there (tapped, with a counter on it, as the spell it was, CR 400.7d; register
    /// `replaced-entry-is-the-entry-as-modified`), by a copy effect
    /// (`instead-of-entering-keeps-the-copy`) or by another replacement effect
    /// (`settled-entry-survives-its-own-instead`), and with what that effect's own instruction
    /// to `you` says of it (`said`). "Put this land onto the battlefield" names no player: it
    /// enters under the control of the one it was to enter under, which for a permanent spell
    /// another player gained control of is by default the one who cast it (CR 110.2b).
    pub(crate) fn put_there_instead(mut self, said: EtbInfo, you: PlayerId) -> EtbInfo {
        self.tapped |= said.tapped;
        self.counters.extend(said.counters);
        self.counters_by.extend(said.counters_by);
        if self.controller.is_none() || said.controller.is_some_and(|p| p != you) {
            self.controller = said.controller;
        }
        self
    }

    /// What's left of it once a replacement effect has the object put into another zone
    /// instead: nothing of how it was to enter (CR 614.6: it never enters). A card that was
    /// to enter face down is exiled face up (CR 406.3, 110.5d), and one that was to enter
    /// with its back face up is its front face there (CR 712.6a). A library it was to be
    /// shuffled into before that is still shuffled (CR 701.24c).
    pub(crate) fn put_elsewhere_instead(self) -> EtbInfo {
        EtbInfo {
            still_shuffled: self.still_shuffled,
            owners_shuffle: self.owners_shuffle,
            ..EtbInfo::default()
        }
    }

    /// The copiable values it enters copying from `src` (its `copy_of`): those fixed as
    /// the copy was determined ([`EtbInfo::copy_values`]), or else `src`'s now.
    pub fn copied_values<'a>(&'a self, g: &'a Game, src: ObjectId) -> &'a Characteristics {
        match &self.copy_values {
            Some((s, v)) if *s == src => v,
            _ => &g.obj(src).copiable,
        }
    }
}

#[derive(Clone, Debug)]
pub struct MoveEv {
    pub obj: ObjectId,
    pub to: Zone,
    pub pos: LibraryPosition,
    pub cause: MoveCause,
    pub by: Option<PlayerId>,
    pub etb: EtbInfo,
    /// The source that caused the move (for "if a spell or ability an opponent controls
    /// causes you to discard" style checks and linked abilities). A replacement effect that
    /// exiles the object instead doesn't change it ([`EtbInfo::exiled_with`]).
    pub source: Option<ObjectId>,
}

/// A token about to be created.
#[derive(Clone, Debug)]
pub struct TokenCreate {
    pub chars: Characteristics,
    pub card: Option<Arc<CardDef>>,
    pub tapped: bool,
    pub attacking: Option<Entity>,
    /// A token created as a copy of this object (CR 707.2, 111.10).
    pub copy_of: Option<ObjectId>,
    pub copy_exceptions: Vec<Modification>,
}

/// A proposed event that replacement effects may modify.
#[derive(Clone, Debug)]
pub enum ReplEvent {
    Move(MoveEv),
    Damage {
        source: ObjectId,
        target: Entity,
        amount: u32,
        combat: bool,
    },
    Draw {
        player: PlayerId,
    },
    GainLife {
        player: PlayerId,
        amount: u32,
    },
    LoseLife {
        player: PlayerId,
        amount: u32,
        /// The life loss is the result of damage dealt to the player (CR 120.3a).
        from_damage: bool,
    },
    AddCounters {
        target: Entity,
        kind: CounterKind,
        n: u32,
        source: Option<ObjectId>,
        /// The player who would put them (CR 122.6, 122.6a).
        by: Option<PlayerId>,
        /// Whether by an effect, as a cost, as the result of damage, or by a game rule.
        origin: crate::events::CounterOrigin,
    },
    /// Counters of one kind that several players put at the same time, with a part for each
    /// player (`counters_together.rs`).
    AddCountersTogether {
        target: Entity,
        kind: CounterKind,
        parts: Vec<(crate::event_causes::CounterPut, u32)>,
    },
    CreateTokens {
        /// The player who creates them, and so owns them (CR 111.2).
        creator: PlayerId,
        /// Under whose control they're created: the creator's, unless an effect says
        /// otherwise (Crafty Cutpurse).
        controller: PlayerId,
        spec: Box<TokenCreate>,
        count: u32,
        source: Option<ObjectId>,
        /// Whether an effect creates them, rather than the payment of the cost of a spell or an
        /// activated ability (a loyalty cost of B.O.B. (Bevy of Beebles);
        /// [`Ctx::cost_is_part_of_an_effect`]): what "if an effect would create one or more
        /// tokens" asks. A replacement effect that changed the event makes it an effect's (CR
        /// 614.16).
        by_effect: bool,
    },
    Destroy {
        obj: ObjectId,
        /// The spell or ability destroying it (`None`: a state-based action).
        source: Option<ObjectId>,
        /// The controller of that spell or ability.
        by: Option<PlayerId>,
    },
    LoseGame {
        player: PlayerId,
    },
    /// A player would perform a keyword action (CR 701; see
    /// [`ReplacementEvent::Action`]).
    Action {
        kind: ReplaceableAction,
        player: PlayerId,
        object: Option<ObjectId>,
        amount: u32,
    },
}

/// A replacement or prevention effect that could apply to a damage event
/// ([`Game::damage_effects_for`]).
#[derive(Clone, Debug)]
pub(crate) struct DamageEffect {
    pub key: String,
    /// A keyword's prevention (protection, CR 702.16e).
    pub keyword_prevention: bool,
    pub def: ReplacementDef,
    /// A resolved effect's remaining uses ("the next time ...").
    pub uses: Option<u32>,
    /// A resolved prevention shield's remaining amount.
    pub remaining: Option<u32>,
}

/// The player who shuffles an object of `owner` into their library as a replacement effect
/// controlled by `controller` moves it to `dest` instead ([`EtbInfo::shuffled_by`]):
/// `controller`, or `owner` if the text has the library's owner do it; `None` if it isn't
/// shuffled in.
fn instead_shuffled_by(
    dest: &Destination,
    controller: PlayerId,
    owner: PlayerId,
) -> Option<PlayerId> {
    (dest.zone == ZoneKind::Library && dest.position == LibraryPosition::Shuffled).then_some(
        if dest.owner_shuffles {
            owner
        } else {
            controller
        },
    )
}

/// Identifies a replacement effect for the "only once per event" rule (CR 614.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReplKey {
    Static(ObjectId, u64),
    Instance(u32),
    /// An effect generated by an ability of a player (e.g. protection, CR 702.16e).
    Player(PlayerId, u64),
}

/// Whether the effect adds a number of tokens that doesn't depend on how many there would be
/// ("those tokens plus an additional Food token", "that many plus one"), so that it matters
/// that it's applied once to the whole creation (CR 614.5).
fn adds_a_number(def: &ReplacementDef) -> bool {
    match &def.action {
        ReplacementAction::Add(v) => !matches!(v, Value::EventAmount),
        ReplacementAction::PlusTokens { count, .. } => {
            !format!("{count:?}").contains("EventAmount")
        }
        _ => false,
    }
}

/// The choices made so far for the replacement effects on one creation of tokens
/// ([`Game::creation_choices`]).
#[derive(Clone, Debug, Default)]
pub struct CreationChoices {
    /// Which of several effects was applied first (CR 616.1): the effects there were, and the
    /// one chosen.
    first: Vec<(Vec<ReplKey>, ReplKey)>,
    /// What was chosen as each effect was applied.
    effects: Vec<(ReplKey, EffectChoices)>,
    /// The tokens the creation events whose effects have all been applied make
    /// (`token_limit.rs`).
    made: u32,
}

/// The choices a replacement effect on a creation of tokens offers.
#[derive(Clone, Copy, Debug, Default)]
struct EffectChoices {
    /// Whether it's applied ("you may create that many Clue tokens instead").
    apply: Option<bool>,
    /// Which of its kinds of tokens ("that many 2/2 green Cat creature tokens with haste or
    /// that many 3/1 green Dog creature tokens with vigilance").
    kind: Option<usize>,
    /// What the tokens are copies of ("choose a creature other than ~ and create that many
    /// tokens that are copies of that creature").
    copied: Option<ObjectId>,
}

impl CreationChoices {
    /// The effect chosen among just these.
    fn first_of(&self, among: &[ReplKey]) -> Option<ReplKey> {
        self.first
            .iter()
            .find(|(all, _)| all.len() == among.len() && among.iter().all(|k| all.contains(k)))
            .map(|(_, first)| *first)
    }

    /// The choices made for replacement effect `key`.
    fn of(&mut self, key: ReplKey) -> &mut EffectChoices {
        let i = match self.effects.iter().position(|(k, _)| *k == key) {
            Some(i) => i,
            None => {
                self.effects.push((key, EffectChoices::default()));
                self.effects.len() - 1
            }
        };
        &mut self.effects[i].1
    }
}

/// The key of the rules replacement for Attraction cards (CR 718.6).
const JUNKYARD_KEY: u64 = u64::MAX - 717;

/// The most steps (effects applied or declined) [`Game::replace_rec`] takes for one event
/// and the events it becomes: a safety net against a loop, which no real chain reaches.
/// Each effect gets one opportunity to modify an event (CR 614.5, `applied`), so a chain
/// is as long as the effects that apply to it; the only effect that may apply again, the
/// Attraction junkyard rule (CR 718.6), ends in the command zone, where it no longer does.
const MAX_REPLACEMENT_STEPS: u32 = 4096;

#[derive(Clone, Debug)]
pub(crate) struct Candidate {
    pub key: ReplKey,
    pub source: Option<ObjectId>,
    /// The link of the ability generating the effect (CR 607, 614.14).
    pub link: u16,
    pub controller: PlayerId,
    pub def: ReplacementDef,
    pub class: u8,
    pub text: String,
    pub instance: Option<u32>,
}

impl Candidate {
    /// The effect as the replacement log (`replace_log`) has it.
    pub(crate) fn logged(&self) -> crate::replace_log::CandSnap {
        crate::replace_log::CandSnap {
            key: crate::replace_log::key_name(self.key),
            source: self.source.map(|s| s.0),
            controller: self.controller.0,
            text: self.text.clone(),
            class: self.class,
            optional: self.def.optional,
            def: crate::entering_counters::given_by_the_rules(self.key)
                .then(|| serde_json::to_value(&self.def).unwrap_or_default()),
            on_other_damage: false,
        }
    }
}

/// The object and the text of the static ability that generates the effect, if one does.
pub(crate) fn ability_of(c: &Candidate) -> Option<(ObjectId, String)> {
    match (c.key, c.source) {
        (ReplKey::Static(..), Some(s)) => Some((s, c.text.clone())),
        _ => None,
    }
}

/// The options of a choice among the effects `cands` (CR 616.1), as their indices: the parts
/// one printed ability of one object was compiled into ("enters with ... counters and as a
/// Mutant", Master Biomancer) are one replacement effect, so they're one option. (Several
/// instances of one ability are one option too, as nothing tells them apart, but the one
/// chosen is applied alone: see [`PartsOf`].)
fn one_option_each(cands: &[Candidate]) -> Vec<usize> {
    let mut options: Vec<usize> = Vec::new();
    for (i, c) in cands.iter().enumerate() {
        let a = ability_of(c);
        if a.is_none() || !options.iter().any(|j| ability_of(&cands[*j]) == a) {
            options.push(i);
        }
    }
    options
}

/// An ability of one object, one part of which was applied to an event: the parts it was
/// compiled into ("enters with ... counters and as a Mutant", Master Biomancer) are one
/// replacement effect, whose other parts apply next.
#[derive(Clone, Debug)]
pub(crate) struct PartsOf {
    /// The object and the ability's text ([`Candidate::text`]).
    ability: (ObjectId, String),
    /// The definitions of the parts applied. A candidate with one of them is of another
    /// instance of the ability (a creature with bloodthirst 3 twice), an effect of its own
    /// ("each applies separately", CR 702.54c, 702.43b, 702.136b), which another effect can
    /// be chosen before.
    applied: Vec<String>,
}

/// The replacement effects that would modify how a permanent enters the battlefield,
/// determined as the event is first proposed and again at each step of its replacement,
/// from the permanent as it would exist there with the effects applied so far (CR 614.12,
/// 616.2: an effect that becomes applicable through another one is kept too). They still
/// apply whatever happens meanwhile to what generates them (registers
/// `simultaneous-entries-ordered-by-controller`, `entry-effects-of-a-leaving-source`): if
/// applying one of them made a permanent leave the battlefield (an "as this enters, return
/// a permanent you control" choice returning the permanent that grants riot, Rhythm of the
/// Wild's ruling) or turned it face down (Ixidron turning Grumgully, the Generous face down
/// as a creature enters with it), as long as the permanent still enters the same way (a
/// copy, control, back-face, or face-down effect applied meanwhile changes what applies,
/// CR 616.1b–d, 616.1f: they're then determined again from what applies now), and only
/// while each one still applies to the permanent as it would now exist, with the effects
/// already applied (CR 614.12, 616.1f: Metallic Mimic naming Human as it enters, that
/// choice applied first, no longer gets Grumgully's counter for non-Humans;
/// [`Game::still_modifies`]). For several permanents entering at the same time, each one's
/// are first determined as that event is proposed, before any of their effects is applied
/// ([`Game::entry_snapshot`]).
pub(crate) struct EntrySnapshot {
    obj: ObjectId,
    copy_of: Option<ObjectId>,
    /// The player who would control it ([`Game::entering_controller`]).
    controller: PlayerId,
    face: Option<FaceState>,
    transformed: bool,
    face_down: Option<KeywordKind>,
    cands: Vec<Candidate>,
}

impl EntrySnapshot {
    /// Each effect's text, what it does, and whether it's an ability of the entering
    /// object itself (rather than of another object, which can stop generating it).
    pub(crate) fn effects(&self) -> impl Iterator<Item = (&str, &ReplacementAction, bool)> {
        self.cands
            .iter()
            .map(|c| (c.text.as_str(), &c.def.action, c.source == Some(self.obj)))
    }

    /// The effects that would modify how `obj`, a token just like the object these were
    /// determined for, enters with it, if that's none.
    pub(crate) fn for_one_like_it(&self, obj: ObjectId) -> Option<Rc<EntrySnapshot>> {
        self.cands.is_empty().then(|| {
            Rc::new(EntrySnapshot {
                obj,
                cands: Vec::new(),
                ..*self
            })
        })
    }

    /// Whether `m`, which would have the object enter under the control of `controller`,
    /// moves the object these effects were determined for onto the battlefield the same way:
    /// not once a copy, control, back-face, or face-down effect has changed what applies (CR
    /// 616.1b–d, 616.1f).
    fn enters_the_same_way(&self, m: &MoveEv, controller: PlayerId) -> bool {
        self.obj == m.obj
            && self.copy_of == m.etb.copy_of
            && self.controller == controller
            && self.face == m.etb.face
            && self.transformed == m.etb.transformed
            && self.face_down == m.etb.face_down
    }
}

/// How far [`Game::replace_rec`] goes with an event.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// Every effect that applies (CR 616.1a–f).
    All,
    /// Only self-replacement effects (CR 614.17c).
    SelfOnly,
    /// Up to the effects that change under whose control an object enters the battlefield
    /// (CR 616.1a–b), leaving the others ([`Game::replace_entering_controller`]).
    Controller,
}

/// The effects changing under whose control one of several objects entering together would
/// enter, applied before the order of their other effects is chosen
/// ([`Game::replace_entering_controller`]).
pub(crate) struct ControllerChanged {
    /// The event as it was proposed (for the log of the pipeline).
    proposed: ReplEvent,
    /// The effects applied to it, which don't apply again (CR 614.5).
    applied: Vec<ReplKey>,
    steps: Vec<crate::replace_log::StepSnap>,
}

/// Which replacement effects to look for (see [`Game::replacement_candidates`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CandScope {
    All,
    /// Effects that modify how a permanent enters the battlefield.
    EntryOnly,
    /// All others.
    NotEntry,
}

/// A replacement effect's key as a number (as `prevention::damage_prevented` keys them).
pub(crate) fn numeric_key(k: ReplKey) -> u64 {
    match k {
        ReplKey::Static(o, u) => (o.0 as u64) << 32 ^ u,
        ReplKey::Instance(i) => (1u64 << 63) | i as u64,
        ReplKey::Player(p, u) => (3u64 << 62) ^ ((p.0 as u64) << 48) ^ u,
    }
}

impl Game {
    /// Before simultaneous damage events are replaced: for each
    /// [`ReplacementAction::PreventPerSource`] effect ("prevent X of that damage", Cover of
    /// Winter) that would apply to a source's damage to two or more recipients, more than X
    /// in all, its controller divides X among those recipients (Cover of Winter's ruling:
    /// "you decide how to divide the prevention effect"). Recorded in
    /// `per_source_division`; an invalid answer prevents in the order the events are
    /// replaced.
    pub(crate) fn divide_per_source_prevention(
        &mut self,
        events: &[(ObjectId, Entity, u32)],
        combat: bool,
    ) {
        // (effect key, damage source, chooser, effect source, X, event indices)
        type Group = (u64, ObjectId, PlayerId, Option<ObjectId>, u32, Vec<usize>);
        let mut groups: Vec<Group> = Vec::new();
        for (i, (s, t, a)) in events.iter().enumerate() {
            let ev = ReplEvent::Damage {
                source: *s,
                target: *t,
                amount: *a,
                combat,
            };
            for c in self.replacement_candidates(&ev, &[], CandScope::All) {
                let ReplacementAction::PreventPerSource(v) = &c.def.action else {
                    continue;
                };
                let key = numeric_key(c.key);
                if let Some(g) = groups.iter_mut().find(|g| g.0 == key && g.1 == *s) {
                    g.5.push(i);
                    continue;
                }
                let mut ctx = Ctx::new(c.source, c.controller);
                ctx.link = c.link;
                let x = self.eval_value(v, &ctx).max(0) as u32;
                groups.push((key, *s, c.controller, c.source, x, vec![i]));
            }
        }
        for (key, source, chooser, effect_source, x, idx) in groups {
            let total: u32 = idx.iter().map(|i| events[*i].2).sum();
            if idx.len() < 2 || x == 0 || total <= x {
                continue;
            }
            let recipients: Vec<Entity> = idx.iter().map(|i| events[*i].1).collect();
            let ans = self.ask(
                chooser,
                Decision::Divide {
                    source: effect_source.unwrap_or(source),
                    total: x,
                    recipients: recipients.clone(),
                    min_each: 0,
                },
            );
            let div: Vec<u32> = match ans {
                Answer::Numbers(v)
                    if v.len() == idx.len()
                        && v.iter().all(|n| *n >= 0)
                        && crate::decision::checked_sum(&v) == Some(x as i64)
                        && v.iter().zip(&idx).all(|(n, i)| *n <= events[*i].2 as i64) =>
                {
                    v.into_iter().map(|n| n as u32).collect()
                }
                _ => continue,
            };
            for (t, n) in recipients.into_iter().zip(div) {
                self.per_source_division.push((key, source, t, n));
            }
        }
    }

    /// Runs the replacement pipeline on a proposed event and returns the event(s) that
    /// actually happen.
    pub fn replace(&mut self, ev: ReplEvent) -> Vec<ReplEvent> {
        self.replace_entering(ev, None, None)
    }

    /// For one of several objects entering the battlefield together, the effects that
    /// change under whose control it would enter (Gather Specimens: "it enters under your
    /// control instead"), applied before anyone orders the other effects of the objects
    /// entering with it, as they're applied before any other effect to the object itself
    /// (CR 616.1b; after self-replacement effects, 616.1a): the player it now would enter
    /// under is then the one who chooses (`entry-order-chosen-before-control-changes`).
    /// Changes `m` and returns what was applied, for [`Game::replace_entering`] to go on
    /// from; `None` if no such effect applies. (One that comes to apply only later, to a
    /// permanent another effect made a creature, is applied then.)
    pub(crate) fn replace_entering_controller(
        &mut self,
        m: &mut MoveEv,
    ) -> Option<ControllerChanged> {
        if self.dirty {
            self.recompute();
        }
        // (Most batches meet no such effect: a cheap look before the hypothetical entry.)
        let changes_control =
            |d: &ReplacementDef| matches!(d.action, ReplacementAction::EnterUnderControl(_));
        let as_it_is = m.etb.copy_of.is_none() && m.etb.face.is_none() && !m.etb.transformed;
        let own = |a: &Ability| {
            matches!(&a.kind, AbilityKind::Static(s)
                if matches!(&s.effect, StaticEffect::Replacement(d) if changes_control(d)))
        };
        if as_it_is
            && !self
                .statics
                .replacements
                .iter()
                .any(|r| changes_control(&r.4))
            && !self.replacements.iter().any(|r| changes_control(&r.def))
            && !self.obj(m.obj).chars.abilities.iter().any(own)
        {
            return None;
        }
        let context: Vec<ReplKey> = self.repl_context.last().cloned().unwrap_or_default();
        let snap = self.entry_snapshot(m, None);
        if !snap.cands.iter().any(|c| c.class == CONTROL_CLASS) {
            return None;
        }
        let proposed = ReplEvent::Move(m.clone());
        crate::replace_log::hold_steps();
        let ev = proposed.clone();
        let entering = self.entering.len();
        let mut out =
            self.atomically(|g| g.replace_rec(ev, context, 0, Stage::Controller, None, None));
        self.entering.truncate(entering);
        let steps = crate::replace_log::held_steps();
        // (Every effect of these classes modifies how the one object enters.)
        debug_assert!(out.len() == 1, "a control change split an entering event");
        let (ReplEvent::Move(changed), applied) = out.pop()? else {
            return None;
        };
        *m = changed;
        Some(ControllerChanged {
            proposed,
            applied,
            steps,
        })
    }

    /// [`Game::replace`] for an object entering the battlefield along with others, with the
    /// effects that would modify how it enters determined as that event was proposed
    /// ([`Game::entry_snapshot`]): one that applied then still applies if applying the
    /// effects of another object entering at the same time made what generated it leave
    /// the battlefield (Rhythm of the Wild's ruling: "If Rhythm of the Wild leaves the
    /// battlefield at the same time that a nontoken creature enters the battlefield (most
    /// likely because that creature has a replacement effect, such as that of Rescuer
    /// Sphinx), that creature still gets a +1/+1 counter or haste."). `changed`: the
    /// control-changing effects already applied to `ev`
    /// ([`Game::replace_entering_controller`]).
    pub(crate) fn replace_entering(
        &mut self,
        ev: ReplEvent,
        snap: Option<Rc<EntrySnapshot>>,
        changed: Option<ControllerChanged>,
    ) -> Vec<ReplEvent> {
        let (log, applied) = match changed {
            Some(c) => {
                let log = crate::replace_log::begin(self, &c.proposed, "replace");
                crate::replace_log::earlier_steps(c.steps);
                (log, c.applied)
            }
            None => (
                crate::replace_log::begin(self, &ev, "replace"),
                self.repl_context.last().cloned().unwrap_or_default(),
            ),
        };
        // What replacement effects do is part of the event they modify: no trigger check
        // happens in the middle (see `trigger_timing`).
        let entering = self.entering.len();
        let out = self.atomically(|g| g.replace_rec(ev, applied, 0, Stage::All, snap, None));
        self.entering.truncate(entering);
        let out: Vec<ReplEvent> = out.into_iter().map(|(e, _)| e).collect();
        crate::replace_log::end(self, log, &out);
        out
    }

    /// [`Game::replace`] for a part of an event, to which `applied` have been applied before:
    /// each event it becomes, with the effects applied (or declined) on the way to it (CR
    /// 614.5).
    pub(crate) fn replace_noting_applied(
        &mut self,
        ev: ReplEvent,
        applied: Option<Vec<ReplKey>>,
    ) -> Vec<(ReplEvent, Vec<ReplKey>)> {
        let applied = applied.or_else(|| self.repl_context.last().cloned());
        let log = crate::replace_log::begin(self, &ev, "replace");
        let out = self.atomically(|g| {
            g.replace_rec(ev, applied.unwrap_or_default(), 0, Stage::All, None, None)
        });
        let events: Vec<ReplEvent> = out.iter().map(|(e, _)| e.clone()).collect();
        crate::replace_log::end(self, log, &events);
        out
    }

    /// [`Game::replace`] for a later kind of the tokens one instruction creates for one
    /// player ("For each creature target player controls, create a token that's a copy of
    /// that creature.", Clone Legion), when `earlier` are the creation events of the earlier
    /// kinds and the events they became: the tokens are one creation (register
    /// `for-each-tokens-counters-life-one-event`; engine-gaps GI08), but the pipeline's
    /// creation event carries one kind, so each kind is replaced on its own. An effect that
    /// adds a fixed number of tokens to the creation ("those tokens plus an additional Food
    /// token", Peregrin Took; "If one or more artifact tokens would be created ..., those
    /// tokens plus an additional 1/1 colorless Thopter ...", Stridehangar Automaton; "that
    /// many plus one") gets one opportunity for all of them (CR 614.5): one that could
    /// apply to an earlier kind, or to what an earlier kind became (the Food Peregrin Took
    /// added is an artifact token), doesn't apply to this kind again. Effects whose result
    /// for the whole creation is their result for each kind together (doubling, "that
    /// many" more, changing what the tokens are) still apply to each kind, with the choices
    /// made for the creation ([`Game::creation_choices`]).
    pub(crate) fn replace_later_token_kind(
        &mut self,
        ev: ReplEvent,
        earlier: &[ReplEvent],
    ) -> Vec<ReplEvent> {
        let mut applied: Vec<ReplKey> = self.repl_context.last().cloned().unwrap_or_default();
        if self.dirty {
            self.recompute();
        }
        for e in earlier {
            let adders: Vec<ReplKey> = self
                .replacement_candidates(e, &applied, CandScope::All)
                .into_iter()
                .filter(|c| adds_a_number(&c.def))
                .map(|c| c.key)
                .collect();
            applied.extend(adders);
        }
        let log = crate::replace_log::begin(self, &ev, "later_tokens");
        let out = self.atomically(|g| g.replace_rec(ev, applied, 0, Stage::All, None, None));
        let out: Vec<ReplEvent> = out.into_iter().map(|(e, _)| e).collect();
        crate::replace_log::end(self, log, &out);
        out
    }

    /// Whether the effect applied as `key` is one that adds a number of tokens to a creation
    /// ([`adds_a_number`]).
    fn adds_a_number_of_tokens(&self, key: ReplKey) -> bool {
        match key {
            ReplKey::Static(source, uid) => {
                let batch = self.zones.batch_statics.iter();
                batch
                    .flat_map(|b| b.replacements.iter())
                    .chain(self.statics.replacements.iter())
                    .any(|r| r.0 == source && r.3.uid == uid && adds_a_number(&r.4))
            }
            ReplKey::Instance(i) => self
                .replacements
                .iter()
                .any(|r| r.id == i && adds_a_number(&r.def)),
            ReplKey::Player(..) => false,
        }
    }

    /// The replacement effects that would modify how the object `m` moving onto the
    /// battlefield enters, determined now from it as it would exist there (CR 614.12):
    /// for each of several objects entering at the same time, taken as that event is
    /// proposed, before any of their effects is applied (`Game::move_objects`; see
    /// [`Game::replace_entering`] and `entry_replacement_order.rs`).
    /// `changed`: the control-changing effects already applied to it
    /// ([`Game::replace_entering_controller`]).
    pub(crate) fn entry_snapshot(
        &mut self,
        m: &MoveEv,
        changed: Option<&ControllerChanged>,
    ) -> Rc<EntrySnapshot> {
        let applied: Vec<ReplKey> = match changed {
            Some(c) => c.applied.clone(),
            None => self.repl_context.last().cloned().unwrap_or_default(),
        };
        let ev = ReplEvent::Move(m.clone());
        let cands = self.with_hypothetical_entry(m, |g| {
            g.replacement_candidates(&ev, &applied, CandScope::EntryOnly)
        });
        Rc::new(EntrySnapshot {
            obj: m.obj,
            copy_of: m.etb.copy_of,
            controller: self.entering_controller(m),
            face: m.etb.face,
            transformed: m.etb.transformed,
            face_down: m.etb.face_down,
            cands,
        })
    }

    /// Whether an effect that replaces the entering of `obj` ("... instead") is being
    /// applied: `obj` may be a token that isn't anywhere yet.
    pub(crate) fn entry_being_replaced(&self, obj: ObjectId) -> bool {
        self.zones
            .recording_entry
            .as_ref()
            .is_some_and(|r| r.instead && r.entering == obj)
    }

    /// Runs only self-replacement effects on an event that can't happen (CR 614.17c).
    pub fn replace_self_only(&mut self, ev: ReplEvent) -> Vec<ReplEvent> {
        let applied: Vec<ReplKey> = self.repl_context.last().cloned().unwrap_or_default();
        let log = crate::replace_log::begin(self, &ev, "self_only");
        let out = self.replace_rec(ev, applied, 0, Stage::SelfOnly, None, None);
        let out: Vec<ReplEvent> = out.into_iter().map(|(e, _)| e).collect();
        crate::replace_log::end(self, log, &out);
        out
    }

    /// Goes on replacing `ev`, part of the damage dealt at the same time, to which `applied`
    /// have been applied in `depth` steps (`damage_together.rs`).
    pub(crate) fn replace_damage_part(
        &mut self,
        ev: ReplEvent,
        applied: Vec<ReplKey>,
        depth: u32,
        parts_of: Option<PartsOf>,
    ) -> Vec<(ReplEvent, Vec<ReplKey>)> {
        self.replace_rec(ev, applied, depth, Stage::All, None, parts_of)
    }

    /// `parts_of`: an ability one part of which was applied to the event this one modified,
    /// whose other parts apply next (see below).
    ///
    /// Each step applies (or declines) one effect not yet applied to the event or the
    /// events it became (`applied`, CR 614.5), and the process is repeated "until there are
    /// no more left to apply" (CR 616.1f), however many there are (34 Hardened Scales). A
    /// step that yields one event goes on in this loop, so a long chain takes no stack;
    /// `depth`, the number of steps so far, stops only a loop ([`MAX_REPLACEMENT_STEPS`]).
    ///
    /// Returns the events that happen, each with the effects applied (or declined) on the
    /// way to it.
    fn replace_rec(
        &mut self,
        mut ev: ReplEvent,
        mut applied: Vec<ReplKey>,
        mut depth: u32,
        stage: Stage,
        mut snap: Option<Rc<EntrySnapshot>>,
        mut parts_of: Option<PartsOf>,
    ) -> Vec<(ReplEvent, Vec<ReplKey>)> {
        loop {
            if depth > MAX_REPLACEMENT_STEPS {
                return vec![(ev, applied)];
            }
            // (A creation that has made all the tokens it can.)
            if matches!(ev, ReplEvent::CreateTokens { .. })
                && self.creation_choices.made >= crate::token_limit::MAX_TOKENS
            {
                return vec![];
            }
            if self.dirty {
                self.recompute();
            }
            // The effects on the counters an entering permanent is given (`entering_counters.rs`).
            let mut counter_effects = None;
            let mut cands = match &ev {
                // CR 614.12: which effects modify how a permanent enters, and how, is
                // determined from the permanent as it would exist on the battlefield.
                ReplEvent::Move(m) if m.to == Zone::Battlefield => {
                    let m = m.clone();
                    let ev2 = ev.clone();
                    // An event that was to put it elsewhere puts it onto the battlefield
                    // instead (Loxodon Smiter, discarded): it's entering from here on.
                    if !self.entering.contains(&m.obj) {
                        self.entering.push(m.obj);
                    }
                    let controller = self.entering_controller(&m);
                    let (mut entry, as_it_would_exist, still_applying, counters) = self
                        .with_hypothetical_entry(&m, |g| {
                            let entry =
                                g.replacement_candidates(&ev2, &applied, CandScope::EntryOnly);
                            // Effects that applied to the permanent at an earlier step (as the
                            // event was proposed, or after another one made them applicable)
                            // still apply, whatever happens to what generated them (what the
                            // effects have players do is done only once all are applied, see
                            // `entry_actions.rs`). But each must still apply to the permanent as
                            // it would now exist (CR 614.12, 616.1f). See [`EntrySnapshot`].
                            let still_applying: Vec<Candidate> = match snap.as_deref() {
                                Some(sn) if sn.enters_the_same_way(&m, controller) => sn
                                    .cands
                                    .iter()
                                    .filter(|c| {
                                        !applied.contains(&c.key)
                                            && !entry.iter().any(|e| e.key == c.key)
                                            && g.still_modifies(c, &ev2)
                                    })
                                    .cloned()
                                    .collect(),
                                _ => Vec::new(),
                            };
                            let counters = g.entry_counter_effects(&m, &applied);
                            let chars = Box::new(g.obj(m.obj).chars.clone());
                            (entry, chars, still_applying, counters)
                        });
                    counter_effects = (stage == Stage::All).then_some(counters);
                    // The others are checked where the object is ("and it wasn't cast": it's on
                    // the stack), but what they say of the permanent ("if a nontoken creature
                    // would enter", Containment Priest) is checked against the permanent as it
                    // would exist on the battlefield (CR 614.12; Containment Priest's ruling:
                    // a noncreature card entering as a creature is exiled).
                    let outer = self.entering_chars.replace((m.obj, as_it_would_exist));
                    let mut v = self.replacement_candidates(&ev, &applied, CandScope::NotEntry);
                    self.entering_chars = outer;
                    // The entering object's own conditional entry replacements ("If ~ would
                    // enter and it wasn't cast, exile it instead") apply only if it would have
                    // that ability on the battlefield (CR 614.12: not under Humility, Primeval
                    // Spawn's ruling).
                    let own_where = |c: &Candidate| {
                        matches!(c.key, ReplKey::Static(s, _) if s == m.obj)
                            && matches!(c.def.event, ReplacementEvent::Where { .. })
                    };
                    if v.iter().any(own_where) {
                        let key = |d: &ReplacementDef| serde_json::to_string(d).unwrap_or_default();
                        let kept: Vec<String> = self.with_hypothetical_entry(&m, |g| {
                            g.obj(m.obj)
                                .chars
                                .abilities
                                .iter()
                                .filter_map(|a| match &a.kind {
                                    AbilityKind::Static(s) => match &s.effect {
                                        StaticEffect::Replacement(d) => Some(key(d)),
                                        _ => None,
                                    },
                                    _ => None,
                                })
                                .collect()
                        });
                        v.retain(|c| !own_where(c) || kept.contains(&key(&c.def)));
                    }
                    // They're added back, and with the effects that apply now (one that another
                    // effect already applied made applicable, CR 616.2: Master Biomancer's "as
                    // a Mutant" making Metallic Mimic naming Mutant apply) they're kept for the
                    // next steps. Once a copy, control, back-face or face-down effect has
                    // changed how the permanent enters, those kept are the ones that apply
                    // now (Clone entering as a Rescuer Sphinx that returns Grumgully keeps
                    // Grumgully's counter as a Sphinx; `entry-effects-of-a-leaving-source`).
                    entry.extend(still_applying);
                    snap = Some(Rc::new(EntrySnapshot {
                        obj: m.obj,
                        copy_of: m.etb.copy_of,
                        controller,
                        face: m.etb.face,
                        transformed: m.etb.transformed,
                        face_down: m.etb.face_down,
                        cands: entry.clone(),
                    }));
                    v.extend(entry);
                    v
                }
                _ => self.replacement_candidates(&ev, &applied, CandScope::All),
            };
            if stage == Stage::SelfOnly {
                cands.retain(|c| c.def.self_replacement);
            }
            self.retain_applicable(&mut cands, &ev);
            cands.retain(|c| {
                let mut ctx = Ctx::new(c.source, c.controller);
                ctx.link = c.link;
                !crate::search_rules::forbidden_replacement(self, &c.def, &ctx)
            });
            if let ReplEvent::LoseLife { player, amount, .. } = &ev {
                cands.retain(|c| self.applies_to_life_lost(c, *player, *amount));
            }
            // The rules' own "enters with counters" effects (loyalty, lore) are listed first
            // among those of the permanent's entry, and the effects that modify how many
            // counters are put last: a default answer applies every "enters with" effect
            // before any of those.
            let mut cant_be_put = Vec::new();
            if let Some(c) = counter_effects {
                let at = cands
                    .iter()
                    .position(|c| matches!(c.def.event, ReplacementEvent::EntersBattlefield(_)))
                    .unwrap_or(cands.len());
                cands.splice(at..at, c.intrinsic);
                cands.extend(c.modifiers);
                cant_be_put = c.cant_be_put;
            }
            if cands.is_empty() {
                if let (ReplEvent::Move(m), Stage::All) = (&mut ev, stage) {
                    if m.to == Zone::Battlefield {
                        self.settle_entering_counters(m, &cant_be_put);
                    }
                }
                if let ReplEvent::CreateTokens { count, .. } = &mut ev {
                    let made = &mut self.creation_choices.made;
                    *count = crate::token_limit::within_limit(made, *count);
                }
                if crate::damage_together::moved(self, &ev) {
                    crate::damage_together::park(self, ev, applied, depth, parts_of);
                    return vec![];
                }
                return vec![(ev, applied)];
            }
            // CR 616.1a–e: self-replacement, then control, then copy, then back-face, then any
            // (a "can't" effect before all but self-replacement effects, CR 614.17c).
            let min_class = cands.iter().map(|c| c.class).min().unwrap();
            if stage == Stage::Controller && min_class > CONTROL_CLASS {
                return vec![(ev, applied)];
            }
            cands.retain(|c| c.class == min_class);
            // "Can't" effects aren't replacement effects to choose among (CR 614.17): any one
            // of them stops the event.
            if min_class == CANT_CLASS {
                cands.truncate(1);
            }
            // Damage dealt at the same time as other damage: an effect may be for all of it
            // (`damage_together.rs`).
            let offered = crate::damage_together::offer(self, &ev, &applied, &mut cands);
            let Some(others) = offered else {
                crate::damage_together::park(self, ev, applied, depth, parts_of);
                return vec![];
            };
            let own = cands.len() - others.len();
            // CR 733.3: a process that would repeat forever because a player keeps choosing
            // the effect that puts the card back into its library, not the one that puts it
            // elsewhere (Helm of Obedience, Leyline of the Void and Darksteel Colossus):
            // that player must make the other choice (`kw/mill_until.rs`).
            let returns = |c: &Candidate| {
                matches!(
                    &c.def.action,
                    ReplacementAction::MoveInstead(d) | ReplacementAction::RevealAndMoveInstead(d)
                        if d.zone == ZoneKind::Library
                )
            };
            let mut return_is_a_choice = None;
            let mut no_return = None;
            if let ReplEvent::Move(m) = &ev {
                let away = |c: &Candidate| {
                    !c.def.optional
                        && matches!(
                            &c.def.action,
                            ReplacementAction::MoveInstead(d) if d.zone != ZoneKind::Library
                        )
                };
                if cands.iter().any(returns) && cands.iter().any(away) {
                    self.library_return_was_a_choice = true;
                    return_is_a_choice = Some(m.obj);
                    if self.must_not_return_to_library {
                        no_return = Some(NoReturn::MillUntil);
                    } else if crate::repeat_process::must_leave(self, m.obj) {
                        // Or a process that repeats itself (`repeat_process.rs`: Grindstone).
                        no_return = Some(NoReturn::RepeatedProcess);
                    }
                    if no_return.is_some() {
                        cands.retain(|c| !returns(c));
                    }
                }
            }
            // A spell leaving the stack (countered, resolving, returned) lists its own
            // effects first (flashback's "exile this card instead of putting it anywhere
            // else", Nexus of Fate's), so a default answer applies the card's own effect, as
            // between rebound or buyback and another effect
            // (`keyword_impls::choose_resolved_spell_destination`; register
            // `default-first-listed-choice`). The effects that modify how many counters are
            // put (its own compleated among them) stay last, as they were found.
            if let ReplEvent::Move(m) = &ev {
                if self.obj(m.obj).zone == Zone::Stack {
                    cands.sort_by_key(|c| {
                        c.source != Some(m.obj)
                            || crate::entering_counters::modifies_counters(&c.def)
                    });
                }
            }
            let chooser = self.affected_player(&ev);
            // (Once a part of an ability is applied, the others follow before any other effect
            // is chosen.)
            let options_of = one_option_each(&cands);
            // The effect a resolving spell's controller has already chosen for its move.
            let chosen = match &ev {
                ReplEvent::Move(m) => self
                    .chosen_for_resolved_spell
                    .take_if(|(spell, _)| *spell == m.obj),
                _ => None,
            };
            let definition = |c: &Candidate| serde_json::to_string(&c.def).unwrap_or_default();
            let next_part = parts_of.as_ref().and_then(|p| {
                cands[..own].iter().position(|c| {
                    ability_of(c).as_ref() == Some(&p.ability)
                        && !p.applied.contains(&definition(c))
                })
            });
            let mut asked = false;
            let mut chosen_before = false;
            let pick = if let Some(i) = next_part {
                i
            } else if options_of.len() == 1 {
                0
            } else {
                let shown: Vec<Candidate> = options_of.iter().map(|i| cands[*i].clone()).collect();
                let keys: Vec<ReplKey> = shown.iter().map(|c| c.key).collect();
                // One choice for all the tokens of a creation.
                let creation = matches!(ev, ReplEvent::CreateTokens { .. });
                let made = self
                    .creation_choices
                    .first_of(&keys)
                    .filter(|_| creation)
                    .and_then(|first| keys.iter().position(|k| *k == first));
                let before = chosen.and_then(|(_, c)| keys.iter().position(|k| *k == c));
                chosen_before = before.is_some();
                let made = made.or(before);
                let options = self.replacement_options(&shown);
                let n = options.len();
                // CR 733.3: applying the others would keep a loop going.
                let open = crate::followup_loops::open_answers(self, chooser, &options, n)
                    .unwrap_or_else(|| (0..n).collect());
                let picked = if let [only] = open[..] {
                    only
                } else if let Some(i) = made {
                    asked = true;
                    i
                } else {
                    asked = true;
                    let options = open.iter().map(|i| options[*i].clone()).collect();
                    match self.ask(chooser, Decision::ChooseReplacement { options }) {
                        Answer::Index(i) if i < open.len() => open[i],
                        _ => open[0],
                    }
                };
                if creation && made.is_none() {
                    let first = keys[picked];
                    self.creation_choices.first.push((keys, first));
                }
                crate::followup_loops::chose(self, chooser, &options, n, picked);
                options_of[picked]
            };
            // Of an "enter as a copy ..., except ..." ability's parts, its exceptions first
            // (see `is_copy_rider`).
            let pick = match ability_of(&cands[pick]) {
                a @ Some(_) if !is_copy_rider(&cands[pick].def.action) => cands
                    .iter()
                    .position(|c| is_copy_rider(&c.def.action) && ability_of(c) == a)
                    .unwrap_or(pick),
                _ => pick,
            };
            let now = crate::damage_together::picked(self, &ev, &cands, pick, others);
            if crate::replace_log::enabled() {
                self.log_step(&ev, (&cands, own), chooser, pick, asked, no_return);
                if chosen_before {
                    crate::replace_log::chosen_before();
                }
            }
            if !now {
                // (An effect on other damage comes first.)
                crate::replace_log::declined();
                continue;
            }
            cands.truncate(own);
            let mut cand = cands.swap_remove(pick);
            if let Some(card) = return_is_a_choice {
                crate::repeat_process::chose(self, card, returns(&cand));
            }
            // The ability whose other parts are applied next: this one's, or the one whose
            // parts were waiting for a choice of an earlier class (CR 616.1a–d).
            let ability = ability_of(&cand);
            let more = ability.is_some() && cands.iter().any(|c| ability_of(c) == ability);
            parts_of = match ability {
                Some(ability) if more => {
                    let mut applied = match parts_of {
                        Some(p) if next_part.is_some() => p.applied,
                        _ => Vec::new(),
                    };
                    applied.push(definition(&cand));
                    Some(PartsOf { ability, applied })
                }
                _ if next_part.is_none() => parts_of,
                _ => None,
            };
            applied.push(cand.key);
            // Optional ("you may") replacements.
            if cand.def.optional {
                let who = cand.controller;
                // The card an event moves is named when the deciding player may see it: the
                // choice can depend on it (Library of Leng: "You can look at a randomly
                // discarded card before deciding where it goes.").
                let about = match &ev {
                    // (A face-down permanent has no name to show.)
                    ReplEvent::Move(m)
                        if crate::player_control::can_see(self, who, m.obj)
                            && !self.obj(m.obj).chars.name.is_empty() =>
                    {
                        format!(" ({})", self.obj(m.obj).chars.name)
                    }
                    _ => String::new(),
                };
                // One choice for all the tokens of a creation, and for all the damage dealt to
                // one recipient at the same time.
                let creation = matches!(ev, ReplEvent::CreateTokens { .. });
                let made = if creation {
                    self.creation_choices.of(cand.key).apply
                } else {
                    crate::damage_together::answered(self, &cand, &ev)
                };
                let apply = made.unwrap_or_else(|| {
                    let prompt = format!("Apply: {}?{about}", cand.text);
                    self.ask_yes_no(who, cand.source, &prompt, true)
                });
                if creation {
                    self.creation_choices.of(cand.key).apply = Some(apply);
                } else if made.is_none() {
                    crate::damage_together::note_answer(self, &cand, &ev, apply);
                }
                if !apply {
                    crate::replace_log::declined();
                    depth += 1;
                    parts_of = None;
                    continue;
                }
            }
            let mut results = match ev {
                ReplEvent::Move(m) if crate::entering_counters::modifies_counters(&cand.def) => {
                    let ev = ReplEvent::Move(m.clone());
                    self.use_up(&cand, &ev, false);
                    vec![ReplEvent::Move(self.modify_entering_counters(&cand, m))]
                }
                ev => {
                    if let ReplEvent::Move(m) = &ev {
                        self.choose_entering_lore(&mut cand, m);
                    }
                    self.modify_counters_together(&cand, ev, &applied)
                }
            };
            if let ReplKey::Static(src, uid) = cand.key {
                crate::structure::record_replacement(self, src, uid);
            }
            // CR 801.13a: the parts of the modified event that would have a spell or ability
            // affect objects or players outside its controller's range of influence do nothing.
            results.retain(|r| crate::multiplayer::range::replaced_event_in_range(self, r));
            depth += 1;
            if results.len() == 1 {
                ev = results.remove(0);
                continue;
            }
            let mut out: Vec<(ReplEvent, Vec<ReplKey>)> = Vec::new();
            for r in results {
                let mut applied = applied.clone();
                // The kinds of tokens an effect makes of one creation are still one creation:
                // an effect that adds a number of tokens and was applied to an earlier kind
                // has had its opportunity to affect it (CR 614.5; register
                // `for-each-tokens-counters-life-one-event`).
                if matches!(r, ReplEvent::CreateTokens { .. }) {
                    for key in out.iter().flat_map(|(_, keys)| keys) {
                        if !applied.contains(key) && self.adds_a_number_of_tokens(*key) {
                            applied.push(*key);
                        }
                    }
                }
                out.extend(self.replace_rec(
                    r,
                    applied,
                    depth,
                    stage,
                    snap.clone(),
                    parts_of.clone(),
                ));
            }
            return out;
        }
    }

    /// Whether an effect that matches the event of `player`'s losing `amount` life applies to
    /// it. "Damage that would reduce your life total to less than N reduces it to N instead"
    /// does only to a life loss that would (CR 614.1a): one that doesn't isn't offered among
    /// the effects to apply (CR 616.1). "Damage doesn't cause you to lose life" (Archon of
    /// Coronation) isn't about the life total, which the damage dealt to a teammate changes
    /// too: that causes the teammate to lose life (CR 810.9).
    fn applies_to_life_lost(&self, c: &Candidate, player: PlayerId, amount: u32) -> bool {
        let mut ctx = Ctx::new(c.source, c.controller);
        ctx.link = c.link;
        match (&c.def.event, &c.def.action) {
            (ReplacementEvent::LifeReducedTo { .. }, _) => true,
            _ if self.event_life.reductions_only => false,
            (_, ReplacementAction::LifeFloor(v)) => {
                let floor = self.eval_value(v, &ctx) as i32;
                self.life_floor_reduces(player, amount, floor)
            }
            (ReplacementEvent::LifeLossFromDamage(whose), _) => {
                self.player_filter_matches(whose, player, &ctx)
            }
            _ => true,
        }
    }

    /// Whether losing `amount` life would reduce `p`'s life total to less than `floor`
    /// from `floor` or more ("damage that would reduce your life total to less than N"; a
    /// player with less than N life loses life normally).
    fn life_floor_reduces(&self, p: PlayerId, amount: u32, floor: i32) -> bool {
        let life = self.life_before_damage(p);
        life >= floor && life.saturating_sub(signed(amount)) < floor
    }

    /// `p`'s life total before the damage dealt to them in an event has them lose life, for an
    /// effect on that: the life the event gains counts (register
    /// `life-floor-counts-life-gained-in-the-same-damage-event`), but not what else it has them
    /// lose ("Worship does not prevent loss of life, so loss of life bypasses Worship.").
    fn life_before_damage(&self, p: PlayerId) -> i32 {
        self.life_with_rest_of_event(p, |e| {
            !matches!(
                e,
                ReplEvent::LoseLife {
                    from_damage: false,
                    ..
                }
            )
        })
    }

    /// Notes a step of the pipeline in the replacement log (`replace_log`). Of `cands`, all but
    /// the first `own` are effects on other damage.
    fn log_step(
        &self,
        ev: &ReplEvent,
        (cands, own): (&[Candidate], usize),
        chooser: PlayerId,
        pick: usize,
        asked: bool,
        no_return: Option<NoReturn>,
    ) {
        let shown = cands
            .iter()
            .enumerate()
            .map(|(i, c)| crate::replace_log::CandSnap {
                on_other_damage: i >= own,
                ..c.logged()
            })
            .collect();
        crate::replace_log::step(self, ev, shown, chooser, pick, asked, no_return);
    }

    /// The options of a choice among replacement effects (CR 616.1): their texts.
    fn replacement_options(&self, cands: &[Candidate]) -> Vec<String> {
        let texts = cands.iter().map(|c| (&*c.text, c.source, c.controller));
        crate::prompts::told_apart(&texts.collect::<Vec<_>>())
    }

    /// The replacement effects that would apply to the proposed event `ev` (without applying
    /// any), as the options of a choice among them (CR 616.1), e.g. to offer them alongside a
    /// replacement effect that's applied outside the pipeline: what identifies each, and its
    /// text.
    pub fn applicable_replacements(&mut self, ev: &ReplEvent) -> Vec<(ReplKey, String)> {
        if self.dirty {
            self.recompute();
        }
        let applied: Vec<ReplKey> = self.repl_context.last().cloned().unwrap_or_default();
        let mut cands = self.replacement_candidates(ev, &applied, CandScope::All);
        self.retain_applicable(&mut cands, ev);
        let options = one_option_each(&cands).into_iter();
        let shown: Vec<Candidate> = options.map(|i| cands[i].clone()).collect();
        let keys = shown.iter().map(|c| c.key);
        keys.zip(self.replacement_options(&shown)).collect()
    }

    /// Whether an effect applies to `player`'s losing `amount` life besides those that look at
    /// what the event it's part of does to their life total ("If your life total would be
    /// reduced to 0 or less", "damage that would reduce your life total to less than 1").
    pub(crate) fn other_effects_on_life_lost(
        &self,
        player: PlayerId,
        amount: u32,
        from_damage: bool,
    ) -> bool {
        let applied: Vec<ReplKey> = self.repl_context.last().cloned().unwrap_or_default();
        let loss = ReplEvent::LoseLife {
            player,
            amount,
            from_damage,
        };
        self.replacement_candidates(&loss, &applied, CandScope::All)
            .iter()
            .any(|c| {
                !matches!(c.def.event, ReplacementEvent::LifeReducedTo { .. })
                    && !matches!(c.def.action, ReplacementAction::LifeFloor(_))
                    && self.applies_to_life_lost(c, player, amount)
            })
    }

    /// Whether an effect that applies if a life total would be reduced to some number applies
    /// to the loss of life `e` ("If your life total would be reduced to 0 or less"), to which
    /// `applied` have been applied.
    pub(crate) fn reduction_is_replaced(&self, e: &ReplEvent, applied: &[ReplKey]) -> bool {
        self.replacement_candidates(e, applied, CandScope::All)
            .iter()
            .any(|c| matches!(c.def.event, ReplacementEvent::LifeReducedTo { .. }))
    }

    /// Whether the proposed event can't happen: a mandatory replacement effect that applies
    /// to it prevents it ("~ can't have counters put on it", CR 113.6i, 614.1). Used to
    /// tell whether a player "can" do something before offering it.
    pub fn would_be_prevented(&self, ev: &ReplEvent) -> bool {
        let applied: Vec<ReplKey> = self.repl_context.last().cloned().unwrap_or_default();
        self.replacement_candidates(ev, &applied, CandScope::All)
            .iter()
            .any(|c| matches!(c.def.action, ReplacementAction::Prevent) && !c.def.optional)
    }

    /// The player who chooses among replacement effects for an event (CR 616.1).
    pub(crate) fn affected_player(&self, ev: &ReplEvent) -> PlayerId {
        match ev {
            // A permanent entering the battlefield: the player it would enter under the
            // control of, as the effects applied so far have it (CR 614.12). After a
            // control-changing effect (CR 616.1b), the new would-be controller makes the
            // next choice (Gather Specimens' ruling), not the controller of the spell
            // (`entering-would-be-controller-chooses`).
            ReplEvent::Move(m) if m.to == Zone::Battlefield => self.entering_controller(m),
            ReplEvent::Move(m) => {
                let o = self.obj(m.obj);
                match o.zone {
                    Zone::Battlefield | Zone::Stack => o.controller,
                    _ => o.owner,
                }
            }
            ReplEvent::Damage { target, .. } => match target {
                Entity::Player(p) => *p,
                Entity::Object(o) => self.obj(*o).controller,
            },
            ReplEvent::Draw { player }
            | ReplEvent::GainLife { player, .. }
            | ReplEvent::LoseLife { player, .. }
            | ReplEvent::LoseGame { player } => *player,
            ReplEvent::AddCounters { target, .. }
            | ReplEvent::AddCountersTogether { target, .. } => match target {
                Entity::Player(p) => *p,
                Entity::Object(o) => self.obj(*o).controller,
            },
            ReplEvent::CreateTokens { controller, .. } => *controller,
            ReplEvent::Destroy { obj, .. } => self.obj(*obj).controller,
            ReplEvent::Action { player, .. } => *player,
        }
    }

    /// Whether `key` is a keyword's prevention of the damage `ev` (protection, CR 702.16e).
    pub(crate) fn is_keyword_prevention(&self, key: ReplKey, ev: &ReplEvent) -> bool {
        let ReplEvent::Damage { source, target, .. } = ev else {
            return false;
        };
        crate::kw::damage_prevention(self, *source, *target)
            .into_iter()
            .any(|s| match s.holder {
                Entity::Object(o) => key == ReplKey::Static(o, s.id),
                Entity::Player(p) => key == ReplKey::Player(p, s.id),
            })
    }

    /// The replacement and prevention effects that could apply to a damage event now, for
    /// the combat export (`combat_export`): each with an identity, whether it's a keyword's
    /// prevention (protection, CR 702.16e), its definition, and for a resolved effect its
    /// remaining uses and prevention shield amount.
    pub(crate) fn damage_effects_for(&self, ev: &ReplEvent) -> Vec<DamageEffect> {
        self.replacement_candidates(ev, &[], CandScope::All)
            .into_iter()
            // CR 801.13: as `replace` does, not effects that would affect objects or players
            // outside their controller's range of influence.
            .filter(|c| {
                crate::multiplayer::range::replacement_in_range(
                    self,
                    c.controller,
                    c.source,
                    &c.def,
                    ev,
                )
            })
            .map(|c| {
                let inst = c
                    .instance
                    .and_then(|id| self.replacements.iter().find(|r| r.id == id));
                DamageEffect {
                    key: format!("{:?}", c.key),
                    keyword_prevention: self.is_keyword_prevention(c.key, ev),
                    def: c.def,
                    uses: inst.and_then(|i| i.uses),
                    remaining: inst.and_then(|i| i.remaining),
                }
            })
            .collect()
    }

    /// Whether any replacement or prevention effect could apply to the event now (for the
    /// combat export, `combat_export`).
    pub(crate) fn has_replacement_for(&self, ev: &ReplEvent) -> bool {
        !self
            .replacement_candidates(ev, &[], CandScope::All)
            .is_empty()
    }

    pub(crate) fn replacement_candidates(
        &self,
        ev: &ReplEvent,
        applied: &[ReplKey],
        scope: CandScope,
    ) -> Vec<Candidate> {
        let mut out = Vec::new();
        // An entering event, possibly with a condition ("If ~ would enter and it wasn't
        // cast", `ReplacementEvent::Where`): the entering object's own applies too.
        fn entry(e: &ReplacementEvent) -> Option<&Filter> {
            match e {
                ReplacementEvent::EntersBattlefield(f) => Some(f),
                ReplacementEvent::Where { event, .. } => entry(event),
                _ => None,
            }
        }
        let in_scope = |d: &ReplacementDef| match scope {
            CandScope::All => true,
            CandScope::EntryOnly => matches!(d.event, ReplacementEvent::EntersBattlefield(_)),
            CandScope::NotEntry => !matches!(d.event, ReplacementEvent::EntersBattlefield(_)),
        };
        // Static abilities of objects (CR 614.12: include the entering object's own
        // abilities for ETB replacements). CR 614.4: to the events of a simultaneous batch,
        // the ones that existed as it was proposed (`ZoneState::batch_statics`), "you" being
        // who controlled their source then (CR 109.5), whatever an earlier event's
        // replacement has moved or changed since: Kalitas, Traitor of Ghet dying with
        // another, the first one's "instead exile that card and create a 2/2 black Zombie
        // creature token" carried out, still replaces the creatures dying at the same time,
        // and a Grumgully, the Generous controlled because of a Sower of Temptation dying
        // with them still gives the Zombie its counter. Not one whose source an earlier
        // event's replacement put onto the battlefield (or gave the ability), save the
        // event's own object's abilities (CR 614.12, below).
        let own = match ev {
            ReplEvent::Move(m) => Some(m.obj),
            ReplEvent::AddCounters {
                target: Entity::Object(t),
                ..
            }
            | ReplEvent::AddCountersTogether {
                target: Entity::Object(t),
                ..
            } => Some(*t),
            _ => None,
        };
        let batch = self.zones.batch_statics.as_ref();
        let existed = batch.map_or(&self.statics.replacements, |b| &b.replacements);
        let its_own = self.statics.replacements.iter().filter(|r| {
            batch.is_some()
                && Some(r.0) == own
                && !existed.iter().any(|b| b.0 == r.0 && b.3.uid == r.3.uid)
        });
        let mut sources: Vec<(ObjectId, PlayerId, Ability, ReplacementDef)> = existed
            .iter()
            .chain(its_own)
            .map(|(s, c, _, a, d)| (*s, *c, a.clone(), d.clone()))
            .collect();
        if let ReplEvent::Move(m) = ev {
            if m.to == Zone::Battlefield {
                let o = self.obj(m.obj);
                // CR 614.12, 707.9: once it's entering as a copy, the copied object's
                // "as this enters" / "enters with" abilities apply instead of its own.
                // A card entering with another face up (a modal DFC's back face played
                // as a land, or entering transformed) has that face's abilities.
                // Looking for the effects that modify how it enters, it's on the
                // battlefield as it would exist there (`with_hypothetical_entry`: the
                // copy effect and face it enters with, and "continuous effects that
                // already exist and would apply to the permanent", CR 614.12): it has
                // its abilities as computed there, those effects grant included (a
                // Clone entering as a copy under Rhythm of the Wild has riot).
                let as_it_would_exist =
                    scope == CandScope::EntryOnly && o.zone == Zone::Battlefield;
                let face = if m.etb.transformed {
                    Some(FaceState::Back)
                } else {
                    m.etb.face
                };
                let face_chars = match (face, &o.card) {
                    (Some(f), Some(card)) if f != o.face => Some(card.characteristics(f)),
                    _ => None,
                };
                let chars = match (m.etb.copy_of, &face_chars) {
                    _ if as_it_would_exist => None,
                    (Some(c), _) => Some(m.etb.copied_values(self, c)),
                    (None, Some(fc)) => Some(fc),
                    (None, None) => None,
                };
                // Copiable values and face characteristics hold keywords unexpanded: the
                // "enters with" abilities a keyword stands for (vanishing, modular, ...)
                // apply too (CR 702.63a, 707.2).
                let derived: Vec<Ability> = chars
                    .map(|c| {
                        crate::keyword_impls::derived_by_keyword(c)
                            .into_iter()
                            .map(|(_, a)| a)
                            .collect()
                    })
                    .unwrap_or_default();
                // The abilities it will have through the copy effect are the copied ones,
                // with the links they have on the copy (CR 607.5, 707.7): what their
                // "as this enters" effects note and choose is for the abilities linked to
                // them there.
                let copied: Vec<Ability>;
                let abilities = match (m.etb.copy_of, m.etb.copy_effect, chars) {
                    (Some(_), Some(eid), Some(c)) => {
                        copied = c
                            .abilities
                            .iter()
                            .map(|a| crate::layers::copied_ability(a, eid))
                            .collect();
                        &copied
                    }
                    _ => chars.map_or(&o.chars.abilities, |c| &c.abilities),
                };
                // Those it would have on the battlefield with the text box it's to exchange its
                // own for ("If ~ would enter and it wasn't cast, exile it instead", Primeval
                // Spawn's, taken by Deadpool, Trading Card; CR 616.2).
                let exchanged: &[Ability] = match &self.entering_chars {
                    Some((o, c))
                        if *o == m.obj
                            && scope == CandScope::NotEntry
                            && crate::text_change::exchanges_text(m) =>
                    {
                        &c.abilities
                    }
                    _ => &[],
                };
                let entering_ctx = Ctx::new(Some(m.obj), self.entering_controller(m));
                for a in abilities.iter().chain(derived.iter()).chain(exchanged) {
                    if let AbilityKind::Static(s) = &a.kind {
                        // A conditional one ("If you attacked this turn, you may have ~
                        // enter as a copy ...") applies only if its condition is true as
                        // the permanent enters.
                        if s.condition
                            .as_ref()
                            .is_some_and(|c| !self.eval_cond(c, &entering_ctx))
                        {
                            continue;
                        }
                        // CR 614.12: only effects that affect just that permanent apply
                        // from the permanent itself ("Permanents enter tapped" doesn't
                        // affect the permanent that has it).
                        if let StaticEffect::Replacement(d) = &s.effect {
                            // "If ~ would enter and it wasn't cast, ..." is checked against
                            // the object where it is, with the other zone-change
                            // replacements; "~ enters tapped" with the effects that modify
                            // how it enters (CR 614.12).
                            let own = match &d.event {
                                ReplacementEvent::EntersBattlefield(Filter::Source) => {
                                    scope != CandScope::NotEntry
                                }
                                ReplacementEvent::Where { event, .. } => {
                                    scope != CandScope::EntryOnly
                                        && matches!(entry(event), Some(Filter::Source))
                                }
                                _ => false,
                            };
                            if own
                                && !sources
                                    .iter()
                                    .any(|(src, _, ab, _)| *src == m.obj && ab.uid == a.uid)
                            {
                                // Its own abilities are controlled by the player it
                                // enters under ("your graveyard", CR 109.5), not the
                                // player whose effect puts it there (an opponent's
                                // Oblivion Ring returning it under its owner's control).
                                sources.push((
                                    m.obj,
                                    self.entering_controller(m),
                                    a.clone(),
                                    d.clone(),
                                ));
                            }
                        }
                    }
                }
            }
        }
        // CR 400.6: the moving object's own abilities that would affect the move apply,
        // even from a hidden zone.
        if let ReplEvent::Move(m) = ev {
            for own in crate::zones::own_move_replacements(self, m) {
                if !sources
                    .iter()
                    .any(|(src, _, ab, _)| *src == own.0 && ab.uid == own.2.uid)
                {
                    sources.push(own);
                }
            }
        }
        // CR 614.12: the counters a permanent enters with are modified only by replacement
        // effects that already exist, or that come from that permanent itself and affect
        // only it — not by the effects of the permanents entering at the same time.
        let entering_now = |g: &Self, id: ObjectId| g.entering.iter().any(|e| g.current(*e) == id);
        let entering_target = match ev {
            ReplEvent::AddCounters {
                target: Entity::Object(t),
                ..
            }
            | ReplEvent::AddCountersTogether {
                target: Entity::Object(t),
                ..
            } if entering_now(self, *t) => Some(*t),
            _ => None,
        };
        // The permanent's own (compleated) as it would exist on the battlefield
        // (`Game::entry_counter_effects`): the effects that exist, `statics`, have those of
        // the object where it still is.
        if let Some(t) = entering_target {
            let o = self.obj(t);
            for a in o.chars.abilities.iter() {
                let AbilityKind::Static(s) = &a.kind else {
                    continue;
                };
                if let StaticEffect::Replacement(d) = &s.effect {
                    let ctx = Ctx::new(Some(t), o.controller);
                    if crate::entering_counters::modifies_counters(d)
                        && s.condition.as_ref().is_none_or(|c| self.eval_cond(c, &ctx))
                        && !sources
                            .iter()
                            .any(|(src, _, ab, _)| *src == t && ab.uid == a.uid)
                    {
                        sources.push((t, o.controller, a.clone(), d.clone()));
                    }
                }
            }
        }
        for (src, ctl, a, d) in sources {
            let key = ReplKey::Static(src, a.uid);
            if applied.contains(&key) || !in_scope(&d) {
                continue;
            }
            if let Some(t) = entering_target {
                // Only the source itself: "Source", or a conjunction including it
                // (compleated: "Source and entering").
                fn only_source(f: &Filter) -> bool {
                    match f {
                        Filter::Source => true,
                        Filter::And(v) => v.iter().any(only_source),
                        _ => false,
                    }
                }
                let only_itself = src == t
                    && matches!(
                        &d.event,
                        ReplacementEvent::PutCounters {
                            on_objects: Some(f),
                            ..
                        } if only_source(f)
                    );
                if entering_now(self, src) && !only_itself {
                    continue;
                }
            }
            let mut ctx = Ctx::new(Some(src), ctl);
            ctx.link = a.link;
            if self.repl_event_matches(&d.event, &ctx, ev, None) {
                out.push(Candidate {
                    key,
                    source: Some(src),
                    link: a.link,
                    controller: ctl,
                    class: repl_class(&d, false, ev),
                    text: crate::prompts::ability(&self.obj(src).chars.name, &a.text),
                    def: d,
                    instance: None,
                });
            }
        }
        for inst in &self.replacements {
            let key = ReplKey::Instance(inst.id);
            if applied.contains(&key) {
                continue;
            }
            if (inst.uses == Some(0) && !self.used_by_this_entry(inst.id, ev))
                || !in_scope(&inst.def)
            {
                continue;
            }
            // CR 615.7: "Once the shield has been reduced to 0, any remaining damage is dealt
            // normally." A shield of 0 (Panacea's "Prevent the next X damage" with X = 0)
            // prevents or redirects nothing: it isn't among the effects chosen between
            // (CR 616.1).
            if inst.remaining == Some(0) {
                continue;
            }
            let ctx = Ctx::new(inst.source, inst.controller);
            if self.repl_event_matches(&inst.def.event, &ctx, ev, inst.objects.as_deref()) {
                out.push(Candidate {
                    key,
                    source: inst.source,
                    link: 0,
                    controller: inst.controller,
                    class: repl_class(&inst.def, true, ev),
                    // Named after the object that created it, so a player choosing the
                    // order (CR 616.1) can tell the effects apart.
                    text: match inst.source {
                        Some(s) => format!("{} (effect #{})", self.obj(s).chars.name, inst.id),
                        None => format!("effect #{}", inst.id),
                    },
                    def: inst.def.clone(),
                    instance: Some(inst.id),
                });
            }
        }
        // Effects that shield and finality counters create (CR 122.1c, 122.1h).
        for (key, obj, controller, def, text) in
            crate::counter_rules::counter_replacements(self, ev)
        {
            if !applied.contains(&key) {
                out.push(Candidate {
                    key,
                    source: Some(obj),
                    link: 0,
                    controller,
                    class: ANY_CLASS,
                    text,
                    def,
                    instance: None,
                });
            }
        }
        // CR 701.19c: a permanent that "can't be regenerated" isn't affected by
        // regeneration shields or effects; other replacement effects still apply.
        if let ReplEvent::Destroy { obj, .. } = ev {
            if self.restricted_obj(*obj, |r| match r {
                Restriction::CantBeRegenerated(f) => Some(f),
                _ => None,
            }) {
                out.retain(|c| !matches!(c.def.action, ReplacementAction::Regenerate));
            }
        }
        // Built-in rules replacement: commander to hand/library (CR 903.9b).
        if let ReplEvent::Move(m) = ev {
            let o = self.obj(m.obj);
            let key = ReplKey::Static(m.obj, 0);
            if o.is_commander
                && self.config.variant == Variant::Commander
                && matches!(m.to, Zone::Hand(_) | Zone::Library(_))
                && !applied.contains(&key)
                && scope != CandScope::EntryOnly
            {
                out.push(Candidate {
                    key,
                    source: None,
                    link: 0,
                    controller: o.owner,
                    class: ANY_CLASS,
                    text: "Commander: put into command zone instead".into(),
                    def: ReplacementDef {
                        event: ReplacementEvent::ZoneChange {
                            filter: Filter::Any,
                            from: None,
                            to: None,
                        },
                        // CR 903.9c: a merged or melded commander splits up.
                        action: crate::commander_rules::command_zone_instead(self, m),
                        self_replacement: false,
                        optional: true,
                    },
                    instance: None,
                });
            }
        }
        // Built-in rules replacement: a card with an Astrotorium card back that would be
        // put into a zone other than the battlefield, exile or the command zone is put
        // into the command zone instead (CR 718.6). It may apply more than once to the
        // same event (an exception to CR 614.5).
        if let ReplEvent::Move(m) = ev {
            if scope != CandScope::EntryOnly && crate::attraction_cards::goes_to_junkyard(self, m) {
                out.push(Candidate {
                    key: ReplKey::Static(m.obj, JUNKYARD_KEY),
                    source: None,
                    link: 0,
                    controller: self.obj(m.obj).owner,
                    class: ANY_CLASS,
                    text: "Attraction: put into the command zone instead".into(),
                    def: ReplacementDef {
                        event: ReplacementEvent::ZoneChange {
                            filter: Filter::Any,
                            from: None,
                            to: None,
                        },
                        action: ReplacementAction::MoveInstead(Destination::zone(
                            ZoneKind::Command,
                        )),
                        self_replacement: false,
                        optional: false,
                    },
                    instance: None,
                });
            }
        }
        // Prevention effects of keyword abilities, e.g. protection (CR 702.16e).
        if let ReplEvent::Damage {
            source,
            target,
            amount,
            ..
        } = ev
        {
            if *amount > 0 && scope != CandScope::EntryOnly {
                for s in crate::kw::damage_prevention(self, *source, *target) {
                    let key = match s.holder {
                        Entity::Object(o) => ReplKey::Static(o, s.id),
                        Entity::Player(p) => ReplKey::Player(p, s.id),
                    };
                    if applied.contains(&key) {
                        continue;
                    }
                    out.push(Candidate {
                        key,
                        source: s.holder.object(),
                        link: 0,
                        controller: s.controller,
                        class: ANY_CLASS,
                        text: s.text,
                        def: ReplacementDef {
                            event: ReplacementEvent::Damage {
                                source: Filter::Any,
                                to_players: Some(PlayerFilter::Any),
                                to_objects: Some(Filter::Any),
                                combat_only: false,
                            },
                            action: ReplacementAction::Prevent,
                            self_replacement: false,
                            optional: false,
                        },
                        instance: None,
                    });
                }
            }
        }
        // "Exile it instead of putting it anywhere else" (unearth, CR 702.84a; flashback,
        // CR 702.34a; ...): an object already going to that zone isn't put anywhere else,
        // so the effect doesn't apply — a spell or ability exiling it succeeds, and the
        // card is exiled with (linked to) that spell or ability, not the replacement's
        // source (CR 607.2a). Library and battlefield destinations may still change the
        // position or the way it enters, and one that exiles it face down or with
        // counters still changes the event.
        if let ReplEvent::Move(m) = ev {
            out.retain(|c| {
                !matches!(&c.def.action, ReplacementAction::MoveInstead(d)
                    if !matches!(d.zone, ZoneKind::Library | ZoneKind::Battlefield)
                        && m.to.kind() == Some(d.zone)
                        && !d.face_down
                        && d.with_counters.is_empty())
            });
            // "If [a player] would discard [a card], put it [somewhere] instead of into
            // [the] graveyard" (Wilt-Leaf Liege, Library of Leng, madness): once another
            // effect has the discarded card go somewhere else (Leyline of the Void exiles
            // it), it would no longer be put into a graveyard, so the effect no longer
            // applies (CR 616.1f). ("Instead of putting it anywhere else" still does.)
            // Madness discards the card into exile and then notes it ("exiled this way"):
            // it still applies to a card already going to exile (Leyline of the Void's
            // ruling: "a madness ability of the discarded card ... still work[s]"), but not
            // to one put on top of a library instead (Nephalia Academy's ruling: "you
            // can't cast it using madness").
            if !matches!(m.to, Zone::Graveyard(_)) {
                out.retain(|c| {
                    if !matches!(
                        c.def.event,
                        ReplacementEvent::Discard(..) | ReplacementEvent::DiscardCausedBy { .. }
                    ) {
                        return true;
                    }
                    match &c.def.action {
                        ReplacementAction::MoveInstead(_) => false,
                        ReplacementAction::Then(first, _) => match first.as_ref() {
                            ReplacementAction::MoveInstead(d) => m.to.kind() == Some(d.zone),
                            _ => true,
                        },
                        _ => true,
                    }
                });
            }
        }
        out
    }

    /// Whether `c`, an effect determined at an earlier step of an entering event's
    /// replacement (see [`EntrySnapshot`]), still modifies `ev`, that event as the effects
    /// applied so far have modified it, with the permanent as it would now exist on the
    /// battlefield (CR 614.12, 616.1f: "taking into account only replacement or prevention
    /// effects that would now be applicable"). The effect is the one determined then,
    /// whatever has happened to its source since; what the permanent now enters as is
    /// checked again: Metallic Mimic naming Human as it enters, that choice applied first,
    /// is a Human, so Grumgully, the Generous's "Each other non-Human creature you control
    /// enters with an additional +1/+1 counter on it." no longer applies to it (as
    /// Grumgully's ruling has a creature entering as a copy of a Human get no counter).
    pub(crate) fn still_modifies(&self, c: &Candidate, ev: &ReplEvent) -> bool {
        let mut ctx = Ctx::new(c.source, c.controller);
        ctx.link = c.link;
        let locked = match c.instance {
            Some(id) => match self.replacements.iter().find(|r| r.id == id) {
                Some(inst) => inst.objects.as_deref(),
                // Used up by another permanent entering at the same time: it applies once
                // for all of them (`ZoneState::entry_batch_uses`).
                None => return true,
            },
            None => None,
        };
        self.repl_event_matches(&c.def.event, &ctx, ev, locked)
    }

    /// Whether the resolved replacement/prevention effect with this id would apply to
    /// the event.
    pub(crate) fn instance_matches(&self, id: u32, ev: &ReplEvent) -> bool {
        self.replacements.iter().any(|inst| {
            inst.id == id
                && (inst.uses != Some(0) || self.used_by_this_entry(inst.id, ev))
                && self.repl_event_matches(
                    &inst.def.event,
                    &Ctx::new(inst.source, inst.controller),
                    ev,
                    inst.objects.as_deref(),
                )
        })
    }

    /// Evaluates `f` with the object of a move onto the battlefield temporarily put there
    /// as it would exist (CR 614.12, 614.17d): under the player who'll control it, with
    /// the face, copy effect, and tapped status from replacement effects already applied,
    /// its own static abilities, and continuous effects that already exist, but without the
    /// counters it enters with: what depends on those (Arixmethes being a land, an Overlord
    /// cast for its impending cost not being a creature) isn't so until it has entered
    /// (`entering-counters-dont-count-as-it-enters`). The replacement and restriction effects
    /// considered are those that exist now, not ones the entering permanent's abilities
    /// would create.
    pub(crate) fn with_hypothetical_entry<R>(
        &mut self,
        m: &MoveEv,
        f: impl FnOnce(&Game) -> R,
    ) -> R {
        if self.dirty {
            self.recompute();
        }
        let id = m.obj;
        let saved_obj = self.objects[id.0 as usize].clone();
        let saved_bf = self.battlefield.clone();
        let saved_effects = self.effects.len();
        let saved_statics = self.statics.clone();
        let saved_next_ts = self.next_timestamp;
        let saved_events = self.events.len();
        let from = self.obj(id).zone;
        let saved_list = self.zone_list_mut(from).map(|l| l.clone());
        let default_controller = self.entry_controller(m);
        let controller = self.entering_controller(m);
        // CR 122.2: the counters it has where it is don't come with it (unless an ability
        // keeps them, `counters_remain`). Those it enters with aren't there yet: they don't
        // count (`entering-counters-dont-count-as-it-enters`).
        let keeps_counters = from == Zone::Battlefield
            || crate::rule_statics::counters_remain::remain(self, id, Zone::Battlefield);
        if let Some(l) = self.zone_list_mut(from) {
            l.retain(|x| *x != id);
        }
        {
            let o = &mut self.objects[id.0 as usize];
            if !keeps_counters {
                o.counters.clear();
                o.counter_timestamps.clear();
            }
            o.zone = Zone::Battlefield;
            o.controller = controller;
            o.base_controller = default_controller;
            o.tapped = m.etb.tapped;
            o.cast = m.etb.cast.clone().map(Box::new);
            o.phased_out = false;
            o.before_phasing_out = None;
            o.phased_out_now = None;
            o.timestamp = saved_next_ts;
            o.created_at = saved_next_ts;
            o.face = if m.etb.transformed {
                FaceState::Back
            } else if let Some(fc) = m.etb.face {
                fc
            } else {
                match o.face {
                    FaceState::Half(_) | FaceState::Fused | FaceState::Flipped => FaceState::Front,
                    f => f,
                }
            };
            if let Some(card) = o.card.clone() {
                o.base = card.characteristics(o.face);
            }
            if let Some(k) = m.etb.face_down {
                // Its face-down characteristics are those of the way it's put onto the
                // battlefield face down (a cloaked permanent has ward {2}, CR 701.58a), as
                // `perform_move` records it.
                o.face_down = true;
                o.choices.text = Some(m.etb.face_down_way.clone().unwrap_or(k.name().into()));
            }
        }
        // Timestamps in the order `perform_move` gives them: the permanent's, then the
        // effects its "as this enters" abilities created, the effect that says what it "is"
        // as it enters, and what "as this enters" replacements already applied do.
        let mut ts = saved_next_ts;
        let mut next_ts = || {
            ts += 1;
            ts
        };
        self.battlefield.push(id);
        // The copy effects it enters with and what its "as this enters" replacements already
        // did, as `perform_move` creates them (`EtbInfo::entry_effects`): the replacement
        // effects applied after them see the permanent with them (CR 614.12; the "enters
        // with" abilities of a creature Cursed Mirror becomes a copy of apply, its rulings).
        for (mut e, later) in m.etb.entry_effects(self, id, id, controller) {
            e.timestamp = if later { next_ts() } else { saved_next_ts };
            self.effects.push(e);
        }
        // What an effect says the permanent "is" as it enters (CR 611.3c, 614.1c).
        // Characteristics listed for a permanent put onto the battlefield face down are its
        // face-down characteristics, its copiable values (layer 1b, CR 708.2, 613.2b), as
        // `perform_move` has them.
        // (With a condition about the permanent, "If it's a creature, it's ...", only once that
        // was looked at, below.)
        let mut only_if = None;
        if let Some(said) = &m.etb.with_mods {
            if let Some(f) = &said.only_if {
                only_if = Some((self.effects.len(), f, said));
            }
            self.effects.push(ContinuousEffect {
                id: 0,
                source: said.source,
                controller: said.controller,
                timestamp: next_ts(),
                duration: if m.etb.face_down.is_some() {
                    Duration::WhileFaceDown
                } else {
                    Duration::Permanent
                },
                affected: Affected::Objects(vec![id]),
                mods: if said.only_if.is_some() {
                    vec![]
                } else {
                    said.mods.clone()
                },
                layer1: None,
                created_turn: self.turn.number,
            });
        }
        // What replacement effects already applied have it enter as ("enters ... as a
        // Mutant in addition to its other types", Master Biomancer; "enters with haste"):
        // performed as it's put onto the battlefield (`EtbInfo::as_enters`), they're part
        // of the permanent as it would exist there, which later effects check (CR 614.12,
        // 616.2: a Mutant entering under Metallic Mimic naming Mutant gets its counter).
        // So is an exchange of text boxes ("As Deadpool enters, you may exchange his text box
        // and another creature's"): he has the other's text box in time for what it says of
        // his own entering to apply (Phyrexian Revoker's name, Servant of the Scale's counter;
        // register `text-box-exchanged-as-it-enters-counts-for-its-entering`), as have the
        // objects that enter with him after his effect was applied.
        let created_turn = self.turn.number;
        let made = |timestamp, to: ObjectId, mods, layer1| ContinuousEffect {
            id: 0,
            source: Some(id),
            controller,
            timestamp,
            duration: Duration::Permanent,
            affected: Affected::Objects(vec![to]),
            mods,
            layer1,
            created_turn,
        };
        let noted = self.zones.texts_as_they_enter.clone().unwrap_or_default();
        for x in noted.into_iter().filter(|x| x.entering != id) {
            let timestamp = next_ts();
            for (to, mods) in x.parts.into_iter().filter(|(to, _)| *to != x.entering) {
                self.effects.push(made(timestamp, to, mods, None));
            }
        }
        for (n, (c, e)) in m.etb.as_enters.iter().enumerate() {
            if let Some(parts) = crate::text_change::exchange_as_it_enters(self, id, n, c, e) {
                let timestamp = next_ts();
                for (to, mods) in parts {
                    self.effects.push(made(timestamp, to, mods, None));
                }
            } else if let Effect::Modify {
                what: Sel::This,
                mods,
                ..
            } = e
            {
                let sets_pt = mods.iter().any(|x| matches!(x, Modification::SetPT(..)));
                let layer1 = sets_pt.then(|| Layer1::Copiable(mods.clone()));
                let mods = if sets_pt { vec![] } else { mods.clone() };
                self.effects.push(made(next_ts(), id, mods, layer1));
            }
        }
        self.compute_characteristics(false);
        if let Some((i, f, said)) = only_if {
            if self.matches(id, f, &Ctx::new(said.source, said.controller)) {
                self.effects[i].mods.clone_from(&said.mods);
                self.compute_characteristics(false);
            }
        }
        // Put onto the battlefield attached to something, it exists there attached to it.
        if let Some(to) = m.etb.attach_to {
            if crate::kw::reconfigure::as_it_enters_attached(self, id, to) {
                self.compute_characteristics(false);
            }
        }
        self.statics.replacements = saved_statics.replacements.clone();
        self.statics.restrictions = saved_statics.restrictions.clone();
        let r = f(self);
        self.objects[id.0 as usize] = saved_obj;
        self.battlefield = saved_bf;
        if let (Some(l), Some(saved)) = (self.zone_list_mut(from), saved_list) {
            *l = saved;
        }
        self.effects.truncate(saved_effects);
        self.next_timestamp = saved_next_ts;
        self.events.truncate(saved_events);
        self.compute_characteristics(false);
        r
    }

    /// Whether a "can't enter the battlefield" effect stops this move (CR 614.17d), checking
    /// the object as it would exist on the battlefield, or, for an effect about cards in
    /// other zones, the card as it is there.
    pub(crate) fn cant_enter(&mut self, m: &MoveEv) -> bool {
        // "[cards] in [zones] can't enter the battlefield": checked against the card in its
        // zone (CR 109.2a), whatever it would be on the battlefield, face down included
        // (Yedora's creature card is stopped, Magar's instant card isn't). A card being
        // manifested or cloaked has already become a face-down 2/2 creature card there (CR
        // 701.40a, 701.58a; Grafdigger's Cage makes manifesting from a library impossible).
        if m.to == Zone::Battlefield {
            if m.etb.face_down_way.is_none() {
                if self.cant_enter_from_its_zone(m.obj) {
                    return true;
                }
            } else if let Some(zone) = self.obj(m.obj).zone.kind() {
                let any = self.cant_effects().iter().any(
                    |(_, _, r)| matches!(r, Restriction::CantEnterFrom { zones, .. } if zones.contains(&zone)),
                ) || self.rule_effects.iter().any(
                    |e| matches!(&e.restriction, Restriction::CantEnterFrom { zones, .. } if zones.contains(&zone)),
                );
                if any && self.with_hypothetical_entry(m, |g| g.cant_enter_from(m.obj, zone)) {
                    return true;
                }
            }
        }
        let any = self.cant_effects().iter().any(|(_, _, r)| {
            matches!(
                r,
                Restriction::CantEnter(_) | Restriction::CantEnterBattlefield(_)
            )
        }) || self.rule_effects.iter().any(|e| {
            matches!(
                e.restriction,
                Restriction::CantEnter(_) | Restriction::CantEnterBattlefield(_)
            )
        });
        if !any {
            return false;
        }
        self.with_hypothetical_entry(m, |g| {
            let id = m.obj;
            g.cant_effects().iter().any(|(s, c, r)| match r {
                Restriction::CantEnter(f) | Restriction::CantEnterBattlefield(f) => {
                    g.matches(id, f, &Ctx::new(Some(*s), *c))
                }
                _ => false,
            }) || g.rule_effects.iter().any(|e| match &e.restriction {
                Restriction::CantEnter(f) | Restriction::CantEnterBattlefield(f) => {
                    e.objects.as_ref().is_none_or(|v| v.contains(&id))
                        && g.matches(id, f, &Ctx::new(e.source, e.controller))
                }
                _ => false,
            })
        })
    }

    /// Whether counters given to `o` are "put on an object" (CR 122.6): one on the
    /// battlefield, or entering it (which is judged as it would exist there), whatever a card
    /// in another zone is (the time counters of a suspended creature card).
    fn counters_put_on_permanent(&self, o: ObjectId) -> bool {
        self.obj(o).zone == Zone::Battlefield
    }

    /// Whether a replacement effect's event pattern matches the proposed event.
    fn repl_event_matches(
        &self,
        pat: &ReplacementEvent,
        ctx: &Ctx,
        ev: &ReplEvent,
        locked: Option<&[ObjectId]>,
    ) -> bool {
        // Counters several players put at once: those of any of them.
        if let ReplEvent::AddCountersTogether { .. } = ev {
            let parts = ev.apart();
            return (parts.iter()).any(|e| self.repl_event_matches(pat, ctx, e, locked));
        }
        // Ranges of influence are applied to the candidates afterwards (CR 801.13).
        let unranged;
        let ctx = if crate::multiplayer::range::option_used(self) {
            let mut c = ctx.clone();
            c.ignore_range = true;
            unranged = c;
            &unranged
        } else {
            ctx
        };
        let locked_ok = |o: ObjectId| locked.is_none_or(|v| v.contains(&o));
        match (pat, ev) {
            (ReplacementEvent::EntersBattlefield(f), ReplEvent::Move(m)) => {
                m.to == Zone::Battlefield && locked_ok(m.obj) && self.matches_entering(m, f, ctx)
            }
            (ReplacementEvent::ZoneChange { filter, from, to }, ReplEvent::Move(m)) => {
                let o = self.obj(m.obj);
                from.is_none_or(|z| o.zone.kind() == Some(z))
                    && to.is_none_or(|z| m.to.kind() == Some(z))
                    && locked_ok(m.obj)
                    // A move to the battlefield: the permanent as it would exist there
                    // (CR 614.12; register `zone-change-to-battlefield-as-it-would-exist`).
                    && if m.to == Zone::Battlefield {
                        self.matches_entering(m, filter, ctx)
                    } else {
                        self.matches(m.obj, filter, ctx)
                    }
            }
            // "If [a player] would discard [a card]" (CR 701.9): a move from a hand caused
            // by discarding, e.g. madness (CR 702.35a).
            (ReplacementEvent::Discard(pf, f), ReplEvent::Move(m)) => {
                let o = self.obj(m.obj);
                m.cause == MoveCause::Discard
                    && matches!(o.zone, Zone::Hand(_))
                    && locked_ok(m.obj)
                    && self.player_filter_matches(pf, m.by.unwrap_or(o.owner), ctx)
                    && self.matches(m.obj, f, ctx)
            }
            (ReplacementEvent::DiscardCausedBy { who, filter, by }, ReplEvent::Move(m)) => {
                let o = self.obj(m.obj);
                m.cause == MoveCause::Discard
                    && matches!(o.zone, Zone::Hand(_))
                    && self.special.casting == 0
                    && locked_ok(m.obj)
                    && self.player_filter_matches(who, m.by.unwrap_or(o.owner), ctx)
                    && self.matches(m.obj, filter, ctx)
                    && m.source
                        .is_some_and(|s| self.player_rel_matches(*by, self.obj(s).controller, ctx))
            }
            (ReplacementEvent::Dies(f), ReplEvent::Move(m)) => {
                let o = self.obj(m.obj);
                o.zone == Zone::Battlefield
                    && matches!(m.to, Zone::Graveyard(_))
                    && o.is_creature()
                    && locked_ok(m.obj)
                    && self.matches(m.obj, f, ctx)
            }
            (ReplacementEvent::Draw(pf), ReplEvent::Draw { player }) => {
                self.player_filter_matches(pf, *player, ctx)
            }
            (
                ReplacementEvent::Damage {
                    source,
                    to_players,
                    to_objects,
                    combat_only,
                },
                ReplEvent::Damage {
                    source: s,
                    target,
                    combat,
                    amount,
                },
            ) => {
                if *amount == 0 || (*combat_only && !combat) {
                    return false;
                }
                if !crate::game_rules::damage_source_matches(self, *s, source, ctx) {
                    return false;
                }
                match target {
                    Entity::Player(p) => {
                        to_players
                            .as_ref()
                            .is_some_and(|f| self.player_filter_matches(f, *p, ctx))
                            && locked.is_none_or(|_| true)
                    }
                    Entity::Object(o) => {
                        to_objects
                            .as_ref()
                            .is_some_and(|f| self.matches(*o, f, ctx))
                            && locked_ok(*o)
                    }
                }
            }
            // "If a spell or ability that targets that creature would cause a source to
            // deal damage to that creature": the spell or ability resolving (it's on the
            // stack while it resolves, CR 608.2) targets the creature (Silhouette).
            (
                ReplacementEvent::DamageCausedByTargeting(f),
                ReplEvent::Damage {
                    target: target @ Entity::Object(o),
                    amount,
                    ..
                },
            ) => {
                *amount > 0
                    && self.matches(*o, f, ctx)
                    && locked_ok(*o)
                    && self.turn.priority.is_none()
                    && self.stack.last().is_some_and(|s| {
                        self.obj(*s).stack.as_deref().is_some_and(|si| {
                            si.chosen
                                .iter()
                                .any(|c| c.targets.iter().flatten().any(|e| e == target))
                        })
                    })
            }
            // CR 120.2b: noncombat damage is any damage other than combat damage.
            (
                ReplacementEvent::NoncombatDamage {
                    source,
                    to_players,
                    to_objects,
                },
                ReplEvent::Damage { combat: false, .. },
            ) => self.repl_event_matches(
                &ReplacementEvent::Damage {
                    source: source.clone(),
                    to_players: to_players.clone(),
                    to_objects: to_objects.clone(),
                    combat_only: false,
                },
                ctx,
                ev,
                locked,
            ),
            (ReplacementEvent::GainLife(pf), ReplEvent::GainLife { player, amount }) => {
                *amount > 0 && self.player_filter_matches(pf, *player, ctx)
            }
            (ReplacementEvent::LoseLife(pf), ReplEvent::LoseLife { player, amount, .. }) => {
                *amount > 0 && self.player_filter_matches(pf, *player, ctx)
            }
            // What reduces the life total is the whole event (CR 120.4d). With a shared team
            // life total, what a teammate loses reduces it too (CR 810.9a).
            (
                ReplacementEvent::LifeReducedTo { who, to },
                ReplEvent::LoseLife { player, amount, .. },
            ) => {
                self.event_reduces_life_to(*player, *amount, *to)
                    && crate::life_totals::life_scope(self, *player)
                        .into_iter()
                        .any(|q| self.player_filter_matches(who, q, ctx))
            }
            // "Damage that would reduce your life total ...": with a shared team life
            // total, damage dealt to a teammate reduces it too (CR 810.9a).
            (
                ReplacementEvent::LifeLossFromDamage(pf),
                ReplEvent::LoseLife {
                    player,
                    amount,
                    from_damage: true,
                },
            ) => {
                *amount > 0
                    && crate::life_totals::life_scope(self, *player)
                        .into_iter()
                        .any(|q| self.player_filter_matches(pf, q, ctx))
            }
            (
                ReplacementEvent::PutCounters {
                    on_objects,
                    on_players,
                    kind,
                },
                ReplEvent::AddCounters {
                    target, kind: k, n, ..
                },
            ) => {
                if *n == 0 || kind.as_ref().is_some_and(|x| x != k) {
                    return false;
                }
                match target {
                    Entity::Object(o) => {
                        self.counters_put_on_permanent(*o)
                            && on_objects
                                .as_ref()
                                .is_some_and(|f| self.matches(*o, f, ctx))
                    }
                    Entity::Player(p) => on_players
                        .as_ref()
                        .is_some_and(|f| self.player_filter_matches(f, *p, ctx)),
                }
            }
            (
                ReplacementEvent::PutCountersBy { by, kind },
                ReplEvent::AddCounters {
                    target,
                    kind: k,
                    n,
                    by: putter,
                    ..
                },
            ) => {
                // CR 122.6a: the player who puts them, as the event says.
                *n > 0
                    && target
                        .object()
                        .is_none_or(|o| self.counters_put_on_permanent(o))
                    && kind.as_ref().is_none_or(|x| x == k)
                    && putter.is_some_and(|p| self.player_rel_matches(*by, p, ctx))
            }
            (
                ReplacementEvent::PutCountersMatching {
                    on_objects,
                    on_players,
                    kind,
                    by,
                    effect_only,
                },
                ReplEvent::AddCounters {
                    target,
                    kind: k,
                    n,
                    by: putter,
                    origin,
                    ..
                },
            ) => {
                if *n == 0
                    || kind.as_ref().is_some_and(|x| x != k)
                    || (*effect_only && *origin != crate::events::CounterOrigin::Effect)
                {
                    return false;
                }
                if let Some(rel) = by {
                    if !putter.is_some_and(|p| self.player_rel_matches(*rel, p, ctx)) {
                        return false;
                    }
                }
                match target {
                    Entity::Object(o) => {
                        self.counters_put_on_permanent(*o)
                            && on_objects
                                .as_ref()
                                .is_some_and(|f| self.matches(*o, f, ctx))
                    }
                    Entity::Player(p) => on_players
                        .as_ref()
                        .is_some_and(|f| self.player_filter_matches(f, *p, ctx)),
                }
            }
            (
                ReplacementEvent::CreateTokens(pf),
                ReplEvent::CreateTokens {
                    controller, count, ..
                },
            ) => *count > 0 && self.player_filter_matches(pf, *controller, ctx),
            // CR 614.16: tokens created as a cost aren't an effect's.
            (
                ReplacementEvent::CreateTokensByEffect(pf),
                ReplEvent::CreateTokens {
                    controller,
                    count,
                    by_effect: true,
                    ..
                },
            ) => *count > 0 && self.player_filter_matches(pf, *controller, ctx),
            (
                ReplacementEvent::CreateTokensMatching { who, tokens },
                ReplEvent::CreateTokens {
                    controller,
                    count,
                    spec,
                    ..
                },
            ) => {
                *count > 0
                    && self.player_filter_matches(who, *controller, ctx)
                    && crate::create_rules::token_chars_match(
                        &crate::create_rules::created_characteristics(self, spec, *controller),
                        tokens,
                    )
            }
            (
                ReplacementEvent::TokensCreatedBy { who, tokens },
                ReplEvent::CreateTokens {
                    creator,
                    controller,
                    count,
                    spec,
                    ..
                },
            ) => {
                *count > 0
                    && self.player_filter_matches(who, *creator, ctx)
                    && crate::create_rules::token_chars_match(
                        &crate::create_rules::created_characteristics(self, spec, *controller),
                        tokens,
                    )
            }
            (ReplacementEvent::Destroy(f), ReplEvent::Destroy { obj, .. }) => {
                locked_ok(*obj) && self.matches(*obj, f, ctx)
            }
            (ReplacementEvent::LoseGame(pf), ReplEvent::LoseGame { player }) => {
                self.player_filter_matches(pf, *player, ctx)
            }
            (
                ReplacementEvent::Action { kind, who, objects },
                ReplEvent::Action {
                    kind: k,
                    player,
                    object,
                    ..
                },
            ) => {
                kind == k
                    && self.player_filter_matches(who, *player, ctx)
                    && match (objects, object) {
                        (None, _) => true,
                        (Some(f), Some(o)) => self.matches(*o, f, ctx),
                        (Some(_), None) => false,
                    }
            }
            // CR 614.1a: an event pattern with a condition on the event ("3 or more
            // damage", "during your turn").
            (ReplacementEvent::Where { event, cond }, ev) => {
                self.repl_event_matches(event, ctx, ev, locked) && {
                    let mut c = ctx.clone();
                    let info = event_info_of(ev);
                    let object = info.object;
                    c.event = Some(info);
                    match (cond, object) {
                        // The object of the event, though it may be a card in a library that
                        // isn't revealed ("If that card has mana value 3 or less, it enters
                        // with ...", Turntimber Symbiosis), which `Sel::TriggerObject` doesn't
                        // find for the abilities that trigger on an event.
                        (Condition::SelMatches(Sel::TriggerObject, f), Some(o)) => {
                            self.matches(o, f, &c)
                        }
                        _ => self.eval_cond(cond, &c),
                    }
                }
            }
            _ => false,
        }
    }

    /// Checks an entering object against a filter "as it would exist on the battlefield"
    /// (CR 614.12), with the player who will control it. When `replace` gathers the
    /// effects that modify how a permanent enters, this runs inside
    /// `with_hypothetical_entry`, so the object's characteristics are those it would have
    /// on the battlefield; when it gathers the others ("if a nontoken creature would enter
    /// and it wasn't cast", whose condition is checked where the object is), they're
    /// `Game::entering_chars`; the queries over all effects (`applicable_replacements`
    /// and the like) see its current characteristics.
    fn matches_entering(&self, m: &MoveEv, f: &Filter, ctx: &Ctx) -> bool {
        let view = EnteringView {
            obj: m.obj,
            controller: self.entering_controller(m),
            chars: self
                .entering_chars
                .as_ref()
                .filter(|(o, _)| *o == m.obj)
                .map(|(_, c)| &**c),
        };
        self.matches_view(&view, m.obj, f, ctx)
    }

    /// The number of counters an "enters with N counters" effect gives the permanent `m`
    /// moves onto the battlefield: N computed for the effect's source (`source`, or the
    /// entering permanent itself) and the spell it was.
    pub(crate) fn enter_counters_amount(
        &self,
        ctx: &Ctx,
        source: Option<ObjectId>,
        m: &MoveEv,
        v: &Value,
    ) -> u32 {
        let mut c = ctx.clone();
        // The amount is computed for the replacement effect's source: the entering
        // permanent itself, or e.g. "each other creature you control enters with X
        // additional counters, where X is the number of counters on ~".
        c.source = source.or(Some(m.obj));
        c.cast = m.etb.cast.clone();
        // The entering permanent, as the spell it was ("a number of counters equal to the
        // number of times it's been cast from the command zone", Opal Palace), unless the
        // context already has an event.
        if c.event.is_none() {
            c.event = Some(crate::object::EventInfo {
                object: Some(m.obj),
                spell: Some(m.obj),
                ..Default::default()
            });
        }
        c.x = m.etb.cast.as_ref().and_then(|ci| ci.x).unwrap_or(0);
        self.eval_value(v, &c).max(0) as u32
    }

    /// The player who will control a permanent entering the battlefield: the one
    /// `perform_move` puts it under the control of ([`Game::entry_controller`]), or the one
    /// an effect gave control of the permanent spell, who also controls the permanent it
    /// becomes (Commandeer; CR 110.2b, 400.7a, 608.3a). That player is the "you" of its text
    /// (CR 109.5) and makes the choices for it as it enters.
    pub fn entering_controller(&self, m: &MoveEv) -> PlayerId {
        let o = self.obj(m.obj);
        match o.zone {
            // As it would exist there (`with_hypothetical_entry`), or as it now does.
            Zone::Battlefield => o.controller,
            Zone::Stack if o.controller != o.base_controller => o.controller,
            _ => self.entry_controller(m),
        }
    }

    /// Whether the limited-use replacement effect `id` was used up by another object
    /// entering the battlefield at the same time as the one `ev` moves there (see
    /// `ZoneState::entry_batch_uses`).
    /// The same holds for damage dealt at the same time (`ZoneState::damage_batch_uses`).
    fn used_by_this_entry(&self, id: u32, ev: &ReplEvent) -> bool {
        let batch = match ev {
            ReplEvent::Move(m) if m.to == Zone::Battlefield => &self.zones.entry_batch_uses,
            ReplEvent::Damage { .. } => &self.zones.damage_batch_uses,
            _ => return false,
        };
        batch.as_ref().is_some_and(|v| v.contains(&id))
    }

    /// Regenerates `obj` (CR 701.19a): all damage removed, tapped, removed from combat.
    pub(crate) fn regenerate_now(&mut self, obj: ObjectId) {
        let o = &mut self.objects[obj.0 as usize];
        o.remove_all_damage();
        self.tap(obj);
        crate::combat::remove_from_combat(self, obj);
    }

    /// `ev` with its amount multiplied, increased or reduced as `action` says (`None`: an
    /// action that does something else).
    pub(crate) fn modified_amount(
        &self,
        action: &ReplacementAction,
        ctx: &Ctx,
        ev: ReplEvent,
    ) -> Option<ReplEvent> {
        // The amount may depend on the event's ("damage equal to ~'s power", "half that
        // many, rounded down").
        let mut c = ctx.clone();
        c.event = Some(event_info_of(&ev));
        Some(match action {
            ReplacementAction::Multiply(k) => {
                scale_event(ev, |n| n.saturating_mul((*k).max(0) as u32))
            }
            ReplacementAction::Add(v) => {
                let d = self.eval_value(v, &c).max(0) as u32;
                scale_event(ev, |n| n.saturating_add(d))
            }
            // "it deals 2 damage instead": the amount minus (the amount minus 2) is 2, even
            // when that's more than the amount ("If any source would deal 1 or more damage
            // ..., it deals 2 damage ... instead").
            ReplacementAction::Subtract(Value::Diff(a, b))
                if matches!(a.as_ref(), Value::EventAmount)
                    && matches!(b.as_ref(), Value::Const(_)) =>
            {
                let k = self.eval_value(b, &c).max(0) as u32;
                scale_event(ev, |_| k)
            }
            ReplacementAction::Subtract(v) => {
                let d = self.eval_value(v, &c).max(0) as u32;
                scale_event(ev, |n| n.saturating_sub(d))
            }
            _ => return None,
        })
    }

    /// Uses up one application of a limited-use effect applied to `ev`: once for all the
    /// objects entering the battlefield at the same time.
    fn use_up(&mut self, cand: &Candidate, ev: &ReplEvent, unpreventable: bool) {
        if let Some(id) = cand.instance {
            let batch = match ev {
                ReplEvent::Move(m) if m.to == Zone::Battlefield => {
                    self.zones.entry_batch_uses.as_mut()
                }
                ReplEvent::Damage { .. } => self.zones.damage_batch_uses.as_mut(),
                _ => None,
            };
            // (Damage that can't be prevented doesn't use up a prevention effect, so it
            // doesn't count as the event of the batch that used it, CR 615.12.)
            let again = match batch {
                Some(used) if used.contains(&id) => true,
                Some(used) if !unpreventable => {
                    used.push(id);
                    false
                }
                _ => false,
            };
            if !unpreventable && !again {
                if let Some(inst) = self.replacements.iter_mut().find(|r| r.id == id) {
                    if let Some(u) = inst.uses.as_mut() {
                        *u = u.saturating_sub(1);
                    }
                }
            }
        }
    }

    pub(crate) fn apply_replacement(
        &mut self,
        cand: &Candidate,
        ev: ReplEvent,
        applied: &[ReplKey],
    ) -> Vec<ReplEvent> {
        let mut ctx = Ctx::new(cand.source, cand.controller);
        ctx.link = cand.link;
        // CR 615.12: prevention effects applied to damage that can't be prevented prevent
        // nothing (their other effects still happen), and a shield that prevents nothing
        // isn't used up (CR 609.7b).
        let unpreventable = match &ev {
            ReplEvent::Damage {
                source,
                combat,
                target,
                ..
            } => {
                crate::prevention::is_prevention(&cand.def.action)
                    && (crate::prevention::damage_event_cant_be_prevented(
                        self, *source, *target, *combat,
                    ) || crate::prevention::damage_cant_be_prevented_or_redirected(
                        self, *source, *target,
                    ))
            }
            _ => false,
        };
        self.use_up(cand, &ev, unpreventable);
        let key = numeric_key(cand.key);
        let mut action = cand.def.action.clone();
        // "... instead. When you do, ...": the instruction after the modified event (the
        // innermost one's first).
        let mut thens = Vec::new();
        while let ReplacementAction::Then(inner, then) = action {
            let mut c = ctx.clone();
            let info = event_info_of(&ev);
            if let Some(o) = info.object {
                c.vars.insert(vars::IT, vec![Entity::Object(o)]);
                c.nums.insert(FOLLOW_IT, 1);
            }
            c.event = Some(info);
            thens.push((c, *then));
            action = *inner;
        }
        self.post_replacement_effects
            .extend(thens.into_iter().rev());
        // "Reveal that card and put it on top of your library instead": the card is
        // revealed where it is (CR 701.20b) by the player it's moving away from, or by the
        // player who then shuffles it in ("reveal ~ and shuffle it into its owner's library
        // instead"), then the event is modified as any other move elsewhere.
        if let (ReplacementAction::RevealAndMoveInstead(dest), ReplEvent::Move(m)) = (&action, &ev)
        {
            let o = self.obj(m.obj);
            let who = instead_shuffled_by(dest, cand.controller, o.owner).unwrap_or(match o.zone {
                Zone::Hand(p) | Zone::Library(p) | Zone::Graveyard(p) => p,
                _ => o.controller,
            });
            crate::reveal::reveal_in(self, who, &[m.obj], Some(&ctx));
            action = ReplacementAction::MoveInstead(dest.clone());
        }
        // "Instead exile it and you gain 2 life": as with "exile it instead", its zone change
        // goes on to exile (CR 614.6), so it leaves with the others leaving at the same time,
        // still destroyed or sacrificed; the rest happens in the same event.
        if let (ReplacementAction::Instead(effect), ReplEvent::Move(m)) = (&action, &ev) {
            if m.to != Zone::Battlefield {
                if let Some((dest, rest)) =
                    crate::destinations::exiled_instead(effect, cand.source == Some(m.obj))
                {
                    if let Some(rest) = rest {
                        self.do_instead(instead_of(rest, &ev, &ctx, applied), true);
                    }
                    action = ReplacementAction::MoveInstead(dest);
                }
            }
        }
        match (action, ev) {
            (
                ReplacementAction::Prevent
                | ReplacementAction::PreventAmount(_)
                | ReplacementAction::PreventPerSource(_)
                | ReplacementAction::PreventPortion(_)
                | ReplacementAction::PreventAndThen(..),
                ReplEvent::Damage {
                    source,
                    target,
                    amount,
                    combat,
                },
            ) => {
                // Prevention (CR 615): all of the damage, or a shield of N.
                let (limit, then) = match &cand.def.action {
                    ReplacementAction::Prevent => (None, None),
                    ReplacementAction::PreventAmount(v)
                    | ReplacementAction::PreventPerSource(v) => (Some(v.clone()), None),
                    ReplacementAction::PreventAndThen(v, e) => (v.clone(), Some((**e).clone())),
                    _ => (None, None),
                };
                let inst = cand
                    .instance
                    .and_then(|id| self.replacements.iter().position(|r| r.id == id));
                // A budget shared by simultaneous damage events: X of each source's damage
                // (`PreventPerSource`, Cover of Winter), or a static "prevent [up to N] and
                // then ..." whose N counts down as it prevents each 1 damage to its
                // recipient (Rock Hydra's +1/+1 counters, removed right after; CR 615.5,
                // 615.7). Keyed by the source or the recipient.
                let per_source = matches!(cand.def.action, ReplacementAction::PreventPerSource(_));
                let per_recipient = inst.is_none()
                    && matches!(
                        cand.def.action,
                        ReplacementAction::PreventAndThen(Some(_), _)
                    );
                let budget_key = match (per_source, target) {
                    (true, _) => Some(source),
                    (false, Entity::Object(o)) if per_recipient => Some(o),
                    _ => None,
                };
                let used_by_source = |g: &Self| -> u32 {
                    g.prevented_per_source
                        .iter()
                        .filter(|(k, s, _)| *k == key && Some(*s) == budget_key)
                        .map(|(_, _, n)| *n)
                        .sum()
                };
                let division = self
                    .per_source_division
                    .iter()
                    .find(|d| d.0 == key && d.1 == source && d.2 == target)
                    .copied();
                let shield = match &limit {
                    None => None,
                    Some(v) => Some(match inst.and_then(|i| self.replacements[i].remaining) {
                        Some(r) => r,
                        // What's left of X for this source's simultaneous damage.
                        // The part of X its controller put on this recipient.
                        None if per_source && division.is_some() => division.map_or(0, |d| d.3),
                        None if budget_key.is_some() => (self.eval_value(v, &ctx).max(0) as u32)
                            .saturating_sub(used_by_source(self)),
                        None => self.eval_value(v, &ctx).max(0) as u32,
                    }),
                };
                // "Prevent half that damage": part of each damage event, not a shield.
                let portion = match &cand.def.action {
                    ReplacementAction::PreventPortion(v) => {
                        let mut c = ctx.clone();
                        c.event = Some(event_info_of(&ReplEvent::Damage {
                            source,
                            target,
                            amount,
                            combat,
                        }));
                        Some(self.eval_value(v, &c).max(0) as u32)
                    }
                    _ => None,
                };
                // A shield divided among simultaneous damage to several of its recipients
                // (`prevention::divide_shields`): the part put on this damage.
                let cap = division
                    .filter(|_| inst.is_some())
                    .map_or(u32::MAX, |d| d.3);
                let prevented = if unpreventable {
                    0
                } else if let Some(p) = portion {
                    p.min(amount)
                } else {
                    shield.map_or(amount, |s| s.min(amount)).min(cap)
                };
                if let (Some(i), Some(s)) = (inst, shield) {
                    if !unpreventable {
                        let rem = s - prevented;
                        self.replacements[i].remaining = Some(rem);
                        if rem == 0 {
                            self.replacements.remove(i);
                        }
                    }
                }
                if let (true, Some(i)) = (
                    (per_source || inst.is_some()) && !unpreventable,
                    self.per_source_division
                        .iter()
                        .position(|d| d.0 == key && d.1 == source && d.2 == target),
                ) {
                    let d = &mut self.per_source_division[i].3;
                    *d = d.saturating_sub(prevented);
                }
                // (Each 1 damage that can't be prevented costs Rock Hydra a counter too, which
                // other damage then isn't prevented for: CR 615.12.)
                let used = match per_recipient && unpreventable {
                    true => shield.unwrap_or(0).min(amount),
                    false => prevented,
                };
                if let (Some(b), true) = (budget_key, used > 0) {
                    self.prevented_per_source.push((key, b, used));
                }
                crate::prevention::damage_prevented(
                    self,
                    key,
                    cand.source,
                    source,
                    target,
                    prevented,
                );
                if let Some(e) = then {
                    // CR 615.5: the rest of the effect happens immediately afterward.
                    let mut c = ctx.clone();
                    let mut info = event_info_of(&ReplEvent::Damage {
                        source,
                        target,
                        amount,
                        combat,
                    });
                    info.amount = signed(prevented);
                    c.event = Some(info);
                    c.nums.insert(crate::prevention::THAT_DAMAGE, amount as i64);
                    // Applied to simultaneous damage events, a prevention effect is
                    // applied once: its instruction happens once, for all the damage
                    // (once for each recipient if it's about the recipient).
                    let per_recipient = crate::prevention::followup_about_recipient(&e);
                    // Putting a fixed number of counters happens for each damage event ("If a
                    // source would deal damage": one for each, Nine Lives); shield counters
                    // are one effect for all of it (CR 122.1c).
                    // So does what a static ability about a source's damage says ("If a
                    // source you control would deal damage to an opponent", The Mindskinner).
                    let per_event = (crate::prevention::followup_each_event(&e)
                        || inst.is_none() && crate::prevention::about_a_source(&cand.def.event))
                        && !crate::counter_rules::is_shield_prevention(&cand.key);
                    let recipient = |c: &Ctx| c.event.as_ref().map(|i| (i.object, i.player));
                    let this = recipient(&c);
                    // Once for each source if it's about the source (Judgment of
                    // Alexander's "to that creature").
                    let about_source = crate::prevention::followup_about_source(&e);
                    let source_of = |c: &Ctx| c.event.as_ref().and_then(|i| i.other);
                    let this_source = source_of(&c);
                    // Damage that can't be prevented makes no difference to any of this: it's
                    // still one application for all the damage dealt at once (CR 615.12a;
                    // register `prevention-additional-effect-once-for-unpreventable-damage`).
                    let this_event = ReplEvent::Damage {
                        source,
                        target,
                        amount,
                        combat,
                    };
                    let followup = crate::prevention::Followup {
                        key: cand.key,
                        text: cand.text.clone(),
                        chooser: self.affected_player(&this_event),
                        after: (applied.iter().copied())
                            .filter(|k| *k != cand.key)
                            .collect(),
                        ctx: c,
                        effect: e,
                    };
                    match self.prevention_followups.as_mut() {
                        Some(list) if per_event => list.push(followup),
                        Some(list) => match list.iter_mut().find(|f| {
                            f.key == cand.key
                                && (!per_recipient || recipient(&f.ctx) == this)
                                && (!about_source || source_of(&f.ctx) == this_source)
                        }) {
                            Some(first) => {
                                if let Some(ev) = first.ctx.event.as_mut() {
                                    ev.amount = ev.amount.saturating_add(signed(prevented));
                                }
                                *first
                                    .ctx
                                    .nums
                                    .entry(crate::prevention::THAT_DAMAGE)
                                    .or_insert(0) += amount as i64;
                                first.after.extend(followup.after);
                            }
                            None => list.push(followup),
                        },
                        None => {
                            (self.post_replacement_effects).push((followup.ctx, followup.effect))
                        }
                    }
                }
                let left = amount - prevented;
                if left == 0 {
                    vec![]
                } else {
                    vec![ReplEvent::Damage {
                        source,
                        target,
                        amount: left,
                        combat,
                    }]
                }
            }
            (ReplacementAction::EnterTransformed, ReplEvent::Move(mut m)) => {
                // Only a permanent represented by a double-faced card or token can enter
                // transformed (CR 712.7, 701.27j); any other permanent just enters.
                if crate::transform_rules::can_enter_transformed(self, m.obj) {
                    m.etb.transformed = true;
                }
                vec![ReplEvent::Move(m)]
            }
            (ReplacementAction::EnterTapped, ReplEvent::Move(mut m)) => {
                m.etb.tapped = true;
                vec![ReplEvent::Move(m)]
            }
            (ReplacementAction::EnterUntapped, ReplEvent::Move(mut m)) => {
                m.etb.tapped = false;
                vec![ReplEvent::Move(m)]
            }
            (ReplacementAction::EnterAttacking, ReplEvent::Move(mut m)) => {
                m.etb.tapped = true;
                // What another effect says it's attacking still applies (CR 508.4e).
                if m.etb.attacking.is_none() {
                    let p = self.entering_controller(&m);
                    m.etb.attacking = crate::combat::choose_attack_target_for_new_attacker(self, p);
                }
                vec![ReplEvent::Move(m)]
            }
            (ReplacementAction::EnterWithCounters(k, v), ReplEvent::Move(mut m)) => {
                let n = self.enter_counters_amount(&ctx, cand.source, &m, &v);
                if k.as_str() == crate::ability::EACH_KIND_ON_SOURCE {
                    // "For each kind of counter on ~, each other Dinosaur you control
                    // enters with a counter of that kind on it" (Blue, Loyal Raptor): that
                    // many of each kind on the source as the permanent enters.
                    if let Some(src) = cand.source.filter(|s| self.is_live(*s)) {
                        let kinds: Vec<CounterKind> = self
                            .obj(src)
                            .counters
                            .iter()
                            .filter(|(_, n)| **n > 0)
                            .map(|(k, _)| k.clone())
                            .collect();
                        for kind in kinds {
                            if n > 0 {
                                m.etb.counters.push((kind, n));
                            }
                        }
                    }
                } else if n > 0 {
                    if crate::entering_counters::goes_with_the_copy(cand) {
                        m.etb.copy_counters.push((k.clone(), n));
                    }
                    m.etb.counters.push((k, n));
                }
                vec![ReplEvent::Move(m)]
            }
            (ReplacementAction::AsEnters(e), ReplEvent::Move(mut m)) => {
                // CR 614.12a: choices required by a replacement effect that modifies how a
                // permanent enters are made before it enters. The effect runs now, with
                // the entering object as its source; choices are stored on that object
                // and carried onto the permanent (see `perform_move`), and entry
                // modifications ("it enters tapped") are applied to this event.
                let mut c = ctx.clone();
                c.source = Some(m.obj);
                c.controller = self.entering_controller(&m);
                c.cast = m.etb.cast.clone();
                c.x = m.etb.cast.as_ref().and_then(|ci| ci.x).unwrap_or(0);
                c.entering = Some(crate::eval::EntryMods::default());
                let linked_before = self.obj(m.obj).linked.clone();
                // CR 614.12: when it's entering as a copy (a copy effect applied earlier,
                // CR 616.1c) or face down, the effect sees it as it would exist on the
                // battlefield ("if its mana value is 4 or less", Thunderous Velocipede with
                // Essence of the Wild or a manifested card).
                let differs = m.etb.copy_of.is_some() || m.etb.face_down.is_some();
                let mut seen = differs.then(|| {
                    self.with_hypothetical_entry(&m, |g| {
                        let o = g.obj(m.obj);
                        (o.chars.clone(), o.copiable_changes.clone())
                    })
                });
                let mut swap = |g: &mut Game| {
                    if let Some((chars, changes)) = &mut seen {
                        let o = &mut g.objects[m.obj.0 as usize];
                        std::mem::swap(&mut o.chars, chars);
                        std::mem::swap(&mut o.copiable_changes, changes);
                    }
                };
                swap(self);
                let effects_before: Vec<u32> = self.effects.iter().map(|x| x.id).collect();
                // CR 614.13a restricts only choices of objects that will also change
                // zones: an effect that moves nothing it chooses ("put a counter on an
                // artifact you control") may choose an object leaving a zone at the same
                // time, or one another entering permanent devours.
                let unmoved = (!crate::entry_replacement_order::moves_objects(&e)).then(|| {
                    (
                        std::mem::take(&mut self.zones.leaving_together),
                        self.zones.hide_claimed_objects(),
                    )
                });
                // What it does happens as the permanent enters, before the instructions
                // other effects left for after its entering (CR 614.6).
                // What it says to do is only recorded (`entry_actions.rs`).
                let applying = EntryRecording::as_it_enters(m.obj);
                let outer = self.zones.recording_entry.replace(applying);
                self.rider_scope(|g| g.exec(&e, &mut c));
                self.zones.recording_entry = outer;
                if let Some((leaving, hidden)) = unmoved {
                    self.zones.leaving_together = leaving;
                    let shown = std::mem::replace(&mut self.zones.entry_actions, hidden);
                    self.zones.entry_actions.extend(shown);
                }
                let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.effects)
                    .into_iter()
                    .partition(|x| {
                        !effects_before.contains(&x.id)
                            && matches!(&x.affected, Affected::Objects(v) if v == &[m.obj])
                    });
                self.effects = rest;
                // "As this artifact enters, you may have it become a copy of any creature on the
                // battlefield until end of turn" (Cursed Mirror).
                if mine.iter().any(|e| e.copies()) {
                    m.etb.undo_what_goes_with_the_copy();
                }
                m.etb.as_enters_effects.extend(mine);
                swap(self);
                for (link, objs) in self.obj(m.obj).linked.clone() {
                    for o in objs {
                        if !linked_before.get(&link).is_some_and(|v| v.contains(&o)) {
                            m.etb.exiled_as_it_entered.push((link, o));
                        }
                    }
                }
                if let Some(em) = c.entering.take() {
                    m.etb.tapped |= em.tapped;
                    m.etb.counters.extend(em.counters);
                    m.etb.counters_by.extend(em.counters_by);
                    // The exceptions of its own "enter as a copy" abilities apply to the
                    // copy effect the next of those creates (CR 707.9).
                    m.etb.own_copy_exceptions.extend(em.copy_exceptions);
                    m.etb.own_copy_extras.extend(em.copy_extras);
                    m.etb.copiable_mods.extend(em.copiable);
                    if let Some(a) = em.attach_to {
                        m.etb.attach_to = Some(a);
                        m.etb.attach_options.clear();
                        m.etb.attach_specified = true;
                    }
                    if em.graveyard_instead {
                        // CR 614.1c: it goes to its owner's graveyard instead, as it is.
                        let owner = self.obj(m.obj).owner;
                        m.to = Zone::Graveyard(owner);
                        m.etb = m.etb.put_elsewhere_instead();
                        return vec![ReplEvent::Move(m)];
                    }
                    // "It enters as a copy of one of those cards" (CR 707.9).
                    if let Some(o) = em.copy_of {
                        m.etb.keep_earlier_copy(self, m.obj);
                        // CR 707.9e, 707.9g: as for `EnterAsCopy`.
                        m.etb.copy_exceptions = std::mem::take(&mut m.etb.own_copy_exceptions);
                        m.etb.copy_extras = std::mem::take(&mut m.etb.own_copy_extras);
                        m.etb.copy_of = Some(o);
                        m.etb.copy_values = Some((o, Box::new(self.obj(o).copiable.clone())));
                        m.etb.copy_effect = Some(self.new_effect_id());
                        m.etb.copied_abilities_have_no_x();
                    }
                    // CR 614.1c: "it enters with haste" — performed on the permanent as
                    // it's put onto the battlefield.
                    for e in em.on_entry {
                        m.etb.as_enters.push((c.clone(), e));
                    }
                    if em.prepared {
                        // CR 723.3a/c: it gains the designation (and its prepare-spell
                        // copy is created) as it's put onto the battlefield.
                        m.etb.as_enters.push((
                            c.clone(),
                            Effect::SetPrepared {
                                what: Sel::This,
                                prepared: true,
                            },
                        ));
                    }
                }
                vec![ReplEvent::Move(m)]
            }
            (
                ReplacementAction::EnterAsCopy {
                    filter,
                    optional,
                    tapped,
                },
                ReplEvent::Move(mut m),
            ) => {
                // "enter as a copy of [this creature]" refers to the effect's source.
                let c = ctx.clone();
                let mut cands: Vec<ObjectId> = self
                    .objects_matching(&filter, &c)
                    .into_iter()
                    .filter(|o| *o != m.obj)
                    .collect();
                // A permanent locked in as the effect was created ("they enter as copies of
                // the chosen creature") that has left the battlefield: its copiable values
                // as it last existed there (Mystic Reflection's rulings).
                if let (true, Filter::Objects(v)) = (cands.is_empty(), &filter) {
                    cands = v
                        .iter()
                        .copied()
                        .filter(|o| !self.is_live(*o) && self.obj(*o).zone == Zone::Battlefield)
                        .collect();
                }
                // "You may have ~ enter as a copy": "you" is the player it enters under
                // the control of (CR 109.5), who chooses before it enters (CR 614.12a),
                // e.g. each player for their own card put onto the battlefield by Show
                // and Tell.
                let chooser = self.entering_controller(&m);
                let min = if optional { 0 } else { 1 };
                let chosen = self.ask_objects(
                    chooser,
                    Some(m.obj),
                    "Choose an object to copy",
                    cands,
                    min,
                    1,
                );
                if let Some(o) = chosen.first() {
                    // The copy effect this creates has its own exceptions (CR 707.9); if
                    // it's applied after one it would have entered with, that one's
                    // exceptions (and linked triggered abilities) don't happen
                    // (CR 707.9e, 707.9g). The exceptions the entering permanent's own
                    // "enter as a copy ..., except ..." ability added are that ability's:
                    // a copy effect from another source (Essence of the Wild's) has none
                    // of them, and once the permanent enters as a copy of something else,
                    // its own ability no longer applies (CR 614.12).
                    let own = cand.source == Some(m.obj);
                    m.etb.keep_earlier_copy(self, m.obj);
                    let exceptions = std::mem::take(&mut m.etb.own_copy_exceptions);
                    let extras = std::mem::take(&mut m.etb.own_copy_extras);
                    m.etb.copy_exceptions = if own { exceptions } else { Vec::new() };
                    m.etb.copy_extras = if own { extras } else { Vec::new() };
                    m.etb.copy_of = Some(*o);
                    m.etb.copy_values = Some((*o, Box::new(self.obj(*o).copiable.clone())));
                    m.etb.copy_effect = Some(self.new_effect_id());
                    m.etb.copied_abilities_have_no_x();
                    // "Enter tapped as a copy of": only as a copy (Vesuva's rulings).
                    if tapped {
                        m.etb.tapped = true;
                    }
                } else {
                    // It copies nothing this way: the exceptions of the copy effect this
                    // would have created don't apply (CR 707.9).
                    m.etb.own_copy_exceptions.clear();
                    m.etb.own_copy_extras.clear();
                }
                vec![ReplEvent::Move(m)]
            }
            (
                ReplacementAction::EnterUnderControl(r),
                ReplEvent::CreateTokens {
                    creator,
                    controller,
                    spec,
                    count,
                    source,
                    ..
                },
            ) => {
                // "each token that would be created under an opponent's control this turn
                // is created under your control instead" (Crafty Cutpurse): the same
                // player creates it.
                let controller = self.eval_player(&r, &ctx).unwrap_or(controller);
                vec![ReplEvent::CreateTokens {
                    creator,
                    controller,
                    spec,
                    count,
                    source,
                    by_effect: true,
                }]
            }
            (ReplacementAction::EnterUnderControl(r), ReplEvent::Move(mut m)) => {
                // "enters under the control of an opponent of your choice": the player
                // who would control it chooses among them (CR 614.12a).
                let choice = match &r {
                    PlayerRef::Each(_) => {
                        let cands: Vec<Entity> = self
                            .eval_players(&r, &ctx)
                            .into_iter()
                            .map(Entity::Player)
                            .collect();
                        let chooser = self.entering_controller(&m);
                        self.ask_entities(chooser, Some(m.obj), "Choose a player", cands, 1, 1)
                            .into_iter()
                            .find_map(|e| match e {
                                Entity::Player(p) => Some(p),
                                _ => None,
                            })
                    }
                    _ => self.eval_player(&r, &ctx),
                };
                if let Some(p) = choice {
                    m.etb.controller = Some(p);
                }
                vec![ReplEvent::Move(m)]
            }
            (ReplacementAction::MoveInstead(dest), ReplEvent::Move(mut m)) => {
                // CR 614.6: the modified event moves it to the whole destination (tapped,
                // under whose control, with counters, your choice of position, ...).
                let owner = self.obj(m.obj).owner;
                let prepared = self.prepare_destination(&dest, &mut ctx);
                if let (Zone::Library(p), LibraryPosition::Shuffled) = (m.to, m.pos) {
                    m.etb.still_shuffled = Some((p, crate::actions::shuffled_by(&m, p)));
                }
                self.redirect_move(&prepared, &mut m, owner, &ctx);
                m.etb.shuffled_by = instead_shuffled_by(&dest, cand.controller, owner);
                m.etb.owners_shuffle |= dest.owner_shuffles;
                // CR 607.2b, 614.14: a card exiled by a replacement effect is exiled with
                // (linked to) the effect's source. What caused the move still did (CR
                // 614.6): a discard an opponent's spell causes is still that spell's doing
                // once the discarding player's own effect exiles the card (Nephalia
                // Academy's ruling: "When you apply Nephalia Academy’s effect, the card was
                // still discarded.").
                if dest.zone == ZoneKind::Exile && cand.source.is_some() {
                    m.etb.exiled_with = cand.source;
                    m.etb.link = Some(cand.link);
                }
                vec![ReplEvent::Move(m)]
            }
            (ReplacementAction::MoveInstead(dest), ReplEvent::Destroy { obj, .. }) => {
                let owner = self.obj(obj).owner;
                let prepared = self.prepare_destination(&dest, &mut ctx);
                let mut etb = self.destination_etb(&prepared, owner, &ctx);
                etb.shuffled_by = instead_shuffled_by(&dest, cand.controller, owner);
                vec![ReplEvent::Move(MoveEv {
                    obj,
                    to: prepared.zone(owner),
                    pos: prepared.position(),
                    cause: MoveCause::Destroy,
                    by: None,
                    etb,
                    source: cand.source,
                })]
            }
            (ReplacementAction::Prevent, _) => vec![],
            (ReplacementAction::Regenerate, ReplEvent::Destroy { obj, .. }) => {
                // CR 701.19a: remove all damage, tap it, remove it from combat (during a
                // state-based action check, with the check's other actions: `check_sbas`).
                self.history.regenerated.push(obj);
                match self.zones.regenerated_instead.as_mut() {
                    Some(v) => v.push(obj),
                    None => self.regenerate_now(obj),
                }
                if let Some(id) = cand.instance {
                    self.replacements.retain(|r| r.id != id);
                    // "When it regenerates this way, ...": the shield's rider, about the
                    // regenerated permanent.
                    if let Some(i) = self.regeneration_riders.iter().position(|r| r.0 == id) {
                        let (_, mut c, e) = self.regeneration_riders.remove(i);
                        c.vars.insert(vars::IT, vec![Entity::Object(obj)]);
                        self.post_replacement_effects.push((c, e));
                    }
                }
                vec![]
            }
            (
                action @ (ReplacementAction::Multiply(_)
                | ReplacementAction::Add(_)
                | ReplacementAction::Subtract(_)),
                ev,
            ) => self
                .modified_amount(&action, &ctx, ev)
                .filter(|e| {
                    !matches!(action, ReplacementAction::Subtract(_)) || event_amount(e) != Some(0)
                })
                .into_iter()
                .collect(),
            (
                ReplacementAction::LifeFloor(v),
                ReplEvent::LoseLife {
                    player,
                    amount,
                    from_damage,
                },
            ) => {
                // "Damage that would reduce your life total to less than N reduces it to N
                // instead": a player with less than N life loses life normally.
                // The life the player gains as part of the same damage event counts
                // (CR 120.4d): [lose 5, gain 5] doesn't reduce 2 life to less than 1.
                let floor = self.eval_value(&v, &ctx) as i32;
                let amount = if self.life_floor_reduces(player, amount, floor) {
                    (self.life_before_damage(player) - floor) as u32
                } else {
                    amount
                };
                if amount == 0 {
                    vec![]
                } else {
                    vec![ReplEvent::LoseLife {
                        player,
                        amount,
                        from_damage,
                    }]
                }
            }
            (
                ReplacementAction::PlusTokens { spec, count },
                ReplEvent::CreateTokens {
                    creator,
                    controller,
                    spec: tokens,
                    count: n,
                    source,
                    ..
                },
            ) => {
                let original = ReplEvent::CreateTokens {
                    creator,
                    controller,
                    spec: tokens,
                    count: n,
                    source,
                    by_effect: true,
                };
                let mut c = ctx.clone();
                c.event = Some(event_info_of(&original));
                let more = crate::token_limit::amount_created(self, &count, &c);
                // Everything else the creating effect specifies (tapped, attacking) applies
                // to the additional tokens too; they don't get the original tokens'
                // characteristics or abilities.
                let (tapped, attacking) = match &original {
                    ReplEvent::CreateTokens { spec, .. } => (spec.tapped, spec.attacking),
                    _ => (false, None),
                };
                let plus = TokenCreate {
                    chars: crate::tokens::token_characteristics_in(self, &spec, &c),
                    card: crate::tokens::predefined_card(&spec),
                    tapped,
                    attacking,
                    copy_of: None,
                    copy_exceptions: vec![],
                };
                // The same event creates them all (this effect doesn't apply to its own
                // result again, CR 614.5).
                vec![
                    original,
                    ReplEvent::CreateTokens {
                        creator,
                        controller,
                        spec: Box::new(plus),
                        count: more,
                        source,
                        by_effect: true,
                    },
                ]
            }
            (
                ReplacementAction::TokensInsteadOf { specs, each },
                ReplEvent::CreateTokens {
                    creator,
                    controller,
                    spec: tokens,
                    count,
                    source,
                    ..
                },
            ) => {
                let chosen: Vec<TokenSpec> = if each {
                    specs
                } else {
                    let labels = specs
                        .iter()
                        .map(|s| {
                            crate::tokens::token_characteristics_in(self, s, &ctx)
                                .name
                                .to_string()
                        })
                        .collect();
                    let made = self.creation_choices.of(cand.key).kind;
                    let i = made.unwrap_or_else(|| {
                        self.ask_option(ctx.controller, ctx.source, "Create which tokens", labels)
                    });
                    self.creation_choices.of(cand.key).kind = Some(i);
                    specs.get(i).cloned().into_iter().collect()
                };
                chosen
                    .iter()
                    .map(|spec| ReplEvent::CreateTokens {
                        creator,
                        controller,
                        spec: Box::new(TokenCreate {
                            chars: crate::tokens::token_characteristics_in(self, spec, &ctx),
                            card: crate::tokens::predefined_card(spec),
                            tapped: tokens.tapped,
                            attacking: tokens.attacking,
                            copy_of: None,
                            copy_exceptions: vec![],
                        }),
                        count,
                        source,
                        by_effect: true,
                    })
                    .collect()
            }
            (
                ReplacementAction::TokenCopiesInstead { of, choose },
                ReplEvent::CreateTokens {
                    creator,
                    controller,
                    spec: tokens,
                    count,
                    source,
                    by_effect,
                },
            ) => {
                let mut c = ctx.clone();
                let target = match (&of, &choose) {
                    (Some(sel), _) => crate::copy_rules::token_copy_sources(self, sel, &mut c)
                        .into_iter()
                        .next(),
                    (None, Some(f)) => {
                        let made = self.creation_choices.of(cand.key).copied;
                        let chosen = made.or_else(|| {
                            let cands: Vec<ObjectId> = self
                                .permanent_ids()
                                .into_iter()
                                .filter(|o| self.matches(*o, f, &c))
                                .collect();
                            self.ask_objects(
                                c.controller,
                                c.source,
                                "Choose an object to copy",
                                cands,
                                1,
                                1,
                            )
                            .into_iter()
                            .next()
                        });
                        self.creation_choices.of(cand.key).copied = chosen;
                        chosen
                    }
                    (None, None) => None,
                };
                let original = ReplEvent::CreateTokens {
                    creator,
                    controller,
                    spec: tokens,
                    count,
                    source,
                    by_effect,
                };
                let Some(t) = target else {
                    return vec![original];
                };
                let ReplEvent::CreateTokens { spec: tokens, .. } = &original else {
                    return vec![original];
                };
                vec![ReplEvent::CreateTokens {
                    creator,
                    controller,
                    spec: Box::new(TokenCreate {
                        chars: self.obj(t).copiable.clone(),
                        card: self.obj(t).card.clone(),
                        tapped: tokens.tapped,
                        attacking: tokens.attacking,
                        copy_of: Some(t),
                        copy_exceptions: vec![],
                    }),
                    count,
                    source,
                    by_effect: true,
                }]
            }
            (
                ReplacementAction::TokensInstead { spec },
                ReplEvent::CreateTokens {
                    creator,
                    controller,
                    spec: tokens,
                    count,
                    source,
                    ..
                },
            ) => {
                // The tokens' characteristics are entirely replaced; how the effect creates
                // them (tapped, attacking) still applies.
                let instead = TokenCreate {
                    chars: crate::tokens::token_characteristics_in(self, &spec, &ctx),
                    card: crate::tokens::predefined_card(&spec),
                    tapped: tokens.tapped,
                    attacking: tokens.attacking,
                    copy_of: None,
                    copy_exceptions: vec![],
                };
                vec![ReplEvent::CreateTokens {
                    creator,
                    controller,
                    spec: Box::new(instead),
                    count,
                    source,
                    by_effect: true,
                }]
            }
            (
                ReplacementAction::Redirect(sel),
                ReplEvent::Damage {
                    source,
                    target,
                    amount,
                    combat,
                },
            ) => {
                let ev = ReplEvent::Damage {
                    source,
                    target,
                    amount,
                    combat,
                };
                match self.recipient_instead(&sel, &ctx, &ev) {
                    Some(t) => {
                        self.move_division_parts(source, target, t, amount, applied);
                        vec![ReplEvent::Damage {
                            source,
                            target: t,
                            amount,
                            combat,
                        }]
                    }
                    None => vec![ev],
                }
            }
            (
                ReplacementAction::RedirectNext(sel, n),
                ReplEvent::Damage {
                    source,
                    target,
                    amount,
                    combat,
                },
            ) => {
                let original = ReplEvent::Damage {
                    source,
                    target,
                    amount,
                    combat,
                };
                // CR 614.9: redirection to something no longer valid does nothing (and
                // doesn't use up the shield).
                let Some(to) = self
                    .eval_sel(&sel, &ctx)
                    .into_iter()
                    .next()
                    .filter(|t| self.valid_damage_recipient(*t))
                else {
                    return vec![original];
                };
                let inst = cand
                    .instance
                    .and_then(|id| self.replacements.iter().position(|r| r.id == id));
                let shield = match inst.and_then(|i| self.replacements[i].remaining) {
                    Some(r) => r,
                    None => self.eval_value(&n, &ctx).max(0) as u32,
                };
                // A shield divided among simultaneous damage to several of its recipients
                // (`prevention::divide_shields`): the part put on this damage.
                let division = self
                    .per_source_division
                    .iter()
                    .position(|d| d.0 == key && d.1 == source && d.2 == target)
                    .filter(|_| inst.is_some());
                let cap = division.map_or(u32::MAX, |i| self.per_source_division[i].3);
                let moved = shield.min(amount).min(cap);
                if let Some(d) = division {
                    let d = &mut self.per_source_division[d].3;
                    *d = d.saturating_sub(moved);
                }
                self.move_division_parts(source, target, to, moved, applied);
                if let Some(i) = inst {
                    let rem = shield - moved;
                    self.replacements[i].remaining = Some(rem);
                    if rem == 0 {
                        self.replacements.remove(i);
                    }
                }
                // (Some of it dealt to what's dealt the rest, too, is still one event: register
                // `one-source-one-recipient-at-once-is-one-damage-event`.)
                if to == target {
                    return vec![original];
                }
                let mut out = Vec::new();
                if moved > 0 {
                    out.push(ReplEvent::Damage {
                        source,
                        target: to,
                        amount: moved,
                        combat,
                    });
                }
                if amount > moved {
                    out.push(ReplEvent::Damage {
                        source,
                        target,
                        amount: amount - moved,
                        combat,
                    });
                }
                out
            }
            (ReplacementAction::Instead(effect), ev) => {
                // (All of the event's reducing the life total, `event_reduces_life_to`.)
                let of_all;
                let applied = match (&cand.def.event, &ev) {
                    (
                        ReplacementEvent::LifeReducedTo { .. },
                        ReplEvent::LoseLife { player, .. },
                    ) => {
                        of_all = self.replace_reduction(*player, applied);
                        &of_all
                    }
                    _ => applied,
                };
                if let Some(lost) = self.lost_instead_of_gained(&effect, &ev, &ctx) {
                    return lost;
                }
                let instead = instead_of(*effect, &ev, &ctx, applied);
                match ev {
                    // What's done instead of an object's entering is part of working out how
                    // the objects of the move enter (`entry_actions.rs`).
                    ReplEvent::Move(m) if m.to == Zone::Battlefield => {
                        crate::entry_actions::instead_of_entering(self, m, instead)
                    }
                    ReplEvent::Damage { .. }
                        if crate::damage_together::joins_waiting(self, cand, &ev, &instead) =>
                    {
                        vec![]
                    }
                    ReplEvent::Damage { .. }
                    | ReplEvent::Destroy { .. }
                    | ReplEvent::GainLife { .. }
                    | ReplEvent::LoseLife { .. } => {
                        self.do_instead(instead, true);
                        vec![]
                    }
                    _ => {
                        self.do_instead(instead, false);
                        vec![]
                    }
                }
            }
            (ReplacementAction::Also(effect), ev) => {
                let mut c = ctx.clone();
                c.event = Some(event_info_of(&ev));
                self.post_replacement_effects.push((c, *effect));
                vec![ev]
            }
            (ReplacementAction::AlsoFirst(effect), ev) => {
                let mut c = ctx.clone();
                c.event = Some(event_info_of(&ev));
                self.repl_context.push(applied.to_vec());
                self.rider_scope(|g| crate::reveal::until_done(g, |g| g.exec(&effect, &mut c)));
                self.repl_context.pop();
                vec![ev]
            }
            (_, ev) => vec![ev],
        }
    }

    /// What the damage `ev` is dealt to instead ("... is dealt to `sel` instead"), which may be
    /// relative to it ("to that source's controller"). CR 614.9: a redirection to something no
    /// longer valid does nothing.
    fn recipient_instead(&self, sel: &Sel, ctx: &Ctx, ev: &ReplEvent) -> Option<Entity> {
        let mut c = ctx.clone();
        c.event = Some(event_info_of(ev));
        let to = self.eval_sel(sel, &c).into_iter().next();
        to.filter(|t| self.valid_damage_recipient(*t))
    }

    /// What `c` has the damage `ev` dealt to instead, if that's what it does.
    pub(crate) fn redirected_to(&self, c: &Candidate, ev: &ReplEvent) -> Option<Entity> {
        let (ReplacementAction::Redirect(sel) | ReplacementAction::RedirectNext(sel, _)) =
            &c.def.action
        else {
            return None;
        };
        let mut ctx = Ctx::new(c.source, c.controller);
        ctx.link = c.link;
        self.recipient_instead(sel, &ctx, ev)
    }

    /// What "that player loses that much life instead" (Tainted Remedy) makes of a player's
    /// gaining life: a loss of life in its place, which the effects that look at what the whole
    /// event does to a life total look at with the rest of it, and which others can apply to (CR
    /// 614.6, 616.1f). A player who can't lose life loses none ("Effects that replace an event
    /// with ... having you lose life will end up replacing the event with nothing.", Platinum
    /// Emperion's ruling).
    fn lost_instead_of_gained(
        &self,
        effect: &Effect,
        ev: &ReplEvent,
        ctx: &Ctx,
    ) -> Option<Vec<ReplEvent>> {
        let (Effect::LoseLife { who, n }, ReplEvent::GainLife { .. }) = (effect, ev) else {
            return None;
        };
        let mut ctx = ctx.clone();
        ctx.event = Some(event_info_of(ev));
        let amount = self.eval_value(n, &ctx).max(0) as u32;
        let mut players = self.eval_players(who, &ctx);
        players.retain(|p| amount > 0 && self.player(*p).in_game() && !self.cant_lose_life(*p));
        let lost = players.into_iter().map(|player| ReplEvent::LoseLife {
            player,
            amount,
            from_damage: false,
        });
        Some(lost.collect())
    }

    /// Does what an effect has happen instead of an event, or with what it changed that event
    /// into: as the effect applies to it, or (`waits`) once the events that happen at the same
    /// time have happened ([`crate::zones::ZoneState::instead_waiting`]).
    pub(crate) fn do_instead(&mut self, instead: Instead, waits: bool) {
        if instead.effect.is_some() {
            if let (true, Some(waiting)) = (waits, &mut self.zones.instead_waiting) {
                waiting.push(instead);
                return;
            }
            self.keep_before();
        }
        // (With the events at the same time, it's one event: CR 603.2c, 614.6.)
        let simultaneous = self.zones.batch_statics.is_some();
        self.batch_hold += simultaneous as u32;
        self.carry_out_instead(instead);
        self.batch_hold -= simultaneous as u32;
    }

    /// Does what an effect has happen instead of an event, and leaves the draws for after
    /// the event. In what's done of a batch it's one event with the rest of it (CR 614.6), so
    /// it doesn't find what that has put somewhere.
    pub(crate) fn carry_out_instead(&mut self, instead: Instead) {
        let mut c = instead.ctx;
        let batch = self.zones.batch_statics.as_ref();
        let before = batch.and_then(|b| b.before.as_ref());
        c.arrived_meanwhile = before.map(|b| b.objects..self.objects.len() as u32);
        if let Some(effect) = &instead.effect {
            self.exec_replacing(effect, &mut c, &instead.applied);
        }
        if let Some(rest) = instead.after {
            // (Which finds everything the event has put somewhere.)
            c.arrived_meanwhile = None;
            c.repl_applied = instead.applied;
            self.post_replacement_effects.push((c, rest));
        }
    }

    /// Carries out the instructions that replace an event as their effect applies to it,
    /// after the effects `applied` to it so far. The instructions effects applied earlier
    /// left for after the modified event wait for it: the events these cause (Heart of
    /// Yavimaya's Forest sacrifice) don't run them (CR 614.6, 616.1).
    ///
    /// What they do is one event, however many things that is: the static effects that
    /// existed before it apply to all of it (CR 614.4), also one whose source it moves.
    /// Thalia, Heretic Cathar, exiled for Kalitas, Traitor of Ghet, has the Zombie created
    /// for her enter tapped (register `replacing-instructions-run-as-the-effect-applies`).
    /// Not for instructions that draw cards: the draws come one at a time after what's
    /// before them (CR 121.7), so the effects there by then apply to each (Blood
    /// Scrivener's "while you have no cards in hand", once Chains of Mephistopheles had
    /// its player discard their last card).
    fn exec_replacing(&mut self, effect: &Effect, c: &mut Ctx, applied: &[ReplKey]) {
        let outer_statics =
            (!crate::draw_rules::draws_cards(effect)).then(|| self.open_batch_statics(true));
        self.repl_context.push(applied.to_vec());
        self.rider_scope(|g| crate::reveal::until_done(g, |g| g.exec(effect, c)));
        self.repl_context.pop();
        if let Some(outer) = outer_statics {
            self.close_batch_statics(outer);
        }
    }

    /// `amount` of the damage `source` would deal to `from` is dealt to `to` instead (CR
    /// 614.9): the parts of it the prevention effects not yet applied to that damage were
    /// divided to prevent (`per_source_division`, Cover of Winter's X or a divided shield)
    /// go with it, up to that amount, to the part each has for `to` (made if `to` has none:
    /// even a part of 0 keeps the effect from preventing more of that damage there than
    /// its controller divided). Applying the redirection first, the damage still meets
    /// those effects, the affected player's choice (CR 616.1), and they still prevent what
    /// their controller divided (Cover of Winter's ruling: "as long as the total amount of
    /// that creature's damage that would be prevented is X";
    /// `per-source-prevention-division`, `shield-divided-among-recipients`).
    fn move_division_parts(
        &mut self,
        source: ObjectId,
        from: Entity,
        to: Entity,
        amount: u32,
        applied: &[ReplKey],
    ) {
        if from == to || amount == 0 {
            return;
        }
        let applied: Vec<u64> = applied.iter().map(|k| numeric_key(*k)).collect();
        let mut moved: Vec<(u64, u32)> = Vec::new();
        for d in self.per_source_division.iter_mut() {
            if d.1 == source && d.2 == from && !applied.contains(&d.0) {
                let n = d.3.min(amount);
                d.3 -= n;
                moved.push((d.0, n));
            }
        }
        for (key, n) in moved {
            match self
                .per_source_division
                .iter_mut()
                .find(|d| d.0 == key && d.1 == source && d.2 == to)
            {
                Some(d) => d.3 += n,
                None => self.per_source_division.push((key, source, to, n)),
            }
        }
    }

    pub fn valid_damage_recipient(&self, e: Entity) -> bool {
        match e {
            Entity::Player(p) => self.player(p).in_game(),
            Entity::Object(o) => {
                let ob = self.obj(o);
                // A phased-out permanent can't be dealt damage (CR 702.26b).
                self.is_live(o)
                    && ob.zone == Zone::Battlefield
                    && !ob.phased_out
                    && (ob.is_creature()
                        || ob.is(CardType::Planeswalker)
                        || ob.is(CardType::Battle))
            }
        }
    }
}

/// Characteristics of an object about to enter the battlefield, with the controller it
/// will have there (CR 614.12).
struct EnteringView<'c> {
    obj: ObjectId,
    controller: PlayerId,
    /// Its characteristics as it would exist on the battlefield, if they differ from its
    /// current ones (see [`Game::matches_entering`]).
    chars: Option<&'c Characteristics>,
}

impl crate::eval::View for EnteringView<'_> {
    fn chars<'a>(&'a self, g: &'a Game, id: ObjectId) -> &'a Characteristics {
        match self.chars {
            Some(c) if id == self.obj => c,
            _ => &g.obj(id).chars,
        }
    }
    fn controller(&self, g: &Game, id: ObjectId) -> PlayerId {
        if id == self.obj {
            self.controller
        } else {
            g.obj(id).controller
        }
    }
    fn controller_override(&self, id: ObjectId) -> Option<PlayerId> {
        (id == self.obj).then_some(self.controller)
    }
}

/// The [`repl_class`] of a self-replacement effect (CR 614.15, 616.1a).
const SELF_CLASS: u8 = 0;
/// The [`repl_class`] of a "can't" effect (CR 614.17).
pub(crate) const CANT_CLASS: u8 = 1;
/// The [`repl_class`] of an effect that changes under whose control an object enters the
/// battlefield (CR 616.1b).
const CONTROL_CLASS: u8 = 2;
/// The [`repl_class`] of an effect that has an object enter the battlefield as a copy (CR
/// 616.1c).
const COPY_CLASS: u8 = 3;
/// The [`repl_class`] of an effect that has a card enter the battlefield with its back face
/// up (CR 616.1d).
pub(crate) const BACK_FACE_CLASS: u8 = 4;
/// The [`repl_class`] of a resolving spell's or ability's own effect on the permanent it puts
/// onto the battlefield that asks what that permanent is ("If its mana cost contains {X}, it
/// enters with a number of +1/+1 counters on it ...", "... if it's a creature"). The First
/// Tyrannic War's ruling judges it by the permanent as it would enter, as a copy if it's one,
/// "regardless of the original card's mana cost": after the effects above that decide what
/// the permanent is, before any other (register
/// `conditional-entry-of-an-instruction-judged-after-copy-effects`).
const AS_IT_ENTERS_CLASS: u8 = 5;
/// The [`repl_class`] of any other effect (CR 616.1e).
pub(crate) const ANY_CLASS: u8 = 6;

/// Whether an effect performed as a permanent enters makes it a copy of something for a
/// while (Cursed Mirror).
fn becomes_copy(e: &Effect) -> bool {
    match e {
        Effect::May { effect, .. } => becomes_copy(effect),
        Effect::BecomeCopy {
            what: Sel::This, ..
        }
        | Effect::BecomeCopyExcept {
            what: Sel::This, ..
        } => true,
        _ => false,
    }
}

/// Whether a replacement is the part of an "enter as a copy" ability that holds the
/// exceptions of its copy effect and what goes with it ("..., except it's an artifact in
/// addition to its other types", "If you do, it gains haste", CR 707.9). It only notes them
/// for the copy effect (`EtbInfo::own_copy_exceptions`), so it's applied right before the
/// part that chooses what to copy, while the permanent still has the ability.
fn is_copy_rider(a: &ReplacementAction) -> bool {
    fn notes(e: &Effect) -> bool {
        match e {
            Effect::EnterCopyExceptions(_) | Effect::EnterCopyExtra { .. } => true,
            Effect::Seq(v) => !v.is_empty() && v.iter().all(notes),
            Effect::If {
                then, otherwise, ..
            } => notes(then) && (matches!(**otherwise, Effect::Noop) || notes(otherwise)),
            _ => false,
        }
    }
    matches!(a, ReplacementAction::AsEnters(e) if notes(e))
}

/// Which effects are applied first (CR 616.1a-e). `created`: a resolving spell or ability made
/// the effect, which isn't a permanent's static ability (whose exceptions to what it copies
/// are applied with that, whatever they're flagged as).
fn repl_class(d: &ReplacementDef, created: bool, ev: &ReplEvent) -> u8 {
    if d.self_replacement {
        return match d.event {
            ReplacementEvent::EntersBattlefield(_) if created => AS_IT_ENTERS_CLASS,
            _ => SELF_CLASS,
        };
    }
    // "Counters can't be put on ..." / "can't get counters" (modeled as an effect that
    // prevents the event): a "can't" effect, not a replacement effect (CR 614.17). An event
    // that can't happen can be replaced only by a self-replacement effect (CR 614.17c), so
    // it applies before any other effect, which doesn't get to modify the event, and no
    // choice among them is offered.
    if matches!(
        ev,
        ReplEvent::AddCounters { .. } | ReplEvent::AddCountersTogether { .. }
    ) && matches!(d.action, ReplacementAction::Prevent)
        && !d.optional
    {
        return CANT_CLASS;
    }
    // An effect that changes under whose control tokens would be created applies before
    // the effects that modify how they're created (Divine Visitation's rulings).
    if matches!(ev, ReplEvent::CreateTokens { .. })
        && matches!(d.action, ReplacementAction::EnterUnderControl(_))
    {
        return CONTROL_CLASS;
    }
    if let ReplEvent::Move(m) = ev {
        if m.to == Zone::Battlefield {
            match &d.action {
                ReplacementAction::EnterUnderControl(_) => return CONTROL_CLASS,
                ReplacementAction::EnterAsCopy { .. } => return COPY_CLASS,
                // "As ~ enters, ... it enters as a copy of one of those cards" (The
                // Mimeoplasm): a copy effect too (CR 616.1c).
                ReplacementAction::AsEnters(e) if matches!(e.as_ref(), Effect::Procedure(p) if p.enters_as_copy()) => {
                    return COPY_CLASS
                }
                // "As ~ enters, you may have it become a copy of any creature on the
                // battlefield until end of turn" (Cursed Mirror).
                ReplacementAction::AsEnters(e) if becomes_copy(e) => return COPY_CLASS,
                // The exceptions of an "enter as a copy" ability, compiled into a part of
                // their own: that ability is one copy effect.
                a if is_copy_rider(a) => return COPY_CLASS,
                ReplacementAction::EnterTransformed => return BACK_FACE_CLASS,
                _ => {}
            }
        }
    }
    ANY_CLASS
}

fn scale_event(ev: ReplEvent, f: impl Fn(u32) -> u32) -> ReplEvent {
    match ev {
        ReplEvent::Damage {
            source,
            target,
            amount,
            combat,
        } => ReplEvent::Damage {
            source,
            target,
            amount: f(amount),
            combat,
        },
        ReplEvent::GainLife { player, amount } => ReplEvent::GainLife {
            player,
            amount: f(amount),
        },
        ReplEvent::LoseLife {
            player,
            amount,
            from_damage,
        } => ReplEvent::LoseLife {
            player,
            amount: f(amount),
            from_damage,
        },
        // CR 614.16: "If an effect would put one or more counters on a permanent" (Doubling
        // Season) applies "if another replacement or prevention effect does so, even if the
        // original event being modified wasn't itself an effect": Pir, Imaginative Rascal
        // makes the counters of a loyalty cost an effect's (register
        // `counters-a-replacement-effect-changed-are-put-by-an-effect`).
        ReplEvent::AddCounters {
            target,
            kind,
            n,
            source,
            by,
            origin: _,
        } => ReplEvent::AddCounters {
            target,
            kind,
            n: f(n),
            source,
            by,
            origin: crate::events::CounterOrigin::Effect,
        },
        ReplEvent::CreateTokens {
            creator,
            controller,
            spec,
            count,
            source,
            by_effect: _,
        } => ReplEvent::CreateTokens {
            creator,
            controller,
            spec,
            count: f(count),
            source,
            by_effect: true,
        },
        ReplEvent::Action {
            kind,
            player,
            object,
            amount,
        } => ReplEvent::Action {
            kind,
            player,
            object,
            amount: f(amount),
        },
        other => other,
    }
}

pub(crate) fn event_amount(ev: &ReplEvent) -> Option<u32> {
    match ev {
        ReplEvent::Damage { amount, .. }
        | ReplEvent::GainLife { amount, .. }
        | ReplEvent::LoseLife { amount, .. } => Some(*amount),
        ReplEvent::AddCounters { n, .. } => Some(*n),
        ReplEvent::AddCountersTogether { parts, .. } => {
            Some(parts.iter().fold(0, |a, p| a.saturating_add(p.1)))
        }
        ReplEvent::CreateTokens { count, .. } => Some(*count),
        ReplEvent::Action { amount, .. } => Some(*amount),
        _ => None,
    }
}

/// A context flag: "it" in an instruction performed after a replacement's modified event
/// (`ReplacementAction::Then`) is the object the event moved, wherever it went ("exile it
/// instead. Return it to the battlefield ...", CR 400.7: the same card, followed).
pub const FOLLOW_IT: Var = vars::USER + 4242;

/// What `effect`, applied after `applied`, has happen instead of `ev`, or with what it changed
/// `ev` into ([`Game::do_instead`]).
fn instead_of(effect: Effect, ev: &ReplEvent, ctx: &Ctx, applied: &[ReplKey]) -> Instead {
    let mut c = ctx.clone();
    c.event = Some(event_info_of(ev));
    // CR 614.6: the modified event is caused by what caused the replaced one. A spell or
    // ability that would have destroyed a permanent destroys what the replacement effect
    // destroys instead; lethal damage's state-based action does if it would have (umbra armor,
    // CR 702.89a).
    if let ReplEvent::Destroy { source, by, .. } = ev {
        c.cause = Some(crate::event_causes::Cause {
            obj: *source,
            by: *by,
        });
    }
    // CR 121.7: card draws resulting from a replacement or prevention effect happen after the
    // parts of the original event that weren't replaced. A keyword action replaced entirely
    // leaves no such part, and its instructions must run while this effect is known to have
    // applied (CR 614.5: "instead you draw a card, then that creature connives").
    let draws_after = !matches!(ev, ReplEvent::Draw { .. } | ReplEvent::Action { .. })
        && crate::draw_rules::draws_cards(&effect);
    // What it does before the draws ("instead shuffle your hand, your graveyard, and all
    // permanents you own into your library, then draw seven cards") is part of the event (CR
    // 614.6).
    let (effect, after) = if draws_after {
        let (first, rest) = crate::draw_rules::split_at_draws(effect);
        (first, Some(rest))
    } else {
        (Some(effect), None)
    };
    Instead {
        ctx: c,
        effect,
        after,
        applied: applied.to_vec(),
        log: crate::replace_log::open_record(),
    }
}

/// An event's amount as life totals and [`EventInfo::amount`] count, stopping at the largest
/// (`life-totals-and-life-stakes-bounded`).
fn signed(n: u32) -> i32 {
    i32::try_from(n).unwrap_or(i32::MAX)
}

pub fn event_info_of(ev: &ReplEvent) -> EventInfo {
    let mut e = EventInfo::default();
    match ev {
        ReplEvent::Move(m) => {
            e.object = Some(m.obj);
            // Why it would move ("creatures played by your opponents", CR 305.1).
            e.cause = Some(m.cause);
            // What moves it: a card discarded to pay its own cycling cost was cycled.
            e.other = m.source;
            // The player who moves it: who plays a land or puts it onto the battlefield
            // ("If an opponent would put a land onto the battlefield, that player ...",
            // Land Equilibrium).
            e.player = m.by;
        }
        ReplEvent::Damage {
            source,
            target,
            amount,
            ..
        } => {
            e.other = Some(*source);
            match target {
                Entity::Player(p) => e.player = Some(*p),
                Entity::Object(o) => e.object = Some(*o),
            }
            e.amount = signed(*amount);
        }
        ReplEvent::Draw { player } | ReplEvent::LoseGame { player } => e.player = Some(*player),
        ReplEvent::GainLife { player, amount } | ReplEvent::LoseLife { player, amount, .. } => {
            e.player = Some(*player);
            e.amount = signed(*amount);
        }
        ReplEvent::AddCounters { target, .. } | ReplEvent::AddCountersTogether { target, .. } => {
            match target {
                Entity::Player(p) => e.player = Some(*p),
                Entity::Object(o) => e.object = Some(*o),
            }
            e.amount = signed(event_amount(ev).unwrap_or(0));
        }
        ReplEvent::CreateTokens { creator, count, .. } => {
            // (The player who creates them: "the first time you would create ... tokens".)
            e.player = Some(*creator);
            e.amount = signed(*count);
        }
        ReplEvent::Destroy { obj, .. } => e.object = Some(*obj),
        ReplEvent::Action {
            player,
            object,
            amount,
            ..
        } => {
            e.player = Some(*player);
            e.object = *object;
            e.amount = signed(*amount);
        }
    }
    e
}

impl Game {
    /// Proposes a keyword action to replacement effects (CR 614.1a, 701): returns the
    /// amount to perform it with ("that many cards plus four"), or `None` if it was
    /// replaced by something else ("proliferate twice instead" performs its own
    /// instructions, during which this effect doesn't apply again, CR 614.5).
    pub fn replace_action(
        &mut self,
        kind: ReplaceableAction,
        player: PlayerId,
        object: Option<ObjectId>,
        amount: u32,
    ) -> Option<u32> {
        let applicable = self.statics_or_instances_have_action(kind);
        if !applicable {
            return Some(amount);
        }
        let evs = self.replace(ReplEvent::Action {
            kind,
            player,
            object,
            amount,
        });
        self.run_post_replacement_effects();
        match evs.into_iter().next() {
            Some(ReplEvent::Action { amount, .. }) => Some(amount),
            _ => None,
        }
    }

    /// Whether any replacement effect watches that keyword action (a fast path).
    fn statics_or_instances_have_action(&mut self, kind: ReplaceableAction) -> bool {
        if self.dirty {
            self.recompute();
        }
        fn watches(e: &ReplacementEvent, kind: ReplaceableAction) -> bool {
            match e {
                ReplacementEvent::Action { kind: k, .. } => *k == kind,
                ReplacementEvent::Where { event, .. } => watches(event, kind),
                _ => false,
            }
        }
        self.statics
            .replacements
            .iter()
            .any(|(_, _, _, _, d)| watches(&d.event, kind))
            || self
                .replacements
                .iter()
                .any(|r| watches(&r.def.event, kind))
    }
}
