//! Characteristic computation: the layer system (CR 613), plus collection of the
//! rule-modifying static effects that apply after it (CR 613.10–613.11).
//!
//! Characteristics are computed in place: each object's `chars`/`controller` is reset
//! to its base values and then modified layer by layer, so filters evaluated during a
//! layer see the interim values produced by earlier layers (CR 613.5, 613.6).

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::*;
use crate::keywords::{Keyword, KeywordKind};
use crate::layer_independence::{changed_by, judged_by};
use crate::object::*;
use crate::types::*;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::Arc;

/// A fast hasher for the layer system's bookkeeping maps, whose keys are small integers
/// (effect keys, object ids, ability uids): the default SipHash took a fifth of the time
/// of a characteristics computation. The maps' iteration order is never relied on (each
/// is sorted or looked up by key).
#[derive(Default, Clone, Copy)]
struct FastHasher(u64);

impl FastHasher {
    #[inline]
    fn add(&mut self, x: u64) {
        self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x51_7c_c1_b7_27_22_0a_95);
    }
}

impl Hasher for FastHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.add(*b as u64);
        }
    }
    #[inline]
    fn write_u8(&mut self, i: u8) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u32(&mut self, i: u32) {
        self.add(i as u64);
    }
    #[inline]
    fn write_u64(&mut self, i: u64) {
        self.add(i);
    }
    #[inline]
    fn write_usize(&mut self, i: usize) {
        self.add(i as u64);
    }
    #[inline]
    fn write_isize(&mut self, i: isize) {
        self.add(i as u64);
    }
    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<FastHasher>>;
type FastSet<K> = HashSet<K, BuildHasherDefault<FastHasher>>;

/// Identifies a continuous effect for ordering and "already started" tracking.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EffKey {
    /// A resolved effect, by index into `Game::effects` at the time of computation.
    Resolved(usize),
    /// A static ability: (source object, ability uid).
    Static(ObjectId, u64),
    /// The keyword counters of one kind on an object (index into [`KEYWORD_COUNTERS`], or,
    /// past its end, of a variant of one of those keywords, "hexproof from white", the
    /// counter kind's position among the object's counters: [`keyword_counter_kind`]),
    /// which grant their keyword in layer 6 at the counters' timestamp (CR 613.1f, 613.7c).
    KwCounter(ObjectId, u8),
}

#[derive(Clone, Debug)]
struct LayerEff {
    key: EffKey,
    /// Timestamp order (CR 613.7): the timestamp, then a secondary order for abilities
    /// granted to an object (see [`Game::static_timestamp`]).
    ts: (Timestamp, Timestamp),
    cda: bool,
    /// What the effect of a static ability is judged by in the layer, and what applying the
    /// effect can change there (`layer_independence.rs`): it plainly doesn't depend on one
    /// that changes none of the former.
    judged_by: crate::layer_independence::Set,
    changes: crate::layer_independence::Set,
}

/// Bookkeeping for one characteristic computation, shared across layers.
#[derive(Default)]
struct LayerState {
    /// Objects each effect applied to when it started to apply (CR 613.6); static
    /// abilities keep applying to them in later layers even if the ability is removed.
    started: FastMap<EffKey, Vec<ObjectId>>,
    /// The ability each static-ability effect comes from.
    abilities: FastMap<EffKey, Ability>,
    /// Timestamp of the effect that granted an ability to an object (CR 613.7a). Also
    /// kept for keyword abilities granted by effects or keyword counters, and for the
    /// abilities derived from them, which share their timestamp.
    grants: FastMap<(ObjectId, u64), Timestamp>,
    /// Timestamp of the last exchange that gave an object the text box it has (CR 612.5), and
    /// so the abilities in it.
    text_boxes: FastMap<ObjectId, Timestamp>,
    /// The abilities keywords stand for (see [`crate::keyword_impls::derived_by_keyword`]),
    /// memoized by the uids of an object's keyword abilities, and the latest ones of each
    /// object.
    derived: FastMap<Vec<u64>, Derived>,
    derived_of: FastMap<ObjectId, (Vec<u64>, Derived)>,
    /// What's been worked out for each keyword ability on the way.
    keyword_memo: crate::keyword_impls::DerivedMemo,
    /// The position of each object (by id) in the objects whose characteristics are
    /// computed (its first, if it were there twice), plus one; 0 for the others.
    positions: Vec<u32>,
    /// Whether an object is there twice (never, as the objects are listed by zone).
    duplicates: bool,
}

impl LayerState {
    fn new(live: &[ObjectId]) -> Self {
        let mut positions = vec![0u32; live.iter().map(|id| id.0 as usize + 1).max().unwrap_or(0)];
        let mut duplicates = false;
        for (pos, id) in live.iter().enumerate().rev() {
            duplicates |= positions[id.0 as usize] != 0;
            positions[id.0 as usize] = pos as u32 + 1;
        }
        LayerState {
            positions,
            duplicates,
            ..Default::default()
        }
    }

    /// The position of `id` among the objects whose characteristics are computed.
    #[inline]
    fn live_position(&self, id: ObjectId) -> Option<usize> {
        match self.positions.get(id.0 as usize) {
            Some(p) if *p > 0 => Some(*p as usize - 1),
            _ => None,
        }
    }
}

/// The candidate effects of one layer, kept between the iterations of
/// [`Game::apply_layer`] (see [`Game::layer_candidates`]).
struct LayerCandidates {
    /// The effects of resolved spells and abilities with modifications in the layer, in
    /// timestamp order ([`eff_order`]).
    resolved: Vec<LayerEff>,
    /// The first of `resolved` that may not have been applied yet.
    next_resolved: usize,
    /// The effects of each object of `live` (by position), gathered when the layer began
    /// or since the last effect applied to it.
    objects: Vec<Vec<LayerEff>>,
    /// Whether every object's effects are still to be gathered (the layer's first
    /// iteration); then the positions whose effects are to be gathered again, each once
    /// (`scheduled`).
    first_pass: bool,
    to_scan: Vec<usize>,
    scheduled: Vec<bool>,
    /// The positions with effects in `objects`, and where each is in that list, plus one
    /// (0 for none).
    nonempty: Vec<usize>,
    in_nonempty: Vec<usize>,
    /// The static-ability effects that started in an earlier layer, by source.
    started_by_src: FastMap<ObjectId, Vec<EffKey>>,
    /// Those whose source isn't in `live`, and their effects in the layer.
    orphans: Vec<EffKey>,
    of_orphans: Vec<LayerEff>,
    /// How many objects there are (`objects`, `scheduled` and `in_nonempty` are made only
    /// once an object has effects in the layer or one was applied to: most layers of most
    /// computations have none).
    len: usize,
}

impl LayerCandidates {
    fn allocate(&mut self) {
        if self.objects.len() != self.len {
            self.objects = vec![Vec::new(); self.len];
            self.scheduled = vec![false; self.len];
            self.in_nonempty = vec![0; self.len];
        }
    }

    /// Keeps `list` as the effects of the object at `pos`.
    #[inline]
    fn set(&mut self, pos: usize, list: Vec<LayerEff>) {
        if list.is_empty() && self.objects.is_empty() {
            return;
        }
        self.allocate();
        match (list.is_empty(), self.in_nonempty[pos]) {
            (false, 0) => {
                self.nonempty.push(pos);
                self.in_nonempty[pos] = self.nonempty.len();
            }
            (true, i) if i > 0 => {
                self.nonempty.swap_remove(i - 1);
                if let Some(moved) = self.nonempty.get(i - 1) {
                    self.in_nonempty[*moved] = i;
                }
                self.in_nonempty[pos] = 0;
            }
            _ => {}
        }
        self.objects[pos] = list;
    }

    /// The effects of objects still to be applied, in no particular order.
    fn of_objects(&self) -> impl Iterator<Item = &LayerEff> + Clone {
        let lists = self.nonempty.iter().map(|pos| &self.objects[*pos]);
        lists.flatten().chain(&self.of_orphans)
    }

    /// The effect `key` has been applied: `pos` is where its object is, if it has one there.
    fn applied(&mut self, key: &EffKey, pos: Option<usize>) {
        let Some(list) = pos.and_then(|pos| self.objects.get_mut(pos)) else {
            return self.of_orphans.retain(|e| e.key != *key);
        };
        if let Some(i) = list.iter().position(|e| e.key == *key) {
            let mut list = std::mem::take(list);
            list.remove(i);
            self.set(pos.unwrap_or_default(), list);
        }
    }

    /// The effects of the object at `pos` are to be gathered again.
    fn schedule(&mut self, pos: usize) {
        if self.first_pass {
            return;
        }
        self.allocate();
        if !self.scheduled[pos] {
            self.scheduled[pos] = true;
            self.to_scan.push(pos);
        }
    }
}

/// What an effect's dependencies are judged by (see [`Game::effect_footprint`]): whether
/// it exists, the objects it applies to, and the values it applies.
type Footprint = (bool, Vec<ObjectId>, Vec<i64>);

/// The dependency analysis of one choice of the next effect to apply (see
/// [`Game::pick_next_effect`]): each effect's footprint as things stand, and whether
/// effect `i` depends on effect `j` (at `i * n + j`), once worked out.
struct DependencyMemo {
    n: usize,
    footprint: Vec<Option<Footprint>>,
    dep: Vec<Option<bool>>,
}

impl DependencyMemo {
    fn new(n: usize) -> Self {
        DependencyMemo {
            n,
            footprint: vec![None; n],
            dep: vec![None; n * n],
        }
    }
}

/// Abilities keywords stand for, each with the uid of its keyword ability.
type Derived = Arc<Vec<(u64, Ability)>>;

fn keyword_uids(c: &Characteristics) -> impl Iterator<Item = u64> + Clone + '_ {
    c.abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Keyword(_)))
        .map(|a| a.uid)
}

/// The abilities the keywords of object `id` stand for, as its interim characteristics
/// stand (CR 702.1), each with the uid of its keyword ability. `None` if it has no
/// keywords.
fn keyword_derived(g: &Game, id: ObjectId, st: &mut LayerState) -> Option<Derived> {
    let c = &g.obj(id).chars;
    let mut kws = keyword_uids(c).peekable();
    kws.peek()?;
    if let Some((sig, d)) = st.derived_of.get(&id) {
        if kws.clone().eq(sig.iter().copied()) {
            return Some(d.clone());
        }
    }
    let sig: Vec<u64> = kws.collect();
    let d = st
        .derived
        .entry(sig.clone())
        .or_insert_with(|| {
            Arc::new(crate::keyword_impls::derived_by_keyword_memo(
                c,
                &mut st.keyword_memo,
            ))
        })
        .clone();
    st.derived_of.insert(id, (sig, d.clone()));
    Some(d)
}

/// The derived static abilities of the object's keywords (CR 702.1) that generate
/// continuous effects, as its interim characteristics stand. Until the end of layer 6
/// they aren't among the object's abilities, but they exist as soon as the keyword does
/// and apply in the layers of their effects (CR 613.1). Each shares the timestamp of its
/// keyword (CR 613.7a): the object's, or that of the effect or keyword counter that gave
/// the object the keyword.
fn derived_statics(g: &Game, id: ObjectId, st: &mut LayerState) -> Vec<Ability> {
    let Some(derived) = keyword_derived(g, id, st) else {
        return vec![];
    };
    let mut out = Vec::new();
    for (kw, a) in derived.iter() {
        let AbilityKind::Static(s) = &a.kind else {
            continue;
        };
        if !matches!(s.effect, StaticEffect::Continuous { .. }) {
            continue;
        }
        share_keyword_timestamp(st, id, *kw, a.uid);
        out.push(a.clone());
    }
    out
}

/// A derived ability has the timestamp of the keyword it comes from (CR 613.7a): that of
/// the effect that granted the keyword, if one did.
fn share_keyword_timestamp(st: &mut LayerState, id: ObjectId, kw: u64, derived: u64) {
    match st.grants.get(&(id, kw)).copied() {
        Some(ts) => st.grants.insert((id, derived), ts),
        None => st.grants.remove(&(id, derived)),
    };
}

/// Counter kinds that grant keyword abilities (CR 122.1b).
pub const KEYWORD_COUNTERS: [&str; 15] = [
    "flying",
    "first strike",
    "double strike",
    "deathtouch",
    "decayed",
    "exalted",
    "haste",
    "hexproof",
    "indestructible",
    "lifelink",
    "menace",
    "reach",
    "shadow",
    "trample",
    "vigilance",
];

fn is_cant_have(m: &Modification) -> bool {
    matches!(m, Modification::CantHaveKeyword(_))
}

/// Whether any of the modifications applies in `layer` (other than "can't have"
/// modifications, which are applied at the end of layer 6).
fn has_layer_mod(mods: &[Modification], layer: Layer) -> bool {
    mods.iter().any(|m| m.layer() == layer && !is_cant_have(m))
}

/// Whether the effect is an unconditional static ability affecting only its own source with
/// type-changing modifications that don't depend on anything else (see
/// `Game::pick_next_effect`).
fn fixed_self_type_cda(e: &LayerEff, st: &LayerState) -> bool {
    let Some(a) = st.abilities.get(&e.key) else {
        return false;
    };
    let AbilityKind::Static(s) = &a.kind else {
        return false;
    };
    let StaticEffect::Continuous { affected, mods } = &s.effect else {
        return false;
    };
    s.condition.is_none()
        && matches!(affected, Filter::Source)
        && mods.iter().all(|m| {
            matches!(
                m,
                Modification::AllCreatureTypes
                    | Modification::AddTypes(_)
                    | Modification::AddSubtypes(_)
                    | Modification::AddSupertypes(_)
            )
        })
}

std::thread_local! {
    /// The controllers of permanents before the characteristics computation in progress.
    static CONTROL_BEFORE: std::cell::RefCell<Option<std::collections::BTreeMap<ObjectId, PlayerId>>> =
        const { std::cell::RefCell::new(None) };
    /// See [`computations`].
    static COMPUTED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many times this thread has computed the characteristics of everything in a game: most
/// of the work of a game, counted for tests of how much an action takes.
pub fn computations() -> u64 {
    COMPUTED.with(|n| n.get())
}

impl Game {
    /// Whether an effect that applied in the layers just computed affects cards in libraries
    /// ("creature cards you own that aren't on the battlefield", CR 611.3a), even one whose
    /// ability was lost in a later layer (CR 613.6: Painter's Servant with Humility).
    fn reaches_libraries(&self, st: &LayerState) -> bool {
        st.started.keys().any(|key| match key {
            EffKey::Static(..) => st.abilities.get(key).is_some_and(|a| {
                matches!(&a.kind, AbilityKind::Static(s)
                    if matches!(&s.effect, StaticEffect::Continuous { affected, .. }
                        if mentions_library(affected)))
            }),
            EffKey::Resolved(i) => match &self.effects[*i].affected {
                Affected::Filter(f) => mentions_library(f),
                // ("Until end of turn, cards you own that aren't on the battlefield ...")
                Affected::Objects(v) => v
                    .iter()
                    .any(|o| self.is_live(*o) && matches!(self.obj(*o).zone, Zone::Library(_))),
            },
            EffKey::KwCounter(..) => false,
        })
    }

    /// Objects whose characteristics are computed: every current object outside libraries
    /// (library cards keep their printed characteristics), and those in libraries while an
    /// effect affects them ([`Game::reaches_libraries`]).
    pub fn live_objects(&self) -> Vec<ObjectId> {
        let mut v: Vec<ObjectId> =
            Vec::with_capacity(self.battlefield.len() + self.stack.len() + 32);
        v.extend(self.battlefield.iter().copied());
        v.extend(self.stack.iter().copied());
        v.extend(self.exile.iter().copied());
        v.extend(self.command.iter().copied());
        v.extend(self.ante.iter().copied());
        for p in &self.players {
            v.extend(p.hand.iter().copied());
            v.extend(p.graveyard.iter().copied());
            // CR 604.3: characteristic-defining abilities function in all zones, so cards
            // in libraries that have one are recomputed too; so are cards with another
            // static ability that functions everywhere ("if this card would be put into
            // a graveyard from anywhere").
            // Likewise the abilities keywords stand for (devoid's).
            v.extend(p.library.iter().copied().filter(|id| {
                if self.libraries_reached {
                    return true;
                }
                let base = &self.obj(*id).base.abilities;
                base.iter().any(|a| {
                    matches!(&a.kind, AbilityKind::Static(s)
                        if s.is_cda || matches!(s.zone, FunctionZone::Anywhere | FunctionZone::AnywhereExcept(_)))
                }) || crate::keyword_impls::derives_ability_functioning_everywhere(base)
            }));
        }
        v
    }

    /// Whether an ability of this object functions where the object currently is
    /// (CR 113.6).
    pub fn ability_functions(&self, obj: &GameObject, zone: FunctionZone, is_cda: bool) -> bool {
        if is_cda {
            return true;
        }
        // CR 702.26b: a phased-out permanent is treated as though it doesn't exist, so even
        // its abilities that function everywhere (eminence) don't.
        if zone == FunctionZone::Anywhere {
            return !obj.phased_out;
        }
        if let FunctionZone::AnywhereExcept(z) = zone {
            return obj.zone.kind() != Some(z) && !obj.phased_out;
        }
        match obj.zone {
            Zone::Battlefield => {
                matches!(
                    zone,
                    FunctionZone::Battlefield | FunctionZone::BattlefieldOrCommand
                ) && !obj.phased_out
            }
            Zone::Stack => zone == FunctionZone::Stack,
            Zone::Hand(_) => zone == FunctionZone::Hand,
            Zone::Graveyard(_) => {
                zone == FunctionZone::Graveyard || zone == FunctionZone::GraveyardOrExile
            }
            Zone::Exile => zone == FunctionZone::Exile || zone == FunctionZone::GraveyardOrExile,
            Zone::Library(_) => zone == FunctionZone::Library,
            Zone::Command => {
                matches!(
                    zone,
                    FunctionZone::Command | FunctionZone::BattlefieldOrCommand
                ) || (zone == FunctionZone::Battlefield && self.command_object_functions(obj))
            }
            _ => false,
        }
    }

    /// Emblems, planes, phenomena, schemes, vanguards, face-up conspiracies and dungeons
    /// have abilities that function in the command zone (CR 114.4, 311, 312, 313, 314, 315, 309).
    pub(crate) fn command_object_functions(&self, obj: &GameObject) -> bool {
        // A face-down card in the command zone (a card in a planar or scheme deck, a
        // hidden agenda) has no functioning abilities.
        if obj.face_down {
            return false;
        }
        obj.kind == ObjKind::Emblem
            || [
                CardType::Plane,
                CardType::Phenomenon,
                CardType::Scheme,
                CardType::Vanguard,
                CardType::Dungeon,
            ]
            .iter()
            .any(|t| obj.chars.is(*t))
            || (obj.chars.is(CardType::Conspiracy) && !obj.face_down)
    }

    /// Recomputes all characteristics and rule effects.
    pub fn recompute(&mut self) {
        self.dirty = false;
        self.as_before_batch(|g| g.recompute_now());
    }

    fn recompute_now(&mut self) {
        self.expire_dependent_effects();
        self.compute_characteristics(true);
        // A "for as long as" condition about characteristics just computed ("for as long
        // as that creature's power remains less than or equal to ~'s power", CR 611.2b)
        // ends the effect now, not at the next recomputation.
        let before = self.dependent_effects_shape();
        self.expire_dependent_effects();
        if self.dependent_effects_shape() != before {
            self.compute_characteristics(true);
        }
        // The same conditions of the durations of abilities waiting on the stack.
        crate::duration_windows::watch(self);
    }

    /// How many effects from resolved spells and abilities exist, and how many objects
    /// they're locked to: what `expire_dependent_effects` can change.
    pub(crate) fn dependent_effects_shape(&self) -> (usize, usize, usize, usize, usize, usize) {
        let locked: usize = self
            .effects
            .iter()
            .map(|e| match &e.affected {
                crate::game::Affected::Objects(v) => v.len(),
                _ => 0,
            })
            .sum();
        (
            self.effects.len(),
            locked,
            self.rule_effects.len(),
            self.player_effects.len(),
            self.replacements.len(),
            self.play_grants.len(),
        )
    }

    /// Computes every object's characteristics, then the rule-modifying effects. With
    /// `side_effects` false (a hypothetical computation, e.g. of how a permanent would
    /// exist on the battlefield, CR 614.12), changes of control aren't acted on.
    pub(crate) fn compute_characteristics(&mut self, side_effects: bool) {
        self.as_before_batch(|g| g.compute_characteristics_now(side_effects));
    }

    fn compute_characteristics_now(&mut self, side_effects: bool) {
        COMPUTED.with(|n| n.set(n.get() + 1));
        let prev_controllers: Vec<(ObjectId, PlayerId)> = self
            .battlefield
            .iter()
            .map(|id| (*id, self.obj(*id).controller))
            .collect();
        // The controllers before this computation, for "other players can't gain control
        // of [it]" (see `apply_mod_to`).
        let outer_controllers =
            CONTROL_BEFORE.with(|c| c.replace(Some(prev_controllers.iter().copied().collect())));

        let mut live = self.live_objects();
        let mut st = self.apply_layers(&live);
        // What affects cards in libraries is known only now. They're computed for as long as
        // something does, and once more, as printed, when nothing does any longer.
        let reached = self.reaches_libraries(&st);
        if !std::mem::replace(&mut self.libraries_reached, reached) && reached {
            live = self.live_objects();
            st = self.apply_layers(&live);
        }

        CONTROL_BEFORE.with(|c| c.replace(outer_controllers));
        // Post-processing.
        let turn = self.turn.number;
        let prev_controllers = if side_effects {
            prev_controllers
        } else {
            vec![]
        };
        let mut control_changed: Vec<ObjectId> = Vec::new();
        for (id, prev) in prev_controllers {
            // CR 702.26d: phasing out doesn't change who controls a permanent, whatever
            // phased out with it; if an effect that gave control of it ends meanwhile, that
            // shows as it phases in (CR 702.26f).
            if !self.is_live(id) || self.obj(id).phased_out {
                continue;
            }
            let now = self.obj(id).controller;
            if now != prev {
                control_changed.push(id);
                // CR 302.6: a control change resets summoning sickness; CR 506.4: removed from combat.
                self.objects[id.0 as usize].summoning_sick = true;
                let ts = self.new_timestamp();
                self.objects[id.0 as usize].control_since = ts;
                crate::combat::remove_from_combat(self, id);
                self.events.push(crate::events::Event::ControlChanged {
                    obj: id,
                    from: prev,
                    to: now,
                });
            }
        }
        let _ = turn;
        // CR 506.4: type changes can remove permanents from combat.
        crate::combat::update_combat_membership(self);
        // CR 702.95e: control and type changes can unpair soulbond pairs; abilities that
        // apply only while paired then stop applying.
        if side_effects && crate::kw::soulbond::update_pairs(self, &control_changed) {
            return self.compute_characteristics_now(true);
        }
        // CR 702.158b: sector designations are lost with the last space sculptor.
        if side_effects {
            crate::kw::space_sculptor::lose_sectors(self);
        }
        // CR 704.5k: how long each permanent has had the world supertype (a card in another
        // zone isn't a permanent; a new object starts counting afresh). Hypothetical
        // computations don't start the clock.
        for id in live.iter().filter(|_| side_effects) {
            let o = &mut self.objects[id.0 as usize];
            if o.zone == Zone::Battlefield && o.chars.has_supertype(Supertype::World) {
                if o.world_since.is_none() {
                    o.world_since = Some(self.next_timestamp);
                }
            } else {
                o.world_since = None;
            }
        }
        // CR 400.11c: cards outside the game have only their own CDAs applied.
        crate::zones::outside_game_characteristics(self);
        // CR 113.7a, 702.26b: phased-out permanents keep their last known information.
        crate::kw::phasing::as_it_last_existed(self);
        self.collect_statics(&st);
        self.compute_player_effects();
        if side_effects {
            // CR 401.5: the revealed top cards of libraries.
            crate::zones::update_revealed_tops(self);
        }
    }

    /// Gives each of `live` the characteristics it has after all the layers (CR 613.1), starting
    /// from what's printed on it, and returns what was worked out on the way.
    fn apply_layers(&mut self, live: &[ObjectId]) -> LayerState {
        // Layer 0: printed values.
        for id in live {
            let o = &mut self.objects[id.0 as usize];
            o.chars = o.base.clone();
            o.copiable_changes = None;
            o.controller = o.base_controller;
        }
        // Face-up planes and phenomena are controlled by the planar controller (CR 901.6).
        crate::planechase::apply_planar_control(self);
        // The card's halves, faces and alternative characteristics are part of the
        // copiable values (CR 709.5b, 716.2b, 721.2b, 723.2b).
        crate::card::mark_printed(self, live);
        // Prototyped spells and permanents (CR 719.3b).
        crate::kw::prototype::prototyped_characteristics(self, live);

        // Layer 1a: copiable effects (CR 613.2a), in timestamp order: the copy effects (CR
        // 707) of resolved spells and abilities, those of static abilities (`static_copy.rs`),
        // and what merging with other objects makes of a permanent (CR 731.2a).
        let static_copies = crate::static_copy::collect(self, live);
        let merges = crate::merge::merges(self, live);
        #[derive(PartialEq, Eq, PartialOrd, Ord)]
        enum Origin {
            Effect,
            Static,
            Merge,
        }
        // (Those of one timestamp in the order they were made, whatever the order of the list.)
        let mut copiable_effects: Vec<(Timestamp, Origin, u32, usize)> = self
            .effects
            .iter()
            .enumerate()
            .filter(|(_, e)| e.layer1.is_some())
            .map(|(i, e)| (e.timestamp, Origin::Effect, e.id, i))
            .chain(
                static_copies
                    .iter()
                    .enumerate()
                    .map(|(i, c)| (c.timestamp, Origin::Static, c.source.0, i)),
            )
            .chain(
                merges
                    .iter()
                    .enumerate()
                    .map(|(i, m)| (m.at, Origin::Merge, m.component.0, i)),
            )
            .collect();
        copiable_effects.sort();
        for (at, origin, _, i) in copiable_effects {
            if origin == Origin::Merge {
                crate::merge::apply_merge(self, &merges[i]);
                continue;
            }
            if origin == Origin::Static {
                let c = &static_copies[i];
                let eff_id = crate::static_copy::link_effect_id(c.source);
                for t in &c.affected {
                    if self.is_live(*t) {
                        self.apply_copy_values(
                            *t,
                            &c.values,
                            &[],
                            (eff_id, at),
                            Some(c.source),
                            c.controller,
                        );
                        crate::merge::cover_copy(self, *t, at);
                    }
                }
                continue;
            }
            let eff = self.effects[i].clone();
            let Affected::Objects(targets) = &eff.affected else {
                continue;
            };
            let Some(layer1) = &eff.layer1 else {
                continue;
            };
            let ctx = Ctx::new(eff.source, eff.controller);
            for t in targets {
                if !self.is_live(*t) {
                    continue;
                }
                let before = || self.objects[t.0 as usize].chars.clone();
                let c = match layer1 {
                    Layer1::Copy { values, exceptions } => {
                        let (id, source) = ((eff.id, at), eff.source);
                        self.apply_copy_values(*t, values, exceptions, id, source, eff.controller);
                        crate::merge::cover_copy(self, *t, at);
                        continue;
                    }
                    Layer1::Copiable(mods) => {
                        let (before, mut c) = (before(), before());
                        for m in mods {
                            apply_mod(&mut c, m, self, &ctx, *t);
                        }
                        drop_ungainable_subtypes(&mut c, &before);
                        c
                    }
                    Layer1::FaceExceptions(mods) => {
                        self.with_copy_exceptions(before(), mods, &ctx, *t, None)
                    }
                };
                let o = &mut self.objects[t.0 as usize];
                o.chars = c;
                let made = o.copiable_changes.get_or_insert_default();
                made.changes.push(layer1.clone());
                crate::merge::cover_copy(self, *t, at);
            }
        }

        // Layer 1b: face-down (CR 708.2). A card exiled face down has no characteristics
        // (CR 406.3a).
        for id in live {
            if self.obj(*id).face_down {
                let fd = if self.obj(*id).zone == Zone::Exile {
                    Characteristics {
                        rules_text: std::sync::Arc::from(""),
                        ..Default::default()
                    }
                } else {
                    let mut fd = crate::facedown::face_down_characteristics(self, *id);
                    self.apply_face_down_listed(&mut fd, *id);
                    fd
                };
                self.objects[id.0 as usize].chars = fd;
            }
        }
        for id in live {
            let o = &mut self.objects[id.0 as usize];
            o.copiable = o.chars.clone();
        }
        // The locked halves of Rooms (CR 709.5) and the sides of flip cards not in use (CR
        // 710.2), by each permanent's own designations and status.
        crate::card_parts::choose(self, live);

        // Layers 2–7.
        let mut st = LayerState::new(live);
        for layer in [
            Layer::L2Control,
            Layer::L3Text,
            Layer::L4Type,
            Layer::L5Color,
            Layer::L6Ability,
            Layer::L7aCda,
            Layer::L7bSet,
            Layer::L7cModify,
            Layer::L7dSwitch,
        ] {
            if layer == Layer::L7cModify {
                // CR 208.5: a creature with no value for its power or toughness has 0, so
                // counters and modifications apply to 0 (e.g. an equipped planeswalker
                // that became a creature, CR 702.6e).
                for id in live {
                    let o = &mut self.objects[id.0 as usize];
                    if o.chars.is(CardType::Creature) {
                        o.chars.power.get_or_insert(0);
                        o.chars.toughness.get_or_insert(0);
                    }
                    // CR 208.4b: base power and toughness are the values after layers
                    // 7a and 7b, before modifications and counters.
                    o.base_pt = (o.chars.power, o.chars.toughness);
                }
                self.apply_pt_counters(live);
            }
            self.apply_layer(layer, live, &mut st);
            if layer == Layer::L3Text {
                // Text changes keywords make on their own spells (overload, CR 702.96c).
                crate::kw::spell_text_changes(self, live);
                crate::text_change::note_rules_texts(self, live);
            }
            if layer == Layer::L2Control {
                // CR 313.5, 314.5, 315.6: vanguards, schemes and conspiracies are
                // controlled by their owners.
                crate::variants::command_cards_controlled_by_owners(self, live);
            }
            if layer == Layer::L4Type {
                // CR 205.3d: an object has only the subtypes that correspond to its card
                // types. A creature type an effect gave it ("It's a Phyrexian in addition
                // to its other types") is gone while it isn't a creature, and back when it
                // is one again (Terror of Towashi rulings).
                for id in live {
                    let c = &mut self.objects[id.0 as usize].chars;
                    let types = c.card_types;
                    if c.subtypes.iter().any(|s| !subtype_still_valid(s, types)) {
                        c.subtypes.retain(|s| subtype_still_valid(s, types));
                    }
                    // The same for "every creature type" (changeling).
                    if !types.contains(CardType::Creature) && !types.contains(CardType::Kindred) {
                        c.all_creature_types = false;
                    }
                }
                // CR 305.6: basic land types have intrinsic mana abilities. They're
                // determined by the object's types after layer 4 (CR 305.7) and can be
                // removed by layer 6 effects.
                for id in live {
                    let o = &self.objects[id.0 as usize];
                    // CR 310.12b: likewise a Siege's intrinsic ability.
                    let siege = crate::battle::intrinsic_abilities(&o.chars);
                    self.objects[id.0 as usize].chars.abilities.extend(siege);
                    let o = &self.objects[id.0 as usize];
                    if !o.chars.is_land() {
                        continue;
                    }
                    let extra: Vec<Ability> = o
                        .chars
                        .subtypes
                        .iter()
                        .filter_map(|s| intrinsic_mana_ability(s))
                        .collect();
                    self.objects[id.0 as usize].chars.abilities.extend(extra);
                }
                // CR 804.2: with the deploy creatures option, each creature has the deploy
                // ability.
                crate::multiplayer::deploy::grant(self, live);
            }
            if layer == Layer::L6Ability {
                self.apply_cant_have(live, &mut st);
                // Keywords bring the abilities they stand for (CR 702.1). Their static
                // abilities' effects in layers 2–6 have already been applied (see
                // `derived_statics`); from layer 7 on they're among the object's abilities.
                for id in live {
                    let Some(derived) = keyword_derived(self, *id, &mut st) else {
                        continue;
                    };
                    for (kw, a) in derived.iter() {
                        share_keyword_timestamp(&mut st, *id, *kw, a.uid);
                    }
                    self.objects[id.0 as usize]
                        .chars
                        .abilities
                        .extend(derived.iter().map(|(_, a)| a.clone()));
                }
            }
        }
        // CR 208.3, 302.4, 301.7a: power and toughness are characteristics only creatures
        // have; a noncreature permanent has none, even with a printed power and toughness
        // (such as a Vehicle). Likewise loyalty is a characteristic only planeswalkers have
        // (CR 306.5) and defense one only battles have (CR 310.4).
        for id in live {
            let o = &mut self.objects[id.0 as usize];
            if o.zone != Zone::Battlefield {
                continue;
            }
            if !o.chars.is(CardType::Creature) {
                o.chars.power = None;
                o.chars.toughness = None;
            }
            if !o.chars.is(CardType::Planeswalker) {
                o.chars.loyalty = None;
            }
            if !o.chars.is(CardType::Battle) {
                o.chars.defense = None;
            }
        }
        st
    }

    /// Gives `t` the copiable values `values` of a copy effect (CR 707.2), with the
    /// effect's exceptions applied on top (CR 707.9b). `eff_id` identifies the effect for
    /// the links between the abilities it gives (CR 607.5a); `at` is its timestamp, which the
    /// effects of the static abilities it gives have too if it's later than the object
    /// (CR 613.7a, [`GameObject::copied_at`]).
    fn apply_copy_values(
        &mut self,
        t: ObjectId,
        values: &Characteristics,
        exceptions: &[Modification],
        (eff_id, at): (u32, Timestamp),
        source: Option<ObjectId>,
        controller: PlayerId,
    ) {
        // A flipped permanent copying a flip card has its alternative
        // characteristics, an unflipped one its normal ones, whatever the status of what
        // it copies (CR 707.3, 110.5c).
        let v = if self.objects[t.0 as usize].flipped {
            crate::flip::flipped_copy_values(values).unwrap_or_else(|| values.clone())
        } else {
            crate::flip::unflipped_copy_values(values).unwrap_or_else(|| values.clone())
        };
        let own_color = self.objects[t.0 as usize].chars.colors;
        let ctx = Ctx::new(source, controller);
        let v = self.copied_with_exceptions(v, exceptions, eff_id, &ctx, t, Some(own_color));
        let o = &mut self.objects[t.0 as usize];
        o.chars = v;
        let made = o.copiable_changes.get_or_insert_default();
        made.is_copy = true;
        made.copied_at = (at > o.created_at).then_some(at);
    }

    /// The copiable values `v` of a copy effect with its exceptions applied, which are part of
    /// the copy's own copiable values (CR 707.9b). `t`: the copy, or what's copied while there
    /// is no copy yet; `own_color`: the colors the copy has without the effect.
    pub(crate) fn copied_with_exceptions(
        &self,
        v: Characteristics,
        exceptions: &[Modification],
        eff_id: u32,
        ctx: &Ctx,
        t: ObjectId,
        own_color: Option<ColorSet>,
    ) -> Characteristics {
        let copied = |mut v: Characteristics| {
            v.abilities = v
                .abilities
                .iter()
                .map(|a| copied_ability(a, eff_id))
                .collect();
            self.with_copy_exceptions(v, exceptions, ctx, t, own_color)
        };
        let mut v = copied(v);
        if !exceptions.is_empty() {
            crate::flip::except_both_sides(&mut v, copied);
            crate::rooms::except_colors(&mut v, copied);
        }
        v
    }

    /// The copied values `v` as changed by the copy effect's exceptions (CR 707.9b): see
    /// [`Game::copied_with_exceptions`].
    pub(crate) fn with_copy_exceptions(
        &self,
        mut v: Characteristics,
        exceptions: &[Modification],
        ctx: &Ctx,
        t: ObjectId,
        own_color: Option<ColorSet>,
    ) -> Characteristics {
        let values = v.clone();
        crate::copy::drop_overridden_cdas(&mut v, exceptions);
        for m in exceptions {
            // "except it doesn't copy that creature's color": the object retains the color
            // it has without this copy effect (CR 707.9c), its own as modified by the copy
            // effects applied before this one (layer 1a in timestamp order, CR 613.2a,
            // 613.7), worked out again each time, so an earlier copy effect that ends
            // stops coloring it (CR 613.1, 514.2).
            if matches!(m, Modification::KeepsOwnColor) {
                v.colors = own_color.unwrap_or(v.colors);
                continue;
            }
            apply_mod(&mut v, m, self, ctx, t);
        }
        drop_pt_of_noncreature_copy(&mut v, &values);
        drop_ungainable_subtypes(&mut v, &values);
        v
    }

    pub fn is_live(&self, id: ObjectId) -> bool {
        let o = self.obj(id);
        o.next.is_none() && o.zone != Zone::Nowhere
    }

    /// The objects a "for as long as" duration about them can still see: the phased-out
    /// ones are left out (CR 702.26f).
    fn seen_by_duration(&self, v: &[ObjectId]) -> Vec<Entity> {
        v.iter()
            .filter(|o| !self.obj(**o).phased_out)
            .map(|o| Entity::Object(*o))
            .collect()
    }

    /// Whether a "for as long as it has a [kind] counter on it" duration still sees the
    /// object with such a counter: it's live and not phased out (CR 611.2b, 702.26f).
    fn has_counter_seen(&self, o: ObjectId, kind: &str) -> bool {
        self.is_live(o) && !self.obj(o).phased_out && self.obj(o).counter(kind) > 0
    }

    fn expire_dependent_effects(&mut self) {
        // "For as long as it has a [kind] counter on it" (CR 611.2b): an object that no
        // longer has one stops being affected for good. A phased-out one can't be seen to
        // have one, so it stops too (CR 702.26f).
        for i in 0..self.effects.len() {
            let (Duration::WhileAffectedHasCounter(kind), Affected::Objects(v)) =
                (&self.effects[i].duration, &self.effects[i].affected)
            else {
                continue;
            };
            let keep: Vec<ObjectId> = v
                .iter()
                .copied()
                .filter(|o| self.has_counter_seen(*o, kind))
                .collect();
            if keep.len() != v.len() {
                self.effects[i].affected = Affected::Objects(keep);
            }
        }
        // The same for a rule effect locked to objects ("Each of those creatures doesn't
        // untap during its controller's untap step for as long as it has a paralyzation
        // counter on it").
        for i in 0..self.rule_effects.len() {
            let (Duration::WhileAffectedHasCounter(kind), Some(v)) = (
                &self.rule_effects[i].duration,
                &self.rule_effects[i].objects,
            ) else {
                continue;
            };
            let keep: Vec<ObjectId> = v
                .iter()
                .copied()
                .filter(|o| self.has_counter_seen(*o, kind))
                .collect();
            if keep.len() != v.len() {
                self.rule_effects[i].objects = Some(keep);
            }
        }
        // Delayed triggered abilities "for as long as [condition]": once it's false, they're
        // gone for good (CR 603.7b, 611.2b).
        let ended: Vec<u32> = self
            .delayed_triggers
            .iter()
            .filter(|d| match &d.trigger {
                TriggerCond::ForAsLongAs(_, c) => {
                    let mut ctx = d.ctx.clone();
                    ctx.source = d.source;
                    ctx.controller = d.controller;
                    !self.eval_cond(c, &ctx)
                }
                _ => false,
            })
            .map(|d| d.id)
            .collect();
        if !ended.is_empty() {
            self.delayed_triggers.retain(|d| !ended.contains(&d.id));
        }
        // Characteristics listed for a permanent turned face down (CR 708.2a): one that's
        // turned face up stops being affected for good.
        for i in 0..self.effects.len() {
            let (Duration::WhileFaceDown, Affected::Objects(v)) =
                (&self.effects[i].duration, &self.effects[i].affected)
            else {
                continue;
            };
            let keep: Vec<ObjectId> = v
                .iter()
                .copied()
                .filter(|o| self.is_live(*o) && self.obj(*o).face_down)
                .collect();
            if keep.len() != v.len() {
                self.effects[i].affected = Affected::Objects(keep);
            }
        }
        let mut remove: Vec<u32> = Vec::new();
        for e in &self.effects {
            // "For as long as that creature has a bounty counter on it, it has ...": a
            // condition about the objects the effect applies to (CR 611.2b), which can't
            // see a phased-out one (CR 702.26f), nor one of the other objects it names.
            let about_affected = match (&e.duration, &e.affected) {
                (Duration::WhileCondition(c), Affected::Objects(v)) => {
                    let mut ctx = Ctx::new(e.source, e.controller);
                    ctx.set_var(vars::AFFECTED, self.seen_by_duration(v));
                    Some(
                        crate::duration_refs::tracks_phased_out(self, c)
                            || !self.eval_cond(c, &ctx),
                    )
                }
                _ => None,
            };
            if about_affected
                .unwrap_or_else(|| self.effect_expired(&e.duration, e.source, e.controller))
            {
                remove.push(e.id);
            } else if matches!(&e.affected, Affected::Objects(v) if v.iter().all(|o| !self.is_live(*o)))
            {
                // Every object it applied to has left its zone: it can never apply again
                // (CR 400.7).
                remove.push(e.id);
            }
        }
        let gone =
            |d: &Duration, s: Option<ObjectId>, c: PlayerId, g: &Game| g.effect_expired(d, s, c);
        let rm: Vec<u32> = self
            .rule_effects
            .iter()
            .filter(|e| self.rule_effect_expired(&e.duration, e.source, e.controller, &e.objects))
            .map(|e| e.id)
            .collect();
        let pm: Vec<u32> = self
            .player_effects
            .iter()
            .filter(|e| gone(&e.duration, e.source, e.controller, self))
            .map(|e| e.id)
            .collect();
        let rp: Vec<u32> = self
            .replacements
            .iter()
            .filter(|e| gone(&e.duration, e.source, e.controller, self))
            .map(|e| e.id)
            .collect();
        self.effects.retain(|e| !remove.contains(&e.id));
        self.rule_effects.retain(|e| !rm.contains(&e.id));
        self.player_effects.retain(|e| !pm.contains(&e.id));
        self.replacements.retain(|e| !rp.contains(&e.id));
        // "You may play that card for as long as you control ~": once over, it's over,
        // even if that player controls it again.
        let ended: Vec<bool> = self
            .play_grants
            .iter()
            .map(|g| {
                self.effect_expired(&g.duration, g.source, g.player)
                    || (g.terms.while_on_top && !crate::cast_rules::still_on_top(self, g.object))
            })
            .collect();
        if ended.contains(&true) {
            let mut i = 0;
            self.play_grants.retain(|_| {
                i += 1;
                !ended[i - 1]
            });
        }
    }

    /// The characteristics listed by the effects that turned the face-down permanent `id`
    /// face down ("It becomes a 2/2 Cyberman artifact creature", CR 708.2a): they're its
    /// face-down characteristics (layer 1b, CR 613.2b), and so its copiable values.
    fn apply_face_down_listed(&self, c: &mut Characteristics, id: ObjectId) {
        let mut listed: Vec<&ContinuousEffect> = self
            .effects
            .iter()
            .filter(|e| {
                matches!(e.duration, Duration::WhileFaceDown)
                    && matches!(&e.affected, Affected::Objects(v) if v.contains(&id))
            })
            .collect();
        listed.sort_by_key(|e| e.timestamp);
        for e in listed {
            let ctx = Ctx::new(e.source, e.controller);
            for m in &e.mods {
                apply_mod(c, m, self, &ctx, id);
            }
        }
    }

    pub(crate) fn effect_expired(
        &self,
        d: &Duration,
        source: Option<ObjectId>,
        controller: PlayerId,
    ) -> bool {
        match d {
            // CR 702.26f: "for as long as" durations can't see a phased-out permanent.
            Duration::WhileSourceOnBattlefield => source.is_none_or(|s| {
                !self.is_live(s) || self.obj(s).zone != Zone::Battlefield || self.obj(s).phased_out
            }),
            // Phasing out isn't leaving the battlefield (CR 702.26d).
            Duration::UntilSourceLeavesBattlefield => {
                source.is_none_or(|s| crate::until::has_left_battlefield(self, s))
            }
            Duration::WhileYouControlSource => source.is_none_or(|s| {
                !self.is_live(s)
                    || self.obj(s).zone != Zone::Battlefield
                    || self.obj(s).phased_out
                    || self.obj(s).controller != controller
            }),
            // Nor a phased-out permanent the condition names (CR 702.26f).
            Duration::WhileCondition(c) => {
                crate::duration_refs::tracks_phased_out(self, c)
                    || !self.eval_cond(c, &Ctx::new(source, controller))
            }
            _ => false,
        }
    }

    /// [`Self::effect_expired`] for a rule effect locked to `objects`: a condition about
    /// the objects it applies to ("for as long as it remains tapped") is checked for them.
    pub(crate) fn rule_effect_expired(
        &self,
        d: &Duration,
        source: Option<ObjectId>,
        controller: PlayerId,
        objects: &Option<Vec<ObjectId>>,
    ) -> bool {
        match (d, objects) {
            (Duration::WhileCondition(c), Some(v)) => {
                let mut ctx = Ctx::new(source, controller);
                ctx.set_var(vars::AFFECTED, self.seen_by_duration(v));
                crate::duration_refs::tracks_phased_out(self, c) || !self.eval_cond(c, &ctx)
            }
            // CR 611.2b: none of them has such a counter (any more).
            (Duration::WhileAffectedHasCounter(kind), Some(v)) => {
                !v.iter().any(|o| self.has_counter_seen(*o, kind))
            }
            _ => self.effect_expired(d, source, controller),
        }
    }

    /// Gathers the continuous effects that apply in `layer` and haven't been applied yet
    /// in it: effects from resolved spells and abilities, effects of static abilities as
    /// the objects' interim characteristics currently stand (so an ability removed by an
    /// earlier effect in the layer no longer generates an effect, and one granted by an
    /// earlier effect does, CR 613.8a), effects that started to apply in an earlier layer
    /// (CR 613.6), and keyword counters (CR 613.1f, 613.7c).
    ///
    /// The effects of each object (its static abilities', those that started in an earlier
    /// layer with it as their source, its keyword counters') depend only on that object's
    /// interim characteristics and on the bookkeeping kept for it (the timestamps of the
    /// abilities it was granted), which change only when an effect is applied to it: they
    /// are gathered again only then (`cands.objects`), the others kept from the iteration
    /// before (without those applied since, `LayerCandidates::applied`). The effects of
    /// resolved spells and abilities are in `cands.resolved`, in timestamp order. No two
    /// effects have the same key.
    fn layer_candidates(
        &self,
        layer: Layer,
        live: &[ObjectId],
        st: &mut LayerState,
        done: &FastSet<EffKey>,
        cands: &mut LayerCandidates,
    ) {
        if cands.first_pass {
            cands.first_pass = false;
            for (pos, id) in live.iter().enumerate() {
                // The same object twice: its effects are gathered at its first position.
                if st.duplicates && st.live_position(*id) != Some(pos) {
                    continue;
                }
                let started = cands.started_by_src.get(id).map_or(&[][..], |v| &v[..]);
                let list = self.object_candidates(layer, *id, st, done, started);
                if !list.is_empty() || !cands.objects.is_empty() {
                    cands.set(pos, list);
                }
            }
            // Effects that started in an earlier layer whose source isn't among the objects
            // (none, as their sources are among them as they start).
            for key in std::mem::take(&mut cands.orphans) {
                let EffKey::Static(src, _) = key else {
                    continue;
                };
                let effect = self.started_candidate(layer, key, src, st);
                cands.of_orphans.extend(effect);
            }
        } else {
            let mut to_scan = std::mem::take(&mut cands.to_scan);
            to_scan.sort_unstable();
            for pos in to_scan {
                cands.scheduled[pos] = false;
                let id = live[pos];
                let started = cands.started_by_src.get(&id).map_or(&[][..], |v| &v[..]);
                let list = self.object_candidates(layer, id, st, done, started);
                if !list.is_empty() || !cands.objects.is_empty() {
                    cands.set(pos, list);
                }
            }
        }
    }

    /// The effects of object `id` that apply in `layer` and haven't been applied yet in it
    /// (see [`Game::layer_candidates`]): those of its static abilities, those of the
    /// effects `started` (with it as their source) that started in an earlier layer and
    /// continue even if the ability generating them was removed (CR 613.6), and those of
    /// its keyword counters in layer 6.
    #[inline(always)]
    fn object_candidates(
        &self,
        layer: Layer,
        id: ObjectId,
        st: &mut LayerState,
        done: &FastSet<EffKey>,
        started: &[EffKey],
    ) -> Vec<LayerEff> {
        let mut effs: Vec<LayerEff> = Vec::new();
        // Static abilities keywords stand for apply in their own layers as soon as the
        // object has the keyword (CR 613.1, 702.1); from layer 7 on they're among its
        // abilities.
        let derived = if layer < Layer::L7aCda {
            derived_statics(self, id, st)
        } else {
            vec![]
        };
        let o = self.obj(id);
        for a in o.chars.abilities.iter().chain(derived.iter()) {
            let AbilityKind::Static(s) = &a.kind else {
                continue;
            };
            let StaticEffect::Continuous { mods, .. } = &s.effect else {
                continue;
            };
            if !has_layer_mod(mods, layer)
                || !self.ability_functions(o, s.zone, s.is_cda)
                || crate::next_spell::is_cast_grant(s)
            {
                continue;
            }
            let key = EffKey::Static(id, a.uid);
            if done.contains(&key) || effs.iter().any(|e| e.key == key) {
                continue;
            }
            st.abilities.insert(key, a.clone());
            effs.push(LayerEff {
                key,
                ts: self.static_timestamp(id, a, st),
                cda: s.is_cda,
                judged_by: judged_by(s, o.zone == Zone::Battlefield, layer),
                changes: changed_by(mods, layer),
            });
        }
        // Effects that started in an earlier layer continue even if the ability generating
        // them was removed (CR 613.6).
        for key in started {
            let EffKey::Static(src, _) = *key else {
                continue;
            };
            if done.contains(key) || effs.iter().any(|e| e.key == *key) {
                continue;
            }
            if let Some(e) = self.started_candidate(layer, *key, src, st) {
                effs.push(e);
            }
        }
        if layer == Layer::L6Ability {
            // CR 122.1b: keyword counters on a permanent, or on a card in a zone other
            // than the battlefield.
            for (pos, (k, n)) in o.counters.iter().enumerate() {
                if *n == 0 {
                    continue;
                }
                // A variant of one of those keywords ("hexproof from white", CR 122.1b).
                let idx = match KEYWORD_COUNTERS.iter().position(|c| *c == k.as_str()) {
                    Some(i) => i,
                    None if keyword_counter(k).is_some() => KEYWORD_COUNTERS.len() + pos,
                    None => continue,
                };
                let Ok(idx) = u8::try_from(idx) else {
                    continue;
                };
                let key = EffKey::KwCounter(id, idx);
                if done.contains(&key) {
                    continue;
                }
                let ts = o.counter_timestamps.get(k).copied().unwrap_or(o.timestamp);
                effs.push(LayerEff {
                    key,
                    ts: (ts, 0),
                    cda: false,
                    judged_by: 0,
                    changes: crate::layer_independence::KEYWORD_COUNTER,
                });
            }
        }
        effs
    }

    /// The effect of a static ability that started to apply in an earlier layer, if it
    /// applies in `layer` (CR 613.6).
    fn started_candidate(
        &self,
        layer: Layer,
        key: EffKey,
        src: ObjectId,
        st: &LayerState,
    ) -> Option<LayerEff> {
        let a = st.abilities.get(&key)?;
        let AbilityKind::Static(s) = &a.kind else {
            return None;
        };
        let StaticEffect::Continuous { mods, .. } = &s.effect else {
            return None;
        };
        has_layer_mod(mods, layer).then(|| LayerEff {
            key,
            ts: self.static_timestamp(src, a, st),
            cda: s.is_cda,
            judged_by: judged_by(s, self.obj(src).zone == Zone::Battlefield, layer),
            changes: changed_by(mods, layer),
        })
    }

    /// The bookkeeping of [`Game::layer_candidates`] for one layer.
    fn layer_candidate_cache(
        &self,
        layer: Layer,
        live: &[ObjectId],
        st: &LayerState,
    ) -> LayerCandidates {
        let mut resolved: Vec<LayerEff> = self
            .effects
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                // Characteristics listed for a face-down permanent apply in layer 1b.
                e.layer1.is_none()
                    && !matches!(e.duration, Duration::WhileFaceDown)
                    && has_layer_mod(&e.mods, layer)
            })
            .map(|(i, e)| LayerEff {
                key: EffKey::Resolved(i),
                ts: crate::stickers::effect_timestamp(self, e),
                cda: false,
                judged_by: 0,
                changes: changed_by(&e.mods, layer),
            })
            .collect();
        resolved.sort_by_key(eff_order);
        // The effects started in earlier layers (those that start in this one are applied
        // in it as they start), by source.
        let mut started_by_src: FastMap<ObjectId, Vec<EffKey>> = FastMap::default();
        let mut orphans = Vec::new();
        for key in st.started.keys() {
            if let EffKey::Static(src, _) = key {
                if st.live_position(*src).is_some() {
                    started_by_src.entry(*src).or_default().push(*key);
                } else {
                    orphans.push(*key);
                }
            }
        }
        LayerCandidates {
            resolved,
            next_resolved: 0,
            objects: Vec::new(),
            first_pass: true,
            to_scan: Vec::new(),
            scheduled: Vec::new(),
            nonempty: Vec::new(),
            in_nonempty: Vec::new(),
            len: live.len(),
            started_by_src,
            orphans,
            of_orphans: Vec::new(),
        }
    }

    /// Timestamp order of a static ability's effect (CR 613.7a): the later of the
    /// object's timestamp and the timestamp of the effect that gave it the ability: one that
    /// granted it, or else the exchange it has its text box from, or else the copy effect it
    /// has its copiable values from ([`GameObject::copied_at`]). When the object gets a new
    /// timestamp, those abilities keep their order after its own abilities and among
    /// themselves.
    fn static_timestamp(
        &self,
        src: ObjectId,
        a: &AbilityDef,
        st: &LayerState,
    ) -> (Timestamp, Timestamp) {
        let o = self.obj(src);
        let mut obj_ts = o.timestamp;
        // A Room's door unlocked after the permanent entered (see `rooms::door_timestamp`).
        if let Some(ts) = crate::rooms::door_timestamp(self, src, a) {
            obj_ts = obj_ts.max(ts);
        }
        let granted = st.grants.get(&(src, a.uid));
        let given = granted.or_else(|| st.text_boxes.get(&src)).copied();
        match given.or_else(|| o.copied_at()) {
            Some(g) => (obj_ts.max(g), g),
            None => (obj_ts, 0),
        }
    }

    fn apply_layer(&mut self, layer: Layer, live: &[ObjectId], st: &mut LayerState) {
        let mut done: FastSet<EffKey> = FastSet::default();
        let mut cands = self.layer_candidate_cache(layer, live, st);
        // Each iteration re-gathers the effects and re-evaluates dependencies, since
        // applying an effect can change which effects exist and how they depend on each
        // other (CR 613.8c).
        for _ in 0..10_000 {
            self.layer_candidates(layer, live, st, &done, &mut cands);
            while cands
                .resolved
                .get(cands.next_resolved)
                .is_some_and(|e| done.contains(&e.key))
            {
                cands.next_resolved += 1;
            }
            let first_resolved = cands.resolved.get(cands.next_resolved);
            let e = {
                // CR 613.3, 613.4a: characteristic-defining abilities apply first.
                let cda = cands.of_objects().any(|e| e.cda);
                let of_objects = cands.of_objects().filter(|e| e.cda || !cda);
                // The effects of resolved spells and abilities still to be applied.
                let resolved = cands.resolved[cands.next_resolved..].iter();
                let resolved = resolved.filter(|e| !cda && !done.contains(&e.key));
                // The earliest effect applies first unless it's a static ability's that depends on
                // another: only then are all the effects listed and analyzed (`pick_next_effect`).
                match (
                    of_objects.clone().min_by_key(|e| eff_order(e)),
                    first_resolved,
                ) {
                    (Some(o), r) if cda || r.is_none_or(|r| eff_order(o) < eff_order(r)) => {
                        let independent = !matches!(o.key, EffKey::Static(..))
                            || of_objects
                                .clone()
                                .chain(resolved.clone())
                                .all(|e| e.key == o.key || o.judged_by & e.changes == 0);
                        if independent {
                            o.clone()
                        } else {
                            let mut effs: Vec<LayerEff> =
                                of_objects.chain(resolved).cloned().collect();
                            effs.sort_by_key(eff_order);
                            let pick = self.pick_next_effect(&effs, layer, live, st);
                            effs.swap_remove(pick)
                        }
                    }
                    (_, Some(r)) => r.clone(),
                    (_, None) => break,
                }
            };
            done.insert(e.key);
            let source = match e.key {
                EffKey::Static(o, _) | EffKey::KwCounter(o, _) => Some(o),
                EffKey::Resolved(_) => None,
            };
            if let Some(o) = source {
                cands.applied(&e.key, st.live_position(o));
            }
            // The objects it was applied to have their effects gathered again.
            for t in self.apply_effect_in_layer(&e, layer, live, st, false) {
                if let Some(pos) = st.live_position(t) {
                    cands.schedule(pos);
                }
            }
        }
    }

    /// Chooses the next effect to apply within a layer (CR 613.8b): an effect waits until
    /// every effect it depends on has been applied, except that effects in a dependency
    /// loop are applied in timestamp order, from when the oldest of them depends on nothing
    /// outside the loop. `effs` is sorted by timestamp.
    fn pick_next_effect(
        &mut self,
        effs: &[LayerEff],
        layer: Layer,
        live: &[ObjectId],
        st: &mut LayerState,
    ) -> usize {
        let n = effs.len();
        if n == 1 {
            return 0;
        }
        // Only static abilities can depend on other effects: resolved effects have a
        // locked set of affected objects and fixed values (CR 611.2c, 608.2h), and keyword
        // counters exist regardless of other effects.
        if !effs.iter().any(|e| matches!(e.key, EffKey::Static(..))) {
            return 0;
        }
        // A characteristic-defining ability that only gives its own object fixed types
        // (changeling's "is every creature type") depends on no other characteristic-
        // defining ability: the earliest such one applies first without the (costly)
        // dependency analysis.
        if layer == Layer::L4Type && effs[0].cda && fixed_self_type_cda(&effs[0], st) {
            return 0;
        }
        // Each effect's footprint as things stand, and each dependency, is worked out once
        // (every trial application is undone, so they don't change during the analysis).
        let mut memo = DependencyMemo::new(n);
        // The earliest effect applies first if it depends on nothing — the usual case, and
        // the answer of the full analysis below too — found with one row of it.
        let depends_on_any =
            |g: &mut Game, i: usize, st: &mut LayerState, memo: &mut DependencyMemo| {
                matches!(effs[i].key, EffKey::Static(..))
                    && (0..n).any(|j| {
                        i != j
                            && effs[i].cda == effs[j].cda
                            && g.depends_on(effs, i, j, layer, live, st, memo)
                    })
            };
        if !depends_on_any(self, 0, st, &mut memo) {
            return 0;
        }
        let mut dep = vec![vec![false; n]; n];
        for i in 0..n {
            if !matches!(effs[i].key, EffKey::Static(..)) {
                continue;
            }
            for j in 0..n {
                // CR 613.8a(c): an effect from a characteristic-defining ability and one
                // that isn't are independent of each other.
                if i != j
                    && effs[i].cda == effs[j].cda
                    && self.depends_on(effs, i, j, layer, live, st, &mut memo)
                {
                    dep[i][j] = true;
                }
            }
        }
        // Transitive closure: reach[i][j] = i depends (possibly indirectly) on j.
        let mut reach = dep.clone();
        for k in 0..n {
            for i in 0..n {
                if reach[i][k] {
                    for j in 0..n {
                        if reach[k][j] {
                            reach[i][j] = true;
                        }
                    }
                }
            }
        }
        // An effect may apply once everything it depends on outside its own dependency
        // loop has been applied, and the effects of a loop are applied in timestamp order
        // (CR 613.8b): a loop starts when its oldest member left depends on nothing outside
        // it, whatever its younger members depend on (register
        // `dependency-loop-starts-with-its-oldest-member`).
        let in_loop = |i: usize, k: usize| reach[i][k] && reach[k][i];
        (0..n)
            .find(|&i| {
                !(0..i).any(|k| in_loop(i, k)) && (0..n).all(|j| !dep[i][j] || in_loop(i, j))
            })
            .unwrap_or(0)
    }

    /// Whether effect `a` depends on effect `b` in this layer (CR 613.8a): applying `b`
    /// would change `a`'s text or existence, what it applies to, or what it does to any of
    /// the things it applies to.
    ///
    /// `a` and `b` are `effs[i]` and `effs[j]`; `memo` keeps the answers, and the
    /// footprints of the effects as things stand, for the rest of the analysis of `effs`.
    #[allow(clippy::too_many_arguments)]
    fn depends_on(
        &mut self,
        effs: &[LayerEff],
        i: usize,
        j: usize,
        layer: Layer,
        live: &[ObjectId],
        st: &mut LayerState,
        memo: &mut DependencyMemo,
    ) -> bool {
        if let Some(d) = memo.dep[i * memo.n + j] {
            return d;
        }
        let (a, b) = (&effs[i], &effs[j]);
        // Most pairs plainly don't depend on each other, whatever's on the battlefield.
        if a.judged_by & b.changes == 0 {
            memo.dep[i * memo.n + j] = Some(false);
            return false;
        }
        if memo.footprint[i].is_none() {
            memo.footprint[i] = Some(self.effect_footprint(a, layer, live, st));
        }
        if memo.footprint[j].is_none() {
            memo.footprint[j] = Some(self.effect_footprint(b, layer, live, st));
        }
        // Applying `b` only changes the objects it affects: when there are none, nothing
        // changes.
        let touched = memo.footprint[j].as_ref().map_or(&[][..], |f| &f.1[..]);
        let d = if touched.is_empty() {
            false
        } else {
            let snapshot: Vec<(ObjectId, Characteristics, PlayerId)> = touched
                .iter()
                .map(|id| (*id, self.obj(*id).chars.clone(), self.obj(*id).controller))
                .collect();
            self.apply_effect_in_layer(b, layer, live, st, true);
            let after = self.effect_footprint(a, layer, live, st);
            for (id, c, ctl) in snapshot {
                let o = &mut self.objects[id.0 as usize];
                o.chars = c;
                o.controller = ctl;
            }
            memo.footprint[i].as_ref() != Some(&after)
        };
        memo.dep[i * memo.n + j] = Some(d);
        d
    }

    /// (exists, affected objects, evaluated numeric values) for dependency comparison.
    fn effect_footprint(
        &self,
        e: &LayerEff,
        layer: Layer,
        live: &[ObjectId],
        st: &mut LayerState,
    ) -> Footprint {
        match &e.key {
            EffKey::Resolved(i) => {
                let eff = &self.effects[*i];
                let ctx = Ctx::new(eff.source, eff.controller);
                let affected = match st.started.get(&e.key) {
                    Some(v) => v.clone(),
                    None => match &eff.affected {
                        Affected::Objects(v) => v.clone(),
                        Affected::Filter(f) => self.static_affected(ObjectId(0), f, live, &ctx),
                    },
                };
                let vals = mod_values(self, &eff.mods, layer, &ctx);
                (true, affected, vals)
            }
            EffKey::Static(src, uid) => {
                let Some(a) = st.abilities.get(&e.key).cloned() else {
                    return (false, vec![], vec![]);
                };
                let AbilityKind::Static(s) = &a.kind else {
                    return (false, vec![], vec![]);
                };
                let StaticEffect::Continuous { affected, mods } = &s.effect else {
                    return (false, vec![], vec![]);
                };
                // Same context as when the effect is applied (see `apply_effect_in_layer`).
                let mut ctx = Ctx::for_object(self, *src);
                ctx.link = a.link;
                let o = self.obj(*src);
                // An ability a keyword stands for exists as long as the keyword does
                // (see `derived_statics`).
                let has_ability = o.chars.abilities.iter().any(|x| x.uid == *uid)
                    || (layer < Layer::L7aCda
                        && keyword_derived(self, *src, st)
                            .is_some_and(|d| d.iter().any(|(_, x)| x.uid == *uid)));
                let started = st.started.get(&e.key);
                let exists = started.is_some()
                    || (has_ability
                        && self.ability_functions(o, s.zone, s.is_cda)
                        && s.condition.as_ref().is_none_or(|c| self.eval_cond(c, &ctx)));
                let aff = match started {
                    Some(v) => v.clone(),
                    None => self.static_affected(*src, affected, live, &ctx),
                };
                (exists, aff, mod_values(self, mods, layer, &ctx))
            }
            EffKey::KwCounter(obj, _) => (true, vec![*obj], vec![]),
        }
    }

    pub(crate) fn static_affected(
        &self,
        src: ObjectId,
        affected: &Filter,
        live: &[ObjectId],
        ctx: &Ctx,
    ) -> Vec<ObjectId> {
        let zone = affected.zone();
        // A static ability that affects only its own object applies wherever that object
        // is when the ability functions there (e.g. characteristic-defining abilities,
        // CR 604.3; "this spell has flash as long as ...", CR 601.3d).
        let self_only = filter_is_self(affected);
        // Alternatives in several zones ("creatures you control and creature cards you own
        // that aren't on the battlefield", "Noble creatures you control and Lesson spells
        // you control"): each alternative in its own zone, the battlefield if it names none.
        let zones = match zone {
            None => crate::eval::alternative_zones_or_battlefield(affected),
            Some(_) => None,
        };
        let applies = |o: &ObjectId| {
            let obj = self.obj(*o);
            let in_zone = match (zone, &zones) {
                (Some(z), _) => obj.zone.kind() == Some(z),
                (None, Some(zs)) => {
                    obj.zone.kind().is_some_and(|k| zs.contains(&k))
                        && self.matches_alternative_of_its_zone(*o, affected, ctx)
                }
                (None, None) => obj.zone == Zone::Battlefield || (self_only && *o == src),
            };
            in_zone && !obj.phased_out && self.matches(*o, affected, ctx)
        };
        // "~" and "enchanted creature" can only be one object: no need to look at the others.
        match self.only_match(affected, ctx) {
            Some(one) => one
                .into_iter()
                .filter(|o| live.contains(o) && applies(o))
                .collect(),
            None => live.iter().copied().filter(applies).collect(),
        }
    }

    /// The only object that can match the filter `f`, if it's about the source or what the
    /// source is attached to (`Some(None)`: nothing does); `None` if others could.
    fn only_match(&self, f: &Filter, ctx: &Ctx) -> Option<Option<ObjectId>> {
        match f {
            Filter::Source => Some(ctx.source),
            Filter::AttachedToSource => Some(ctx.source.and_then(|s| {
                let src = self.obj(s);
                src.attached_to.or(src.last_attached_to)?.object()
            })),
            Filter::And(v) => v.iter().find_map(|f| self.only_match(f, ctx)),
            _ => None,
        }
    }

    /// Applies one effect's modifications for this layer, and returns the objects it
    /// applied to (the only ones whose characteristics it can have changed). A trial
    /// application (for dependency checks) doesn't record anything.
    fn apply_effect_in_layer(
        &mut self,
        e: &LayerEff,
        layer: Layer,
        live: &[ObjectId],
        st: &mut LayerState,
        trial: bool,
    ) -> Vec<ObjectId> {
        let mut touched = Vec::new();
        match &e.key {
            EffKey::Resolved(i) => {
                // (Only its modifications are needed while the game changes.)
                let eff = &self.effects[*i];
                let ctx = Ctx::new(eff.source, eff.controller);
                let affected = match st.started.get(&e.key) {
                    Some(v) => v.clone(),
                    None => {
                        let v = match &eff.affected {
                            Affected::Objects(v) => {
                                v.iter().copied().filter(|o| self.is_live(*o)).collect()
                            }
                            Affected::Filter(f) => self.static_affected(ObjectId(0), f, live, &ctx),
                        };
                        if !trial {
                            st.started.insert(e.key, v.clone());
                        }
                        v
                    }
                };
                let mods = self.effects[*i].mods.clone();
                for t in affected {
                    if !self.is_live(t) {
                        continue;
                    }
                    self.apply_mods_to(t, &mods, layer, &ctx, e.ts.0, st, trial);
                    touched.push(t);
                }
            }
            EffKey::Static(src, _uid) => {
                let Some(a) = st.abilities.get(&e.key).cloned() else {
                    return touched;
                };
                let AbilityKind::Static(s) = &a.kind else {
                    return touched;
                };
                let StaticEffect::Continuous { affected, mods } = &s.effect else {
                    return touched;
                };
                let mut ctx = Ctx::for_object(self, *src);
                ctx.link = a.link;
                let affected_now = match st.started.get(&e.key) {
                    Some(v) => v.clone(),
                    None => {
                        if let Some(c) = &s.condition {
                            if !self.eval_cond(c, &ctx) {
                                return touched;
                            }
                        }
                        let v = self.static_affected(*src, affected, live, &ctx);
                        if !trial {
                            st.started.insert(e.key, v.clone());
                        }
                        v
                    }
                };
                if !trial && !affected_now.is_empty() {
                    crate::structure::record(&a, &self.obj(*src).chars.name, "static");
                }
                for t in affected_now {
                    self.apply_mods_to(t, mods, layer, &ctx, e.ts.0, st, trial);
                    touched.push(t);
                }
            }
            EffKey::KwCounter(obj, idx) => {
                let name = keyword_counter_kind(self.obj(*obj), *idx);
                if let Some((name, kw)) = name.and_then(|k| Some((k.clone(), keyword_counter(&k)?)))
                {
                    // Each keyword counter is one instance of the keyword (CR 122.1b):
                    // a creature with two exalted counters has exalted twice.
                    let n = self
                        .obj(*obj)
                        .counters
                        .iter()
                        .find(|(k, _)| **k == name)
                        .map_or(1, |(_, n)| (*n).max(1));
                    for i in 0..n {
                        let a = keyword_counter_ability(&name, &kw, i);
                        if !trial {
                            // Abilities the keyword stands for have the counters'
                            // timestamp (CR 613.7a, 613.7c).
                            st.grants.insert((*obj, a.uid), e.ts.0);
                        }
                        self.objects[obj.0 as usize].chars.abilities.push(a);
                    }
                    touched.push(*obj);
                }
            }
        }
        touched
    }

    /// Applies an effect's modifications for `layer` to one object, recording the
    /// timestamp of the abilities it gives it (CR 613.7a). "Can't have" modifications are
    /// applied after all other layer 6 effects (see [`Game::apply_cant_have`]).
    #[allow(clippy::too_many_arguments)]
    fn apply_mods_to(
        &mut self,
        t: ObjectId,
        mods: &[Modification],
        layer: Layer,
        ctx: &Ctx,
        ts: Timestamp,
        st: &mut LayerState,
        trial: bool,
    ) {
        for m in mods
            .iter()
            .filter(|m| m.layer() == layer && !is_cant_have(m))
        {
            let before = self.obj(t).chars.abilities.len();
            self.apply_mod_to(t, m, ctx);
            // A granted keyword's timestamp is shared by the abilities it stands for
            // (see `derived_statics`).
            let grants = matches!(
                m,
                Modification::AddAbility(_)
                    | Modification::AddKeyword(_)
                    | Modification::AddKeywordX(..)
                    | Modification::AddKeywordOwnCost(..)
                    | Modification::AddKeywordsOf { .. }
                    | Modification::AddAbilitiesOf { .. }
            );
            if !trial && matches!(m, Modification::SetText { .. }) {
                st.text_boxes.insert(t, ts);
            }
            if !trial && grants {
                let after = self.obj(t).chars.abilities.len();
                for k in before..after {
                    let uid = self.obj(t).chars.abilities[k].uid;
                    st.grants.insert((t, uid), ts);
                }
            }
        }
    }

    fn apply_mod_to(&mut self, target: ObjectId, m: &Modification, ctx: &Ctx) {
        if let Modification::SetController(r) = m {
            // CR 800.4a, 800.4b: an effect that would give control to a player who has
            // left the game doesn't (a static ability of a permanent that player still
            // controls, as they leave, included). A player who has lost, but hasn't left yet
            // (others lose in the same event, CR 104.4a), still controls it.
            if let Some(p) = self
                .eval_player(r, ctx)
                .filter(|p| !self.player(*p).left_game)
            {
                // "Other players can't gain control of [it]" (Guardian Beast): a player
                // other than the one who controlled it before doesn't gain control of it.
                let now = self.objects[target.0 as usize].controller;
                let before = CONTROL_BEFORE
                    .with(|c| c.borrow().as_ref().and_then(|m| m.get(&target).copied()))
                    .unwrap_or(now);
                self.objects[target.0 as usize].controller = before;
                let prohibited =
                    crate::prohibitions::control_gain_prohibited(self, target, before, p);
                self.objects[target.0 as usize].controller = if prohibited { now } else { p };
            }
            return;
        }
        // Values are evaluated against the current interim characteristics, including the
        // object's own (e.g. a CDA counting the creatures its controller controls). P/T
        // values may refer to the affected object itself.
        let mut chars = self.objects[target.0 as usize].chars.clone();
        let computed = |v: &Value| !matches!(v, Value::Const(_));
        let needs_target = match m {
            Modification::ModifyPT(p, t) => computed(p) || computed(t),
            Modification::SetPT(p, t) | Modification::CdaPT(p, t) => {
                p.as_ref().is_some_and(computed) || t.as_ref().is_some_and(computed)
            }
            // "Each creature card in your graveyard has encore {X}, where X is its mana
            // value": X for each affected object.
            Modification::AddKeywordX(_, x) => computed(x),
            _ => false,
        };
        let with_target;
        let ctx = if needs_target {
            let mut c = ctx.clone();
            c.set_var(vars::AFFECTED, vec![Entity::Object(target)]);
            with_target = c;
            &with_target
        } else {
            ctx
        };
        apply_mod(&mut chars, m, self, ctx, target);
        self.objects[target.0 as usize].chars = chars;
    }

    /// +1/+1, -1/-1 and other P/T counters (CR 613.4c, 122.1a).
    fn apply_pt_counters(&mut self, live: &[ObjectId]) {
        let honed = crate::counter_rules::honed_equipment(self);
        for id in live {
            let o = &self.objects[id.0 as usize];
            // CR 122.1a: counters on a creature, or on a creature card in a zone other than
            // the battlefield. CR 122.1j: hone counters on Equipment attached to it.
            if !o.is_creature() {
                continue;
            }
            let mut dp = if o.zone == Zone::Battlefield {
                let mine = honed.iter().filter(|(on, _)| *on == Entity::Object(*id));
                mine.map(|(_, n)| n).sum()
            } else {
                0
            };
            let mut dt = 0i32;
            for (k, n) in &o.counters {
                if let Some((p, t)) = parse_pt_counter(k) {
                    let n = i32::try_from(*n).unwrap_or(i32::MAX);
                    dp = dp.saturating_add(p.saturating_mul(n));
                    dt = dt.saturating_add(t.saturating_mul(n));
                }
            }
            if dp != 0 || dt != 0 {
                let o = &mut self.objects[id.0 as usize];
                if let Some(p) = o.chars.power.as_mut() {
                    *p = p.saturating_add(dp);
                }
                if let Some(t) = o.chars.toughness.as_mut() {
                    *t = t.saturating_add(dt);
                }
            }
        }
    }

    /// "Can't have [ability]" effects (CR 613.1f) are applied after every other layer 6
    /// effect, including keyword counters, so the object doesn't have the ability no
    /// matter when it was granted.
    fn apply_cant_have(&mut self, live: &[ObjectId], st: &mut LayerState) {
        let mut work: Vec<(Vec<ObjectId>, Vec<Modification>, Ctx)> = Vec::new();
        for (i, e) in self.effects.iter().enumerate() {
            if e.layer1.is_some() || !e.mods.iter().any(is_cant_have) {
                continue;
            }
            let ctx = Ctx::new(e.source, e.controller);
            let affected = match st.started.get(&EffKey::Resolved(i)) {
                Some(v) => v.clone(),
                None => match &e.affected {
                    Affected::Objects(v) => v.clone(),
                    Affected::Filter(f) => self.static_affected(ObjectId(0), f, live, &ctx),
                },
            };
            work.push((affected, e.mods.clone(), ctx));
        }
        for id in live {
            let derived = derived_statics(self, *id, st);
            let o = self.obj(*id);
            for a in o.chars.abilities.iter().chain(derived.iter()) {
                let AbilityKind::Static(s) = &a.kind else {
                    continue;
                };
                let StaticEffect::Continuous { affected, mods } = &s.effect else {
                    continue;
                };
                if !mods.iter().any(is_cant_have) || !self.ability_functions(o, s.zone, s.is_cda) {
                    continue;
                }
                let mut ctx = Ctx::for_object(self, *id);
                ctx.link = a.link;
                let key = EffKey::Static(*id, a.uid);
                let aff = match st.started.get(&key) {
                    Some(v) => v.clone(),
                    None => {
                        if s.condition
                            .as_ref()
                            .is_some_and(|c| !self.eval_cond(c, &ctx))
                        {
                            continue;
                        }
                        self.static_affected(*id, affected, live, &ctx)
                    }
                };
                work.push((aff, mods.clone(), ctx));
            }
        }
        for (affected, mods, ctx) in work {
            for t in affected {
                if !self.is_live(t) {
                    continue;
                }
                for m in mods.iter().filter(|m| is_cant_have(m)) {
                    self.apply_mod_to(t, m, &ctx);
                }
            }
        }
    }

    /// Collects functioning non-characteristic static abilities for rule queries. (`layers`: the
    /// computation that gave the objects their abilities.)
    fn collect_statics(&mut self, layers: &LayerState) {
        let mut st = ActiveStatics::default();
        let ids: Vec<ObjectId> = self.live_objects();
        for id in ids {
            let o = self.obj(id);
            for a in &o.chars.abilities {
                let AbilityKind::Static(s) = &a.kind else {
                    continue;
                };
                if !self.ability_functions(o, s.zone, s.is_cda) {
                    continue;
                }
                let ctl = o.controller;
                let of = |p: PlayerId| {
                    let mut ctx = Ctx::new(Some(id), p);
                    ctx.link = a.link;
                    ctx
                };
                // "You can't cast ~ unless an opponent lost life this turn", "cast ~ only
                // during your turn": "you" is the player who would cast it (CR 109.5), not
                // the card's owner while it's in a hidden or public zone, so the condition
                // is checked for each player and the restriction applies to those it holds
                // for. It must be legal both as the player begins to cast it (CR 601.3) and
                // once it has moved to the stack (CR 601.2e, 601.6), when it isn't among the
                // cards of the zone it was cast from.
                if let (
                    Some(c),
                    StaticEffect::Restriction(Restriction::CantCast {
                        who: PlayerFilter::Any,
                        what: Filter::Source,
                    }),
                ) = (&s.condition, &s.effect)
                {
                    for p in self.player_ids() {
                        let begun = of(p);
                        let mut proposed = begun.clone();
                        proposed.casting_card = (o.zone != Zone::Stack).then_some(id);
                        if self.eval_cond(c, &begun) || self.eval_cond(c, &proposed) {
                            crate::structure::record(a, &o.chars.name, "static");
                            st.restrictions.push((
                                id,
                                ctl,
                                Restriction::CantCast {
                                    who: PlayerFilter::Is(p),
                                    what: Filter::Source,
                                },
                            ));
                        }
                    }
                    continue;
                }
                // "Each creature you control can't be blocked as long as defending player
                // controls an artifact land", with several defending players: checked for
                // each attacking creature.
                if let (Some(c), StaticEffect::Restriction(r)) = (&s.condition, &s.effect) {
                    if let Some(r) = crate::defending_player::per_attacker(self, c, r) {
                        if crate::defending_player::applies(self, &r, &of(ctl)) {
                            crate::structure::record(a, &o.chars.name, "static");
                        }
                        st.restrictions.push((id, ctl, r));
                        continue;
                    }
                }
                if let Some(c) = &s.condition {
                    if !self.eval_cond(c, &of(ctl)) {
                        continue;
                    }
                }
                if !matches!(
                    s.effect,
                    StaticEffect::Continuous { .. } | StaticEffect::Replacement(_)
                ) {
                    crate::structure::record(a, &o.chars.name, "static");
                }
                let effect = match &s.effect {
                    // (These know their ability's link.)
                    StaticEffect::Continuous { .. }
                    | StaticEffect::Replacement(_)
                    | StaticEffect::PlayPermission(_) => Some(Cow::Borrowed(&s.effect)),
                    effect => crate::linked_statics::with_linked(self, a, effect, &of(ctl)),
                };
                let Some(effect) = effect else {
                    continue;
                };
                match &*effect {
                    StaticEffect::Continuous { .. } => {}
                    StaticEffect::Restriction(r) => st.restrictions.push((id, ctl, r.clone())),
                    StaticEffect::CostModifier(c) => {
                        crate::kw::offered_costs::collect(
                            &mut st.offered_alt_costs,
                            id,
                            ctl,
                            c,
                            s.condition.as_ref(),
                        );
                        st.cost_modifiers.push((id, ctl, c.clone()))
                    }
                    StaticEffect::Replacement(r) => {
                        let (ts, _) = self.static_timestamp(id, a, layers);
                        st.replacements.push((id, ctl, ts, a.clone(), r.clone()))
                    }
                    StaticEffect::PlayPermission(p) => st.play_permissions.push((
                        id,
                        ctl,
                        p.clone(),
                        crate::kw::once_each_turn_cast::once_slot(s),
                        a.link,
                        a.uid,
                    )),
                    StaticEffect::FlashPermission { who, what } => {
                        st.flash_permissions.push((id, ctl, *who, what.clone()))
                    }
                    StaticEffect::Custom(n) => st.customs.push((id, ctl, n.clone())),
                    StaticEffect::Rule(r) => st.rules.push(crate::game_rules::ActiveRule {
                        source: id,
                        player: ctl,
                        rule: r.clone(),
                        effect: None,
                        once: false,
                    }),
                    other => {
                        let ts = self.static_timestamp(id, a, layers);
                        if ts != (o.timestamp, 0) {
                            st.other_ts.insert(st.other.len(), ts);
                        }
                        st.other.push((id, ctl, other.clone()))
                    }
                }
            }
        }
        // Cost modifiers and play permissions resolved effects created for players
        // ("Until your next turn, spells that player casts cost {2} less to cast"),
        // relative to each such player.
        for e in &self.player_effects {
            match (&e.effect, e.source) {
                (PlayerModification::CostModifier(cm), Some(src)) => {
                    for p in &e.players {
                        crate::kw::offered_costs::collect(
                            &mut st.offered_alt_costs,
                            src,
                            *p,
                            cm,
                            None,
                        );
                        st.cost_modifiers.push((src, *p, cm.clone()));
                    }
                }
                // "Until end of turn, you may play lands and cast spells from the top of
                // your library."
                (PlayerModification::PlayPermission(pp), Some(src)) => {
                    // "You may cast a creature spell from your graveyard this turn": a
                    // single use, this effect's own (see `permissions.rs`).
                    let once = pp
                        .terms
                        .limit
                        .map(|_| smol_str::SmolStr::from(format!("effect {}", e.id)));
                    for p in &e.players {
                        st.play_permissions
                            .push((src, *p, pp.clone(), once.clone(), 0, 0));
                    }
                }
                // "You may cast sorcery spells this turn as though they had flash."
                (PlayerModification::FlashPermission(f), Some(src)) => {
                    for p in &e.players {
                        st.flash_permissions
                            .push((src, *p, PlayerRel::You, f.clone()));
                    }
                }
                // "Until end of turn, you may activate loyalty abilities of Jace
                // planeswalkers you control ... any time you could cast an instant."
                (PlayerModification::ActivationPermission(perm), Some(src)) => {
                    for p in &e.players {
                        st.other
                            .push((src, *p, StaticEffect::ActivationPermission(perm.clone())));
                    }
                }
                // "For as long as ~ remains tapped, if a triggered ability of that creature
                // triggers, that ability triggers an additional time."
                (PlayerModification::AdditionalTriggers(f), Some(src)) => {
                    for p in &e.players {
                        let again = StaticEffect::AdditionalTrigger {
                            sources: f.clone(),
                            cause: None,
                        };
                        st.other.push((src, *p, again));
                    }
                }
                // "Spells you control can't be countered by blue or black spells this
                // turn": a rule for each affected player while its condition holds
                // (`game_rules.rs`).
                (
                    PlayerModification::Rule {
                        rule,
                        condition,
                        once,
                    },
                    Some(src),
                ) => {
                    for p in &e.players {
                        if condition
                            .as_ref()
                            .is_some_and(|c| !self.eval_cond(c, &Ctx::new(Some(src), *p)))
                        {
                            continue;
                        }
                        st.rules.push(crate::game_rules::ActiveRule {
                            source: src,
                            player: *p,
                            rule: rule.clone(),
                            effect: Some(e.id),
                            once: *once,
                        });
                    }
                }
                _ => {}
            }
        }
        crate::special_actions::apply_ignoring(self, &mut st.restrictions);
        self.statics = st;
    }

    /// Player-affecting effects (CR 613.10): hexproof, hand size, land plays, ...
    fn compute_player_effects(&mut self) {
        // CR 613.10: effects on players apply after objects' characteristics are
        // determined, in timestamp order; CR 613.11: rule-modifying effects such as
        // maximum hand size changes likewise apply in timestamp order.
        let n = self.players.len();
        type Ordered = (
            (Timestamp, Timestamp),
            usize,
            PlayerId,
            PlayerModification,
            Ctx,
        );
        let mut ordered: Vec<Ordered> = Vec::new();
        for (k, (src, ctl, e)) in self.statics.other.clone().into_iter().enumerate() {
            let ts = (self.statics.other_ts.get(&k).copied())
                .unwrap_or_else(|| (self.obj(src).timestamp, 0));
            let ctx = Ctx::new(Some(src), ctl);
            match e {
                StaticEffect::PlayerEffect { affected, effect } => {
                    for p in self.player_ids() {
                        if self.player_filter_matches(&affected, p, &ctx) {
                            ordered.push((ts, k, p, effect.clone(), ctx.clone()));
                        }
                    }
                }
                StaticEffect::AdditionalLandPlays(rel, x) => {
                    for p in self.player_ids() {
                        if self.player_rel_matches(rel, p, &ctx) {
                            ordered.push((
                                ts,
                                k,
                                p,
                                PlayerModification::AdditionalLandPlays(x),
                                ctx.clone(),
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        let base = self.statics.other.len();
        for (k, e) in self.player_effects.clone().into_iter().enumerate() {
            let ctx = Ctx::new(e.source, e.controller);
            for p in e.players {
                ordered.push(((e.timestamp, 0), base + k, p, e.effect.clone(), ctx.clone()));
            }
        }
        ordered.sort_by_key(|(ts, k, ..)| (*ts, *k));
        let mut mods: Vec<Vec<(PlayerModification, Ctx)>> = vec![vec![]; n];
        for (_, _, p, m, ctx) in ordered {
            mods[p.idx()].push((m, ctx));
        }
        for (i, m) in mods.into_iter().enumerate() {
            // CR 313.6, 902.5b: the hand modifier of the player's vanguard applies to their
            // maximum hand size.
            let vanguard = self.vanguard_hand_modifier(PlayerId(i as u8));
            let mut max_hand: Option<i32> = Some(7 + vanguard);
            let mut land_plays = 1u32;
            for (x, ctx) in &m {
                match x {
                    PlayerModification::MaxHandSize(v) => {
                        max_hand = v.as_ref().map(|v| self.eval_value(v, ctx) as i32)
                    }
                    PlayerModification::HandSizeDelta(d) => max_hand = max_hand.map(|h| h + d),
                    PlayerModification::AdditionalLandPlays(k) => {
                        land_plays = land_plays.saturating_add(*k)
                    }
                    _ => {}
                }
            }
            // "You have protection from the chosen card name": the choice is the source's
            // (CR 607.2d); the player's protection keeps the chosen value.
            let bound: Vec<PlayerModification> = m
                .into_iter()
                .map(|(x, ctx)| match x {
                    PlayerModification::ProtectionFrom(f)
                        if crate::choices::filter_mentions_choice(&f) =>
                    {
                        PlayerModification::ProtectionFrom(match self.source_choices(&ctx) {
                            Some(ch) => crate::choices::bind_choices(&f, ch),
                            None => Filter::not(Filter::Any),
                        })
                    }
                    other => other,
                })
                .collect();
            // Vanguard hand modifier (CR 902.3) handled by the variant module via HandSizeDelta.
            let p = &mut self.players[i];
            p.max_hand_size = max_hand;
            p.land_plays = land_plays;
            p.mods = bound;
        }
    }
}

/// Whether a filter can only match the ability's own source object.
fn filter_is_self(f: &Filter) -> bool {
    match f {
        Filter::Source => true,
        Filter::And(v) => v.iter().any(filter_is_self),
        _ => false,
    }
}

/// The order effects are applied in a layer, unless dependencies change it: timestamp
/// order (CR 613.7), then by key (no two effects have the same).
fn eff_order(e: &LayerEff) -> ((Timestamp, Timestamp), (u8, u64)) {
    (e.ts, key_order(&e.key))
}

fn key_order(k: &EffKey) -> (u8, u64) {
    match k {
        EffKey::Resolved(i) => (0, *i as u64),
        EffKey::Static(o, u) => (1, (o.0 as u64) << 32 | (*u & 0xffff_ffff)),
        EffKey::KwCounter(o, i) => (2, (o.0 as u64) << 8 | *i as u64),
    }
}

fn mod_values(g: &Game, mods: &[Modification], layer: Layer, ctx: &Ctx) -> Vec<i64> {
    let mut out = Vec::new();
    for m in mods.iter().filter(|m| m.layer() == layer) {
        match m {
            // "You control enchanted creature": who "you" are is what another effect in this
            // layer can change (Confiscate on Control Magic).
            Modification::SetController(r) => {
                out.push(g.eval_player(r, ctx).map_or(i64::MIN, |p| i64::from(p.0)))
            }
            Modification::CdaPT(p, t) | Modification::SetPT(p, t) => {
                out.push(p.as_ref().map_or(i64::MIN, |v| g.eval_value(v, ctx)));
                out.push(t.as_ref().map_or(i64::MIN, |v| g.eval_value(v, ctx)));
            }
            Modification::ModifyPT(p, t) => {
                out.push(g.eval_value(p, ctx));
                out.push(g.eval_value(t, ctx));
            }
            // What abilities it gives depends on the abilities other objects have, which
            // other layer-6 effects can change (CR 613.8a).
            Modification::AddAbilitiesOf { from, which, .. } => {
                out.extend(crate::ability_grants::copied_uids(g, from, which, ctx))
            }
            Modification::AddKeywordsOf { kinds, from } => {
                let kws = keywords_of(g, kinds, from, ctx);
                out.extend(kws.iter().map(|k| number_for(&format!("{k:?}"))))
            }
            // "... has the ... creature types of the last creature card exiled with it": another
            // effect in this layer can change that card's (Arcane Adaptation).
            Modification::CreatureTypesOf(from) => {
                if let Some(o) = g.eval_sel_objects(from, ctx).first() {
                    let c = &g.obj(*o).chars;
                    let types = c.subtypes.iter().filter(|s| is_creature_type(s));
                    let mut types: Vec<i64> = types.map(|s| number_for(s)).collect();
                    types.sort_unstable();
                    out.push(i64::from(c.all_creature_types));
                    out.extend(types);
                }
            }
            _ => {}
        }
    }
    out
}

/// A number that stands for `text` among an effect's values ([`mod_values`]).
fn number_for(text: &str) -> i64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    text.hash(&mut h);
    h.finish() as i64
}

/// Parses a P/T counter kind like "+1/+1", "-1/-1", "+1/+0", "-0/-1".
pub fn parse_pt_counter(k: &str) -> Option<(i32, i32)> {
    let (p, t) = k.split_once('/')?;
    let p: i32 = p.trim_start_matches('+').replace("−", "-").parse().ok()?;
    let t: i32 = t.trim_start_matches('+').replace("−", "-").parse().ok()?;
    if !k.starts_with('+') && !k.starts_with('-') {
        return None;
    }
    Some((p, t))
}

/// The counter kind of [`EffKey::KwCounter`]'s index on `o`.
fn keyword_counter_kind(o: &crate::object::GameObject, idx: u8) -> Option<CounterKind> {
    let idx = idx as usize;
    match KEYWORD_COUNTERS.get(idx) {
        Some(k) => Some(CounterKind::new(k)),
        None => o.counters.keys().nth(idx - KEYWORD_COUNTERS.len()).cloned(),
    }
}

/// The counter kind for an instance of one of the keywords keyword counters can be, or of
/// a variant of one ("hexproof from white", CR 122.1b): the keyword's name, with the one
/// quality of a variant ("from white"); `None` for a variant whose wording can't be told
/// (its text names several qualities none of which is this one's alone).
pub fn keyword_counter_name(kw: &Keyword) -> Option<CounterKind> {
    // CR 702.19c: trample over planeswalkers is a variant of trample.
    if crate::kw::trample::is_over_planeswalkers(kw) {
        return Some(CounterKind::new(crate::kw::trample::OVER_PLANESWALKERS));
    }
    let base = KEYWORD_COUNTERS
        .iter()
        .find(|k| keyword_counter(k).is_some_and(|b| b.kind == kw.kind))?;
    let Some(f) = &kw.filter else {
        return Some(CounterKind::new(base));
    };
    let text = kw.text.as_ref()?.to_lowercase();
    let rest = text.strip_prefix(&format!("{base} from "))?;
    let want = format!("{f:?}");
    let mut candidates = vec![rest.to_string()];
    for sep in [
        ", and from ",
        " and from ",
        ", from ",
        ", and ",
        " and ",
        ", ",
    ] {
        candidates.extend(rest.split(sep).map(str::to_string));
    }
    // "Hexproof from each color" (Breaker of Creation) is five abilities, one for each
    // color (as "protection from each color", CR 702.16h): each one's quality is a color
    // its text doesn't name.
    candidates.extend(["white", "blue", "black", "red", "green"].map(str::to_string));
    candidates.into_iter().find_map(|c| {
        let name = format!("{base} from {}", c.trim());
        let k = keyword_counter(&name)?;
        k.filter
            .as_ref()
            .is_some_and(|g| format!("{g:?}") == want)
            .then(|| CounterKind::new(name))
    })
}

/// Keyword counters (CR 122.1b), and those of a variant of one of the keywords they can be
/// ("hexproof from white", "trample over planeswalkers": "The keywords that a keyword
/// counter can be are flying, ... as well as any variants of those keywords.").
pub fn keyword_counter(k: &str) -> Option<Keyword> {
    if k == crate::kw::trample::OVER_PLANESWALKERS {
        let mut kw = Keyword::new(KeywordKind::Trample);
        kw.text = Some(k.into());
        return Some(kw);
    }
    if let Some(rest) = k.strip_prefix("hexproof from ") {
        let mut kw = Keyword::new(KeywordKind::Hexproof);
        kw.text = Some(k.into());
        if let Some(f) = crate::kw::hexproof::ability_quality(rest) {
            kw.filter = Some(f);
            return Some(kw);
        }
        let mut qualities = crate::oracle::keywords::protection_qualities(rest)?;
        if qualities.len() != 1 {
            return None;
        }
        kw.filter = qualities.pop();
        return Some(kw);
    }
    let kind = match k {
        "flying" => KeywordKind::Flying,
        "first strike" => KeywordKind::FirstStrike,
        "double strike" => KeywordKind::DoubleStrike,
        "deathtouch" => KeywordKind::Deathtouch,
        "decayed" => KeywordKind::Decayed,
        "exalted" => KeywordKind::Exalted,
        "haste" => KeywordKind::Haste,
        "hexproof" => KeywordKind::Hexproof,
        "indestructible" => KeywordKind::Indestructible,
        "lifelink" => KeywordKind::Lifelink,
        "menace" => KeywordKind::Menace,
        "reach" => KeywordKind::Reach,
        "shadow" => KeywordKind::Shadow,
        "trample" => KeywordKind::Trample,
        "vigilance" => KeywordKind::Vigilance,
        _ => return None,
    };
    Some(Keyword::new(kind))
}

/// The ability the `i`th keyword counter of a kind grants; each instance has its own
/// uid, so instances that aren't redundant (exalted) each work.
fn keyword_counter_ability(name: &str, kw: &Keyword, i: u32) -> Ability {
    use std::sync::OnceLock;
    type Cache = HashMap<(String, u32), Ability>;
    static CACHE: OnceLock<std::sync::Mutex<Cache>> = OnceLock::new();
    let m = CACHE.get_or_init(Default::default);
    let mut g = m.lock().unwrap();
    g.entry((name.to_string(), i))
        .or_insert_with(|| {
            let text = if kw.filter.is_some() || kw.text.is_some() {
                name.to_string()
            } else {
                kw.kind.name().to_string()
            };
            AbilityDef::new(AbilityKind::Keyword(kw.clone()), &text)
        })
        .clone()
}

/// The keywords of the given kinds that objects matching `from` have, with every variant
/// and variable, each distinct instance once (CR 702.1c, "the same is true for").
pub fn keywords_of(g: &Game, kinds: &[KeywordKind], from: &Filter, ctx: &Ctx) -> Vec<Keyword> {
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    // Alternatives may be in different zones ("a creature you control or a card in your
    // hand").
    let objects: Vec<ObjectId> = match from {
        Filter::Or(v) => v.iter().flat_map(|f| g.objects_matching(f, ctx)).collect(),
        f => g.objects_matching(f, ctx),
    };
    for o in objects {
        for k in g
            .obj(o)
            .chars
            .keywords()
            .filter(|k| kinds.contains(&k.kind))
        {
            // (Trample over planeswalkers is a variant of trample, CR 702.19c.)
            let key = format!(
                "{:?}{:?}{:?}{:?}{:?}{}",
                k.kind,
                k.n,
                k.cost,
                k.costs,
                k.filter,
                crate::kw::trample::is_over_planeswalkers(k)
            );
            if !seen.contains(&key) {
                seen.push(key);
                out.push(k.clone());
            }
        }
    }
    out
}

/// The keyword `k` with a cost equal to the mana cost of the object with characteristics
/// `c`, reduced by {`reduce`} generic mana (`Modification::AddKeywordOwnCost`). An object
/// without a mana cost gets a cost that can't be paid (CR 118.6).
pub fn own_cost_keyword(
    k: &crate::keywords::Keyword,
    reduce: u32,
    c: &Characteristics,
) -> crate::keywords::Keyword {
    let mut k = k.clone();
    let mut m = c
        .mana_cost
        .clone()
        .unwrap_or_else(crate::cost_rules::unpayable);
    crate::hybrid_halves::reduce_generic(&mut m, reduce);
    k.cost = Some(Cost::mana(m));
    k
}

/// Applies a single layer modification to a set of characteristics.
pub fn apply_mod(
    c: &mut Characteristics,
    m: &Modification,
    g: &Game,
    ctx: &Ctx,
    _target: ObjectId,
) {
    match m {
        Modification::SetController(_) => {}
        Modification::ChangeText { from, to } => crate::text_change::change_text(c, from, to),
        Modification::ColorWordsToChosen => {
            if let Some(to) = g.source_choices(ctx).and_then(|c| c.color) {
                for from in crate::types::Color::ALL {
                    if from != to {
                        crate::text_change::change_text(c, from.word(), to.word());
                    }
                }
            }
        }
        // Applied by the copy effect it's an exception of, in layer 1a (`apply_copy_values`).
        Modification::KeepsOwnColor => {}
        Modification::SetName(n) => {
            // CR 612.8: the object loses its other names (CR 201.3a included).
            c.name = n.clone();
            c.all_creature_names = false;
            c.interchangeable_names.clear();
        }
        Modification::AllCreatureNames => c.all_creature_names = true,
        Modification::NoManaCost => c.mana_cost = None,
        Modification::NameSticker { word, position } => {
            c.name = crate::stickers::add_name_word(&c.name, word, *position as usize).into();
            // A new name isn't interchangeable with the old one's partners (CR 201.3).
            c.interchangeable_names.clear();
        }
        // Becomes `SetText` for each object as the effect is created.
        Modification::ExchangeText => {}
        Modification::SetText { abilities, text } => {
            c.abilities = abilities.clone();
            c.rules_text = std::sync::Arc::from(text.as_str());
        }
        Modification::FullTextOf(sel) => {
            if let Some(t) = g.eval_sel_objects(sel, ctx).first() {
                crate::text_change::take_full_text(g, c, _target, *t, ctx.source);
            }
        }
        Modification::AddText { abilities, text } => {
            c.abilities.extend(abilities.iter().cloned());
            let own = c.rules_text.trim_end();
            let joined = if own.is_empty() {
                text.to_string()
            } else {
                format!("{own}\n{text}")
            };
            c.rules_text = std::sync::Arc::from(joined.as_str());
        }
        Modification::AddTypes(ts) => {
            for t in ts {
                c.card_types.insert(*t);
            }
        }
        Modification::RemoveTypes(ts) => {
            let before = c.card_types;
            for t in ts {
                c.card_types.remove(*t);
            }
            drop_subtypes_of_removed_types(c, before);
        }
        Modification::AddSupertypes(ts) => {
            for t in ts {
                c.supertypes.insert(*t);
            }
        }
        Modification::RemoveSupertypes(ts) => {
            for t in ts {
                c.supertypes.remove(*t);
            }
        }
        Modification::AddSubtypes(ss) => {
            for s in ss {
                if !c.subtypes.contains(s) {
                    c.subtypes.push(s.clone());
                }
            }
        }
        Modification::RemoveSubtypes(ss) => c.subtypes.retain(|s| !ss.contains(s)),
        Modification::SetSubtypes(ss) => {
            // CR 205.1a: "the new subtype(s) replaces any existing subtypes from the
            // appropriate set".
            let replaced: Vec<SubtypeKind> = ss.iter().flat_map(|s| subtype_kinds(s)).collect();
            c.subtypes
                .retain(|s| !subtype_kinds(s).iter().any(|k| replaced.contains(k)));
            for s in ss {
                if !c.subtypes.contains(s) {
                    c.subtypes.push(s.clone());
                }
            }
            if replaced.contains(&SubtypeKind::Creature) {
                c.all_creature_types = false;
            }
        }
        Modification::SetTypes { types, subtypes } => {
            // CR 205.1a: the new card types replace the old ones, except that an instant or
            // sorcery retains that type, and the new subtypes replace the existing subtypes
            // of their sets. The subtypes of the card types it no longer has go with them.
            let before = c.card_types;
            let kept = [CardType::Instant, CardType::Sorcery];
            let kept = kept.into_iter().filter(|t| before.contains(*t));
            c.card_types = types.iter().copied().chain(kept).collect();
            let replaced: Vec<SubtypeKind> =
                subtypes.iter().flat_map(|s| subtype_kinds(s)).collect();
            c.subtypes.retain(|s| {
                let kinds = subtype_kinds(s);
                !kinds.is_empty() && !kinds.iter().any(|k| replaced.contains(k))
            });
            drop_subtypes_of_removed_types(c, before);
            for s in subtypes {
                if !c.subtypes.contains(s) {
                    c.subtypes.push(s.clone());
                }
            }
            if replaced.contains(&SubtypeKind::Creature) {
                c.all_creature_types = false;
            }
        }
        // Every creature type (CR 205.3m, 702.73a), kept as a flag rather than a list of
        // every creature type (see `Characteristics::has_subtype`).
        Modification::AllCreatureTypes => c.all_creature_types = true,
        Modification::Custom { name, .. } => {
            crate::kw::custom_modification(g, name, c, ctx, _target)
        }
        // Applied with the copy effects in layer 1 (`static_copy.rs`).
        Modification::CopyOf(_) => {}
        Modification::RemoveAllCreatureTypes => {
            c.subtypes.retain(|s| !is_creature_type(s));
            c.all_creature_types = false;
        }
        // "has the creature types of the last creature card exiled with it" (Duplicant):
        // those the object has now; with none selected, nothing changes.
        Modification::CreatureTypesOf(sel) => {
            if let Some(t) = g.eval_sel_objects(sel, ctx).first() {
                let from = &g.obj(*t).chars;
                c.subtypes.retain(|s| !is_creature_type(s));
                for s in from.subtypes.iter().filter(|s| is_creature_type(s)) {
                    if !c.subtypes.contains(s) {
                        c.subtypes.push(s.clone());
                    }
                }
                c.all_creature_types = from.all_creature_types;
            }
        }
        Modification::SetBasicLandType(ts) => {
            // CR 305.7: loses all land types and abilities from its rules text, gains the
            // basic land type(s) and their intrinsic mana abilities.
            c.subtypes
                .retain(|s| !subtype_lists().land.contains(s.as_str()));
            for t in ts {
                c.subtypes.push(t.clone());
            }
            c.lose_all_abilities();
        }
        Modification::AddChosenType => {
            // CR 607.2d / 607.5a: the type chosen for the effect's source, if any.
            if let Some(ch) = g.source_choices(ctx) {
                if let Some(t) = ch.creature_type.clone().or(ch.basic_land_type.clone()) {
                    if !c.subtypes.contains(&t) {
                        c.subtypes.push(t);
                    }
                }
            }
        }
        Modification::SetChosenBasicLandType => {
            if let Some(t) = g
                .source_choices(ctx)
                .and_then(|ch| ch.basic_land_type.clone())
            {
                // CR 305.7, as for SetBasicLandType.
                c.subtypes
                    .retain(|s| !subtype_lists().land.contains(s.as_str()));
                c.subtypes.push(t);
                c.lose_all_abilities();
            }
        }
        Modification::SetColors(cs) => c.colors = *cs,
        Modification::SetLinkedChosenColor => {
            if let Some(col) = g.linked_choice(ctx).and_then(|ch| ch.color) {
                let mut cs = ColorSet::NONE;
                cs.insert(col);
                c.colors = cs;
            }
        }
        Modification::SetChosenColor => {
            if let Some(col) = g.source_choices(ctx).and_then(|ch| ch.color) {
                c.colors = ColorSet::single(col);
            }
        }
        Modification::SetChosenColors => {
            if let Some(cs) = g.source_choices(ctx).and_then(|ch| ch.colors) {
                c.colors = cs;
            }
        }
        Modification::AddColors(cs) => c.colors = c.colors.union(*cs),
        Modification::AddChosenColor => {
            if let Some(col) = g.source_choices(ctx).and_then(|ch| ch.color) {
                c.colors = c.colors.union(ColorSet::single(col));
            }
        }
        Modification::AddAbility(a) => {
            // An ability a card gave itself before it changed zones ("you may exile ~. If
            // you do, it gains \"... if ~ is exiled ...\"", Cosima) is its own, from the
            // object it is now.
            let from = ctx.source.map(|s| if g.current(s) == _target { _target } else { s });
            c.abilities.push(acquired_ability(g, a, from, _target))
        }
        // Replaced by the ability itself as the effect is created (`Game::fix_mods`).
        Modification::AddThisAbility => {}
        Modification::AddKeyword(k) => {
            // "Protection from the chosen color": the choice is the granting ability's,
            // not the object gaining it's (CR 607.2d); an undefined linked choice grants
            // nothing (CR 607.5a).
            let mut k = k.clone();
            if let Some(f) = &k.filter {
                match resolve_chosen(f, g, ctx) {
                    Some(f) => k.filter = Some(f),
                    None => return,
                }
            }
            // "~ can't be beamed up to cast a spell this way" (Scotty, Miracle Worker): the
            // granting object, named in the granted keyword (see `granted_by`).
            if let (Some(f), Some(src)) = (k.filter.as_mut(), ctx.source) {
                if crate::granted_by::names_granter(f) {
                    *f = crate::granted_by::bind_granter_filter(f, src);
                }
            }
            // "Protection from each color / mana value among [objects]": the qualities
            // those objects have now, from the granting ability's point of view. "Your" in
            // "each color that's not in your commander's color identity" is that ability's
            // controller too (CR 109.5; `commander-identity-protection-player`), and
            // without a commander nothing is granted (CR 903.4f).
            if k.kind == KeywordKind::Protection {
                if crate::kw::game_rules_4::is_outside_commander_identity(k.filter.as_ref())
                    && crate::commander_rules::commanders_identity(g, ctx.controller).is_none()
                {
                    return;
                }
                if let Some(f) = qualities_among(k.filter.as_ref(), g, ctx) {
                    k.filter = Some(f);
                }
            }
            if let Some(f) = k.filter.as_ref() {
                if crate::choices::filter_mentions_choice(f) {
                    let ch = g.source_choices(ctx);
                    // "Protection from the [last] chosen color" with no color chosen, or
                    // "from each mana value other than the chosen number" with no number,
                    // grants no protection ability at all (CR 607.5a; Sanctuary Blade,
                    // Haktos the Unscarred's rulings).
                    if k.kind == KeywordKind::Protection
                        && crate::choices::filter_refers_to_undefined_choice(f, ch)
                    {
                        return;
                    }
                    if let Some(ch) = ch {
                        k.filter = Some(crate::choices::bind_choices(f, ch));
                    }
                }
            }
            // CR 702.16n, 702.16p: "This effect doesn't remove [this Aura / what's
            // already attached]" — remember which object granted the protection.
            if let (Some(t), Some(src)) = (k.text.as_deref(), ctx.source) {
                if let Some(m) = crate::kw::protection::bind_marker(t, src) {
                    k.text = Some(m);
                }
            }
            let name = k.kind.name();
            c.abilities
                .push(AbilityDef::new(AbilityKind::Keyword(k), name))
        }
        Modification::AddKeywordX(k, x) => {
            // CR 702.1b: the variable is reevaluated whenever this is applied.
            let n = g.eval_value(x, ctx).max(0);
            let mut k = k.clone();
            if crate::kw::x_determined_on_resolution(k.kind) {
                // CR 702.21b: the keyword's ability also determines X as it resolves,
                // paying the cost with X kept in `costs`.
                k.x = Some(x.clone());
                k.costs = k.cost.iter().cloned().collect();
            }
            k.n = Some(n as i32);
            if let Some(m) = k.cost.as_mut().and_then(|c| c.mana.as_mut()) {
                for s in m.symbols.iter_mut() {
                    if *s == crate::mana::ManaSymbol::X {
                        *s = crate::mana::ManaSymbol::Generic(n as u32);
                    }
                }
            }
            apply_mod(c, &Modification::AddKeyword(k), g, ctx, _target);
        }
        Modification::AddKeywordOwnCost(k, reduce) => {
            apply_mod(c, &Modification::AddKeyword(own_cost_keyword(k, *reduce, c)), g, ctx, _target);
        }
        Modification::AddKeywordsOf { kinds, from } => {
            for k in keywords_of(g, kinds, from, ctx) {
                apply_mod(c, &Modification::AddKeyword(k), g, ctx, _target);
            }
        }
        Modification::AddAbilitiesOf { from, which, terms } => c.abilities.extend(
            crate::ability_grants::abilities_for(g, from, which, terms, ctx, _target),
        ),
        Modification::RemoveKeyword(k) => c
            .abilities
            .retain(|a| !matches!(&a.kind, AbilityKind::Keyword(kw) if kw.kind == *k)),
        Modification::LoseKeyword(k) => c.abilities.retain(|a| {
            !matches!(&a.kind, AbilityKind::Keyword(kw) if crate::keywords::same_instance(kw, k))
        }),
        Modification::LoseKeywordWithQuality { kind, quality } => c.abilities.retain(|a| {
            !matches!(&a.kind, AbilityKind::Keyword(kw)
                if kw.kind == *kind && crate::keywords::has_quality(kw, quality.as_ref()))
        }),
        Modification::RemoveAllAbilities => c.lose_all_abilities(),
        Modification::CantHaveKeyword(k) => c
            .abilities
            .retain(|a| !matches!(&a.kind, AbilityKind::Keyword(kw) if kw.kind == *k)),
        Modification::CdaPT(p, t) | Modification::SetPT(p, t) => {
            if let Some(p) = p {
                c.power = Some(g.eval_value(p, ctx) as i32);
            }
            if let Some(t) = t {
                c.toughness = Some(g.eval_value(t, ctx) as i32);
            }
        }
        Modification::ModifyPT(p, t) => {
            let dp = g.eval_value(p, ctx) as i32;
            let dt = g.eval_value(t, ctx) as i32;
            if let Some(x) = c.power.as_mut() {
                *x += dp;
            }
            if let Some(x) = c.toughness.as_mut() {
                *x += dt;
            }
        }
        Modification::SwitchPT => {
            if let (Some(p), Some(t)) = (c.power, c.toughness) {
                c.power = Some(t);
                c.toughness = Some(p);
            }
        }
    }
}

/// An ability an object acquires from another object. It's a distinct ability from
/// identically worded abilities the object has or acquires from other objects, so
/// restrictions on its use apply only to it as acquired from that object (CR 602.5c),
/// and linked abilities acquired together are linked only to each other (CR 607.5).
/// Derived abilities are cached so their identity is stable across recomputation.
pub fn acquired_ability(
    g: &Game,
    a: &Ability,
    from: Option<ObjectId>,
    target: ObjectId,
) -> Ability {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<(u64, u32, u16), Ability>>> = OnceLock::new();
    let m = CACHE.get_or_init(Default::default);
    let Some(src) = from.filter(|s| *s != target) else {
        // An ability an object grants itself that names its granter ("Until end of turn,
        // Ms. Marvel gains \"Ms. Marvel's base power is ...\""): the granter is that object.
        if let Some(s) = from.filter(|_| crate::granted_by::refers_to_granter(a)) {
            let mut c = m.lock().unwrap();
            return c
                .entry((a.uid, s.0 | 0x8000_0000, a.link))
                .or_insert_with(|| crate::granted_by::bind_granter(a, s))
                .clone();
        }
        return a.clone();
    };
    // A link distinct from those of printed abilities and of abilities the object acquires
    // from other objects (CR 607.5), the same each time characteristics are computed
    // (`acquired_links`).
    let link = crate::acquired_links::link(
        g,
        target,
        crate::acquired_links::LinkKey::Given {
            source: src,
            link: a.link,
        },
    );
    let mut c = m.lock().unwrap();
    c.entry((a.uid, src.0, link))
        .or_insert_with(|| {
            // "Sacrifice Blazing Torch": the object granting the ability (`granted_by`).
            let kind = if crate::granted_by::refers_to_granter(a) {
                crate::granted_by::bind_granter(a, src).kind.clone()
            } else {
                a.kind.clone()
            };
            let new = AbilityDef::with_link(kind, a.text.clone(), link);
            let giver = crate::ability_origin::Giver::Effect(src.0, link);
            crate::ability_origin::given(new.uid, a.uid, giver);
            new
        })
        .clone()
}

/// Whether a selection is of the cards linked to an ability ("the exiled card").
fn names_linked(sel: &Sel) -> bool {
    fn within(f: &Filter) -> bool {
        match f {
            Filter::In(s) => names_linked(s),
            Filter::And(v) => v.iter().any(within),
            _ => false,
        }
    }
    match sel {
        Sel::Linked => true,
        Sel::All(f) => within(f),
        _ => false,
    }
}

/// Replaces "the chosen [value]" in a filter with the value chosen by the linked ability
/// of `ctx.source`, and "[the linked cards]'s card types" with those types: the keyword the
/// filter is of doesn't know its ability's link, which a copy's or an acquired ability has of
/// its own (CR 607.5). None if the choice is undefined (CR 607.5a).
fn resolve_chosen(f: &Filter, g: &Game, ctx: &Ctx) -> Option<Filter> {
    Some(match f {
        Filter::LinkedChosenColor => Filter::Color(g.linked_choice(ctx)?.color?),
        Filter::LinkedChosenCreatureType => {
            Filter::Subtype(g.linked_choice(ctx)?.creature_type.clone()?)
        }
        Filter::And(v) => Filter::And(
            v.iter()
                .map(|x| resolve_chosen(x, g, ctx))
                .collect::<Option<Vec<_>>>()?,
        ),
        Filter::Or(v) => Filter::Or(
            v.iter()
                .map(|x| resolve_chosen(x, g, ctx))
                .collect::<Option<Vec<_>>>()?,
        ),
        Filter::Not(x) => Filter::Not(Box::new(resolve_chosen(x, g, ctx)?)),
        Filter::SharesCardType(sel) if names_linked(sel) => {
            let of = |o: &ObjectId| g.obj(*o).chars.card_types;
            let types = g.eval_sel_objects(sel, ctx);
            let has = |t: &CardType| types.iter().any(|o| of(o).contains(*t));
            let all = CardType::ALL.iter().copied();
            Filter::Or(all.filter(has).map(Filter::Type).collect())
        }
        other => other.clone(),
    })
}

/// Abilities an object has because of a copy effect are linked to each other, not to
/// abilities the object had from another copy effect (CR 607.5, 607.5a). Cached so their
/// identity is stable across recomputation.
pub(crate) fn copied_ability(a: &Ability, effect: u32) -> Ability {
    use std::sync::{Mutex, OnceLock};
    static CACHE: OnceLock<Mutex<HashMap<(u64, u32), Ability>>> = OnceLock::new();
    let m = CACHE.get_or_init(Default::default);
    let mut g = m.lock().unwrap();
    g.entry((a.uid, effect))
        .or_insert_with(|| {
            std::sync::Arc::new(AbilityDef {
                link: copied_link(a.link, effect),
                ..crate::ability_origin::anew(a, &format!("copy {effect}"))
            })
        })
        .clone()
}

/// The link id an ability with link `link` has when an object has it through the copy
/// effect `effect` (see [`copied_ability`]).
pub(crate) fn copied_link(link: u16, effect: u32) -> u16 {
    // 0x4000 to 0x7ffd: below haunt's and the pregame links (`kw::haunt::HAUNT_LINK`,
    // `ability::PREGAME_LINK`).
    0x4000 | ((link as u32 * 131 + effect * 37) % 0x3ffe) as u16
}

/// A copy exception can't give power and toughness to a copy that isn't a creature in its
/// copiable values when what it copies (`orig`) has none: a Vehicle copying a land that became
/// a creature, "except it's 4/3", is 0/0 once crewed (CR 208.3; Mindlink Mech's ruling, "a copy
/// effect can't set the power and toughness of a permanent if being a creature isn't part of
/// that permanent's copiable characteristics").
fn drop_pt_of_noncreature_copy(c: &mut Characteristics, orig: &Characteristics) {
    if !c.is(CardType::Creature) && orig.power.is_none() && orig.toughness.is_none() {
        c.power = None;
        c.toughness = None;
    }
}

/// CR 205.3d: an object can't gain a subtype that doesn't correspond to one of its types.
/// Removes the subtypes (and "every creature type") that a copy effect's exceptions added
/// to `c` (compared to the values `orig` it applied to) but that don't correspond to any
/// of its card types — e.g. "it's a Pirate in addition to its other types" on a copy of
/// a noncreature. They stay gone even if it becomes a creature later (in layer 4).
fn drop_ungainable_subtypes(c: &mut Characteristics, orig: &Characteristics) {
    let types = c.card_types;
    c.subtypes
        .retain(|s| orig.subtypes.contains(s) || subtype_still_valid(s, types));
    if c.all_creature_types
        && !orig.all_creature_types
        && !(types.contains(CardType::Creature) || types.contains(CardType::Kindred))
    {
        c.all_creature_types = false;
    }
}

/// Removes from `c`, which had the card types `before`, the subtypes that go with those it
/// has lost (CR 205.1a "If an object's card type is removed, the subtypes correlated with
/// that card type will remain if they are also the subtypes of a card type the object
/// currently has; otherwise, they are also removed"). They stay removed if a later effect
/// gives the card type back (register
/// `subtypes-removed-with-a-card-type-stay-removed-once-it-returns`).
///
/// A subtype that goes with none of the card types lost is left alone, even one the object
/// has no card type for at the moment: a Vehicle that Archangel Elspeth made an Angel while it
/// was crewed is one again once Ensoul Artifact makes it a creature, whatever set its card types
/// in between ("until it becomes a creature again", her ruling; CR 205.3d is checked at the end
/// of layer 4).
fn drop_subtypes_of_removed_types(c: &mut Characteristics, before: CardTypeSet) {
    let types = c.card_types;
    let lost: CardTypeSet = before.iter().filter(|t| !types.contains(*t)).collect();
    if lost.is_empty() {
        return;
    }
    c.subtypes
        .retain(|s| subtype_still_valid(s, types) || !subtype_still_valid(s, lost));
    let creature_types =
        |t: CardTypeSet| t.contains(CardType::Creature) || t.contains(CardType::Kindred);
    if creature_types(lost) && !creature_types(types) {
        c.all_creature_types = false;
    }
}

pub(crate) fn subtype_still_valid(s: &str, types: CardTypeSet) -> bool {
    let kinds = subtype_kinds(s);
    // A subtype on several lists (Spacecraft) is valid with any of those card types.
    kinds.is_empty()
        || kinds.into_iter().any(|k| match k {
            SubtypeKind::Creature => {
                types.contains(CardType::Creature) || types.contains(CardType::Kindred)
            }
            SubtypeKind::Land => types.contains(CardType::Land),
            SubtypeKind::Artifact => types.contains(CardType::Artifact),
            SubtypeKind::Enchantment => types.contains(CardType::Enchantment),
            SubtypeKind::Planeswalker => types.contains(CardType::Planeswalker),
            SubtypeKind::Spell => {
                types.contains(CardType::Instant) || types.contains(CardType::Sorcery)
            }
            SubtypeKind::Battle => types.contains(CardType::Battle),
            SubtypeKind::Plane => types.contains(CardType::Plane),
            SubtypeKind::Dungeon => types.contains(CardType::Dungeon),
        })
}

/// Convenience used by tests: build an ability granting a keyword.
pub fn keyword_ability(k: KeywordKind) -> Ability {
    AbilityDef::new(AbilityKind::Keyword(Keyword::new(k)), k.name())
}

pub fn arc_chars(c: Characteristics) -> Arc<Characteristics> {
    Arc::new(c)
}

/// The intrinsic "{T}: Add [mana]" ability of a basic land type (CR 305.6).
pub fn intrinsic_mana_ability(land_type: &str) -> Option<Ability> {
    use crate::mana::ManaType;
    use std::sync::OnceLock;
    static CACHE: OnceLock<[Ability; 5]> = OnceLock::new();
    let abilities = CACHE.get_or_init(|| {
        let make = |t: ManaType, sym: &str| {
            let mut a = ActivatedAbility::new(
                Cost::tap(),
                Body::effect(Effect::AddMana {
                    who: PlayerRef::You,
                    mana: ManaProduction::Fixed(vec![t]),
                    restriction: None,
                }),
            );
            a.is_mana_ability = true;
            AbilityDef::new(AbilityKind::Activated(a), format!("{{T}}: Add {{{sym}}}."))
        };
        [
            make(ManaType::W, "W"),
            make(ManaType::U, "U"),
            make(ManaType::B, "B"),
            make(ManaType::R, "R"),
            make(ManaType::G, "G"),
        ]
    });
    let i = match land_type {
        "Plains" => 0,
        "Island" => 1,
        "Swamp" => 2,
        "Mountain" => 3,
        "Forest" => 4,
        _ => return None,
    };
    Some(abilities[i].clone())
}

/// CR 613.2a: an "as [this] enters" or "as [this] is turned face up" ability that sets
/// power and toughness generates a copiable effect: continuous effects it created (those
/// after index `from` in `Game::effects`) that apply only to the permanent and set its
/// power and toughness become part of its copiable values.
pub fn as_enters_copiable(g: &mut Game, obj: ObjectId, from: usize) {
    for e in g.effects.iter_mut().skip(from) {
        let only_it = matches!(&e.affected, Affected::Objects(v) if v.as_slice() == [obj]);
        if only_it
            && e.layer1.is_none()
            && e.mods.iter().any(|m| matches!(m, Modification::SetPT(..)))
        {
            let mods = std::mem::take(&mut e.mods);
            e.layer1 = Some(Layer1::Copiable(mods));
            e.duration = Duration::Permanent;
        }
    }
    g.dirty = true;
}

/// Whether a filter describes objects in a library.
fn mentions_library(f: &Filter) -> bool {
    match f {
        Filter::InZone(ZoneKind::Library) => true,
        Filter::And(v) | Filter::Or(v) => v.iter().any(mentions_library),
        _ => false,
    }
}

/// "Each color among [objects]" / "each mana value among [objects]" / "each color that's
/// not in your commander's color identity" as a protection quality (CR 702.16h): one
/// quality per color or mana value, evaluated for the granting ability (`ctx`).
fn qualities_among(f: Option<&Filter>, g: &Game, ctx: &Ctx) -> Option<Filter> {
    match f? {
        Filter::SharesColor(sel) if matches!(**sel, Sel::All(_)) => {
            let colors = g
                .eval_sel(sel, ctx)
                .iter()
                .filter_map(|e| e.object())
                .fold(ColorSet::NONE, |acc, o| acc.union(g.obj(o).chars.colors));
            Some(Filter::Or(
                Color::ALL
                    .iter()
                    .filter(|c| colors.contains(**c))
                    .map(|c| Filter::Color(*c))
                    .collect(),
            ))
        }
        Filter::SharesManaValue(sel) if matches!(**sel, Sel::All(_)) => {
            let mut mvs: Vec<u32> = g
                .eval_sel(sel, ctx)
                .iter()
                .filter_map(|e| e.object())
                .map(|o| crate::mana_value::mana_value_with(g, o, &g.obj(o).chars))
                .collect();
            mvs.sort_unstable();
            mvs.dedup();
            Some(Filter::Or(
                mvs.into_iter()
                    .map(|n| Filter::ManaValue(Cmp::Eq, Box::new(Value::c(n as i32))))
                    .collect(),
            ))
        }
        f if crate::kw::game_rules_4::is_outside_commander_identity(Some(f)) => {
            let identity = crate::commander_rules::commanders_identity(g, ctx.controller)?;
            Some(Filter::Or(
                Color::ALL
                    .iter()
                    .filter(|c| !identity.contains(**c))
                    .map(|c| Filter::Color(*c))
                    .collect(),
            ))
        }
        _ => None,
    }
}
