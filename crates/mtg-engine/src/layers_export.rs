//! Export of a game's layer-relevant state to the input format of the clean-room reference
//! implementation of the layer system (`crates/mtg-layers-ref`, its README documents the
//! JSON), with what this engine computed for each exported object, for the differential
//! harness `mtg-tools layers-diff` (work item nversion-layers-2).
//!
//! The engine doesn't depend on the reference: [`export`] writes plain JSON, which the
//! harness parses into the reference's model. A state with a construct the reference's
//! vocabulary can't express is skipped ([`export`] returns the reason), never compared.
//!
//! Translation, in short:
//! - objects: every object whose characteristics the engine computes ([`Game::live_objects`])
//!   in a zone the reference models, with its base controller, copiable base (`base`),
//!   counters with their timestamps, attachment, face-down, phasing and choices;
//! - static abilities: a continuous effect's affected filter, condition, zone and
//!   modifications in the reference's vocabulary. Filter atoms that don't depend on
//!   characteristics (tapped, attacking, counters, ...) become the fixed list of objects that
//!   match them now; conditions the reference can't evaluate become constants this engine
//!   evaluates; other abilities are opaque names;
//! - resolved effects: their locked object sets and modifications; copy effects with their
//!   locked copiable values and their (already decided) exceptions.
//!
//! # Test snapshots
//!
//! With `MTG_LAYERS_SNAPSHOT=<dir>` set, every [`crate::testing::TestGame`] that ends with a
//! layer-relevant board writes its export, one JSON line per test, to a file of its own per
//! process in that directory ([`snapshot_test_game`]); `mtg-tools layers-diff --snapshots
//! <dir>` compares them.

use crate::ability::*;
use crate::eval::Ctx;
use crate::game::*;
use crate::keywords::{Keyword, KeywordKind};
use crate::object::*;
use crate::types::*;
use serde_json::{json, Map, Value as J};
use std::collections::{BTreeMap, BTreeSet};

/// The environment variable naming the snapshot directory.
pub const SNAPSHOT_ENV: &str = "MTG_LAYERS_SNAPSHOT";

/// One exported game state.
pub struct Export {
    /// The reference's `GameState`, as JSON.
    pub state: J,
    /// What this engine computed for each exported object, by id (see [`observe`]).
    pub observed: J,
}

/// The id of an object in the export.
pub fn oid(id: ObjectId) -> String {
    format!("o{}", id.0)
}

fn zone_name(z: Zone) -> Option<&'static str> {
    Some(match z {
        Zone::Battlefield => "battlefield",
        Zone::Stack => "stack",
        Zone::Graveyard(_) => "graveyard",
        Zone::Hand(_) => "hand",
        Zone::Library(_) => "library",
        Zone::Exile => "exile",
        Zone::Command => "command",
        _ => return None,
    })
}

fn zone_kind_name(z: ZoneKind) -> Option<&'static str> {
    Some(match z {
        ZoneKind::Battlefield => "battlefield",
        ZoneKind::Stack => "stack",
        ZoneKind::Graveyard => "graveyard",
        ZoneKind::Hand => "hand",
        ZoneKind::Library => "library",
        ZoneKind::Exile => "exile",
        ZoneKind::Command => "command",
        _ => return None,
    })
}

const ALL_ZONES: [&str; 7] = [
    "battlefield",
    "stack",
    "graveyard",
    "hand",
    "library",
    "exile",
    "command",
];

fn card_type_name(t: CardType) -> String {
    format!("{t:?}").to_ascii_lowercase()
}

fn supertype_name(t: Supertype) -> String {
    format!("{t:?}").to_ascii_lowercase()
}

fn color_names(cs: ColorSet) -> Vec<&'static str> {
    cs.iter().map(|c| c.word()).collect()
}

/// The name of a keyword ability, the same for the instance on an object and the instance an
/// effect grants: its parameter text if it has one ("Protection from red"), else the
/// keyword's name with its number ("Bushido 2").
pub fn keyword_name(k: &Keyword) -> String {
    // Protection is named by its quality (the compiled filter): its text is a rider ("This
    // effect doesn't remove ~", bound to its source as it's granted, `kw/protection.rs`) or
    // shared by the instances one sentence lists ("protection from white and from black"),
    // which a text change rewrites one at a time.
    if k.kind == KeywordKind::Protection {
        return match &k.filter {
            Some(f) => format!("Protection [{f:?}]"),
            None => k.kind.name().to_string(),
        };
    }
    if let Some(t) = &k.text {
        if !t.is_empty() {
            return t.to_string();
        }
    }
    match k.n {
        Some(n) => format!("{} {n}", k.kind.name()),
        None => k.kind.name().to_string(),
    }
}

/// The name an ability has in the export (and in the observed values): the keyword's name,
/// or its Oracle text, or, without text, its structural fingerprint.
pub fn ability_name(a: &AbilityDef) -> String {
    if let AbilityKind::Keyword(k) = &a.kind {
        return keyword_name(k);
    }
    let t = a.text.trim();
    if !t.is_empty() {
        return t.to_string();
    }
    format!(
        "{} ability {:x}",
        crate::structure::kind_label(a),
        crate::structure::ability_hash(a, &[])
    )
}

/// Why a state isn't exported.
pub type Skip = String;

struct Tx<'a> {
    g: &'a Game,
    /// Exported objects.
    ids: BTreeSet<ObjectId>,
    /// Every keyword ability name seen anywhere in the state, by kind (for "loses [keyword]"
    /// and "can't have [keyword]", which the reference expresses by name).
    kw_names: BTreeMap<KeywordKind, BTreeSet<String>>,
    /// Every keyword instance seen anywhere in the state, by kind (for "loses
    /// [keyword with a quality]").
    kw_seen: BTreeMap<KeywordKind, Vec<Keyword>>,
    /// Objects holding an ability with a condition given as a constant this engine
    /// evaluated, and the objects granting such an ability (whose text holds it).
    const_condition_holders: BTreeSet<ObjectId>,
    /// The objects whose effects grant the abilities being translated (innermost last).
    granting: Vec<ObjectId>,
    /// The objects text-changing effects can apply to (`None`: any).
    text_change_targets: Option<BTreeSet<ObjectId>>,
    /// Whether values are being translated for a [`Filter::ValueCmp`]-style comparison,
    /// whose numbers the reference evaluates for the object tested (`vars::TESTED`)
    /// rather than the affected one.
    in_compare: bool,
    /// Whether the effect being translated applies only in layer 7c or later (after base
    /// power and toughness are known, CR 208.4b).
    after_7b: bool,
    /// Whether any effect could change a mana cost after layer 1 (so mana-value filters
    /// can't be evaluated now).
    mana_cost_changes: bool,
    /// Whether any effect could change a name after layer 1.
    name_changes: bool,
    /// Whether any effect changes control (layer 2).
    control_changes: bool,
    /// The one object the effect being translated applies to, if it applies to just one:
    /// the holder of the abilities it grants (their "this" and conditions).
    holder: Option<ObjectId>,
    /// Depth of granted abilities being translated whose holder isn't known (an effect on
    /// several objects): a condition this engine evaluates can't be given as a constant.
    unknown_holder: u32,
    /// The cards whose text is being read ([`Tx::text_refers_to_a_choice`]).
    texts_read: Vec<ObjectId>,
    /// Whether a condition was given as a constant this engine evaluated.
    const_conditions: bool,
    /// Whether any effect changes text (layer 3).
    text_changes: bool,
    /// The cards whose full text an effect gives permanents (Volrath's Shapeshifter), with
    /// those permanents.
    text_takers: BTreeMap<ObjectId, Vec<ObjectId>>,
}

/// Exports the game state (see the module docs). The game's characteristics must be
/// current (not `dirty`).
pub fn export(g: &Game) -> Result<Export, Skip> {
    let mut ids: BTreeSet<ObjectId> = BTreeSet::new();
    for id in g.live_objects() {
        let o = g.obj(id);
        if zone_name(o.zone).is_none() {
            continue;
        }
        if matches!(o.kind, ObjKind::StackAbility) {
            continue;
        }
        ids.insert(id);
    }
    let mut tx = Tx {
        g,
        ids,
        kw_names: BTreeMap::new(),
        kw_seen: BTreeMap::new(),
        const_condition_holders: BTreeSet::new(),
        granting: Vec::new(),
        text_change_targets: Some(BTreeSet::new()),
        in_compare: false,
        after_7b: false,
        mana_cost_changes: false,
        name_changes: false,
        control_changes: false,
        holder: None,
        unknown_holder: 0,
        texts_read: Vec::new(),
        const_conditions: false,
        text_changes: false,
        text_takers: BTreeMap::new(),
    };
    tx.precheck()?;
    let mut objects = Vec::new();
    for id in tx.ids.clone() {
        objects.push(tx.object(id).map_err(|r| detailed(r, g, Some(id)))?);
    }
    let mut effects = Vec::new();
    for (i, e) in g.effects.iter().enumerate() {
        match tx
            .resolved_effect(i, e)
            .map_err(|r| detailed(r, g, e.source))?
        {
            // A copy effect on several objects, one per object.
            Some(J::Array(v)) => effects.extend(v),
            Some(x) => effects.push(x),
            None => {}
        }
    }
    let text_changed_holder = match &tx.text_change_targets {
        None => !tx.const_condition_holders.is_empty(),
        Some(t) => !t.is_disjoint(&tx.const_condition_holders),
    };
    if tx.text_changes && tx.const_conditions && text_changed_holder {
        // A condition evaluated now is about the ability's text as changed; the reference
        // would rewrite the ability's words but not the constant. (Only when a
        // text-changing effect can apply to the object with that ability.)
        return Err("constant condition under a text-changing effect".into());
    }
    let players: Vec<u32> = turn_order(g);
    let state = json!({ "players": players, "objects": objects, "effects": effects });
    // An object with all names of nonlegendary creature cards (CR 612.7): the reference
    // doesn't know those names, so names can't be compared with it.
    let text = state.to_string();
    if text.contains("\"all_creature_names\"")
        && (text.contains("\"named\"")
            || text.contains("\"same_name_as\"")
            || text.contains("\"what\":\"names\""))
    {
        return Err("all names of creature cards and a comparison of names".into());
    }
    // The reference reads a mana value from the mana cost alone, with X as 0: the back face
    // of a double-faced card and a melded permanent (CR 202.3b–c) and a spell's X on the
    // stack (CR 202.3e) aren't modelled, so such an object can't be measured by mana value.
    if text.contains("\"mana_value") && tx.ids.iter().any(|id| mana_value_not_from_cost(g, *id)) {
        return Err("mana value not given by the mana cost (back face, melded, X)".into());
    }
    Ok(Export {
        state,
        observed: observe(g, &tx.ids),
    })
}

/// Whether this engine's mana value of an object differs from the one its mana cost gives
/// with X as 0 (how the reference computes it).
fn mana_value_not_from_cost(g: &Game, id: ObjectId) -> bool {
    let c = &g.obj(id).chars;
    let from_cost = c.mana_cost.as_ref().map_or(0, |m| m.mana_value_with_x(0));
    crate::mana_value::mana_value_with(g, id, c) != from_cost
}

/// A skip reason with the name of the object it's about, when `MTG_LAYERS_DETAIL` is set
/// (for finding the cards behind a reason).
fn detailed(r: Skip, g: &Game, id: Option<ObjectId>) -> Skip {
    match id {
        Some(id) if std::env::var_os("MTG_LAYERS_DETAIL").is_some() => {
            format!("{r} [{}]", g.obj(id).chars.name)
        }
        _ => r,
    }
}

/// Players in turn order starting with the active player.
fn turn_order(g: &Game) -> Vec<u32> {
    let n = g.players.len();
    let a = g.turn.active.0 as usize;
    (0..n)
        .map(|i| ((a + i) % n) as u32)
        .filter(|p| g.players[*p as usize].in_game())
        .collect()
}

/// Whether the board is worth comparing: some continuous effect from a resolved spell or
/// ability other than one that only modifies power and toughness (CR 613.4c; a switch,
/// 613.4d, counts), a static ability on the battlefield generating one (anthems and lords
/// included; a permanent's own ability counts though the layers removed it, as Humility
/// with two Opalescences or Volrath's Shapeshifter's full text does), or a face-down
/// permanent.
pub fn layer_relevant(g: &Game) -> bool {
    if g.effects.iter().any(|e| {
        e.layer1.is_some()
            || e.mods
                .iter()
                .any(|m| !matches!(m.layer(), Layer::L7cModify))
    }) {
        return true;
    }
    g.battlefield.iter().any(|id| {
        let o = g.obj(*id);
        o.face_down
            || o.chars
                .abilities
                .iter()
                .chain(&o.base.abilities)
                .any(|a| match &a.kind {
                    AbilityKind::Static(s) => matches!(
                        &s.effect,
                        StaticEffect::Continuous { mods, .. } if !mods.is_empty()
                    ),
                    _ => false,
                })
    })
}

impl Tx<'_> {
    fn precheck(&mut self) -> Result<(), Skip> {
        let g = self.g;
        if crate::planechase::planar_controller(g).is_some() {
            return Err("planechase".into());
        }
        if g.config.deploy_creatures {
            // The deploy ability every creature has (CR 804.2): not modelled.
            return Err("deploy creatures option".into());
        }
        if crate::multiplayer::range::option_used(g) {
            // Spells and abilities affect only what is within their controller's range of
            // influence and see only what is within it (CR 801.10, 801.11): not modelled.
            return Err("limited range of influence".into());
        }
        if !g.stickers.is_empty() {
            return Err("stickers".into());
        }
        for id in self.ids.clone() {
            let o = g.obj(id);
            // The parts of a card that a permanent can be without (`card_parts`), those of a
            // merged one too: not modelled.
            let parts = || o.copiable.abilities.iter().filter_map(|a| a.part);
            let flips = parts().any(|p| p == CardPart::Flipped);
            if flips || o.flipped || o.face == FaceState::Flipped {
                return Err("flip card".into());
            }
            if crate::kw::prototype::is_prototyped(o) {
                return Err("prototype".into());
            }
            let halves = parts().any(|p| matches!(p, CardPart::Half(_)));
            if halves || o.chars.has_subtype("Room") || o.base.has_subtype("Room") {
                return Err("room".into());
            }
            if o.phased_out_indirectly && !o.phased_out {
                return Err("phasing".into());
            }
            // What merging makes of a permanent is a copiable effect with a timestamp of its own
            // (CR 731.2a, 613.2a), exported as part of the printed characteristics: only right
            // while no other copiable effect applies before it.
            if let Some(at) = crate::merge::last_merge(g, id) {
                let copiable = |e: &ContinuousEffect| {
                    e.layer1.is_some()
                        && e.timestamp < at
                        && matches!(&e.affected, Affected::Objects(v) if v.contains(&id))
                };
                let copies = |s: &ObjectId| crate::static_copy::makes_copies(g.obj(*s));
                if g.effects.iter().any(copiable) || self.ids.iter().any(copies) {
                    return Err("merged after a copy effect".into());
                }
            }
            if o.is_spell() {
                // Text changes keywords make on their own spells (overload, bestow; applied
                // after layer 3, `kw::spell_text_changes`): not modelled.
                let paid = o
                    .stack
                    .as_deref()
                    .map(|si| si.cast.paid.clone())
                    .unwrap_or_default();
                let mut c = o.base.clone();
                crate::kw::apply_spell_text_changes(g, id, &paid, &mut c);
                if serde_json::to_string(&c).ok() != serde_json::to_string(&o.base).ok() {
                    return Err("keyword text change on a spell (overload, bestow)".into());
                }
            }
            // Planes, phenomena, schemes and vanguards (CR 311–314): not modelled. Emblems,
            // dungeons and conspiracies are objects in the command zone (CR 114, 309, 315).
            if o.zone == Zone::Command
                && o.chars.card_types.iter().any(|t| {
                    matches!(
                        t,
                        CardType::Plane
                            | CardType::Phenomenon
                            | CardType::Scheme
                            | CardType::Vanguard
                    )
                })
            {
                return Err("command-zone card".into());
            }
            let mut chars = vec![&o.base, &o.chars];
            if o.face_down {
                chars.push(&o.copiable);
            }
            for c in chars {
                for a in &c.abilities {
                    self.note_keywords(a);
                }
            }
        }
        for e in &g.effects {
            for m in &e.mods {
                self.note_mod_keywords(m);
            }
            let (values, exceptions) = match &e.layer1 {
                Some(Layer1::Copy { values, exceptions }) => (&values.abilities[..], exceptions),
                Some(Layer1::FaceExceptions(exceptions)) => (&[][..], exceptions),
                _ => continue,
            };
            for a in values {
                self.note_keywords(a);
            }
            for m in exceptions {
                self.note_mod_keywords(m);
            }
        }
        let mana_change = |m: &Modification| {
            matches!(
                m,
                Modification::FullTextOf(_)
                    | Modification::NoManaCost
                    | Modification::SetText { .. }
            )
        };
        self.mana_cost_changes = g.effects.iter().any(|e| e.mods.iter().any(mana_change))
            || self.ids.iter().any(|id| {
                g.obj(*id).chars.abilities.iter().any(|a| {
                    matches!(&a.kind, AbilityKind::Static(s)
                        if matches!(&s.effect, StaticEffect::Continuous { mods, .. } if mods.iter().any(mana_change)))
                })
            });
        let name_change = |m: &Modification| {
            matches!(
                m,
                Modification::FullTextOf(_)
                    | Modification::SetName(_)
                    | Modification::SetText { .. }
                    | Modification::NameSticker { .. }
                    | Modification::AllCreatureNames
            )
        };
        let control_change = |m: &Modification| matches!(m, Modification::SetController(_));
        let any_mod = |pred: &dyn Fn(&Modification) -> bool| {
            g.effects.iter().any(|e| e.mods.iter().any(pred))
                || self.ids.iter().any(|id| {
                    let o = g.obj(*id);
                    o.chars.abilities.iter().chain(o.base.abilities.iter()).any(|a| {
                        matches!(&a.kind, AbilityKind::Static(s)
                            if matches!(&s.effect, StaticEffect::Continuous { mods, .. } if mods.iter().any(pred)))
                    })
                })
        };
        self.name_changes = any_mod(&name_change);
        self.control_changes = any_mod(&control_change);
        let text_change = |m: &Modification| {
            matches!(
                m,
                Modification::ChangeText { .. } | Modification::ColorWordsToChosen
            )
        };
        self.text_changes = any_mod(&text_change);
        // What text-changing effects can apply to: a resolved effect's fixed objects; any
        // object for a static ability's or a resolved effect that applies to a filter.
        let mut targets = BTreeSet::new();
        let mut any = false;
        for e in &g.effects {
            if e.mods.iter().any(text_change) {
                match &e.affected {
                    Affected::Objects(v) => targets.extend(v.iter().copied()),
                    Affected::Filter(_) => any = true,
                }
            }
        }
        if self.ids.iter().any(|id| {
            let o = g.obj(*id);
            o.chars.abilities.iter().chain(o.base.abilities.iter()).any(|a| {
                matches!(&a.kind, AbilityKind::Static(s)
                    if matches!(&s.effect, StaticEffect::Continuous { mods, .. } if mods.iter().any(text_change)))
            })
        }) {
            any = true;
        }
        self.text_change_targets = (!any).then_some(targets);
        self.text_takers = self.full_text_takers();
        Ok(())
    }

    /// The cards whose full text a permanent's own ability gives it ("has the full text of
    /// that card", CR 612.6), with those permanents.
    fn full_text_takers(&self) -> BTreeMap<ObjectId, Vec<ObjectId>> {
        let g = self.g;
        let mut takers: BTreeMap<ObjectId, Vec<ObjectId>> = BTreeMap::new();
        for id in &self.ids {
            let o = g.obj(*id);
            if o.zone != Zone::Battlefield {
                continue;
            }
            let lists = [&o.base.abilities, &o.copiable.abilities, &o.chars.abilities];
            for a in lists.into_iter().flatten() {
                let AbilityKind::Static(s) = &a.kind else {
                    continue;
                };
                let StaticEffect::Continuous { affected, mods } = &s.effect else {
                    continue;
                };
                if !matches!(affected, Filter::Source) {
                    continue;
                }
                for m in mods {
                    let Modification::FullTextOf(sel) = m else {
                        continue;
                    };
                    let mut ctx = Ctx::for_object(g, *id);
                    ctx.link = a.link;
                    if let Some(card) = g.eval_sel_objects(sel, &ctx).first() {
                        let v = takers.entry(*card).or_default();
                        if !v.contains(id) {
                            v.push(*id);
                        }
                    }
                }
            }
        }
        takers
    }

    fn note_keywords(&mut self, a: &AbilityDef) {
        match &a.kind {
            AbilityKind::Keyword(k) => {
                self.kw_names
                    .entry(k.kind)
                    .or_default()
                    .insert(keyword_name(k));
                self.kw_seen.entry(k.kind).or_default().push(k.clone());
            }
            AbilityKind::Static(s) => {
                if let StaticEffect::Continuous { mods, .. } = &s.effect {
                    for m in mods {
                        self.note_mod_keywords(m);
                    }
                }
            }
            _ => {}
        }
    }

    fn note_mod_keywords(&mut self, m: &Modification) {
        match m {
            Modification::AddAbility(a) => self.note_keywords(a),
            Modification::AddKeyword(k) => {
                self.kw_names
                    .entry(k.kind)
                    .or_default()
                    .insert(keyword_name(k));
                self.kw_seen.entry(k.kind).or_default().push(k.clone());
            }
            _ => {}
        }
    }

    // ----- objects -----

    /// The characteristics of the object's face with what "as [this] enters" abilities that set
    /// power and toughness made of it (CR 613.2a): part of the copiable values, exported as if
    /// they were printed, when no copy effect applied before them.
    fn as_entered(&self, id: ObjectId) -> Result<Characteristics, Skip> {
        let g = self.g;
        let mut base = g.obj(id).base.clone();
        for (i, e) in g.effects.iter().enumerate() {
            let Some(Layer1::Copiable(mods)) = &e.layer1 else {
                continue;
            };
            let Affected::Objects(v) = &e.affected else {
                continue;
            };
            if !v.contains(&id) {
                continue;
            }
            let earlier_copy = g.effects.iter().enumerate().any(|(j, f)| {
                j != i
                    && matches!(
                        f.layer1,
                        Some(Layer1::Copy { .. } | Layer1::FaceExceptions(_))
                    )
                    && matches!(&f.affected, Affected::Objects(w) if w.contains(&id))
                    && (f.timestamp, j) < (e.timestamp, i)
            });
            if earlier_copy {
                return Err("as-enters P/T after a copy effect".into());
            }
            for md in mods {
                match md {
                    Modification::SetPT(p, t) => {
                        let ctx = Ctx::new(e.source, e.controller);
                        if let Some(p) = p {
                            base.power = Some(self.const_value(p, &ctx)? as i32);
                        }
                        if let Some(t) = t {
                            base.toughness = Some(self.const_value(t, &ctx)? as i32);
                        }
                    }
                    // "Enters as a [type] in addition to its other types": part of its copiable
                    // values.
                    Modification::AddSubtypes(ss) => {
                        for t in ss {
                            if !base.subtypes.contains(t) {
                                base.subtypes.push(t.clone());
                            }
                        }
                    }
                    Modification::AddTypes(ts) => {
                        for t in ts {
                            base.card_types.insert(*t);
                        }
                    }
                    // "Enters with flying" chosen as it enters: part of its copiable values.
                    Modification::AddKeyword(k) => {
                        base.abilities.push(std::sync::Arc::new(AbilityDef {
                            uid: 0,
                            kind: AbilityKind::Keyword(k.clone()),
                            text: String::new(),
                            link: 0,
                            part: None,
                        }));
                    }
                    other => return Err(format!("as-enters copiable {}", variant(other))),
                }
            }
        }
        Ok(base)
    }

    fn object(&mut self, id: ObjectId) -> Result<J, Skip> {
        let g = self.g;
        let o = g.obj(id);
        let zone = zone_name(o.zone).ok_or("zone")?;
        let mut m = Map::new();
        m.insert("id".into(), json!(oid(id)));
        m.insert("owner".into(), json!(o.owner.0));
        if matches!(o.zone, Zone::Battlefield | Zone::Stack) {
            m.insert("controller".into(), json!(o.base_controller.0));
        }
        m.insert("zone".into(), json!(zone));
        m.insert("timestamp".into(), json!(o.timestamp));
        if o.kind == ObjKind::Token {
            m.insert("token".into(), json!(true));
        }
        // A face-down card outside the battlefield and the stack (exiled face down, a card
        // in an Attraction or planar deck) has no characteristics (CR 406.3a, 708.2).
        let exiled_face_down = o.face_down && !matches!(o.zone, Zone::Battlefield | Zone::Stack);
        let base = if exiled_face_down {
            Characteristics::default()
        } else {
            self.as_entered(id)?
        };
        m.insert("printed".into(), self.chars(&base, id)?);
        let mut counters = Vec::new();
        for (k, n) in &o.counters {
            if *n == 0 {
                continue;
            }
            let mut c = Map::new();
            c.insert("kind".into(), json!(k.as_str()));
            c.insert("count".into(), json!(n));
            if let Some(ts) = o.counter_timestamps.get(k) {
                c.insert("timestamp".into(), json!(ts));
            }
            counters.push(J::Object(c));
        }
        if !counters.is_empty() {
            m.insert("counters".into(), J::Array(counters));
        }
        if let Some(Entity::Object(a)) = o.attached_to {
            if self.ids.contains(&a) {
                m.insert("attached_to".into(), json!(oid(a)));
            }
        }
        if o.face_down && !exiled_face_down {
            m.insert("face_down".into(), json!(true));
            // The face-down characteristics, with those the effects turning it face down
            // list (CR 708.2): this engine's copiable values of a face-down object.
            m.insert(
                "face_down_characteristics".into(),
                self.chars(&o.copiable, id)?,
            );
        }
        if o.phased_out {
            m.insert("phased_out".into(), json!(true));
        }
        let mut choices = Map::new();
        export_choices(&mut choices, &o.choices, "");
        for (link, ch) in &o.linked_choices {
            export_choices(&mut choices, ch, &format!("#{link}"));
        }
        if !choices.is_empty() {
            m.insert("choices".into(), J::Object(choices));
        }
        Ok(J::Object(m))
    }

    /// Characteristics (`printed`, copy values, face-down values) of object `of`.
    fn chars(&mut self, c: &Characteristics, of: ObjectId) -> Result<J, Skip> {
        if c.all_creature_names || !c.interchangeable_names.is_empty() {
            return Err("several names".into());
        }
        let mut m = Map::new();
        if !c.name.is_empty() {
            m.insert("name".into(), json!(c.name.as_str()));
        }
        if let Some(mc) = &c.mana_cost {
            m.insert("mana_cost".into(), json!(mc.to_string()));
        }
        if let Some(ci) = c.color_indicator {
            m.insert("color_indicator".into(), json!(color_names(ci)));
        }
        m.insert("colors".into(), json!(color_names(c.colors)));
        let types: Vec<String> = c.card_types.iter().map(card_type_name).collect();
        m.insert("card_types".into(), json!(types));
        let mut subtypes: Vec<String> = c.subtypes.iter().map(|s| s.to_string()).collect();
        if c.all_creature_types {
            // Every creature type outside a changeling ability (a copy of a changeling's
            // characteristics keeps the ability, which is enough): not modelled.
            if !c.abilities.iter().any(
                |a| matches!(&a.kind, AbilityKind::Keyword(k) if k.kind == KeywordKind::Changeling),
            ) {
                return Err("every creature type without changeling".into());
            }
            subtypes.retain(|_| true);
        }
        m.insert("subtypes".into(), json!(subtypes));
        let sup: Vec<String> = c.supertypes.iter().map(supertype_name).collect();
        m.insert("supertypes".into(), json!(sup));
        let mut abilities = Vec::new();
        let derived = derived_ability_uids(c);
        for a in c.abilities.iter().filter(|a| !derived.contains(&a.uid)) {
            abilities.push(self.ability(a, of, false)?);
        }
        m.insert("abilities".into(), J::Array(abilities));
        if let Some(p) = c.power {
            m.insert("power".into(), json!(p));
        }
        if let Some(t) = c.toughness {
            m.insert("toughness".into(), json!(t));
        }
        if let Some(l) = c.loyalty {
            m.insert("loyalty".into(), json!(l));
        }
        if let Some(d) = c.defense {
            m.insert("defense".into(), json!(d));
        }
        Ok(J::Object(m))
    }

    /// An ability, with the continuous effects it generates if it's a static ability.
    /// `granted`: an ability an effect gives an object.
    fn ability(&mut self, a: &AbilityDef, of: ObjectId, granted: bool) -> Result<J, Skip> {
        if granted {
            // A granted ability is its holder's: its "this" and its conditions are about
            // the object that has it.
            let holder = self.holder;
            if holder.is_none() {
                self.unknown_holder += 1;
            }
            let saved = self.holder.take();
            self.granting.push(of);
            let r = self.ability(a, holder.unwrap_or(of), false);
            self.granting.pop();
            self.holder = saved;
            if holder.is_none() {
                self.unknown_holder -= 1;
            }
            return r;
        }
        let name = ability_name(a);
        let mut effects = Vec::new();
        match &a.kind {
            AbilityKind::Static(s) => {
                if let Some(e) = self.static_effect(s, a, of)? {
                    effects.push(e);
                }
            }
            // Changeling is a characteristic-defining ability (CR 702.73a): this engine
            // keeps its effect in a separate static ability beside the printed keyword
            // (`oracle::keywords::compile_keyword`); the keyword carries it too, so the
            // reference knows the keyword is that ability (a copy exception overriding
            // subtypes doesn't copy it, CR 707.9d).
            AbilityKind::Keyword(k) if k.kind == KeywordKind::Changeling => {
                let cda = crate::kw::changeling::changeling_cda();
                let d = AbilityDef::new(AbilityKind::Static(cda.clone()), a.text.clone());
                if let Some(e) = self.static_effect(&cda, &d, of)? {
                    effects.push(e);
                }
            }
            AbilityKind::Keyword(_) => {
                // The static abilities a keyword stands for (changeling, devoid, CR 702.1).
                let c = Characteristics {
                    abilities: vec![std::sync::Arc::new(a.clone())],
                    ..Default::default()
                };
                for (_, d) in crate::keyword_impls::derived_by_keyword(&c) {
                    if let AbilityKind::Static(s) = &d.kind {
                        if let Some(e) = self.static_effect(s, &d, of)? {
                            effects.push(e);
                        }
                    }
                }
            }
            _ => {}
        }
        let _ = granted;
        let mut m = Map::new();
        m.insert("name".into(), json!(name));
        if !effects.is_empty() {
            m.insert("effects".into(), J::Array(effects));
        }
        let kinds = ability_kinds(a);
        if !kinds.is_empty() {
            m.insert("kinds".into(), json!(kinds));
        }
        if let AbilityKind::Keyword(k) = &a.kind {
            m.insert("keyword".into(), json!(k.kind.name()));
            if let Some(n) = k.n {
                m.insert("amount".into(), json!(n));
            }
        }
        Ok(J::Object(m))
    }

    /// The effect of a static ability of `of`, whose "this" it's about. A permanent with the
    /// full text of `of` has the ability too, and the reference takes it over from `of` as
    /// exported, so there it's exported about the objects it functions on: the one, or each of
    /// them (as an ability granted to several objects is).
    fn static_effect(
        &mut self,
        s: &StaticAbility,
        a: &AbilityDef,
        of: ObjectId,
    ) -> Result<Option<J>, Skip> {
        let Some(takers) = self.text_takers.get(&of) else {
            return self.static_effect_about(s, a, of);
        };
        let g = self.g;
        let holders: Vec<ObjectId> = (takers.iter().copied().chain([of]))
            .filter(|id| g.ability_functions(g.obj(*id), s.zone, s.is_cda))
            .collect();
        let Some((first, others)) = holders.split_first() else {
            return self.static_effect_about(s, a, of);
        };
        let one = self.static_effect_about(s, a, *first)?;
        for h in others {
            if self.static_effect_about(s, a, *h)? != one {
                self.unknown_holder += 1;
                let r = self.static_effect_about(s, a, of);
                self.unknown_holder -= 1;
                return r;
            }
        }
        Ok(one)
    }

    fn static_effect_about(
        &mut self,
        s: &StaticAbility,
        a: &AbilityDef,
        of: ObjectId,
    ) -> Result<Option<J>, Skip> {
        let StaticEffect::Continuous { affected, mods } = &s.effect else {
            return Ok(None);
        };
        let saved = std::mem::replace(&mut self.after_7b, applies_after_7b(mods));
        let r = self.static_effect_of(s, a, of, affected, mods);
        self.after_7b = saved;
        r
    }

    fn static_effect_of(
        &mut self,
        s: &StaticAbility,
        a: &AbilityDef,
        of: ObjectId,
        affected: &Filter,
        mods: &[Modification],
    ) -> Result<Option<J>, Skip> {
        if crate::next_spell::is_cast_grant(s) || s.as_cast {
            return Ok(None);
        }
        let g = self.g;
        let mut ctx = Ctx::for_object(g, of);
        ctx.link = a.link;
        let (affects, zones) = self.affects(affected, &ctx, of)?;
        let holder = match affected {
            Filter::Source => Some(of),
            Filter::AttachedToSource => match g.obj(of).attached_to {
                Some(Entity::Object(h)) => Some(h),
                _ => None,
            },
            _ => None,
        };
        let saved = std::mem::replace(&mut self.holder, holder);
        let r = self.static_effect_rest(s, affects, zones, mods, &ctx);
        self.holder = saved;
        r
    }

    fn static_effect_rest(
        &mut self,
        s: &StaticAbility,
        affects: J,
        zones: Vec<&'static str>,
        mods: &[Modification],
        ctx: &Ctx,
    ) -> Result<Option<J>, Skip> {
        let ctx = ctx.clone();
        let saved = std::mem::replace(&mut self.after_7b, applies_after_7b(mods));
        let r = self.static_effect_parts(s, affects, zones, mods, &ctx);
        self.after_7b = saved;
        r
    }

    fn static_effect_parts(
        &mut self,
        s: &StaticAbility,
        affects: J,
        zones: Vec<&'static str>,
        mods: &[Modification],
        ctx: &Ctx,
    ) -> Result<Option<J>, Skip> {
        let ctx = ctx.clone();
        let mut m = Map::new();
        if s.is_cda {
            m.insert("cda".into(), json!(true));
        }
        m.insert("affects".into(), affects);
        if let Some(c) = &s.condition {
            m.insert("condition".into(), self.condition(c, &ctx)?);
        }
        let functions_in: Vec<&str> = match s.zone {
            _ if s.is_cda => ALL_ZONES.to_vec(),
            // Emblems, dungeons and face-up conspiracies: their abilities function in the
            // command zone (CR 114.4, 309, 315).
            FunctionZone::Battlefield
                if ctx.source.is_some_and(|o| {
                    let o = self.g.obj(o);
                    o.zone == Zone::Command && self.g.command_object_functions(o)
                }) =>
            {
                vec!["command"]
            }
            FunctionZone::Battlefield => vec!["battlefield"],
            FunctionZone::Hand => vec!["hand"],
            FunctionZone::Graveyard => vec!["graveyard"],
            FunctionZone::Exile => vec!["exile"],
            FunctionZone::Library => vec!["library"],
            FunctionZone::Stack => vec!["stack"],
            FunctionZone::Command => vec!["command"],
            FunctionZone::Anywhere => ALL_ZONES.to_vec(),
            FunctionZone::GraveyardOrExile => vec!["graveyard", "exile"],
            FunctionZone::BattlefieldOrCommand => vec!["battlefield", "command"],
            FunctionZone::AnywhereExcept(z) => {
                let z = zone_kind_name(z);
                ALL_ZONES
                    .iter()
                    .copied()
                    .filter(|x| Some(*x) != z)
                    .collect()
            }
        };
        m.insert("functions_in".into(), json!(functions_in));
        let _ = zones;
        m.insert("mods".into(), J::Array(self.mods(mods, &ctx, true)?));
        Ok(Some(J::Object(m)))
    }

    /// A static ability's affected filter: (`affects`, zones).
    fn affects(
        &mut self,
        f: &Filter,
        ctx: &Ctx,
        src: ObjectId,
    ) -> Result<(J, Vec<&'static str>), Skip> {
        if matches!(f, Filter::Source) {
            return Ok((json!("source"), vec![]));
        }
        let (filter, zones) = self.zoned(f, ctx, src)?;
        Ok((
            json!({ "matching": { "filter": filter, "zones": zones } }),
            zones,
        ))
    }

    /// A filter with the zones it looks in: the zone it names (the battlefield if none), or,
    /// for alternatives in several zones ("all cards that aren't on the battlefield, spells,
    /// and permanents"), each alternative in its own zone (`Game::static_affected`).
    fn zoned(
        &mut self,
        f: &Filter,
        ctx: &Ctx,
        src: ObjectId,
    ) -> Result<(J, Vec<&'static str>), Skip> {
        if crate::eval::alternative_zones_or_battlefield(f).is_some() {
            let mut zones = Vec::new();
            let j = self.alternatives(f, ctx, src, &mut zones)?;
            return Ok((j, zones));
        }
        let zones: Vec<&'static str> = match f.zone() {
            Some(z) => vec![zone_kind_name(z).ok_or("zone")?],
            None => vec!["battlefield"],
        };
        let off_bf = zones.iter().any(|z| *z != "battlefield" && *z != "stack");
        Ok((self.filter(f, ctx, off_bf, src)?, zones))
    }

    fn alternatives(
        &mut self,
        f: &Filter,
        ctx: &Ctx,
        src: ObjectId,
        zones: &mut Vec<&'static str>,
    ) -> Result<J, Skip> {
        match f {
            Filter::Or(v) if v.iter().any(|x| x.zone().is_some()) => {
                let mut out = Vec::new();
                for x in v {
                    let z =
                        zone_kind_name(x.zone().unwrap_or(ZoneKind::Battlefield)).ok_or("zone")?;
                    if !zones.contains(&z) {
                        zones.push(z);
                    }
                    let off_bf = z != "battlefield" && z != "stack";
                    out.push(
                        json!({ "and": [{ "zone": [z] }, self.filter(x, ctx, off_bf, src)?] }),
                    );
                }
                Ok(json!({ "or": out }))
            }
            Filter::And(v) => {
                let mut out = Vec::new();
                let mut found = false;
                for x in v {
                    if !found && crate::eval::alternative_zones_or_battlefield(x).is_some() {
                        found = true;
                        out.push(self.alternatives(x, ctx, src, zones)?);
                    } else {
                        out.push(self.filter(x, ctx, true, src)?);
                    }
                }
                Ok(json!({ "and": out }))
            }
            _ => Err("affected objects in several zones".into()),
        }
    }

    // ----- filters -----

    /// The objects among the exported ones matching `atom` now: for an atom that doesn't
    /// depend on characteristics.
    fn ids_matching(&self, atom: &Filter, ctx: &Ctx) -> Result<J, Skip> {
        // An atom about the object an effect is applied to ("each other creature with the
        // same name as that creature") differs per affected object: not a fixed list.
        let text = serde_json::to_string(atom).unwrap_or_default();
        if text.contains(&format!("{{\"Var\":{}}}", vars::AFFECTED)) {
            return Err(format!(
                "filter {} about the affected object",
                variant(atom)
            ));
        }
        // In an ability granted to several objects, only atoms that read nothing of the
        // context (which is the granting object's, `Self::need_holder`).
        if self.unknown_holder > 0 && !context_free_atom(atom) {
            return Err(format!(
                "filter {} in an ability granted to several objects",
                variant(atom)
            ));
        }
        // An atom relating the object to other objects picked by their characteristics
        // ("attached to a creature you control") or comparing it with a number that
        // depends on them ("with mana value less than the number of lands you control"):
        // the objects matching it now needn't match it throughout the layer computation.
        if self.relates_by_characteristics(atom) {
            return Err(format!(
                "filter {} relating it to characteristics",
                variant(atom)
            ));
        }
        let v: Vec<String> = self
            .ids
            .iter()
            .filter(|o| self.g.matches(**o, atom, ctx))
            .map(|o| oid(*o))
            .collect();
        Ok(json!({ "ids": v }))
    }

    /// Whether a filter atom given as a fixed list ([`Self::ids_matching`]) relates the
    /// object to other objects picked by their characteristics, or compares it with a number
    /// that depends on characteristics.
    fn relates_by_characteristics(&self, atom: &Filter) -> bool {
        match atom {
            Filter::In(s) => !self.picks_without_characteristics(s),
            Filter::AttachedTo(s)
            | Filter::AttachedToAnyOf(s)
            | Filter::TargetOf(s)
            | Filter::SameNameAs(s)
            | Filter::DifferentNameFrom(s) => !self.picks_without_characteristics(s),
            Filter::CounterCount(_, _, v) | Filter::ManaValue(_, v) => !char_free_value(v),
            _ => false,
        }
    }

    /// Whether a selection picks objects without looking at characteristics the layers
    /// change: [`char_free_sel`], or all objects matching a filter of such atoms (zones,
    /// links, status, and control while no effect changes control).
    fn picks_without_characteristics(&self, s: &Sel) -> bool {
        match s {
            Sel::Var(vars::TESTED) => false,
            Sel::All(f) => self.filter_without_characteristics(f),
            Sel::Matching(s, f) => {
                self.picks_without_characteristics(s) && self.filter_without_characteristics(f)
            }
            Sel::Union(v) => v.iter().all(|x| self.picks_without_characteristics(x)),
            _ => char_free_sel(s),
        }
    }

    /// See [`Self::picks_without_characteristics`].
    fn filter_without_characteristics(&self, f: &Filter) -> bool {
        match f {
            Filter::Any
            | Filter::Permanent
            | Filter::InZone(_)
            | Filter::Token
            | Filter::Card
            | Filter::Copy
            | Filter::Spell
            | Filter::SpellOnStack
            | Filter::Tapped
            | Filter::Untapped
            | Filter::Attacking
            | Filter::Blocking
            | Filter::Objects(_)
            | Filter::Source
            | Filter::Other
            | Filter::AttachedToSource
            | Filter::Attached
            | Filter::FaceDown
            | Filter::Commander
            | Filter::HasCounter(_)
            | Filter::EnteredThisTurn
            | Filter::OwnedBy(_)
            | Filter::OwnedByPlayer(_) => true,
            Filter::ControlledBy(_) | Filter::ControlledByPlayer(_) => !self.control_changes,
            Filter::In(s) | Filter::AttachedTo(s) | Filter::AttachedToAnyOf(s) => {
                self.picks_without_characteristics(s)
            }
            Filter::And(v) | Filter::Or(v) => {
                v.iter().all(|x| self.filter_without_characteristics(x))
            }
            Filter::Not(x) => self.filter_without_characteristics(x),
            _ => false,
        }
    }

    fn player_rel(&self, r: PlayerRel, ctx: &Ctx) -> Result<J, Skip> {
        Ok(match r {
            PlayerRel::You => json!("you"),
            PlayerRel::Opponent if self.g.players.len() == 2 || self.g.config.teams.is_none() => {
                json!("opponent")
            }
            PlayerRel::Player(p) => json!({ "player": p.0 }),
            PlayerRel::NotYou => json!("opponent"),
            _ => {
                let _ = ctx;
                return Err(format!("player relation {r:?}"));
            }
        })
    }

    /// The players a relation picks now, for one that doesn't follow the source's
    /// controller ("the chosen player"), or follows it while no control changes.
    fn concrete_players(&self, r: PlayerRel, ctx: &Ctx) -> Result<Vec<u32>, Skip> {
        self.need_holder("a player relation")?;
        if self.control_changes && !matches!(r, PlayerRel::Chosen | PlayerRel::Player(_)) {
            return Err(format!("player relation {r:?} under a control change"));
        }
        Ok(self
            .g
            .players
            .iter()
            .filter(|p| p.in_game() && self.g.player_rel_matches(r, p.id, ctx))
            .map(|p| p.id.0 as u32)
            .collect())
    }

    /// "Controlled by" / "owned by" players given as a list.
    fn players_filter(&self, key: &str, players: &[u32], off_bf: bool) -> J {
        let alts: Vec<J> = players
            .iter()
            .map(|p| {
                if key == "controller" && off_bf {
                    json!({ "or": [
                        { "and": [{ "zone": ["battlefield", "stack"] }, { "controller": { "player": p } }] },
                        { "and": [{ "not": { "zone": ["battlefield", "stack"] } }, { "owner": { "player": p } }] }
                    ] })
                } else {
                    json!({ key: { "player": p } })
                }
            })
            .collect();
        json!({ "or": alts })
    }

    fn filter(&mut self, f: &Filter, ctx: &Ctx, off_bf: bool, src: ObjectId) -> Result<J, Skip> {
        let g = self.g;
        Ok(match f {
            Filter::Any => json!("any"),
            Filter::And(v) => {
                let mut out = Vec::new();
                for x in v {
                    out.push(self.filter(x, ctx, off_bf, src)?);
                }
                json!({ "and": out })
            }
            Filter::Or(v) => {
                let mut out = Vec::new();
                for x in v {
                    out.push(self.filter(x, ctx, off_bf, src)?);
                }
                json!({ "or": out })
            }
            Filter::Not(x) => json!({ "not": self.filter(x, ctx, off_bf, src)? }),
            Filter::Type(t) => json!({ "card_type": card_type_name(*t) }),
            Filter::Supertype(t) => json!({ "supertype": supertype_name(*t) }),
            Filter::Subtype(s) => json!({ "subtype": s.as_str() }),
            Filter::Color(c) => json!({ "color": c.word() }),
            Filter::Colorless => json!("colorless"),
            Filter::Multicolored => json!("multicolored"),
            Filter::Monocolored => {
                json!({ "and": [{ "not": "colorless" }, { "not": "multicolored" }] })
            }
            Filter::ExactColors(cs) => {
                let mut parts = Vec::new();
                for c in Color::ALL {
                    if cs.contains(c) {
                        parts.push(json!({ "color": c.word() }));
                    } else {
                        parts.push(json!({ "not": { "color": c.word() } }));
                    }
                }
                json!({ "and": parts })
            }
            Filter::Permanent => json!({ "zone": ["battlefield"] }),
            Filter::PermanentCard => json!({ "or": [
                { "card_type": "artifact" }, { "card_type": "battle" }, { "card_type": "creature" },
                { "card_type": "enchantment" }, { "card_type": "land" }, { "card_type": "planeswalker" }
            ] }),
            Filter::Token => json!("token"),
            Filter::Source => json!("source"),
            Filter::Other => json!({ "not": "source" }),
            Filter::AttachedToSource => json!("attached_to_source"),
            Filter::InZone(z) => json!({ "zone": [zone_kind_name(*z).ok_or("zone")?] }),
            Filter::ChosenColor => match self.choice_ref(ctx, "color") {
                Some(j) => json!({ "color": j }),
                None => return Err("chosen color".into()),
            },
            Filter::ChosenType
                if self
                    .g
                    .source_choices(ctx)
                    .is_some_and(|c| chosen_type(c).is_none() && c.card_type.is_some()) =>
            {
                return Err("chosen card type".into())
            }
            Filter::ChosenType => match self.choice_ref(ctx, "type") {
                Some(j) => json!({ "subtype": j }),
                None => return Err("chosen type".into()),
            },
            Filter::ControlledBy(rel) if self.player_rel(*rel, ctx).is_err() => {
                let ps = self.concrete_players(*rel, ctx)?;
                self.players_filter("controller", &ps, off_bf)
            }
            Filter::OwnedBy(rel) if self.player_rel(*rel, ctx).is_err() => {
                let ps = self.concrete_players(*rel, ctx)?;
                self.players_filter("owner", &ps, off_bf)
            }
            Filter::ControlledByPlayer(r) | Filter::OwnedByPlayer(r)
                if !self.control_changes || matches!(**r, PlayerRef::Player(_)) =>
            {
                if !matches!(**r, PlayerRef::Player(_)) {
                    self.need_holder("a player")?;
                }
                let ps: Vec<u32> = g
                    .eval_players(r, ctx)
                    .iter()
                    .filter(|p| g.player(**p).in_game())
                    .map(|p| p.0 as u32)
                    .collect();
                let key = if matches!(f, Filter::ControlledByPlayer(_)) {
                    "controller"
                } else {
                    "owner"
                };
                self.players_filter(key, &ps, off_bf)
            }
            Filter::ControlledBy(rel) => {
                let p = self.player_rel(*rel, ctx)?;
                if off_bf {
                    // Off the battlefield and stack, this engine reads "you control" as "you
                    // own" (`Game::filter_controller`).
                    json!({ "or": [
                        { "and": [{ "zone": ["battlefield", "stack"] }, { "controller": p }] },
                        { "and": [{ "not": { "zone": ["battlefield", "stack"] } }, { "owner": p }] }
                    ] })
                } else {
                    json!({ "controller": p })
                }
            }
            Filter::OwnedBy(rel) => json!({ "owner": self.player_rel(*rel, ctx)? }),
            Filter::HasKeyword(k) => {
                let names: Vec<J> = self
                    .kw_names
                    .get(k)
                    .map(|s| s.iter().map(|n| json!({ "has_ability": n })).collect())
                    .unwrap_or_default();
                json!({ "or": names })
            }
            Filter::ManaValue(..) | Filter::ManaValueOfChosenQuality | Filter::HasX
                if !self.mana_cost_changes =>
            {
                self.ids_matching(f, ctx)?
            }
            // "With the same name as that creature" (CR 201.2a), as layers stand.
            Filter::SameNameAs(sel)
                if matches!(**sel, Sel::Var(vars::AFFECTED))
                    || (self.name_changes && self.obj_ref(sel, ctx).is_some()) =>
            {
                json!({ "same_name_as": self.obj_ref(sel, ctx).unwrap_or_default() })
            }
            Filter::Named(_) | Filter::SameNameAs(_) | Filter::DifferentNameFrom(_)
                if !self.name_changes =>
            {
                self.ids_matching(f, ctx)?
            }
            Filter::Historic => json!({ "or": [
                { "card_type": "artifact" }, { "supertype": "legendary" }, { "subtype": "Saga" }
            ] }),
            // An Equipment / Aura attached to it, as layers stand.
            Filter::Equipped => json!({ "attached_by": { "subtype": "Equipment" } }),
            Filter::Enchanted => json!({ "attached_by": { "subtype": "Aura" } }),
            Filter::Modified => json!("modified"),
            Filter::HasAbilities => json!("has_abilities"),
            Filter::In(sel) if matches!(**sel, Sel::Var(vars::AFFECTED)) => {
                json!({ "is": "affected" })
            }
            Filter::SharesCreatureType(sel)
            | Filter::SharesColor(sel)
            | Filter::SharesCardType(sel) => {
                let Some(r) = self.obj_ref(sel, ctx) else {
                    return Err(format!("filter {} of a selection", variant(f)));
                };
                let key = match f {
                    Filter::SharesCreatureType(_) => "shares_creature_type_with",
                    Filter::SharesColor(_) => "shares_color_with",
                    _ => "shares_card_type_with",
                };
                json!({ key: r })
            }
            Filter::Named(n) if self.name_changes => json!({ "named": n.as_str() }),
            Filter::ChosenName => {
                let named = |n: &smol_str::SmolStr| json!({ "named": n.as_str() });
                match self.g.source_choices(ctx).map(|c| c.chosen_names()) {
                    Some([n]) => named(n),
                    names => {
                        let names = names.unwrap_or_default().iter().map(named);
                        json!({ "or": names.collect::<Vec<_>>() })
                    }
                }
            }
            Filter::Power(cmp, v) | Filter::Toughness(cmp, v) | Filter::ManaValue(cmp, v)
                if !(matches!(f, Filter::ManaValue(..)) && !self.mana_cost_changes) =>
            {
                let stat = match f {
                    Filter::Power(..) => "power",
                    Filter::Toughness(..) => "toughness",
                    _ => "mana_value",
                };
                let right = self.compare_value(v, ctx, src)?;
                json!({ "compare": { "left": stat, "cmp": cmp_name(*cmp), "right": right } })
            }
            Filter::ValueCmp(a, cmp, b) => {
                let left = self.compare_value(a, ctx, src)?;
                let right = self.compare_value(b, ctx, src)?;
                json!({ "compare": { "left": left, "cmp": cmp_name(*cmp), "right": right } })
            }
            Filter::Custom(name) => self.custom_filter(name, f, ctx)?,
            // Atoms that don't depend on characteristics: the objects matching them now.
            Filter::Card
            | Filter::Copy
            | Filter::Spell
            | Filter::SpellOnStack
            | Filter::Tapped
            | Filter::Untapped
            | Filter::Attacking
            | Filter::Blocking
            | Filter::Blocked
            | Filter::Unblocked
            | Filter::AttackingAlone
            | Filter::AttackingPlayer(_)
            | Filter::BlockingAlone
            | Filter::EnteredThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasCounter(_)
            | Filter::CounterCount(..)
            | Filter::Objects(_)
            | Filter::FaceDown
            | Filter::Commander
            | Filter::TargetOf(_)
            | Filter::AttachedTo(_)
            | Filter::AttachedToAnyOf(_)
            | Filter::Attached
            | Filter::In(_)
            | Filter::ControlledSinceTurnBegan
            | Filter::AttackedThisTurn
            | Filter::AttackedThisCombat
            | Filter::DiedThisTurn
            | Filter::History(_)
            | Filter::Prepared => {
                let _ = g;
                self.ids_matching(f, ctx)?
            }
            other => return Err(format!("filter {}", variant(other))),
        })
    }

    /// A number in a comparison: evaluated by the reference for the object tested.
    fn compare_value(&mut self, v: &Value, ctx: &Ctx, src: ObjectId) -> Result<J, Skip> {
        let saved = std::mem::replace(&mut self.in_compare, true);
        let r = self.value(v, ctx, src);
        self.in_compare = saved;
        r
    }

    /// Custom filters: those that don't depend on characteristics become the objects
    /// matching them now; a few are translated.
    fn custom_filter(&mut self, name: &str, f: &Filter, ctx: &Ctx) -> Result<J, Skip> {
        use crate::kw::soulbond;
        Ok(match name {
            // Attachment, pairing, designations and history: not characteristics.
            soulbond::THE_PAIR
            | soulbond::PAIRED_WITH_THIS
            | soulbond::IS_PAIRED
            | soulbond::PAIRED_WITH_SOULBOND
            | "attached_to_host"
            | "saddled"
            | crate::kwa::ring::RING_BEARER
            | crate::transform_rules::TRANSFORMED
            | crate::kw::delve::EXILED_WITH_IT
            | crate::kw::foretell::FORETOLD_CARD
            | crate::kw::craft::USED_TO_CRAFT
            | crate::kw::grant_filters::ATTACKING_ENCHANTED_PLAYER => self.ids_matching(f, ctx)?,
            // Base power and toughness (CR 208.4b), compared once layer 7b is done: only for
            // effects that apply in layer 7c or later (before that this engine reads the
            // previous computation's values).
            // Offspring's "base power N" (CR 702.175a).
            _ if name.starts_with(crate::kw::offspring::BASE_POWER) && self.after_7b => {
                let n: i64 = name[crate::kw::offspring::BASE_POWER.len()..]
                    .parse()
                    .map_err(|_| format!("filter Custom({name})"))?;
                json!({ "compare": { "left": "base_power", "cmp": "==", "right": n } })
            }
            _ if name.starts_with("base:") && self.after_7b => {
                let r = &name["base:".len()..];
                let stat = if r.starts_with('p') {
                    "base_power"
                } else {
                    "base_toughness"
                };
                let r = &r[1..];
                let (cmp, n) = if let Some(n) = r.strip_prefix("<=") {
                    ("<=", n)
                } else if let Some(n) = r.strip_prefix(">=") {
                    (">=", n)
                } else {
                    ("==", r.strip_prefix('=').unwrap_or(r))
                };
                let n: i64 = n.parse().map_err(|_| format!("filter Custom({name})"))?;
                json!({ "compare": { "left": stat, "cmp": cmp, "right": n } })
            }
            // "With base power or toughness N", "with base power and toughness P/T" (Sword of
            // the Squeak, CR 208.4b), likewise from layer 7c on.
            _ if name.starts_with(crate::kw::value_counts::BASE_POWER_OR_TOUGHNESS)
                && self.after_7b =>
            {
                let n: i64 = name[crate::kw::value_counts::BASE_POWER_OR_TOUGHNESS.len()..]
                    .parse()
                    .map_err(|_| format!("filter Custom({name})"))?;
                json!({ "or": [
                    { "compare": { "left": "base_power", "cmp": "==", "right": n } },
                    { "compare": { "left": "base_toughness", "cmp": "==", "right": n } }
                ] })
            }
            _ if name.starts_with(crate::kw::value_counts::BASE_POWER_AND_TOUGHNESS)
                && self.after_7b =>
            {
                let pt = &name[crate::kw::value_counts::BASE_POWER_AND_TOUGHNESS.len()..];
                let parsed = pt
                    .split_once('/')
                    .and_then(|(p, t)| Some((p.parse::<i64>().ok()?, t.parse::<i64>().ok()?)));
                let Some((p, t)) = parsed else {
                    return Err(format!("filter Custom({name})"));
                };
                json!({ "and": [
                    { "compare": { "left": "base_power", "cmp": "==", "right": p } },
                    { "compare": { "left": "base_toughness", "cmp": "==", "right": t } }
                ] })
            }
            // Cards noted during the draft for cards with the source's name (CR 905.2b).
            crate::draft::NOTED_NAME | crate::draft::NOTED_TYPE if !self.name_changes => {
                let (names, types) = crate::draft::noted_names_and_types(self.g, ctx);
                if name == crate::draft::NOTED_NAME {
                    json!({ "or": names.iter().map(|n| json!({ "named": n.as_str() })).collect::<Vec<_>>() })
                } else if self.text_changes {
                    // The noted words aren't text; the reference's literals would be rewritten.
                    return Err("noted creature type under a text change".into());
                } else {
                    json!({ "or": types.iter().map(|t| json!({ "subtype": t.as_str() })).collect::<Vec<_>>() })
                }
            }
            _ if name.starts_with(
                crate::oracle::patterns::filter_qualities::COUNTERS_PUT_BY_YOU_THIS_TURN,
            ) =>
            {
                self.ids_matching(f, ctx)?
            }
            "attached_to_affected" => json!({ "attached_to": { "is": "affected" } }),
            // Neither the source nor the object it's attached to.
            crate::kw::other_than_attached::OTHER_THAN_ATTACHED => {
                json!({ "and": [{ "not": "source" }, { "not": { "is": "attached" } }] })
            }
            crate::kw::attached_to_creature::ATTACHED_TO_A_CREATURE => {
                json!({ "attached_to": { "card_type": "creature" } })
            }
            // CR 303.4b: enchanted by an Aura "you" control.
            crate::attach::ENCHANTED_BY_YOUR_AURA => {
                json!({ "attached_by": { "and": [{ "subtype": "Aura" }, { "controller": "you" }] } })
            }
            "toughness_gt_power" => {
                json!({ "compare": { "left": "toughness", "cmp": ">", "right": "power" } })
            }
            // The first word chosen for the source, kept with its choices (not text).
            crate::choices::FIRST_CHOSEN_TYPE => json!({ "subtype": { "chosen": "list0" } }),
            _ => return Err(format!("filter Custom({name})")),
        })
    }

    /// Whether the text of the card `of` refers to a choice.
    fn text_refers_to_a_choice(&mut self, of: ObjectId) -> Result<bool, Skip> {
        // A Volrath's Shapeshifter on top of the graveyard says it has its own text.
        if self.texts_read.contains(&of) {
            return Ok(false);
        }
        self.texts_read.push(of);
        let text = self.chars(&self.g.obj(of).base, of);
        self.texts_read.pop();
        Ok(text?.to_string().contains("\"chosen\""))
    }

    /// A chosen value of the ability's source: `{"chosen": key}` when it's the object's own
    /// choice (exported with it), the value itself for a linked choice.
    fn choice_ref(&self, ctx: &Ctx, key: &str) -> Option<J> {
        if self.g.linked_choice(ctx).is_some() || ctx.link != 0 {
            // A choice linked to the ability (CR 607.2d): exported with the object under
            // "<key>#<link>", so a text change doesn't rewrite it (Glamerdye's ruling). If none
            // was made for it, the object lacks that key, which matches nothing (CR 607.5a).
            return Some(json!({ "chosen": format!("{key}#{}", ctx.link) }));
        }
        // No link: whatever was chosen for the object (`Game::source_choices`).
        Some(json!({ "chosen": key }))
    }

    // ----- values and conditions -----

    /// A number that doesn't depend on characteristics, evaluated now.
    fn const_value(&self, v: &Value, ctx: &Ctx) -> Result<i64, Skip> {
        if !matches!(v, Value::Const(_)) {
            self.need_holder("a number")?;
        }
        Ok(self.g.eval_value(v, ctx))
    }

    /// Evaluating something for a granted ability's object needs that object: with an
    /// effect granting the ability to several objects, the context is the granting
    /// object's, so such a translation would be about the wrong object (its "this", "you",
    /// links and targets).
    fn need_holder(&self, what: &str) -> Result<(), Skip> {
        if self.unknown_holder > 0 {
            return Err(format!("{what} in an ability granted to several objects"));
        }
        Ok(())
    }

    fn value(&mut self, v: &Value, ctx: &Ctx, src: ObjectId) -> Result<J, Skip> {
        let per_affected = mentions_var(v, vars::AFFECTED);
        let per_tested = mentions_var(v, vars::TESTED);
        if char_free_value(v) {
            return match (per_affected, per_tested) {
                (false, false) => Ok(json!(self.const_value(v, ctx)?)),
                // A number that doesn't depend on characteristics but differs per object
                // ("for each time it attacked this turn"): this engine's value for each
                // object, which the reference looks up for the object it evaluates the
                // value for (the affected object, or in a comparison the tested one).
                (true, false) if !self.in_compare => {
                    self.need_holder("a number per object")?;
                    Ok(self.by_object(v, ctx, vars::AFFECTED))
                }
                (false, true) if self.in_compare => {
                    self.need_holder("a number per object")?;
                    Ok(self.by_object(v, ctx, vars::TESTED))
                }
                _ => Err("value about the affected object in a comparison".into()),
            };
        }
        Ok(match v {
            Value::Const(n) => json!(n),
            // "During your turn, ... equal to [A]. During turns other than yours, ... [B]"
            // (Angry Mob's characteristic-defining ability): whose turn it is and what's
            // attacking don't change while characteristics are computed.
            Value::If(c, a, b) if char_free_condition(c) => {
                let v = if self.g.eval_cond(c, ctx) { a } else { b };
                self.value(v, ctx, src)?
            }
            // The last known information of objects that are gone (CR 608.2h): fixed.
            Value::CountSel(sel)
            | Value::PowerOf(sel)
            | Value::ToughnessOf(sel)
            | Value::ManaValueOf(sel)
            | Value::Aggregate(_, _, sel)
            | Value::DistinctAmong(_, sel)
                if self.last_known_only(sel, ctx) =>
            {
                json!(self.const_value(v, ctx)?)
            }
            Value::Count(f) => {
                if crate::eval::alternative_zones_or_battlefield(f).is_some() {
                    return Err("count in several zones".into());
                }
                let (f, zones) = self.zoned(f, ctx, src)?;
                json!({ "count": { "filter": f, "zones": zones } })
            }
            Value::CountSel(sel) => {
                let (f, zones) = self.sel_filter(sel, ctx, src)?;
                json!({ "count": { "filter": f, "zones": zones } })
            }
            Value::CardsInGraveyard(r, f) => {
                let ps: Vec<u32> = self
                    .g
                    .eval_players(r, ctx)
                    .iter()
                    .filter(|p| self.g.player(**p).in_game())
                    .map(|p| p.0 as u32)
                    .collect();
                let all = self.g.players.iter().filter(|p| p.in_game()).count();
                let owner = if ps.len() == all {
                    json!("any")
                } else {
                    self.players_filter("owner", &ps, true)
                };
                let f = self.filter(f, ctx, true, src)?;
                json!({ "count": { "filter": { "and": [f, owner] }, "zones": ["graveyard"] } })
            }
            Value::CardTypesAmong(f) => {
                let (f, zones) = self.zoned(f, ctx, src)?;
                json!({ "card_types_among": { "filter": f, "zones": zones } })
            }
            Value::Sum(vs) => {
                let mut out = Vec::new();
                for x in vs {
                    out.push(self.value(x, ctx, src)?);
                }
                json!({ "sum": out })
            }
            Value::Devotion(_) if !self.mana_cost_changes && !self.control_changes => {
                json!(self.const_value(v, ctx)?)
            }
            Value::Diff(a, b) => {
                json!({ "difference": [self.value(a, ctx, src)?, self.value(b, ctx, src)?] })
            }
            Value::Mul(a, b) => {
                json!({ "product": [self.value(a, ctx, src)?, self.value(b, ctx, src)?] })
            }
            Value::Max(a, b) => {
                json!({ "max": [self.value(a, ctx, src)?, self.value(b, ctx, src)?] })
            }
            Value::Min(a, b) => {
                json!({ "min": [self.value(a, ctx, src)?, self.value(b, ctx, src)?] })
            }
            Value::Div(a, d, up) => {
                json!({ "divide": { "value": self.value(a, ctx, src)?, "by": d, "round_up": up } })
            }
            Value::DivBy(a, d) if char_free_value(d) && !mentions_var(d, vars::AFFECTED) => {
                let d = self.const_value(d, ctx)?;
                json!({ "divide": { "value": self.value(a, ctx, src)?, "by": d } })
            }
            // Domain: the basic land types among lands you control.
            Value::Domain => {
                let f = Filter::and(vec![
                    Filter::Type(CardType::Land),
                    Filter::ControlledBy(PlayerRel::You),
                ]);
                self.among("basic_land_types", &f, ctx, src)?
            }
            Value::DistinctNames(f) => self.among("names", f, ctx, src)?,
            Value::ManaValuesAmong(f) => self.among("mana_values", f, ctx, src)?,
            Value::ColorsAmong(f) => self.among("colors", f, ctx, src)?,
            Value::DistinctAmong(what, sel) => {
                let what = match what {
                    Among::CardTypes => "card_types",
                    Among::CreatureTypes => "creature_types",
                    Among::BasicLandTypes => "basic_land_types",
                    Among::Colors => "colors",
                    Among::Names => "names",
                    Among::ManaValues => "mana_values",
                    other => return Err(format!("value DistinctAmong {other:?}")),
                };
                let (f, zones) = self.sel_filter(sel, ctx, src)?;
                json!({ "among": { "what": what, "filter": f, "zones": zones } })
            }
            Value::GreatestPower(f) => self.aggregate("max", json!("power"), f, ctx, src)?,
            Value::GreatestManaValue(f) => {
                self.aggregate("max", json!("mana_value"), f, ctx, src)?
            }
            Value::Aggregate(op, stat, sel) => {
                let op = match op {
                    AggOp::Max => "max",
                    AggOp::Min => "min",
                    AggOp::Sum => "sum",
                };
                let stat = match stat {
                    Stat::Power => json!("power"),
                    Stat::Toughness => json!("toughness"),
                    Stat::PowerOrToughness => json!("power_or_toughness"),
                    Stat::ManaValue => json!("mana_value"),
                    Stat::Counters(k) => json!({ "counters": k.as_ref().map(|k| k.as_str()) }),
                    Stat::ManaSymbols(c) => json!({ "mana_symbols": c.word() }),
                    other => return Err(format!("value Aggregate {}", variant(other))),
                };
                let (f, zones) = self.sel_filter(sel, ctx, src)?;
                json!({ "aggregate": { "op": op, "stat": stat, "filter": f, "zones": zones } })
            }
            // "the greatest [number] among [objects]", each measured as the tested object.
            Value::Extreme(of, sel, greatest) => {
                let stat = match &**of {
                    Value::PowerOf(s) if matches!(**s, Sel::Var(vars::TESTED)) => "power",
                    Value::ToughnessOf(s) if matches!(**s, Sel::Var(vars::TESTED)) => "toughness",
                    Value::ManaValueOf(s) if matches!(**s, Sel::Var(vars::TESTED)) => "mana_value",
                    other => return Err(format!("value Extreme of {}", variant(other))),
                };
                let (f, zones) = self.sel_filter(sel, ctx, src)?;
                let op = if *greatest { "max" } else { "min" };
                json!({ "aggregate": { "op": op, "stat": stat, "filter": f, "zones": zones } })
            }
            Value::PowerOf(sel) => self.stat_of(sel, "power", ctx, src)?,
            Value::ToughnessOf(sel) => self.stat_of(sel, "toughness", ctx, src)?,
            Value::ManaValueOf(sel) => self.stat_of(sel, "mana_value", ctx, src)?,
            Value::CountersOn(sel, k) => {
                let kind = k.as_ref().map(|k| k.as_str());
                match self.obj_ref(sel, ctx) {
                    Some(r) => json!({ "counters_on": { "object": r, "kind": kind } }),
                    None => {
                        let (f, zones) = self.sel_filter(sel, ctx, src)?;
                        json!({ "aggregate": { "op": "sum", "stat": { "counters": kind }, "filter": f, "zones": zones } })
                    }
                }
            }
            // CR 903.3e: the commander's mana value (only a mana cost changes it).
            Value::Custom(name)
                if name == crate::commander_rules::GREATEST_COMMANDER_MANA_VALUE
                    && !self.mana_cost_changes =>
            {
                json!(self.const_value(v, ctx)?)
            }
            // CR 700.8: the creatures in your party.
            Value::Custom(name) if name == crate::game_terms::PARTY_SIZE => {
                let f = Filter::and(vec![
                    Filter::Type(CardType::Creature),
                    Filter::ControlledBy(PlayerRel::You),
                ]);
                let (f, zones) = self.zoned(&f, ctx, src)?;
                json!({ "party_size": { "filter": f, "zones": zones } })
            }
            // "for each point of bushido it has" (CR 702.45a).
            Value::Custom(name) if name == crate::kw::bushido::BUSHIDO_POINTS => {
                json!({ "keyword_amount": { "keyword": KeywordKind::Bushido.name(), "object": "affected" } })
            }
            // "for each of its creature types".
            Value::Custom(name) if name == crate::kw::type_counts::CREATURE_TYPES => {
                json!({ "among": { "what": "creature_types", "filter": { "is": "affected" }, "zones": ALL_ZONES } })
            }
            // "for each of its colors".
            Value::Custom(name) if name.starts_with("colors_of:") => {
                let r = match &name["colors_of:".len()..] {
                    "source" => json!("source"),
                    "host" => json!("attached"),
                    "affected" => json!("affected"),
                    _ => return Err(format!("value Custom({name})")),
                };
                json!({ "among": { "what": "colors", "filter": { "is": r }, "zones": ALL_ZONES } })
            }
            other => return Err(format!("value {}", variant(other))),
        })
    }

    /// Whether a selection picks only objects as they last existed (objects that are gone,
    /// whose last known information no effect changes any more).
    fn last_known_only(&self, sel: &Sel, ctx: &Ctx) -> bool {
        fn lki(sel: &Sel) -> bool {
            match sel {
                Sel::LinkedNotedLastKnown | Sel::TriggerLki => true,
                Sel::Matching(s, _) | Sel::Last(s) => lki(s),
                _ => false,
            }
        }
        lki(sel)
            && self
                .g
                .eval_sel_objects(sel, ctx)
                .iter()
                .all(|o| !self.g.is_live(*o))
    }

    /// This engine's value of a number that doesn't depend on characteristics, for each
    /// exported object as `var` (the affected or tested object): the reference's
    /// `by_object` (objects with 0 left out).
    fn by_object(&self, v: &Value, ctx: &Ctx, var: Var) -> J {
        let mut m = Map::new();
        for o in &self.ids {
            let mut c = ctx.clone();
            c.set_var(var, vec![Entity::Object(*o)]);
            let n = self.g.eval_value(v, &c);
            if n != 0 {
                m.insert(oid(*o), json!(n));
            }
        }
        json!({ "by_object": m })
    }

    /// "How many different [what] among [objects matching f]".
    fn among(&mut self, what: &str, f: &Filter, ctx: &Ctx, src: ObjectId) -> Result<J, Skip> {
        if crate::eval::alternative_zones_or_battlefield(f).is_some() {
            return Err("among objects in several zones".into());
        }
        let (f, zones) = self.zoned(f, ctx, src)?;
        Ok(json!({ "among": { "what": what, "filter": f, "zones": zones } }))
    }

    fn aggregate(
        &mut self,
        op: &str,
        stat: J,
        f: &Filter,
        ctx: &Ctx,
        src: ObjectId,
    ) -> Result<J, Skip> {
        if crate::eval::alternative_zones_or_battlefield(f).is_some() {
            return Err("aggregate over objects in several zones".into());
        }
        let (f, zones) = self.zoned(f, ctx, src)?;
        Ok(json!({ "aggregate": { "op": op, "stat": stat, "filter": f, "zones": zones } }))
    }

    /// The power, toughness or mana value of the selected object(s): of one object referred
    /// to, or the sum over several (CR 607.3: several answers are summed, as this engine does).
    fn stat_of(&mut self, sel: &Sel, stat: &str, ctx: &Ctx, src: ObjectId) -> Result<J, Skip> {
        if self.in_compare && matches!(sel, Sel::Var(vars::TESTED)) {
            return Ok(json!(stat));
        }
        if let Some(r) = self.obj_ref(sel, ctx) {
            return Ok(json!({ format!("{stat}_of"): r }));
        }
        if matches!(sel, Sel::Last(_)) {
            return Ok(match self.object_ref(sel, ctx, src)? {
                Some(r) => json!({ format!("{stat}_of"): r }),
                None => json!(0),
            });
        }
        let (f, zones) = self.sel_filter(sel, ctx, src)?;
        Ok(json!({ "aggregate": { "op": "sum", "stat": stat, "filter": f, "zones": zones } }))
    }

    /// The reference's reference to the one object a selection names, when it names one
    /// by its relation to the effect: its source, the object it's attached to, the affected
    /// object. `None` for other selections.
    fn obj_ref(&self, sel: &Sel, ctx: &Ctx) -> Option<J> {
        match sel {
            Sel::This => Some(json!("source")),
            Sel::AttachedTo => Some(json!("attached")),
            Sel::Var(vars::AFFECTED) => Some(json!("affected")),
            _ => {
                let _ = ctx;
                None
            }
        }
    }

    /// The reference's reference to the one object a selection picks: by relation
    /// ([`Self::obj_ref`]), "the last [matching] of [objects picked without
    /// characteristics]", or the one exported object such a selection picks now. `None`
    /// when it picks nothing.
    fn object_ref(&mut self, sel: &Sel, ctx: &Ctx, src: ObjectId) -> Result<Option<J>, Skip> {
        if let Some(r) = self.obj_ref(sel, ctx) {
            return Ok(Some(r));
        }
        if let Sel::Last(inner) = sel {
            let (base, f) = match &**inner {
                Sel::Matching(s, f) => (&**s, Some(f)),
                s => (s, None),
            };
            if char_free_sel(base) {
                self.need_holder("a selection")?;
                let objs = self.g.eval_sel_objects(base, ctx);
                if objs.iter().any(|o| !self.ids.contains(o)) {
                    return Err("selection of objects not exported".into());
                }
                let ids: Vec<String> = objs.iter().map(|o| oid(*o)).collect();
                let filter = match f {
                    Some(f) => self.filter(f, ctx, true, src)?,
                    None => json!("any"),
                };
                return Ok(Some(json!({ "last_of": { "ids": ids, "filter": filter } })));
            }
        }
        if !char_free_sel(sel) {
            return Err(format!("selection {}", variant(sel)));
        }
        self.need_holder("a selection")?;
        match self.g.eval_sel_objects(sel, ctx).first() {
            Some(o) if self.ids.contains(o) => Ok(Some(json!({ "id": oid(*o) }))),
            Some(_) => Err("selection of objects not exported".into()),
            None => Ok(None),
        }
    }

    /// The objects a selection picks, as a filter with the zones it looks in: a filter
    /// for "all [objects]", and otherwise the fixed list of exported objects it picks now
    /// for a selection that doesn't depend on characteristics (linked objects, the top card
    /// of a library, ...).
    fn sel_filter(
        &mut self,
        sel: &Sel,
        ctx: &Ctx,
        src: ObjectId,
    ) -> Result<(J, Vec<&'static str>), Skip> {
        Ok(match sel {
            Sel::All(f) => self.zoned(f, ctx, src)?,
            Sel::Matching(s, f) => {
                let (a, zones) = self.sel_filter(s, ctx, src)?;
                let b = self.filter(f, ctx, true, src)?;
                (json!({ "and": [a, b] }), zones)
            }
            Sel::Union(v) => {
                let mut out = Vec::new();
                let mut zones: Vec<&'static str> = Vec::new();
                for s in v {
                    let (f, z) = self.sel_filter(s, ctx, src)?;
                    for x in z {
                        if !zones.contains(&x) {
                            zones.push(x);
                        }
                    }
                    out.push(f);
                }
                (json!({ "or": out }), zones)
            }
            _ => {
                if let Some(r) = self.obj_ref(sel, ctx) {
                    return Ok((json!({ "is": r }), ALL_ZONES.to_vec()));
                }
                if !char_free_sel(sel) {
                    return Err(format!("selection {}", variant(sel)));
                }
                self.need_holder("a selection")?;
                let objs = self.g.eval_sel_objects(sel, ctx);
                if objs.iter().any(|o| !self.ids.contains(o)) {
                    return Err("selection of objects not exported".into());
                }
                let v: Vec<String> = objs.iter().map(|o| oid(*o)).collect();
                (json!({ "ids": v }), ALL_ZONES.to_vec())
            }
        })
    }

    fn condition(&mut self, c: &Condition, ctx: &Ctx) -> Result<J, Skip> {
        let src = ctx.source.unwrap_or(ObjectId(0));
        // Conditions on what exists: translated, so the reference evaluates them as layers
        // stand. Others: a constant evaluated by this engine.
        let translated = match c {
            Condition::Exists(f) if f.zone().is_none() => self
                .filter(f, ctx, false, src)
                .ok()
                .map(|f| json!({ "count_at_least": { "filter": f, "n": 1 } })),
            Condition::Compare(Value::Count(f), Cmp::Ge, Value::Const(n)) if f.zone().is_none() => {
                self.filter(f, ctx, false, src)
                    .ok()
                    .map(|f| json!({ "count_at_least": { "filter": f, "n": n } }))
            }
            // "This creature has hexproof as long as it's untapped" granted to several objects
            // (or to none, by an unattached Equipment): about each object that has the
            // ability, the source of its effect in the reference.
            Condition::SelMatches(Sel::This, f) if self.unknown_holder > 0 => {
                self.filter(f, ctx, false, src).ok().map(|f| {
                    json!({ "count_at_least": {
                        "filter": { "and": ["source", f] }, "zones": ALL_ZONES, "n": 1
                    } })
                })
            }
            // "As long as enchanted artifact isn't a creature" (Animate Artifact): about one
            // object, evaluated by the reference as layers stand.
            Condition::SelMatches(sel, f) if self.unknown_holder == 0 => {
                let objs = self.g.eval_sel_objects(sel, ctx);
                match objs.as_slice() {
                    [o] if self.ids.contains(o) => match self.filter(f, ctx, false, src) {
                        Ok(f) => {
                            Some(json!({ "object_matches": { "object": oid(*o), "filter": f } }))
                        }
                        Err(_) => None,
                    },
                    _ => None,
                }
            }
            Condition::Not(x) => Some(json!({ "not": self.condition(x, ctx)? })),
            Condition::And(v) => {
                let mut out = Vec::new();
                for x in v {
                    out.push(self.condition(x, ctx)?);
                }
                Some(json!({ "and": out }))
            }
            Condition::Or(v) => {
                let mut out = Vec::new();
                for x in v {
                    out.push(self.condition(x, ctx)?);
                }
                Some(json!({ "or": out }))
            }
            _ => None,
        };
        match translated {
            Some(j) => Ok(j),
            None if self.unknown_holder > 0 => {
                Err("condition of an ability granted to several objects".into())
            }
            None => {
                self.const_conditions = true;
                // A granted ability's text is in the granting object's text too, which a
                // text-changing effect on that object rewrites.
                self.const_condition_holders
                    .extend(self.granting.iter().copied());
                match ctx.source {
                    Some(s) => {
                        self.const_condition_holders.insert(s);
                    }
                    // A condition of a resolved effect without a source: about no object's
                    // text, but conservatively counted as any object's.
                    None => {
                        self.const_condition_holders
                            .extend(self.ids.iter().copied());
                    }
                }
                Ok(json!({ "const": self.g.eval_cond(c, ctx) }))
            }
        }
    }

    // ----- modifications -----

    fn mods(&mut self, mods: &[Modification], ctx: &Ctx, is_static: bool) -> Result<Vec<J>, Skip> {
        let src = ctx.source.unwrap_or(ObjectId(0));
        let mut out: Vec<J> = Vec::new();
        for m in mods {
            // "Has the full text of [card] and has the text \"...\"" (Volrath's Shapeshifter):
            // the added text is the reference's `plus_abilities` of the full text.
            if let Modification::AddText { abilities, .. } = m {
                let mut plus = Vec::new();
                for a in abilities {
                    plus.push(self.ability(a, src, false)?);
                }
                match out.iter_mut().find_map(|j| j.get_mut("full_text")) {
                    Some(ft) => ft["plus_abilities"] = J::Array(plus),
                    // No card to take the full text of: the ability's condition (the top
                    // card is a creature card) doesn't hold either.
                    None if mods
                        .iter()
                        .any(|x| matches!(x, Modification::FullTextOf(_))) => {}
                    None => return Err("modification AddText".into()),
                }
                continue;
            }
            match self.modification(m, ctx, is_static, src)? {
                Some(J::Array(v)) => out.extend(v),
                Some(j) => out.push(j),
                None => {}
            }
        }
        Ok(out)
    }

    fn subtype_list(v: &[Subtype]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn modification(
        &mut self,
        m: &Modification,
        ctx: &Ctx,
        is_static: bool,
        src: ObjectId,
    ) -> Result<Option<J>, Skip> {
        let g = self.g;
        let pt = |tx: &mut Self, v: &Option<Value>| -> Result<Option<J>, Skip> {
            match v {
                None => Ok(None),
                Some(v) => tx.value(v, ctx, src).map(Some),
            }
        };
        Ok(Some(match m {
            // Control isn't given to a player who has left the game (CR 800.4a).
            Modification::SetController(PlayerRef::Player(p)) if !g.players[p.idx()].in_game() => {
                return Ok(None)
            }
            Modification::SetController(r) => match r {
                PlayerRef::You => json!({ "control": "you" }),
                PlayerRef::Player(p) => json!({ "control": { "player": p.0 } }),
                // The monarch: a designation, not a characteristic (CR 725).
                PlayerRef::Monarch => match g.eval_player(r, ctx) {
                    Some(p) if g.players[p.idx()].in_game() => {
                        json!({ "control": { "player": p.0 } })
                    }
                    _ => return Ok(None),
                },
                _ => match g.eval_player(r, ctx) {
                    Some(p) if !is_static && !g.players[p.idx()].in_game() => return Ok(None),
                    Some(p) if !is_static => json!({ "control": { "player": p.0 } }),
                    _ => return Err(format!("control {r:?}")),
                },
            },
            Modification::ChangeText { from, to } => {
                let word = |w: &str| -> J {
                    match Color::from_word(w) {
                        Some(c) => json!({ "color": c.word() }),
                        None => json!({ "subtype": w }),
                    }
                };
                json!({ "text_swap": { "from": word(from), "to": word(to) } })
            }
            Modification::SetName(n) => json!({ "set_name": n.as_str() }),
            // CR 612.7 (Spy Kit). A state that also compares names is skipped (`export`).
            Modification::AllCreatureNames => json!("all_creature_names"),
            // Each other color word becomes the chosen color's (the choice isn't text).
            Modification::ColorWordsToChosen => {
                let Some(to) = g.source_choices(ctx).and_then(|c| c.color) else {
                    return Ok(None);
                };
                let swaps: Vec<J> = Color::ALL
                    .iter()
                    .filter(|c| **c != to)
                    .map(|c| json!({ "text_swap": { "from": { "color": c.word() }, "to": { "color": to.word() } } }))
                    .collect();
                return Ok(Some(J::Array(swaps)));
            }
            Modification::FullTextOf(_) if self.unknown_holder > 0 => {
                return Err("full text in an ability granted to several objects".into())
            }
            Modification::FullTextOf(sel) => match g.eval_sel_objects(sel, ctx).first() {
                // The object with a card's text has its choices under other links than the
                // card's abilities have on the card (`ability_origin::abilities_of_card`).
                Some(t) if self.text_refers_to_a_choice(*t)? => {
                    return Err("full text that refers to a choice".into())
                }
                Some(t) if self.ids.contains(t) => json!({ "full_text": { "of": oid(*t) } }),
                Some(_) => return Err("full text of an object not exported".into()),
                None => return Ok(None),
            },
            Modification::AddTypes(ts) => {
                json!({ "add_types": { "card_types": ts.iter().map(|t| card_type_name(*t)).collect::<Vec<_>>() } })
            }
            Modification::RemoveTypes(ts) => {
                json!({ "remove_card_types": ts.iter().map(|t| card_type_name(*t)).collect::<Vec<_>>() })
            }
            Modification::AddSupertypes(ts) => {
                json!({ "add_supertypes": ts.iter().map(|t| supertype_name(*t)).collect::<Vec<_>>() })
            }
            Modification::RemoveSupertypes(ts) => {
                json!({ "remove_supertypes": ts.iter().map(|t| supertype_name(*t)).collect::<Vec<_>>() })
            }
            Modification::AddSubtypes(ss) => {
                json!({ "add_types": { "subtypes": Self::subtype_list(ss) } })
            }
            Modification::RemoveSubtypes(ss) => {
                json!({ "remove_subtypes": Self::subtype_list(ss) })
            }
            Modification::SetTypes { types, subtypes } => {
                let types: Vec<String> = types.iter().map(|t| card_type_name(*t)).collect();
                if subtypes.is_empty() {
                    json!({ "set_card_types": types })
                } else {
                    // Two modifications: the reference's `mods` hold one per entry.
                    return Ok(Some(json!([
                        { "set_card_types": types },
                        { "set_subtypes": Self::subtype_list(subtypes) }
                    ])));
                }
            }
            Modification::AllCreatureTypes => json!("all_creature_types"),
            Modification::CreatureTypesOf(sel) => match self.object_ref(sel, ctx, src)? {
                Some(r) => json!({ "creature_types_of": r }),
                None => return Ok(None),
            },
            // A static ability's copy effect (CR 707.2, 613.2a): the copiable values locked in
            // as it first applied (`static_copy.rs`), its abilities linked as this engine
            // links them.
            Modification::CopyOf(_) if is_static => {
                let Some(source) = ctx.source else {
                    return Err("static copy effect without a source".into());
                };
                let Some((values, _)) = crate::static_copy::values_for(g, source, ctx) else {
                    return Ok(None);
                };
                // The copied abilities become the affected object's own: their "this", their
                // "you" and the constants about them are that object's (the review of
                // nversion-layers-3: translated for the copy effect's source, Metamorphic
                // Alteration enchanting a tapped Giant Tortoise copying itself gave it the
                // "+0/+3 as long as it's untapped" of the untapped Aura).
                let Some(target) = self.holder.filter(|_| self.unknown_holder == 0) else {
                    return Err("static copy effect on several objects".into());
                };
                let mut v = (*values).clone();
                let eff = crate::static_copy::link_effect_id(source);
                v.abilities = v
                    .abilities
                    .iter()
                    .map(|a| crate::layers::copied_ability(a, eff))
                    .collect();
                json!({ "copy": { "values": self.chars(&v, target)? } })
            }
            Modification::RemoveAllCreatureTypes => json!("lose_all_creature_types"),
            Modification::SetSubtypes(ss) => json!({ "set_subtypes": Self::subtype_list(ss) }),
            Modification::SetBasicLandType(ts) => json!({ "set_subtypes": Self::subtype_list(ts) }),
            Modification::AddChosenType => {
                if !g
                    .source_choices(ctx)
                    .is_some_and(|c| c.creature_type.is_some() || c.basic_land_type.is_some())
                {
                    return Ok(None);
                }
                json!({ "add_types": { "subtypes": [self.choice_ref(ctx, "type")] } })
            }
            Modification::SetChosenBasicLandType => match self.choice_ref(ctx, "basic_land_type") {
                Some(j)
                    if g.source_choices(ctx)
                        .is_some_and(|c| c.basic_land_type.is_some()) =>
                {
                    json!({ "set_subtypes": [j] })
                }
                _ => return Ok(None),
            },
            Modification::SetColors(cs) => json!({ "set_colors": color_names(*cs) }),
            Modification::AddColors(cs) => json!({ "add_colors": color_names(*cs) }),
            Modification::SetChosenColor | Modification::SetLinkedChosenColor => {
                let has = if matches!(m, Modification::SetLinkedChosenColor) {
                    g.linked_choice(ctx).and_then(|c| c.color).is_some()
                } else {
                    g.source_choices(ctx).and_then(|c| c.color).is_some()
                };
                if !has {
                    return Ok(None);
                }
                json!({ "set_colors": [self.choice_ref(ctx, "color")] })
            }
            Modification::SetChosenColors => match g.source_choices(ctx).and_then(|c| c.colors) {
                Some(cs) => json!({ "set_colors": color_names(cs) }),
                None => return Ok(None),
            },
            Modification::AddChosenColor => {
                if g.source_choices(ctx).and_then(|c| c.color).is_none() {
                    return Ok(None);
                }
                json!({ "add_colors": [self.choice_ref(ctx, "color")] })
            }
            Modification::AddAbility(a) => {
                json!({ "add_abilities": [self.ability(a, src, true)?] })
            }
            // What this engine grants (the chosen quality bound, nothing for an undefined
            // choice, CR 607.5a), as `apply_mod` gives it.
            Modification::AddKeyword(_) => return self.granted_keywords(m, ctx, src),
            Modification::RemoveKeyword(k) | Modification::CantHaveKeyword(k) => {
                let names: Vec<String> = self
                    .kw_names
                    .get(k)
                    .map(|s| s.iter().cloned().collect())
                    .unwrap_or_else(|| vec![k.name().to_string()]);
                if matches!(m, Modification::CantHaveKeyword(_)) {
                    json!({ "cant_have": names })
                } else {
                    json!({ "remove_abilities": names })
                }
            }
            Modification::AddKeywordX(_, x) if char_free_value(x) => {
                if !matches!(x, Value::Const(_)) {
                    self.need_holder("a keyword's number")?;
                }
                return self.granted_keywords(m, ctx, src);
            }
            // A keyword named by its text ("soulshift x", "foretell"): its name doesn't
            // depend on the number or cost the effect computes, which the reference doesn't
            // compare.
            // The keyword is computed for the one object that gets it (its cost from that
            // object's mana cost, its number for that object), so the abilities it stands for
            // are that object's (their conditions name the keyword instance).
            Modification::AddKeywordX(k, _) | Modification::AddKeywordOwnCost(k, _)
                if k.text.as_ref().is_some_and(|t| !t.is_empty()) =>
            {
                let Some(h) = self.holder.filter(|_| self.unknown_holder == 0) else {
                    return Err(format!("{} granted to several objects", variant(m)));
                };
                if self.mana_cost_changes {
                    return Err(format!("{} under a mana cost change", variant(m)));
                }
                let mut c = Characteristics {
                    mana_cost: g.obj(h).chars.mana_cost.clone(),
                    ..Default::default()
                };
                let mut cx = ctx.clone();
                cx.set_var(vars::AFFECTED, vec![Entity::Object(h)]);
                crate::layers::apply_mod(&mut c, m, g, &cx, h);
                let mut out = Vec::new();
                for a in &c.abilities {
                    out.push(self.ability(a, src, true)?);
                }
                json!({ "add_abilities": out })
            }
            Modification::LoseKeyword(k) => json!({ "remove_abilities": [keyword_name(k)] }),
            // "Loses islandwalk": the instances of the kind with that quality.
            Modification::LoseKeywordWithQuality { kind, quality } => {
                let mut names: Vec<String> = self
                    .kw_seen
                    .get(kind)
                    .into_iter()
                    .flatten()
                    .filter(|k| crate::keywords::has_quality(k, quality.as_ref()))
                    .map(keyword_name)
                    .collect();
                names.sort();
                names.dedup();
                json!({ "remove_abilities": names })
            }
            // CR 113.10, 613.1f: "has all activated abilities of [objects]".
            Modification::AddAbilitiesOf { from, which, terms } => {
                let class = |c: &Option<AbilityClass>| -> Result<Option<&'static str>, Skip> {
                    match c {
                        None | Some(AbilityClass::Any) => Ok(None),
                        Some(AbilityClass::Mana) => Ok(Some("mana")),
                        Some(_) => {
                            Err("abilities of a class (loyalty, keyword) of other objects".into())
                        }
                    }
                };
                let only = class(&which.only)?;
                let except = class(&which.except)?;
                if !terms.is_empty() {
                    // The gained keywords are expanded into their abilities.
                    return Err("abilities of other objects with activation terms".into());
                }
                let mut kinds = Vec::new();
                if which.activated {
                    kinds.push("activated");
                }
                if which.triggered {
                    kinds.push("triggered");
                }
                let (f, zones) = self.sel_filter(from, ctx, src)?;
                if let Some(k) = self.split_keyword(&kinds, &zones) {
                    let k = if std::env::var_os("MTG_LAYERS_DETAIL").is_some() {
                        format!(" ({k})")
                    } else {
                        String::new()
                    };
                    return Err(format!(
                        "abilities of other objects with a keyword gained in part{k}"
                    ));
                }
                let mut x = json!({ "filter": f, "zones": zones, "kinds": kinds });
                if let Some(c) = only {
                    x["only"] = json!(c);
                }
                if let Some(c) = except {
                    x["except"] = json!(c);
                }
                json!({ "add_abilities_of": x })
            }
            // "Has [keyword] as long as [objects] have it" (CR 702.1c).
            Modification::AddKeywordsOf { kinds, from } => {
                let (f, zones) = self.zoned(from, ctx, src)?;
                let names: Vec<&str> = kinds.iter().map(|k| k.name()).collect();
                json!({ "add_keywords_of": { "keywords": names, "filter": f, "zones": zones } })
            }
            Modification::Custom { name, .. } => match name.as_str() {
                crate::kw::mana_grammar::EXCEPT_MANA_ABILITIES => {
                    json!({ "remove_all_abilities_except": ["mana"] })
                }
                crate::kw::grant_filters::LOSE_ALL_LAND_TYPES => json!("lose_all_land_types"),
                // As a name-setting effect (CR 612.8).
                crate::kw::attach_choices_5::LAST_CHOSEN_NAME => {
                    match g.source_choices(ctx).and_then(|c| c.card_name.clone()) {
                        Some(n) if !n.is_empty() => json!({ "set_name": n.as_str() }),
                        _ => return Ok(None),
                    }
                }
                // The chosen creature type replaces its creature types.
                crate::kw::attach_choices_5::LAST_CHOSEN_CREATURE_TYPE => {
                    if g.source_choices(ctx)
                        .and_then(|c| c.creature_type.clone())
                        .is_none()
                    {
                        return Ok(None);
                    }
                    json!({ "set_subtypes": [self.choice_ref(ctx, "creature_type")] })
                }
                // The second chosen (basic) land type replaces its land types (CR 305.7).
                crate::choices::SECOND_CHOSEN_TYPE => {
                    match g.source_choices(ctx).and_then(|c| c.list.get(1).cloned()) {
                        Some(t) if crate::types::is_basic_land_type(&t) => {
                            json!({ "set_subtypes": [{ "chosen": "list1" }] })
                        }
                        Some(t) if crate::types::is_land_type(&t) => {
                            return Err("second chosen type, a nonbasic land type".into())
                        }
                        _ => return Ok(None),
                    }
                }
                // Keywords named by the source's choices, whatever the object.
                crate::choices::CHOSEN_ABILITIES => return self.granted_keywords(m, ctx, src),
                // Loses the abilities with this text.
                n if n.starts_with(crate::kw::grant_filters::LOSE_ABILITY_PREFIX) => {
                    json!({ "remove_abilities": [&n[crate::kw::grant_filters::LOSE_ABILITY_PREFIX.len()..]] })
                }
                _ => return Err(format!("modification Custom({name})")),
            },
            Modification::RemoveAllAbilities => json!("remove_all_abilities"),
            Modification::CdaPT(p, t) | Modification::SetPT(p, t) => {
                let mut x = Map::new();
                if let Some(p) = pt(self, p)? {
                    x.insert("power".into(), p);
                }
                if let Some(t) = pt(self, t)? {
                    x.insert("toughness".into(), t);
                }
                json!({ "set_pt": x })
            }
            Modification::ModifyPT(p, t) => {
                json!({ "modify_pt": { "power": self.value(p, ctx, src)?, "toughness": self.value(t, ctx, src)? } })
            }
            Modification::SwitchPT => json!("switch_pt"),
            other => return Err(format!("modification {}", variant(other))),
        }))
    }

    /// A keyword of an exported object in `zones` whose abilities "has all [kinds] abilities
    /// of" would gain one by one rather than as the keyword (`ability_grants::gained_from`),
    /// which the reference can't express: one standing for abilities of a selected kind and
    /// of another kind, or whose abilities the object also has expanded (Lion Sash's
    /// reconfigure).
    fn split_keyword(&self, kinds: &[&str], zones: &[&str]) -> Option<String> {
        for id in &self.ids {
            let o = self.g.obj(*id);
            if !zone_name(o.zone).is_some_and(|z| zones.contains(&z)) {
                continue;
            }
            // The final characteristics have every keyword's abilities expanded (after layer
            // 6, `Game::compute_characteristics`): only the copiable ones show a keyword
            // printed with its abilities.
            for (c, printed) in [(&o.base, true), (&o.chars, false), (&o.copiable, true)] {
                let uids: BTreeSet<u64> = if printed {
                    c.abilities.iter().map(|a| a.uid).collect()
                } else {
                    BTreeSet::new()
                };
                for a in &c.abilities {
                    let AbilityKind::Keyword(k) = &a.kind else {
                        continue;
                    };
                    let derived = crate::keyword_impls::derived_abilities(k);
                    let selected = |d: &AbilityDef| match &d.kind {
                        AbilityKind::Activated(_) => kinds.contains(&"activated"),
                        AbilityKind::Triggered(_) => kinds.contains(&"triggered"),
                        _ => false,
                    };
                    let some = derived.iter().any(|d| selected(d));
                    let all = derived.iter().all(|d| selected(d));
                    let expanded = derived.iter().any(|d| uids.contains(&d.uid));
                    if some && (!all || expanded) {
                        return Some(keyword_name(k));
                    }
                }
            }
        }
        None
    }

    /// The keyword abilities a keyword-granting modification gives, as this engine gives
    /// them (`layers::apply_mod`).
    fn granted_keywords(
        &mut self,
        m: &Modification,
        ctx: &Ctx,
        src: ObjectId,
    ) -> Result<Option<J>, Skip> {
        let mut c = Characteristics::default();
        crate::layers::apply_mod(&mut c, m, self.g, ctx, src);
        if c.abilities.is_empty() {
            return Ok(None);
        }
        let mut out = Vec::new();
        for a in &c.abilities {
            out.push(self.ability(a, src, true)?);
        }
        Ok(Some(json!({ "add_abilities": out })))
    }

    // ----- resolved effects -----

    fn resolved_effect(&mut self, i: usize, e: &ContinuousEffect) -> Result<Option<J>, Skip> {
        let g = self.g;
        if matches!(e.duration, Duration::WhileFaceDown) {
            // Listed characteristics of a face-down permanent: in its face-down values.
            return Ok(None);
        }
        let ctx = Ctx::new(e.source, e.controller);
        let mut m = Map::new();
        m.insert("id".into(), json!(format!("e{}-{}", e.id, i)));
        if let Some(s) = e.source.filter(|s| self.ids.contains(s)) {
            m.insert("source".into(), json!(oid(s)));
        }
        m.insert("controller".into(), json!(e.controller.0));
        let (ts, secondary) = crate::stickers::effect_timestamp(g, e);
        if secondary != 0 {
            return Err("sticker timestamp".into());
        }
        m.insert("timestamp".into(), json!(ts));
        let src = e.source.unwrap_or(ObjectId(0));
        match &e.affected {
            Affected::Objects(v) => {
                let v: Vec<String> = v
                    .iter()
                    .filter(|o| self.ids.contains(o))
                    .map(|o| oid(*o))
                    .collect();
                if v.is_empty() {
                    return Ok(None);
                }
                m.insert("affects".into(), json!({ "objects": v }));
            }
            Affected::Filter(f) => {
                if contains_source(f) {
                    return Err("dynamic resolved effect about its source".into());
                }
                let (filter, zones) = self.zoned(f, &ctx, src)?;
                // Re-evaluated continuously (this engine), with a fixed "you": a listed
                // static effect without a source.
                m.remove("source");
                m.insert("kind".into(), json!("static"));
                m.insert(
                    "affects".into(),
                    json!({ "matching": { "filter": filter, "zones": zones } }),
                );
            }
        }
        let single = match &e.affected {
            Affected::Objects(v) => {
                let live: Vec<ObjectId> =
                    v.iter().copied().filter(|o| self.ids.contains(o)).collect();
                (live.len() == 1).then(|| live[0])
            }
            _ => None,
        };
        match &e.layer1 {
            None => {
                if e.mods.is_empty() {
                    return Ok(None);
                }
                let saved = std::mem::replace(&mut self.holder, single);
                let saved_7b = std::mem::replace(&mut self.after_7b, applies_after_7b(&e.mods));
                let mods = self.mods(&e.mods, &ctx, false);
                self.holder = saved;
                self.after_7b = saved_7b;
                let mods = mods?;
                if mods.is_empty() {
                    return Ok(None);
                }
                m.insert("mods".into(), J::Array(mods));
            }
            Some(Layer1::Copiable(_)) => return Ok(None), // baked into `printed`
            // A double-faced token created as a copy "except ..." (CR 707.8a), or a copy of a
            // double-faced spell (CR 707.10g): a copy of its own face's values with those
            // exceptions, so the reference decides what they come to (the characteristic-
            // defining abilities they override, CR 707.9d; the power and toughness a
            // noncreature face doesn't get).
            Some(Layer1::FaceExceptions(mods)) => {
                let Some(target) = single else {
                    return Ok(None);
                };
                let mut v = self.as_entered(target)?;
                for f in &g.effects {
                    let Some(Layer1::FaceExceptions(before)) = &f.layer1 else {
                        continue;
                    };
                    if !matches!(&f.affected, Affected::Objects(w) if w.contains(&target)) {
                        continue;
                    }
                    // What a copy "except ..." of such a copy copies has the first one's
                    // exceptions: they're in the values the last effect is exported with.
                    match (f.timestamp, f.id).cmp(&(e.timestamp, e.id)) {
                        std::cmp::Ordering::Greater => return Ok(None),
                        std::cmp::Ordering::Less => {
                            v = g.with_copy_exceptions(v, before, &ctx, target, None);
                        }
                        std::cmp::Ordering::Equal => {}
                    }
                }
                let ex = self.copy_exceptions(&mut v, mods, &ctx, target)?;
                let mut copy = Map::new();
                copy.insert("values".into(), self.chars(&v, target)?);
                if !ex.is_empty() {
                    copy.insert("except".into(), J::Object(ex));
                }
                // No copy effect applied to it later (`FaceExceptions` are how it was created),
                // so what it gives is as old as the object (CR 613.7a).
                m.insert("timestamp".into(), json!(g.obj(target).created_at));
                m.insert("affects".into(), json!({ "objects": [oid(target)] }));
                m.insert("mods".into(), json!([{ "copy": copy }]));
            }
            // One copy effect per object it applies to: the copied abilities become each
            // copy's own, with their "this" and the constants about it (the review of
            // nversion-layers-3).
            Some(Layer1::Copy { values, exceptions }) => {
                let targets: Vec<ObjectId> = match &e.affected {
                    Affected::Objects(v) => {
                        v.iter().copied().filter(|o| self.ids.contains(o)).collect()
                    }
                    _ => Vec::new(),
                };
                let mut out = Vec::new();
                for (k, target) in targets.iter().copied().enumerate() {
                    let mut copy = Map::new();
                    // The copy's abilities as the engine gives them (linked to this effect,
                    // CR 607.5a, so a linked choice is the copy's own).
                    let mut v = (**values).clone();
                    v.abilities = v
                        .abilities
                        .iter()
                        .map(|a| crate::layers::copied_ability(a, e.id))
                        .collect();
                    let ex = self.copy_exceptions(&mut v, exceptions, &ctx, target)?;
                    copy.insert("values".into(), self.chars(&v, target)?);
                    if !ex.is_empty() {
                        copy.insert("except".into(), J::Object(ex));
                    }
                    let mut one = m.clone();
                    if targets.len() > 1 {
                        one.insert("id".into(), json!(format!("e{}-{}-{}", e.id, i, k)));
                    }
                    one.insert("affects".into(), json!({ "objects": [oid(target)] }));
                    one.insert("mods".into(), json!([{ "copy": copy }]));
                    out.push(J::Object(one));
                }
                return Ok(match out.len() {
                    0 => None,
                    1 => out.pop(),
                    _ => Some(J::Array(out)),
                });
            }
        }
        Ok(Some(J::Object(m)))
    }

    /// A copy effect's exceptions (CR 707.9) in the reference's terms. Those that only
    /// change one characteristic of the locked values without the reference's 707.9d
    /// consequences are applied to `values` here, as this engine applies them: "has no mana
    /// cost" and "is [color] in addition to its other colors" (colors are exported
    /// explicitly, so the copy's colors stay what this engine gives them).
    /// `target` is the copy, whose own the abilities an exception adds are.
    fn copy_exceptions(
        &mut self,
        values: &mut Characteristics,
        exceptions: &[Modification],
        ctx: &Ctx,
        target: ObjectId,
    ) -> Result<Map<String, J>, Skip> {
        let mut set = Map::new();
        let mut add_types: BTreeMap<&str, Vec<String>> = BTreeMap::new();
        let mut add_abilities = Vec::new();
        let mut retain = Vec::new();
        for m in exceptions {
            match m {
                Modification::SetPT(p, t) => {
                    if let Some(p) = p {
                        set.insert("power".into(), json!(self.const_value(p, ctx)?));
                    }
                    if let Some(t) = t {
                        set.insert("toughness".into(), json!(self.const_value(t, ctx)?));
                    }
                }
                Modification::SetName(n) => {
                    set.insert("name".into(), json!(n.as_str()));
                }
                Modification::SetColors(cs) => {
                    set.insert("colors".into(), json!(color_names(*cs)));
                }
                Modification::AddTypes(ts) => add_types
                    .entry("card_types")
                    .or_default()
                    .extend(ts.iter().map(|t| card_type_name(*t))),
                Modification::AddSubtypes(ss) => add_types
                    .entry("subtypes")
                    .or_default()
                    .extend(ss.iter().map(|s| s.to_string())),
                Modification::AddSupertypes(ss) => add_types
                    .entry("supertypes")
                    .or_default()
                    .extend(ss.iter().map(|s| supertype_name(*s))),
                Modification::RemoveSupertypes(ss) => {
                    let left: Vec<String> = values
                        .supertypes
                        .iter()
                        .filter(|s| !ss.contains(s))
                        .map(supertype_name)
                        .collect();
                    set.insert("supertypes".into(), json!(left));
                }
                Modification::AddAbility(a) => {
                    // One that defines power and toughness replaces what the copied object
                    // has for that (this engine's reading of 707.9d, which the reference
                    // applies to specific values only).
                    crate::copy::drop_overridden_cdas(values, std::slice::from_ref(m));
                    add_abilities.push(self.ability(a, target, false)?);
                }
                Modification::AddKeyword(k) => {
                    let a = AbilityDef {
                        uid: 0,
                        kind: AbilityKind::Keyword(k.clone()),
                        text: String::new(),
                        link: 0,
                        part: None,
                    };
                    add_abilities.push(self.ability(&a, target, false)?);
                }
                Modification::KeepsOwnColor => retain.push(json!("colors")),
                Modification::NoManaCost => values.mana_cost = None,
                Modification::AddColors(cs) => values.colors = values.colors.union(*cs),
                // "Isn't a [creature type]" / "is an artifact [type] instead": the values that
                // result, as a specific set of values for the characteristic (CR 707.9b), so
                // the reference drops the characteristic-defining abilities defining it
                // (707.9d).
                Modification::RemoveAllCreatureTypes | Modification::SetTypes { .. } => {
                    let mut c = values.clone();
                    crate::layers::apply_mod(&mut c, m, self.g, ctx, target);
                    if matches!(m, Modification::SetTypes { .. }) {
                        set.insert(
                            "card_types".into(),
                            json!(c.card_types.iter().map(card_type_name).collect::<Vec<_>>()),
                        );
                    }
                    set.insert(
                        "subtypes".into(),
                        json!(c.subtypes.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
                    );
                }
                other => return Err(format!("copy exception {}", variant(other))),
            }
        }
        let mut ex = Map::new();
        if !set.is_empty() {
            ex.insert("set".into(), J::Object(set));
        }
        if !add_types.is_empty() {
            ex.insert("add_types".into(), json!(add_types));
        }
        if !add_abilities.is_empty() {
            ex.insert("add_abilities".into(), J::Array(add_abilities));
        }
        if !retain.is_empty() {
            ex.insert("retain".into(), J::Array(retain));
        }
        Ok(ex)
    }
}

/// Exports a set of choices under `key<suffix>`: "color", "creature_type",
/// "basic_land_type", and "type", the subtype a "chosen type" refers to
/// (`Filter::ChosenType`: a creature or land type, or a planeswalker type kept as a word).
fn export_choices(out: &mut Map<String, J>, ch: &Choices, suffix: &str) {
    if let Some(c) = ch.color {
        out.insert(format!("color{suffix}"), json!(c.word()));
    }
    if let Some(t) = &ch.creature_type {
        out.insert(format!("creature_type{suffix}"), json!(t.as_str()));
    }
    if let Some(t) = &ch.basic_land_type {
        out.insert(format!("basic_land_type{suffix}"), json!(t.as_str()));
    }
    if let Some(t) = chosen_type(ch) {
        out.insert(format!("type{suffix}"), json!(t.as_str()));
    }
    // The words chosen in order ("choose two creature types").
    for (i, w) in ch.list.iter().enumerate() {
        out.insert(format!("list{i}{suffix}"), json!(w.as_str()));
    }
}

/// The subtype a "chosen type" means, as `Filter::ChosenType` reads the choices.
fn chosen_type(ch: &Choices) -> Option<Subtype> {
    ch.creature_type
        .clone()
        .or(ch.basic_land_type.clone())
        .or(ch
            .text
            .clone()
            .filter(|w| crate::types::is_planeswalker_type(w)))
}

/// The reference's `kinds` of a non-keyword ability (CR 113.3b–c, 605.1a).
fn plain_kinds(a: &AbilityDef) -> Vec<&'static str> {
    match &a.kind {
        AbilityKind::Activated(act) if act.is_mana_ability => vec!["activated", "mana"],
        AbilityKind::Activated(_) => vec!["activated"],
        AbilityKind::Triggered(t) if t.is_mana_ability => vec!["triggered", "mana"],
        AbilityKind::Triggered(_) => vec!["triggered"],
        _ => vec![],
    }
}

/// The kinds of the abilities a keyword stands for, if they're all of one kind
/// (`ability_grants::gained_from` gains such a keyword whole): activated, triggered, or none
/// (static keywords). `None` for a keyword standing for abilities of several kinds.
fn keyword_kinds(k: &Keyword) -> Option<Vec<&'static str>> {
    let derived = crate::keyword_impls::derived_abilities(k);
    let mut kinds: Option<&'static str> = None;
    for d in &derived {
        let kind = match &d.kind {
            AbilityKind::Activated(_) => "activated",
            AbilityKind::Triggered(_) => "triggered",
            _ => "other",
        };
        match kinds {
            None => kinds = Some(kind),
            Some(x) if x == kind => {}
            Some(_) => return None,
        }
    }
    Some(match kinds {
        None | Some("other") => vec![],
        Some(k) => vec![k],
    })
}

/// The reference's `kinds` of an ability.
fn ability_kinds(a: &AbilityDef) -> Vec<&'static str> {
    match &a.kind {
        AbilityKind::Keyword(k) => keyword_kinds(k).unwrap_or_default(),
        _ => plain_kinds(a),
    }
}

/// Whether a number doesn't depend on any object's characteristics (so this engine's value
/// now is the value at every point of the layer computation).
fn char_free_value(v: &Value) -> bool {
    match v {
        Value::Const(_)
        | Value::X
        | Value::LifeTotal(_)
        | Value::StartingLife
        | Value::HandSize(_)
        | Value::LibrarySize(_)
        | Value::GraveyardSize(_)
        | Value::PlayerCounters(..)
        | Value::CardsDrawnThisTurn(_)
        | Value::LifeGainedThisTurn(_)
        | Value::LifeLostThisTurn(_)
        | Value::CreaturesDiedThisTurn
        | Value::StormCount
        | Value::TurnsTaken(_)
        | Value::Speed(_)
        | Value::ClassLevel
        | Value::Chosen
        | Value::TimesKicked
        | Value::ManaSpent
        | Value::ColorsSpent
        | Value::CountPlayers(_)
        | Value::AsTurnBegan(..)
        | Value::PermanentsEnteredThisTurn(..)
        | Value::SpellsCastThisTurn(..)
        | Value::SpellsCastThisTurnManaValue(..)
        | Value::TimesResolvedThisTurn
        | Value::EventsThisTurn(..)
        | Value::EventsDuring(..) => true,
        // Counters aren't characteristics: on objects picked without characteristics.
        Value::CountersOn(sel, _) => char_free_sel(sel),
        // The value for each player (life totals, hand sizes, ...).
        Value::OverPlayers(_, _, v) => char_free_value(v),
        Value::Custom(name) => char_free_custom_value(name),
        Value::Sum(v) => v.iter().all(char_free_value),
        Value::Diff(a, b)
        | Value::Mul(a, b)
        | Value::Min(a, b)
        | Value::Max(a, b)
        | Value::DivBy(a, b)
        | Value::Pow(a, b) => char_free_value(a) && char_free_value(b),
        Value::Div(a, ..) => char_free_value(a),
        _ => false,
    }
}

/// Custom values that don't depend on characteristics: players' counters, mana in pools,
/// die results, commander casts, numbers noted.
fn char_free_custom_value(name: &str) -> bool {
    [
        "opponents_counters:",
        "max_opponent_counters:",
        "unspent mana you have:",
        "die:",
        "noted:",
    ]
    .iter()
    .any(|p| name.starts_with(p))
        || name == "commander:times cast from the command zone"
        || name == crate::kw::value_counts::PLAYERS_WHO_LOST
}

/// Conditions that don't look at characteristics: whose turn it is, the source's status.
fn char_free_condition(c: &Condition) -> bool {
    match c {
        Condition::Always | Condition::Never | Condition::YourTurn | Condition::NotYourTurn => true,
        c if c.is_opponents_turn() => true,
        Condition::Not(c) => char_free_condition(c),
        Condition::SelMatches(Sel::This, f) => context_free_atom(f),
        _ => false,
    }
}

/// Selections that pick objects without looking at characteristics: the source, what it's
/// attached to or what's attached to it, linked and noted objects, targets, the top or
/// bottom cards of a library or graveyard.
fn char_free_sel(sel: &Sel) -> bool {
    match sel {
        Sel::This
        | Sel::AttachedTo
        | Sel::AttachedToThis
        | Sel::Linked
        | Sel::CreatorLinked
        | Sel::LinkedNoted
        | Sel::NotedCard
        | Sel::Target(_)
        | Sel::AllTargets
        | Sel::TriggerObject
        | Sel::TopOfGraveyard(_) => true,
        Sel::TopOfLibrary(_, n) | Sel::BottomOfLibrary(_, n) => char_free_value(n),
        Sel::Var(_) => true,
        Sel::Last(s) => char_free_sel(s),
        Sel::Union(v) => v.iter().all(char_free_sel),
        _ => false,
    }
}

/// Whether a filter atom given as a fixed list reads nothing of the context it's evaluated
/// in (the ability's object, its controller, links, targets, choices): only those are
/// translated for an ability an effect grants to several objects.
fn context_free_atom(atom: &Filter) -> bool {
    matches!(
        atom,
        Filter::Card
            | Filter::Copy
            | Filter::Spell
            | Filter::SpellOnStack
            | Filter::Tapped
            | Filter::Untapped
            | Filter::Attacking
            | Filter::Blocking
            | Filter::Blocked
            | Filter::Unblocked
            | Filter::AttackingAlone
            | Filter::BlockingAlone
            | Filter::EnteredThisTurn
            | Filter::DealtDamageThisTurn
            | Filter::HasCounter(_)
            | Filter::Objects(_)
            | Filter::FaceDown
            | Filter::Commander
            | Filter::Attached
            | Filter::ControlledSinceTurnBegan
            | Filter::AttackedThisTurn
            | Filter::AttackedThisCombat
            | Filter::DiedThisTurn
            | Filter::Named(_)
            | Filter::HasX
    ) || matches!(atom, Filter::ManaValue(_, v) | Filter::CounterCount(_, _, v) if matches!(**v, Value::Const(_)))
}

/// A comparison in the reference's notation.
fn cmp_name(c: Cmp) -> &'static str {
    match c {
        Cmp::Lt => "<",
        Cmp::Le => "<=",
        Cmp::Eq => "==",
        Cmp::Ne => "!=",
        Cmp::Ge => ">=",
        Cmp::Gt => ">",
    }
}

/// Whether `x` refers to the object bound to `var` (the affected or tested object).
fn mentions_var<T: serde::Serialize>(x: &T, var: Var) -> bool {
    serde_json::to_string(x)
        .unwrap_or_default()
        .contains(&format!("{{\"Var\":{var}}}"))
}

/// Whether every modification applies in layer 7c or later (CR 613.4c–d), when base power
/// and toughness are known (CR 208.4b).
fn applies_after_7b(mods: &[Modification]) -> bool {
    !mods.is_empty()
        && mods
            .iter()
            .all(|m| matches!(m.layer(), Layer::L7cModify | Layer::L7dSwitch))
}

fn contains_source(f: &Filter) -> bool {
    match f {
        Filter::Source | Filter::Other | Filter::AttachedToSource => true,
        Filter::And(v) | Filter::Or(v) => v.iter().any(contains_source),
        Filter::Not(x) => contains_source(x),
        _ => false,
    }
}

/// The variant name of an enum value (for skip reasons).
fn variant<T: std::fmt::Debug>(x: &T) -> String {
    let s = format!("{x:?}");
    if std::env::var_os("MTG_LAYERS_DETAIL").is_some() {
        return s.chars().take(220).collect();
    }
    let end = s
        .find(|c: char| !(c.is_alphanumeric() || c == '_'))
        .unwrap_or(s.len());
    s[..end].to_string()
}

// ----- what the engine computed -----

/// What this engine computed for the objects `ids`: characteristics after all layers,
/// base P/T, controller and copiable values, with abilities named as in the export
/// (without the abilities keywords stand for, which the reference doesn't model).
pub fn observe(g: &Game, ids: &BTreeSet<ObjectId>) -> J {
    let mut out = Map::new();
    for id in ids {
        let o = g.obj(*id);
        // A phased-out permanent's `chars` are its last known information
        // (`kw::phasing::as_it_last_existed`); the reference computes what it has now.
        let (controller, chars, copiable, base_pt) = match o.phased_out_now.as_deref() {
            Some(n) => (n.controller, &n.chars, &n.copiable, n.base_pt),
            None => (o.controller, &o.chars, &o.copiable, o.base_pt),
        };
        let mut m = chars_observed(chars);
        m.insert("controller".into(), json!(controller.0));
        m.insert("zone".into(), json!(zone_name(o.zone)));
        m.insert("base_power".into(), json!(base_pt.0));
        m.insert("base_toughness".into(), json!(base_pt.1));
        m.insert("copiable".into(), J::Object(chars_observed(copiable)));
        out.insert(oid(*id), J::Object(m));
    }
    J::Object(out)
}

/// The abilities of `c` the reference doesn't model as abilities of their own: those
/// keywords stand for (exported with their keyword, [`Tx::ability`]), and a Siege's intrinsic
/// ability (CR 310.12b). Characteristics computed by the engine have them alongside the
/// keyword; values built from such characteristics (a token made with them) too.
fn derived_ability_uids(c: &Characteristics) -> BTreeSet<u64> {
    crate::keyword_impls::derived_by_keyword(c)
        .into_iter()
        .map(|(_, a)| a.uid)
        .chain(crate::battle::intrinsic_abilities(c).iter().map(|a| a.uid))
        .collect()
}

fn chars_observed(c: &Characteristics) -> Map<String, J> {
    let derived = derived_ability_uids(c);
    let mut abilities: Vec<String> = c
        .abilities
        .iter()
        .filter(|a| !derived.contains(&a.uid))
        .map(|a| ability_name(a))
        .collect();
    abilities.sort();
    let mut m = Map::new();
    m.insert(
        "name".into(),
        if c.name.is_empty() {
            J::Null
        } else {
            json!(c.name.as_str())
        },
    );
    m.insert("colors".into(), json!(color_names(c.colors)));
    m.insert(
        "card_types".into(),
        json!(c.card_types.iter().map(card_type_name).collect::<Vec<_>>()),
    );
    let mut subtypes: Vec<String> = c.subtypes.iter().map(|s| s.to_string()).collect();
    subtypes.sort();
    m.insert("subtypes".into(), json!(subtypes));
    m.insert("all_creature_types".into(), json!(c.all_creature_types));
    m.insert("all_creature_names".into(), json!(c.all_creature_names));
    m.insert(
        "supertypes".into(),
        json!(c.supertypes.iter().map(supertype_name).collect::<Vec<_>>()),
    );
    m.insert("abilities".into(), json!(abilities));
    m.insert("power".into(), json!(c.power));
    m.insert("toughness".into(), json!(c.toughness));
    m
}

// ----- test snapshots -----

/// The snapshot directory, if `MTG_LAYERS_SNAPSHOT` is set.
pub fn snapshot_dir() -> Option<&'static std::path::Path> {
    use std::sync::OnceLock;
    static DIR: OnceLock<Option<std::path::PathBuf>> = OnceLock::new();
    DIR.get_or_init(|| {
        std::env::var_os(SNAPSHOT_ENV)
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from)
    })
    .as_deref()
}

/// Writes the export of a test's final board (see the module docs), if the snapshot
/// directory is set and the board is layer-relevant. Called as a `TestGame` is dropped;
/// never panics.
pub fn snapshot_test_game(g: &mut Game) {
    let Some(dir) = snapshot_dir() else {
        return;
    };
    if std::thread::panicking() {
        return;
    }
    let test = std::thread::current()
        .name()
        .unwrap_or("unnamed")
        .to_string();
    let line = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        if g.dirty {
            g.recompute();
        }
        if !layer_relevant(g) {
            return None;
        }
        Some(match export(g) {
            Ok(x) => json!({ "test": test, "state": x.state, "observed": x.observed }),
            Err(reason) => json!({ "test": test, "skip": reason }),
        })
    }));
    let Ok(Some(line)) = line else {
        return;
    };
    write_line(dir, &line);
}

fn write_line(dir: &std::path::Path, line: &J) {
    use std::sync::{Mutex, OnceLock};
    static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
    let f = FILE.get_or_init(|| {
        std::fs::create_dir_all(dir).ok()?;
        let path = dir.join(format!("layers-{}.jsonl", std::process::id()));
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()
            .map(Mutex::new)
    });
    if let Some(f) = f {
        if let Ok(mut f) = f.lock() {
            let _ = crate::record_file::write_record(&mut *f, line);
        }
    }
}
