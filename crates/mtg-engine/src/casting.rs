//! Casting spells (CR 601), activating abilities (CR 602, 605, 606), playing lands
//! (CR 305.1), special actions (CR 116), costs (CR 118), and legal-action enumeration.

use crate::ability::*;
use crate::cost_order::Instruction;
use crate::decision::{Action, Answer, Decision, SpecialAction};
use crate::eval::Ctx;
use crate::events::{Event, MoveCause};
use crate::game::*;
use crate::hybrid_halves::HalfWay;
use crate::keywords::KeywordKind;
use crate::mana::*;
use crate::mana_abilities::price::Price;
use crate::object::*;
use crate::replacement::*;
use crate::target_costs::{Activating, Paying};
use crate::types::*;
use std::sync::Arc;

/// Why an action was illegal (the game state is rolled back, CR 734).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Illegal(pub String);

/// Whether a card can be paid for as it's cast in one way, with some additional costs and an X:
/// [`Game::payable_with_x`], [`Game::spendable_with_x`].
pub(crate) type PayableWithX =
    fn(&Game, PlayerId, ObjectId, &Characteristics, &CastOption, &Cost, u32) -> bool;

/// One way of casting a card.
#[derive(Clone, Debug)]
pub struct CastOption {
    pub method: CastMethod,
    /// Replaces the mana cost (alternative cost, CR 118.9). `None` = pay the mana cost.
    pub alt_cost: Option<Cost>,
    /// Face/half to cast.
    pub face: FaceState,
    /// Additional costs that must be paid with this method.
    pub extra_cost: Option<Cost>,
    /// Can be cast at instant speed with this method.
    pub flash: bool,
    /// Ignore normal timing (e.g. cast during resolution).
    pub any_time: bool,
    /// Name recorded in `CastInfo::paid` (e.g. "flashback", "dash").
    pub tag: Option<&'static str>,
    /// Cast this way as a prototyped spell: that isn't casting it for an alternative cost
    /// (CR 719.3), so it combines with the ways effects offer (escape, foretell; see
    /// `cast_faces.rs`). Just prototyped, it's `CastMethod::Keyword(Prototype)` instead.
    pub prototyped: bool,
    /// The permission an effect gives that this way of casting the card from outside its
    /// owner's hand uses (CR 601.3), with its terms; `None` when no such permission is
    /// needed (cast from the hand, or with a rule's or the card's own permission such as
    /// flashback's) or the card is cast while an effect resolves (CR 608.2g). See
    /// `permissions.rs`.
    pub permission: Option<crate::permissions::CastPermission>,
    /// The object whose static ability offers `alt_cost` ("You may pay {W}{U}{B}{R}{G}
    /// rather than pay the mana cost for spells you cast"), with the once-each-turn use it
    /// is; `None` for the card's own alternative costs and a permission's. See
    /// `kw/offered_costs.rs`.
    pub alt_source: Option<crate::kw::offered_costs::AltCostSource>,
    /// The generic mana the effects that reduce the costs of the keyword whose
    /// alternative cost `alt_cost` is ("Flashback costs you pay cost {2} less") take off
    /// the total cost, after every cost increase, as the other reductions are (CR 118.9d,
    /// 601.2f; see `kw::set_alternative_keyword_cost`).
    pub alt_cost_reduction: u32,
    /// While a spell is judged before its repeatable additional costs are announced ("you
    /// may sacrifice any number of creatures"): how often each, by name, is taken to be paid
    /// (`Game::total_cost_payable` tries each number). Empty for the spell as it's cast.
    pub assumed_repeats: Vec<(smol_str::SmolStr, u32)>,
    /// While a spell is judged before the permanent its emerge cost, offering or harmonize cost
    /// asks for is chosen: the one taken to be, `Some(None)` for none
    /// (`Game::some_total_cost_payable` tries each; `kw/chosen_permanent.rs`). `None` for the
    /// spell as it's cast.
    pub assumed_permanent: Option<Option<ObjectId>>,
}

impl CastOption {
    pub fn normal(face: FaceState) -> CastOption {
        CastOption {
            method: CastMethod::Normal,
            alt_cost: None,
            face,
            extra_cost: None,
            flash: false,
            any_time: false,
            tag: None,
            prototyped: false,
            permission: None,
            alt_source: None,
            alt_cost_reduction: 0,
            assumed_repeats: Vec::new(),
            assumed_permanent: None,
        }
    }

    /// What `CastInfo::paid` records of a spell cast this way as it's proposed.
    pub fn recorded(&self) -> Vec<smol_str::SmolStr> {
        let prototype = self.prototyped.then_some(crate::kw::prototype::PROTOTYPE);
        let names = self.tag.into_iter().chain(prototype);
        names.map(smol_str::SmolStr::new).collect()
    }
}

/// Grants for "you may play/cast that card" effects (from resolved effects).
#[derive(Clone, Debug)]
pub struct PlayGrant {
    pub player: PlayerId,
    pub object: ObjectId,
    pub duration: Duration,
    pub free: bool,
    pub source: Option<ObjectId>,
    pub turn: u32,
    /// The terms the permission comes with ("you may cast that card", a required
    /// alternative cost, flash, ...).
    pub terms: PlayTerms,
}

impl PlayGrant {
    /// The player "your" in the permission's duration means ("until your next turn",
    /// "until the end of their next turn", CR 611.2a): usually the player who gets it.
    pub fn duration_player(&self) -> PlayerId {
        self.terms.duration_player.unwrap_or(self.player)
    }
}

/// Recorded in `CastInfo::paid` for a spell cast with an effect's permission for that card
/// ([`PlayGrant`], "you may cast that card this turn") as the permission its controller
/// chose to use (see `permissions.rs`).
pub const CAST_WITH_GRANT: &str = "cast with an effect's permission for the card";

pub fn grant_play_permission(
    g: &mut Game,
    p: PlayerId,
    objs: Vec<ObjectId>,
    duration: Duration,
    free: bool,
    source: Option<ObjectId>,
) {
    let turn = g.turn.number;
    for o in objs {
        g.play_grants.push(PlayGrant {
            player: p,
            object: o,
            duration: duration.clone(),
            free,
            source,
            turn,
            terms: PlayTerms::default(),
        });
    }
}

/// The [`CastMethod::Alternative`] id of a spell cast for the cost a play permission
/// requires ("If you cast a spell this way, pay life equal to its mana value rather than
/// pay its mana cost."), not for an alternative cost of its own (see `permissions.rs`).
pub const PERMISSION_COST: u64 = u64::MAX - 0x5045524d;

/// The faces or halves a card could be cast with: either half of a split card
/// (CR 709.3), the card or its Adventure (CR 716.3) or Omen (CR 721.3), either face of a
/// modal double-faced card (CR 712.8b); a copy of such a card too (CR 709.3c). Faces
/// that are lands can't be cast (CR 305.9). A preparation card is cast only normally
/// (CR 723.3). A face-down card outside the battlefield (a foretold card, CR 702.143a) is
/// turned face up as it's cast, with any of these.
pub fn castable_faces(g: &Game, card: ObjectId) -> Vec<FaceState> {
    use crate::card::Layout;
    let o = g.obj(card);
    let faces = match o.card.as_ref().map(|d| (d.layout, d.faces.len())) {
        // A split card with three halves too (There // They're // Their).
        Some((Layout::Split, n)) if n >= 2 => (0..n as u8).map(FaceState::Half).collect(),
        Some((Layout::Adventure, 2)) => vec![FaceState::Front, FaceState::Half(1)],
        Some((Layout::ModalDfc, 2)) => vec![FaceState::Front, FaceState::Back],
        _ => vec![FaceState::Front],
    };
    if faces.len() == 1 || (o.face_down && o.zone == Zone::Battlefield) {
        return vec![FaceState::Front];
    }
    faces
        .into_iter()
        .filter(|f| !g.face_characteristics(card, *f).is_land())
        .collect()
}

/// Whether `p` could cast `card` as a fused split spell: a split card with fuse in `p`'s
/// hand (CR 702.102a).
pub fn fusable_from_hand(g: &Game, p: PlayerId, card: ObjectId) -> bool {
    let o = g.obj(card);
    o.zone == Zone::Hand(p)
        && o.chars.has_keyword(KeywordKind::Fuse)
        && o.card
            .as_ref()
            .is_some_and(|d| d.layout == crate::card::Layout::Split)
}

/// The casting method that names the face or half a card is cast with: one half of a
/// split card, an Adventure or Omen (CR 709.3, 716.3, 721.3), or the back face of a modal
/// double-faced card (CR 712.8b) is `CastMethod::Half(index of the face)`.
pub fn face_method(face: FaceState) -> CastMethod {
    match face {
        FaceState::Half(i) => CastMethod::Half(i),
        FaceState::Back => CastMethod::Half(1),
        _ => CastMethod::Normal,
    }
}

/// The face or half `p` chooses to cast `card` with (CR 709.3, 712.8b, 716.3, 721.3).
pub(crate) fn choose_face_to_cast(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
    only: Option<&[FaceState]>,
) -> FaceState {
    let mut faces = castable_faces(g, card);
    // CR 702.102a: a split card with fuse cast from its caster's hand may be cast as both
    // halves, also while an effect lets them cast it (CR 608.2g).
    if fusable_from_hand(g, p, card) {
        faces.push(FaceState::Fused);
    }
    // Only the faces an effect lets the player cast (CR 601.3e).
    if let Some(only) = only {
        faces.retain(|f| only.contains(f));
    }
    // Not a face a keyword's rule prohibits casting from here (e.g. aftermath,
    // CR 702.127a).
    let allowed: Vec<FaceState> = faces
        .iter()
        .copied()
        .filter(|f| !crate::kw::cast_prohibited(g, p, card, &g.face_characteristics(card, *f)))
        .collect();
    if !allowed.is_empty() {
        faces = allowed;
    }
    match faces.len() {
        0 => FaceState::Front,
        1 => faces[0],
        _ => {
            let names = faces
                .iter()
                .map(|f| format!("Cast {}", g.face_characteristics(card, *f).name))
                .collect();
            let k = g.ask_option(p, Some(card), "Choose what to cast", names);
            faces[k.min(faces.len() - 1)]
        }
    }
}

/// Casts a card during the resolution of a spell or ability (CR 608.2g). No player
/// receives priority afterward.
pub fn cast_during_resolution(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
    method: CastMethod,
) -> Result<ObjectId, Illegal> {
    cast_during_resolution_as(g, p, card, method, None)
}

/// Plays a card during the resolution of a spell or ability ("You may play that card without
/// paying its mana cost"): a land as a land, if `p` can play one now (CR 305.2b, 305.3), and
/// a card that's either a land or a spell, as they choose: a modal double-faced card one of
/// whose faces is a land (CR 712.8b, 712.9) or a land card with an Adventure (CR 716.3).
/// Returns the spell, if they cast one.
pub fn play_during_resolution(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
    free: bool,
) -> Result<Option<ObjectId>, Illegal> {
    // (A face-down card, e.g. exiled with hideaway, is played face up.)
    let front = g.face_characteristics(card, FaceState::Front);
    let mut spells = castable_faces(g, card).into_iter();
    let spell = spells.find_map(|f| {
        let c = g.face_characteristics(card, f);
        (!c.is_land()).then_some(c.name)
    });
    let Some(spell) = spell else {
        return g.play_land_during_resolution(p, card).map(|()| None);
    };
    if g.check_land_play_during_resolution(p, card).is_ok() {
        let land = match front.is_land() {
            true => front.name,
            false => g.face_characteristics(card, FaceState::Back).name,
        };
        let ways = vec![format!("Cast {spell}"), format!("Play {land}")];
        if !could_cast_during_resolution(g, p, card, free)
            || g.ask_option(p, Some(card), "Choose how to play it", ways) == 1
        {
            return g.play_land_during_resolution(p, card).map(|()| None);
        }
    }
    let method = if free {
        CastMethod::Free
    } else {
        CastMethod::Normal
    };
    cast_during_resolution(g, p, card, method).map(Some)
}

/// `Event::Custom` name: the activated mana ability of `obj` that `player` activated
/// resolved, producing `amount` mana.
pub const MANA_ABILITY_RESOLVED: &str = "mana ability resolved";

/// Whether `p` could begin casting `card` while an effect resolves (CR 608.2g): the
/// timing permissions of its types are ignored, but the card's own restrictions ("Cast
/// this spell only during combat"), prohibitions and the need for legal targets aren't
/// (CR 601.3, 601.2c). Costs aren't judged, so an offer isn't withheld for want of mana.
/// A "you may cast it" effect doesn't offer a card this says can't be cast (rulings of
/// Rashmi, Eternities Crafter and Sunbird's Invocation). `free`: without paying its mana
/// cost.
pub fn could_cast_during_resolution(g: &mut Game, p: PlayerId, card: ObjectId, free: bool) -> bool {
    castable_faces(g, card)
        .into_iter()
        .any(|face| could_cast_face_during_resolution(g, p, card, face, free, true))
}

/// Whether [`play_during_resolution`] could do anything with `card` now: cast it
/// ([`could_cast_during_resolution`]), or play it as a land (CR 305.2a, 305.3).
pub fn could_play_during_resolution(g: &mut Game, p: PlayerId, card: ObjectId, free: bool) -> bool {
    g.check_land_play_during_resolution(p, card).is_ok()
        || could_cast_during_resolution(g, p, card, free)
}

/// Whether `p` could begin to cast `card` as `face` while a spell or ability resolves (CR
/// 608.2g) in one of the ways [`cast_during_resolution_as`] would offer: no prohibition
/// and its costs payable (CR 601.3), the mandatory additional costs among them ("As an
/// additional cost to cast this spell, sacrifice two creatures"), and with `targets` its
/// targets available (CR 601.2c). A card chosen among several to cast during one
/// resolution may target a spell cast before it (Twincast after Lightning Strike, Plargg
/// and Nassari's ruling), so its targets are judged as it's cast rather than as it's
/// chosen.
pub fn could_cast_face_during_resolution(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
    face: FaceState,
    free: bool,
    targets: bool,
) -> bool {
    // A land card can't be cast (CR 305.9).
    if g.split_second_on_stack() || g.face_characteristics(card, face).is_land() {
        return false;
    }
    resolution_cast_options(g, p, card, face, free)
        .iter()
        .any(|opt| g.can_begin_cast_checking(p, card, opt, targets))
}

/// The ways `p` could cast `card` as `face` while an effect resolves, as
/// [`cast_during_resolution_as`] offers them: without paying its mana cost (`free`); for
/// the effect's "rather than" cost ("You may cast it by paying {1} rather than paying its
/// mana cost", Jadzi, CR 118.9); or for its mana cost, one of its own alternative costs
/// (evoke) or another way to cast it (prototyped, CR 719.3); each with the effect's
/// additional cost ("by paying {R}{R} in addition to its other costs", CR 601.2b).
fn resolution_cast_options(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
    face: FaceState,
    free: bool,
) -> Vec<CastOption> {
    let mut base = CastOption::normal(face);
    base.method = face_method(face);
    base.any_time = true;
    let mv = g
        .face_characteristics(card, face)
        .mana_cost
        .as_ref()
        .map_or(0, |m| m.mana_value_with_x(0));
    let mut opts = Vec::new();
    if free {
        base.alt_cost = Some(Cost::free());
        opts.push(base);
    } else if let Some(cost) = crate::permissions::resolution_alt_cost(g) {
        base.alt_cost = Some(crate::permissions::spell_relative_cost(&cost, mv));
        if matches!(base.method, CastMethod::Normal | CastMethod::Half(_)) {
            base.method = CastMethod::Alternative(PERMISSION_COST);
        }
        opts.push(base);
    } else {
        opts.push(base);
        if face == FaceState::Front {
            let mut others = crate::kw::cast_options_with_any_cost(g, p, card);
            others.extend(resolution_alternative_costs(g, p, card));
            for mut o in others {
                o.any_time = true;
                opts.push(o);
            }
        }
    }
    if let Some(extra) = g.resolution_extra_cost.clone() {
        let e = crate::permissions::spell_relative_cost(&extra, mv);
        for o in &mut opts {
            o.extra_cost = Some(match o.extra_cost.take() {
                Some(mut c) => {
                    add_cost(&mut c, &e);
                    c
                }
                None => e.clone(),
            });
        }
    }
    opts
}

/// The most mana casting `card` could take for `p`, cast as an effect resolves for its costs
/// ([`cast_during_resolution`]), if that's known before it's cast: `None` if it could depend
/// on choices made then ({X}, optional additional costs, splice, costs of modes, an increase
/// for its targets).
pub fn most_mana_to_cast(g: &mut Game, p: PlayerId, card: ObjectId) -> Option<u32> {
    let increase = |c: &CostChange| {
        !matches!(
            c,
            CostChange::ReduceGeneric(_)
                | CostChange::ReduceColored(..)
                | CostChange::ReduceGenericMinOne(_)
                | CostChange::ReduceMana { .. }
                | CostChange::SpendAnyType
                | CostChange::Rule(_)
        )
    };
    let depends =
        g.statics.cost_modifiers.iter().any(|(_, _, cm)| {
            matches!(cm.applies_to, CostTarget::Spells(_)) && increase(&cm.change)
        }) || !crate::kw::optional_costs(g, card).is_empty()
            || fusable_from_hand(g, p, card)
            || g.player(p)
                .hand
                .iter()
                .any(|c| g.obj(*c).has_keyword(KeywordKind::Splice));
    if depends {
        return None;
    }
    let mut most = 0;
    for face in castable_faces(g, card) {
        let chars = g.face_characteristics(card, face);
        let varies = chars.abilities.iter().any(|a| match &a.kind {
            AbilityKind::Static(s) => {
                matches!(&s.effect, StaticEffect::CostModifier(cm) if increase(&cm.change))
            }
            AbilityKind::Spell(s) => s
                .body
                .modal
                .as_ref()
                .is_some_and(|m| m.per_mode_cost || m.modes.iter().any(|m| m.cost.is_some())),
            _ => false,
        });
        if varies {
            return None;
        }
        let opts = resolution_cast_options(g, p, card, face, false);
        let each = |opt| crate::kw::chosen_permanent::with_each(g, p, card, &chars, opt);
        for opt in opts.iter().flat_map(each) {
            let own = match &opt.alt_cost {
                Some(c) => c.mana.as_ref(),
                None => chars.mana_cost.as_ref(),
            };
            if own.is_some_and(|m| m.has_x()) {
                return None;
            }
            // (One for each way of paying its symbols, when a minimum total cost applies.)
            for cost in g.total_costs_with(p, card, &chars, &opt, 0, &Cost::free()) {
                most = most.max(cost.mana.map_or(0, |m| m.symbol_mana()));
            }
        }
    }
    Some(most)
}

/// Like [`cast_during_resolution`], cast as one of the faces or halves `only` (those with
/// the characteristics the effect allows, CR 601.3e), if given.
pub fn cast_during_resolution_as(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
    method: CastMethod,
    only: Option<&[FaceState]>,
) -> Result<ObjectId, Illegal> {
    // CR 702.61a: while a spell with split second is on the stack, no other spell can be
    // cast, even as part of a resolving ability's effect.
    if g.split_second_on_stack() {
        return Err(Illegal("a spell with split second is on the stack".into()));
    }
    let face = choose_face_to_cast(g, p, card, only);
    let mut opt = CastOption::normal(face);
    opt.method = face_method(face);
    if face == FaceState::Fused {
        opt.method = CastMethod::Keyword(KeywordKind::Fuse);
    }
    // The ways to cast it: besides the plain one, those that aren't alternative costs (e.g.
    // prototyped, CR 719.3; `true`: they keep their own method, as fused does, CR 702.102a), and,
    // for a spell cast with its costs paid, the alternative costs the card has (evoke, emerge, ...;
    // CR 608.2g, 601.2b).
    let mut ways = vec![(opt, face == FaceState::Fused)];
    if face == FaceState::Front {
        let others = crate::kw::cast_options_with_any_cost(g, p, card);
        ways.extend(others.into_iter().map(|o| (o, true)));
        if method == CastMethod::Normal && crate::permissions::resolution_alt_cost(g).is_none() {
            let alts = resolution_alternative_costs(g, p, card);
            ways.extend(alts.into_iter().map(|o| (o, false)));
        }
    }
    let mut names = vec![format!("Cast {}", g.obj(card).chars.name)];
    names.extend((ways[1..].iter()).map(|(o, _)| crate::prompts::cast_as(g, card, o)));
    let mut ways: Vec<(String, CastOption)> = (names.into_iter().zip(ways))
        .map(|(name, (o, own))| (name, with_resolution_terms(g, card, &method, o, own)))
        .collect();
    // (Those in which it can be cast, CR 608.2d, if any.)
    if ways.len() > 1 {
        let can = |(_, o): &&(String, CastOption)| g.can_begin_cast_checking(p, card, o, true);
        let possible: Vec<(String, CastOption)> = ways.iter().filter(can).cloned().collect();
        if !possible.is_empty() {
            ways = possible;
        }
    }
    let k = if ways.len() > 1 {
        let names = ways.iter().map(|(name, _)| name.clone()).collect();
        g.ask_option(p, Some(card), "Choose how to cast it", names)
    } else {
        0
    };
    let opt = ways.swap_remove(if k < ways.len() { k } else { 0 }).1;
    // A land can't be cast, even by an effect that lets a player cast cards (CR 305.9).
    if g.option_characteristics(card, &opt).is_land() {
        return Err(Illegal("a land can't be cast".into()));
    }
    g.cast_with_option(p, card, opt)
}

/// `opt`, a way to cast `card`, as the effect that lets a player cast it while it resolves has it:
/// without paying its mana cost, for the effect's "rather than" cost ("You may cast that card by
/// paying {1} rather than paying its mana cost", CR 118.9), or "by paying {R}{R} in addition to
/// its other costs" (CR 601.2b, 601.2f). `own`: it keeps its own method ([`CastMethod`]).
fn with_resolution_terms(
    g: &Game,
    card: ObjectId,
    method: &CastMethod,
    mut opt: CastOption,
    own: bool,
) -> CastOption {
    opt.any_time = true;
    let mana_value = |opt: &CastOption| {
        let chars = g.face_characteristics(card, opt.face);
        (chars.mana_cost.as_ref()).map_or(0, |m| m.mana_value_with_x(0))
    };
    if let Some(cost) = crate::permissions::resolution_alt_cost(g)
        .filter(|_| *method == CastMethod::Normal && opt.alt_cost.is_none())
    {
        let mv = mana_value(&opt);
        opt.alt_cost = Some(crate::permissions::spell_relative_cost(&cost, mv));
        if matches!(opt.method, CastMethod::Normal | CastMethod::Half(_)) {
            opt.method = CastMethod::Alternative(PERMISSION_COST);
        }
    }
    if *method == CastMethod::Free {
        if !own {
            opt.method = CastMethod::Free;
        }
        opt.alt_cost = Some(Cost::free());
    }
    if let Some(extra) = g.resolution_extra_cost.clone() {
        let e = crate::permissions::spell_relative_cost(&extra, mana_value(&opt));
        opt.extra_cost = Some(match opt.extra_cost.take() {
            Some(mut c) => {
                add_cost(&mut c, &e);
                c
            }
            None => e,
        });
    }
    opt
}

/// The alternative costs `card` could be cast for by `p` while an effect lets them cast it
/// during its resolution: those its abilities offer wherever it is, as if an effect let
/// them cast it from there (CR 608.2g, 601.2b, 118.9).
pub(crate) fn resolution_alternative_costs(
    g: &mut Game,
    p: PlayerId,
    card: ObjectId,
) -> Vec<CastOption> {
    let turn = g.turn.number;
    g.play_grants.push(PlayGrant {
        player: p,
        object: card,
        duration: Duration::EndOfTurn,
        free: false,
        source: None,
        turn,
        terms: PlayTerms::default(),
    });
    let alts: Vec<CastOption> = g
        .cast_options(p, card)
        .into_iter()
        .filter(|o| {
            matches!(
                o.method,
                CastMethod::Alternative(_) | CastMethod::Keyword(_)
            ) && o.alt_cost.is_some()
        })
        // The effect is the permission it's cast with.
        .map(|mut o| {
            o.permission = None;
            o
        })
        .collect();
    // The permission pushed above (finding the options doesn't change the grants).
    g.play_grants.pop();
    alts
}

/// The ways `card` could be cast without paying its mana cost as a spell whose mana value
/// satisfies `ok` (X is 0, CR 107.3b): one per face or half it could be cast as, with the
/// name it would have. For "cast it without paying its mana cost if the resulting spell's
/// mana value is N or less" (cascade, CR 702.85a; discover, CR 701.57a). Not a face a
/// keyword's rule prohibits `p` from casting from where the card is (e.g. aftermath,
/// CR 702.127a). Ways to cast it that aren't alternative costs are offered too, e.g. as a
/// prototyped spell (CR 719.3), named with the way ("Blitz Automaton (prototype)").
pub fn free_cast_options(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    ok: impl Fn(u32) -> bool,
) -> Vec<(smol_str::SmolStr, CastOption)> {
    let mut opts = Vec::new();
    for face in castable_faces(g, card)
        .into_iter()
        .filter(|f| !crate::kw::cast_prohibited(g, p, card, &g.face_characteristics(card, *f)))
    {
        let mut opt = CastOption::normal(face);
        opt.method = CastMethod::Free;
        opts.push(opt);
        if face == FaceState::Front {
            opts.extend(crate::kw::cast_options_with_any_cost(g, p, card));
        }
    }
    // CR 702.102a: a split card with fuse cast from its caster's hand may be cast as both
    // halves, a fused split spell with the combined mana value (CR 702.102b).
    let o = g.obj(card);
    if o.zone == Zone::Hand(p)
        && o.chars.has_keyword(KeywordKind::Fuse)
        && o.card
            .as_ref()
            .is_some_and(|d| d.layout == crate::card::Layout::Split)
        && !crate::kw::cast_prohibited(g, p, card, &g.face_characteristics(card, FaceState::Fused))
    {
        let mut f = CastOption::normal(FaceState::Fused);
        f.method = CastMethod::Keyword(KeywordKind::Fuse);
        opts.push(f);
    }
    opts.into_iter()
        .filter_map(|mut opt| {
            opt.alt_cost = Some(Cost::free());
            opt.any_time = true;
            let chars = g.option_characteristics(card, &opt);
            let mv = chars
                .mana_cost
                .as_ref()
                .map_or(0, |m| m.mana_value_with_x(0));
            let name = match opt.tag {
                Some(way) if opt.method != CastMethod::Free => {
                    smol_str::SmolStr::new(format!("{} ({way})", chars.name))
                }
                _ => chars.name.clone(),
            };
            (!chars.is_land() && ok(mv)).then_some((name, opt))
        })
        .collect()
}

/// The characteristics of the spell that a card with `chars` (whose X is 0, CR 202.3e) would
/// be with `x` as the value of the {X} in its mana cost, for its mana value.
fn proposed_with_x(chars: &Characteristics, x: u32) -> std::borrow::Cow<'_, Characteristics> {
    match chars.mana_cost.as_ref().filter(|m| m.has_x()) {
        Some(cost) if x > 0 => {
            let mut proposed = chars.clone();
            proposed.mana_cost = Some(cost.with_x_counted_as(x));
            std::borrow::Cow::Owned(proposed)
        }
        _ => std::borrow::Cow::Borrowed(chars),
    }
}

/// What the cost of the spell `card` that `p` casts is read in, with `x` as the value of its X
/// (0: it may have another, which isn't announced yet).
fn spell_cost_ctx(p: PlayerId, card: ObjectId, x: u32) -> Ctx {
    let mut ctx = Ctx::new(Some(card), p);
    ctx.x = x as i32;
    ctx.x_defined = x > 0;
    ctx
}

impl Game {
    // ------------------------------------------------------------------
    // Legal actions
    // ------------------------------------------------------------------

    /// Priority actions available to a player (a superset check: some may still fail
    /// when attempted, in which case the game state is rolled back). None for a player id
    /// the game doesn't have.
    pub fn legal_actions(&mut self, p: PlayerId) -> Vec<Action> {
        if p.idx() >= self.players.len() {
            return vec![];
        }
        if self.dirty {
            self.recompute();
        }
        // Listing what could be done only checks legality: it doesn't exercise the
        // abilities it consults (see `structure`).
        crate::structure::unlogged(|| self.legal_actions_now(p))
    }

    fn legal_actions_now(&mut self, p: PlayerId) -> Vec<Action> {
        let mut out = vec![Action::Pass];
        // Lands (CR 305.1, 505.6b).
        if self.land_play_available(p) {
            for c in self.playable_land_cards(p) {
                if !self.land_play_timing_ok(p, c) || !self.can_pay_land_play_cost(p, c) {
                    continue;
                }
                out.push(Action::PlayLand { card: c });
            }
        }
        // Spells.
        let mut gone = crate::card_gone::CardGone::default();
        for c in self.castable_zone_cards(p) {
            for opt in self.cast_options(p, c) {
                let action = Action::Cast {
                    card: c,
                    method: opt.method.clone(),
                };
                // Several ways with the same method (with different permissions or faces)
                // are one action: the player chooses among them as they cast it.
                if !out.contains(&action) && self.can_begin_cast_with(p, c, &opt, true, &mut gone) {
                    out.push(action);
                }
            }
        }
        // Activated abilities (non-mana).
        for (src, a) in self.activatable_abilities(p) {
            if !a.is_mana_ability() {
                out.push(Action::Activate {
                    source: src,
                    ability: a.uid,
                });
            }
        }
        // Special actions.
        out.extend(crate::keyword_impls::special_actions(self, p));
        out.dedup();
        out
    }

    /// Whether `p` could play a land now but for the timing of land plays (a main phase,
    /// the stack empty): it's their turn (with shared team turns, each player on the active
    /// team's, CR 805.4c), they have priority and a land play left, and nothing stops them
    /// from playing lands (CR 305.2, 305.2b).
    fn land_play_available(&self, p: PlayerId) -> bool {
        self.is_active_player(p)
            && self.has_priority(p)
            && self.player(p).lands_played_this_turn < self.player(p).land_plays
            && !self.player_restricted(p, |r| matches!(r, Restriction::CantPlayLands(_)))
    }

    /// Whether the timing of land plays lets `p` play `card` now: during a main phase
    /// with the stack empty (CR 305.1), or any time they could cast an instant if the
    /// card has flash or may be played as though it had flash (CR 702.8a: "you may play
    /// this card any time you could cast an instant"). Only the timing changes.
    fn land_play_timing_ok(&self, p: PlayerId, card: ObjectId) -> bool {
        if self.turn.step.is_main() && self.stack.is_empty() {
            return true;
        }
        // Permissions to *cast* spells as though they had flash (Vedalken Orrery, "the
        // next creature spell you cast") don't apply: a land is played, never cast
        // (CR 305.9, 601.3b). "The next creature card you play ... as though it had
        // flash" does (Scout's Warning).
        let chars = self.land_face_characteristics(card);
        // Likewise "[players] can cast spells only any time they could cast a sorcery"
        // restricts casting only.
        chars.has_keyword(KeywordKind::Flash)
            || crate::next_spell::lets_land_be_played_with_flash(self, p, card)
    }

    fn playable_land_cards(&self, p: PlayerId) -> Vec<ObjectId> {
        let mut out: Vec<ObjectId> = self
            .player(p)
            .hand
            .iter()
            .copied()
            .filter(|c| self.card_has_land_face(*c))
            .collect();
        // Play permissions from other zones ("play lands from the top of your library").
        for c in self.permitted_cards(p) {
            if self.card_has_land_face(c)
                && !out.contains(&c)
                && self.permission_allows(p, c, &self.land_face_characteristics(c), true)
            {
                out.push(c);
            }
        }
        // Keyword rules ("play this card from your graveyard if you discarded it this turn").
        for c in crate::kw::playable_lands(self, p) {
            if self.card_has_land_face(c) && !out.contains(&c) {
                out.push(c);
            }
        }
        out.retain(|c| !self.land_play_prohibited(p, *c));
        out
    }

    /// Whether an effect prohibits `p` from playing this land card ("players can't play
    /// lands with [a quality]"), judged by the face it would be played with, or keeps the
    /// card from entering the battlefield at all ("Permanent cards in graveyards can't enter
    /// the battlefield"): to play a land is to put it there (CR 101.2, 614.17, 701.18a).
    fn land_play_prohibited(&self, p: PlayerId, card: ObjectId) -> bool {
        let chars = self.land_face_characteristics(card);
        let view = WithChars {
            id: card,
            chars: &chars,
            face_down: self.obj(card).face_down,
        };
        let check = |r: &Restriction, s: Option<ObjectId>, c: PlayerId| -> bool {
            let (who, what) = match r {
                Restriction::CantPlayLandCards { who, what } => (who, what),
                Restriction::CantEnter(f) | Restriction::CantEnterBattlefield(f) => {
                    return self.matches_view(&view, card, f, &Ctx::new(s, c));
                }
                _ => return false,
            };
            let mut ctx = Ctx::new(s, c);
            // The player the restriction is checked for ("from their graveyards").
            ctx.iter_player = Some(p);
            self.player_filter_matches(who, p, &ctx) && self.matches_view(&view, card, what, &ctx)
        };
        self.statics
            .restrictions
            .iter()
            .any(|(s, c, r)| check(r, Some(*s), *c))
            || self
                .rule_effects
                .iter()
                .filter(|e| e.objects.as_ref().is_none_or(|v| v.contains(&card)))
                .any(|e| check(&e.restriction, e.source, e.controller))
            || self.cant_enter_from_its_zone(card)
            || crate::cast_rules::revealed_and_unplayable(self, card)
    }

    /// Characteristics of the face a card would be played with as a land.
    fn land_face_characteristics(&self, c: ObjectId) -> Characteristics {
        let o = self.obj(c);
        if o.chars.is_land() {
            o.chars.clone()
        } else {
            self.face_characteristics(c, FaceState::Back)
        }
    }

    /// Whether a rule or effect allows player `p` to play `card` from where it is, as a
    /// land (`land`) or as a spell with the characteristics `chars` it would have
    /// (CR 601.3, 601.3e, 305.1). Cards in the player's hand are always allowed. A
    /// permission that requires casting the card for an alternative cost ("you may cast
    /// that card without paying its mana cost") doesn't allow casting it any other way,
    /// such as for another alternative cost (CR 118.9a, 118.9b); see
    /// [`Game::permission_allows_with`].
    pub fn permission_allows(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        land: bool,
    ) -> bool {
        self.permission_allows_with(p, card, chars, land, land)
    }

    /// [`Game::permission_allows`], counting permissions that require an alternative cost
    /// ("without paying its mana cost", "pay life equal to its mana value rather than pay
    /// its mana cost") only if `with_required_costs`: they allow the card to be cast only
    /// that way (CR 118.9a, 118.9b). While only cards' own permissions count (see
    /// `permissions.rs`), effects' permissions don't.
    pub fn permission_allows_with(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        land: bool,
        with_required_costs: bool,
    ) -> bool {
        let o = self.obj(card);
        if o.zone == Zone::Hand(p) {
            return true;
        }
        // CR 723.3c: a prepared permanent's controller may cast its prepare-spell copy.
        if !land && crate::designations::castable_prepared_copies(self, p).contains(&card) {
            return true;
        }
        // CR 903.8: a player may cast a commander they own from the command zone.
        if !land && crate::kw::partner::castable_commanders(self, p).contains(&card) {
            return true;
        }
        crate::permissions::allowing(self, p, card, chars, land)
            .iter()
            .any(|c| with_required_costs || !c.requires_cost())
    }

    /// The static permission that lets `p` cast `card` from their hand without paying its
    /// mana cost, as a spell with the characteristics `chars` (CR 601.3e), if one does:
    /// one usable any number of times rather than one usable once each turn ("Once during
    /// each of your turns, you may cast an instant or sorcery spell from your hand without
    /// paying its mana cost"), whose use casting the spell records.
    fn free_from_hand_permission(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
    ) -> Option<crate::permissions::CastPermission> {
        let mut found: Option<crate::permissions::CastPermission> = None;
        for (i, (src, ctl, perm, once, link, ability)) in
            self.statics.play_permissions.iter().enumerate()
        {
            let free = perm.cost.as_ref().is_some_and(Cost::is_free);
            if !free || !perm.spells || perm.zone != ZoneKind::Hand {
                continue;
            }
            let mut ctx = Ctx::new(Some(*src), *ctl);
            ctx.link = *link;
            let view = WithChars {
                id: card,
                chars,
                face_down: self.obj(card).face_down,
            };
            let f = as_spell_filter(&perm.what);
            if !self.player_rel_matches(perm.who, p, &ctx)
                || !self.matches_view(&view, card, &f, &ctx)
            {
                continue;
            }
            let c = crate::permissions::CastPermission {
                way: 0,
                link: *link,
                ability: *ability,
                kind: crate::permissions::PermissionKind::Static(i),
                source: Some(*src),
                free: true,
                terms: perm.terms.clone(),
                once: once.clone().map(|slot| (*src, slot)),
                qualities: None,
            };
            if c.once.is_none() {
                return Some(c);
            }
            found.get_or_insert(c);
        }
        found
    }

    fn card_has_land_face(&self, c: ObjectId) -> bool {
        let o = self.obj(c);
        o.chars.is_land()
            // A face-down card outside the battlefield (e.g. exiled with hideaway) is
            // played face up.
            || (o.face_down
                && o.zone != Zone::Battlefield
                && self.face_characteristics(c, FaceState::Front).is_land())
            || o.card.as_ref().is_some_and(|d| {
                d.layout == crate::card::Layout::ModalDfc
                    && d.faces.get(1).is_some_and(|f| f.chars.is_land())
            })
    }

    /// Cards in zones other than hand that the player may be able to play because of
    /// static permissions or grants. Whether a particular way of playing the card is
    /// permitted is decided by [`Game::permission_allows`] (CR 601.3e: the permission
    /// looks at the characteristics the card would have as it's played). None for a player
    /// id the game doesn't have.
    pub fn permitted_cards(&self, p: PlayerId) -> Vec<ObjectId> {
        if p.idx() >= self.players.len() {
            return vec![];
        }
        let mut out = crate::permissions::effect_permitted_cards(self, p);
        // CR 723.3c: a prepared permanent's controller may cast its prepare-spell copy.
        // CR 903.8: a player may cast a commander they own from the command zone.
        for c in crate::designations::castable_prepared_copies(self, p)
            .into_iter()
            .chain(crate::kw::partner::castable_commanders(self, p))
        {
            if !out.contains(&c) {
                out.push(c);
            }
        }
        out
    }

    fn castable_zone_cards(&self, p: PlayerId) -> Vec<ObjectId> {
        let mut out: Vec<ObjectId> = self.player(p).hand.clone();
        // Cards castable by keyword from other zones (flashback, escape, foretell, ...).
        for c in self
            .player(p)
            .graveyard
            .iter()
            .chain(self.exile.iter())
            .chain(self.command.iter())
        {
            if !out.contains(c) {
                out.push(*c);
            }
        }
        // CR 609.4: "as though those cards were in your graveyard".
        for c in crate::as_though::other_graveyard_cards(self, p) {
            if !out.contains(&c) {
                out.push(c);
            }
        }
        for c in self.permitted_cards(p) {
            if !out.contains(&c) {
                out.push(c);
            }
        }
        out
    }

    /// Ways a card can be cast by this player from where it is, each with the permission
    /// it uses if an effect's permission is needed or chosen for it (CR 601.2, 601.3; see
    /// `permissions.rs`). None for a player or object that doesn't exist (the check of
    /// [`Game::cast_spell`]).
    pub fn cast_options(&self, p: PlayerId, card: ObjectId) -> Vec<CastOption> {
        if self.check_actor_and_object(p, card).is_err() {
            return vec![];
        }
        let all = self.permitted_cast_options(p, card);
        let mut out = if crate::permissions::own_only()
            || !crate::permissions::may_be_permitted(self, p, card)
        {
            all
        } else {
            let own =
                crate::permissions::own_permissions_only(|| self.permitted_cast_options(p, card));
            crate::permissions::attach(self, p, card, own, all)
        };
        // Each of those ways for an alternative cost another object offers, if it has none
        // yet (CR 118.9, 118.9a, 601.2b).
        crate::kw::offered_costs::extend_cast_options(self, p, card, &mut out);
        out
    }

    /// The ways of casting `card` that the rules and the permissions that count now allow,
    /// before the permission each uses is chosen.
    fn permitted_cast_options(&self, p: PlayerId, card: ObjectId) -> Vec<CastOption> {
        let o = self.obj(card);
        let mut out = Vec::new();
        let in_hand = o.zone == Zone::Hand(p);
        let permitted = self.permitted_cards(p).contains(&card);
        let def = o.card.clone();
        let layout = def.as_ref().map(|d| d.layout);
        if in_hand || permitted {
            let push_face = |face: FaceState, out: &mut Vec<CastOption>| {
                let mut opt = CastOption::normal(face);
                opt.method = face_method(face);
                out.push(opt);
            };
            match layout {
                Some(crate::card::Layout::Split) => {
                    push_face(FaceState::Half(0), &mut out);
                    push_face(FaceState::Half(1), &mut out);
                    if o.chars.has_keyword(KeywordKind::Fuse) && in_hand {
                        // Cast from hand without paying its mana cost, both halves can be
                        // cast that way (CR 702.102a, 702.102c): an effect's permission
                        // to do so applies to this way too (`permissions.rs`).
                        let mut f = CastOption::normal(FaceState::Fused);
                        f.method = CastMethod::Keyword(KeywordKind::Fuse);
                        out.push(f);
                    }
                }
                Some(crate::card::Layout::Adventure) => {
                    push_face(FaceState::Front, &mut out);
                    push_face(FaceState::Half(1), &mut out);
                }
                // CR 723.3: a preparation card can't be cast as its prepare spell; only
                // the copy created as it becomes prepared can.
                Some(crate::card::Layout::Prepare) => push_face(FaceState::Front, &mut out),
                Some(crate::card::Layout::ModalDfc) => {
                    push_face(FaceState::Front, &mut out);
                    push_face(FaceState::Back, &mut out);
                }
                _ => push_face(FaceState::Front, &mut out),
            }
            // Alternative costs from the card's own abilities ("You may pay X rather than pay
            // this spell's mana cost", evoke, dash, ...).
            let mut own = self.characteristics_to_cast(card);
            let offers = crate::payment_rules::is_own_alternative_cost;
            if own.abilities.iter().any(offers) && crate::text_change::reaches_spells(self) {
                // The costs are those the spell offers, as it's on the stack by then
                // (CR 601.2a, 601.2b).
                let normal = CastOption::normal(FaceState::Front);
                own = crate::spell_preview::spell_characteristics(self, p, card, &normal);
            }
            let spell = crate::spell_preview::cast_normally(self, p, card);
            let regained = crate::spell_preview::abilities_regained(self, p, card, spell.as_ref());
            let there = own.abilities.iter().map(|a| (a, true));
            for (a, there) in there.chain(regained.iter().map(|a| (a, false))) {
                if let AbilityKind::Static(s) = &a.kind {
                    if let StaticEffect::CostModifier(cm) = &s.effect {
                        match (&cm.applies_to, &cm.change) {
                            (
                                CostTarget::ThisSpell,
                                CostChange::AlternativeCost(c)
                                | CostChange::AlternativeCostWithFlash(c),
                            ) if crate::spell_costs::alternative_cost_allowed(self, p, card, s) => {
                                let mut opt = CastOption::normal(FaceState::Front);
                                opt.method = CastMethod::Alternative(a.uid);
                                opt.alt_cost = Some(c.clone());
                                // CR 601.3c: "... and as though it had flash" (Qasali
                                // Ambusher): only when cast this way.
                                opt.flash = there
                                    && matches!(cm.change, CostChange::AlternativeCostWithFlash(_));
                                out.push(opt);
                            }
                            // CR 601.3c: "You may cast this spell as though it had flash
                            // if you pay [cost] more to cast it."
                            (CostTarget::ThisSpell, CostChange::FlashForAdditionalCost(c))
                                if there =>
                            {
                                let mut opt = CastOption::normal(FaceState::Front);
                                opt.method = CastMethod::Alternative(a.uid);
                                opt.extra_cost = Some(c.clone());
                                opt.flash = true;
                                out.push(opt);
                            }
                            _ => {}
                        }
                    }
                }
            }
            // CR 601.3, 601.3e: outside the hand, each way of casting the card must be
            // permitted by a rule or effect given the characteristics it would have (with
            // the terms of the permission it uses, see `permissions.rs`).
            if !in_hand {
                out.retain(|opt| {
                    let chars = crate::spell_preview::spell_characteristics(self, p, card, opt);
                    self.permission_allows_with(p, card, &chars, false, true)
                });
            }
        }
        out.extend(crate::keyword_impls::keyword_cast_options(self, p, card));
        // "You may cast spells from your hand without paying their mana costs"
        // (Omniscience): an alternative cost of nothing (CR 118.9), with normal timing.
        // The card's own ways that aren't alternative costs combine with it too
        // (CR 118.9a, 118.9d), as with an alternative cost another object offers
        // (`kw::offered_costs::extend_cast_options`): "as though it had flash if you pay
        // {2} more" or "if it's cast using teamwork" (an additional cost, CR 601.3c),
        // offering (CR 702.48a), fused (CR 702.102a), prototyped (CR 719.3). Not its own
        // alternative costs (CR 118.9a), nor face down (CR 702.37c).
        if in_hand {
            let own_ways: Vec<CastOption> = out
                .iter()
                .filter(|o| {
                    o.alt_cost.is_none()
                        && !matches!(
                            o.method,
                            CastMethod::Normal | CastMethod::Half(_) | CastMethod::FaceDown(_)
                        )
                })
                .cloned()
                .collect();
            let faces = castable_faces(self, card).into_iter().map(|face| {
                let mut opt = CastOption::normal(face);
                opt.method = CastMethod::Free;
                opt
            });
            for mut opt in faces.chain(own_ways) {
                let chars = self.option_characteristics(card, &opt);
                if let Some(c) = self.free_from_hand_permission(p, card, &chars) {
                    opt.alt_cost = Some(Cost::free());
                    // A once-each-turn permission is used up by casting with it.
                    if c.once.is_some() {
                        opt.permission = Some(c);
                    }
                    out.push(opt);
                }
            }
        }
        // Lands can't be cast (CR 305.9); nor can a card in a way a keyword's rule
        // prohibits, whatever choices its proposal would make (e.g. aftermath,
        // CR 702.127a).
        out.retain(|opt| {
            let chars = crate::spell_preview::spell_characteristics(self, p, card, opt);
            !chars.is_land() && !crate::kw::cast_prohibited(self, p, card, &chars)
        });
        out
    }

    /// The keyword ability `card` is cast with using `opt`, if an effect gave it that ability:
    /// to the card ("target card gains flashback", "each instant and sorcery card in your
    /// graveyard has flashback"), or only with the characteristics of the inset spell it's cast
    /// as (CR 601.3e, Lier's flashback for Stomp; [`crate::cast_faces::keyword_as`]).
    pub(crate) fn granted_casting_keyword(
        &self,
        card: ObjectId,
        opt: &CastOption,
    ) -> Option<crate::keywords::Keyword> {
        let CastMethod::Keyword(k) = opt.method else {
            return None;
        };
        let o = self.obj(card);
        // The card's own ability wasn't granted by an effect: disturb, printed on the front
        // face of a card cast with its back face up, isn't an ability of that spell
        // (CR 702.146a, 712.6b).
        if o.base.keywords().any(|x| x.kind == k) {
            return None;
        }
        let its = o.chars.keywords().find(|x| x.kind == k).cloned();
        its.or_else(|| crate::cast_faces::keyword_as(self, card, opt, k))
    }

    /// CR 400.7g: the keyword ability an effect gave a card and it's being cast with
    /// ([`Self::granted_casting_keyword`]) continues to apply to the spell `spell` it became,
    /// even though the effect no longer applies to that new object.
    pub(crate) fn keep_granted_casting_keyword(
        &mut self,
        spell: ObjectId,
        granted: Option<crate::keywords::Keyword>,
    ) {
        let Some(kw) = granted else {
            return;
        };
        let o = self.obj(spell);
        if o.chars.has_keyword(kw.kind) || o.base.keywords().any(|x| x.kind == kw.kind) {
            return;
        }
        let controller = o.controller;
        let eid = self.new_effect_id();
        let timestamp = self.new_timestamp();
        self.effects.push(ContinuousEffect {
            id: eid,
            source: Some(spell),
            controller,
            timestamp,
            duration: Duration::Permanent,
            affected: Affected::Objects(vec![spell]),
            mods: vec![Modification::AddKeyword(kw)],
            layer1: None,
            created_turn: self.turn.number,
        });
        self.recompute();
    }

    /// Characteristics a card would have as a spell cast this way (CR 601.3e): those of
    /// the chosen face, or a face-down spell's (CR 702.37c, 708.2a).
    pub fn option_characteristics(&self, card: ObjectId, opt: &CastOption) -> Characteristics {
        if let CastMethod::FaceDown(k) = opt.method {
            // The characteristics the ability it's cast with lists (e.g. disguise's ward
            // {2}, CR 708.4).
            return crate::facedown::face_down_spell_characteristics(k);
        }
        let mut c = self.face_characteristics(card, opt.face);
        // Text changes the way it's cast makes (e.g. overload, CR 702.96c).
        let recorded = opt.recorded();
        if !recorded.is_empty() {
            crate::kw::apply_spell_text_changes(self, card, &recorded, &mut c);
        }
        c
    }

    /// The characteristics whose abilities offer ways to cast `card` (alternative costs,
    /// keywords such as evoke): its own, or those of its front face if it's a face-down
    /// card outside the battlefield, as it's turned face up just before it's cast
    /// (CR 406.3a, 702.143a).
    pub fn characteristics_to_cast(&self, card: ObjectId) -> Characteristics {
        let o = self.obj(card);
        if o.face_down && o.zone != Zone::Battlefield {
            self.face_characteristics(card, FaceState::Front)
        } else {
            o.chars.clone()
        }
    }

    /// Characteristics a card would have as a spell cast with the given face (CR 601.3e).
    pub fn face_characteristics(&self, card: ObjectId, face: FaceState) -> Characteristics {
        let o = self.obj(card);
        match (&o.card, face) {
            (Some(d), FaceState::Front) if d.layout == crate::card::Layout::Split => {
                d.characteristics(FaceState::Front)
            }
            (Some(d), f) if f != FaceState::Front => d.characteristics(f),
            // A face-down card outside the battlefield (e.g. foretold) is cast face up
            // (CR 702.143a).
            (Some(d), f) if o.face_down && o.zone != Zone::Battlefield => d.characteristics(f),
            _ => o.chars.clone(),
        }
    }

    /// Whether the player could begin casting the card this way right now (timing,
    /// permissions, targets, and an optimistic cost check). False for a player or object
    /// that doesn't exist (the check of [`Game::cast_spell`]).
    pub fn can_begin_cast(&self, p: PlayerId, card: ObjectId, opt: &CastOption) -> bool {
        if self.check_actor_and_object(p, card).is_err() {
            return false;
        }
        self.can_begin_cast_checking(p, card, opt, true)
    }

    /// [`Game::can_begin_cast`], judging the spell's targets only with `targets` (see
    /// [`could_cast_face_during_resolution`]).
    pub(crate) fn can_begin_cast_checking(
        &self,
        p: PlayerId,
        card: ObjectId,
        opt: &CastOption,
        targets: bool,
    ) -> bool {
        self.can_begin_cast_with(p, card, opt, targets, &mut Default::default())
    }

    /// [`Game::can_begin_cast_checking`], with the copy of the game `gone` for the cards
    /// considered in one position.
    fn can_begin_cast_with(
        &self,
        p: PlayerId,
        card: ObjectId,
        opt: &CastOption,
        targets: bool,
        gone: &mut crate::card_gone::CardGone,
    ) -> bool {
        // Judged as the spell it would be on the stack (CR 601.3e).
        let chars = Arc::new(crate::spell_preview::spell_characteristics(
            self, p, card, opt,
        ));
        if !opt.any_time && !self.timing_allows_cast(p, card, &chars, opt) {
            return false;
        }
        if opt.any_time && !self.resolution_cast_allowed(p, card, &chars) {
            return false;
        }
        if self.legendary_spell_prohibited(p, &chars) {
            return false;
        }
        // Split second (CR 702.61a).
        if self.split_second_on_stack() {
            return false;
        }
        // The card is on the stack as targets are chosen and costs determined (CR 601.2a,
        // 601.2c, 601.2f), so not as an effect on cards where it is now makes it ("Cards in
        // graveyards lose all abilities.").
        let chars = crate::spell_preview::without_effects_where_it_is(self, p, card, opt)
            .map_or(chars, Arc::new);
        // If it isn't possible as things are, it may be once the card has left its zone (a
        // creature that's bigger with fewer cards in its controller's hand).
        self.can_propose(self, p, card, opt, targets, &chars)
            || crate::card_gone::judge(self, card, gone, |g| {
                g.can_propose(self, p, card, opt, targets, &chars)
            })
    }

    /// Whether the spell with the characteristics `chars` that `card` would be cast as with
    /// `opt` has modes and targets that can be chosen (with `targets`) and a cost that may be
    /// payable, for some value of X that no effect prohibits in `begun`, the game as the player
    /// begins to cast it, and that the permission it's cast with allows (CR 601.3, 601.6).
    fn can_propose(
        &self,
        begun: &Game,
        p: PlayerId,
        card: ObjectId,
        opt: &CastOption,
        targets: bool,
        chars: &Characteristics,
    ) -> bool {
        // Targets must be available. The card itself isn't among them: it's on the stack
        // as they're chosen (CR 601.2a, 601.2c).
        let ctx = crate::spell_preview::choosing_targets(self, p, card, Arc::new(chars.clone()));
        let bodies: Vec<&Body> = chars
            .abilities
            .iter()
            .filter(|_| targets)
            .filter_map(|a| match &a.kind {
                AbilityKind::Spell(s) => Some(&s.body),
                _ => None,
            })
            .collect();
        // The optional costs that would have to be paid for each body to have its targets.
        let for_targets = |b: &Body, x: u32| {
            let mut ctx = ctx.clone();
            ctx.x = x as i32;
            match &b.modal {
                None => {
                    crate::cost_choices::costs_for_targets(self, card, &chars, &b.targets, &ctx)
                }
                // A modal spell needs as many modes that can be chosen as it must have:
                // modes with legal targets (CR 700.2a), as `choose_modes_and_targets`
                // requires when it's cast.
                Some(modal) => {
                    let enough =
                        crate::mode_players::choosable(self, modal, &ctx, card, (card, None));
                    Vec::from_iter(enough.is_some().then(Cost::free))
                }
            }
        };
        let targets_with_x = |x: u32| bodies.iter().all(|b| !for_targets(b, x).is_empty());
        // X is announced before the targets are chosen (CR 601.2b-c), so targets that depend
        // on it ("target creature with power X or less") need only be possible for some X
        // that could be announced and paid for. If 0 can't be ("X can't be 0"), would be
        // prohibited or not permitted ("spells with mana value 4 or greater"), or gives no
        // targets, the other values are looked at.
        let permitted = |x: u32| {
            let perm = opt.permission.as_ref();
            perm.is_none_or(|c| {
                crate::permissions::still_allows(begun, p, c, card, chars, x.into())
            })
        };
        let possible = |x: u32| {
            !begun.cast_prohibited_with_x(p, card, chars, x) && permitted(x) && targets_with_x(x)
        };
        let zero = crate::default_x::zero_announceable(self, p, card, chars, opt) && possible(0);
        let mut others = crate::default_x::announceable(self, p, card, chars, opt)
            .filter(|_| !zero)
            .peekable();
        if !zero && others.peek().is_none() {
            return false;
        }
        // Aura spells need a legal object to enchant (CR 303.4a).
        if targets && chars.has_subtype("Aura") && chars.is(CardType::Enchantment) {
            if let Some(spec) = crate::attach::aura_target_as_cast(chars) {
                if !self.targets_possible(&[spec], &ctx, card) {
                    return false;
                }
            }
        }
        // And a spell cast for its mutate cost a creature to mutate onto (CR 702.140a).
        if targets && opt.method == CastMethod::Keyword(KeywordKind::Mutate) {
            let spec = crate::kw::mutate::target_spec(self, card);
            if !self.targets_possible(&[spec], &ctx, card) {
                return false;
            }
        }
        // Optimistic cost check, with the keywords the spell would be given as it's cast:
        // `chars` has those static abilities and effects waiting for the next spell give
        // (each instance of affinity counts, CR 702.41b: not to be added again), but not
        // the permission's.
        let given = crate::kw::with_permission_rider_keywords(
            self,
            p,
            card,
            chars,
            opt.permission.as_ref(),
        );
        // With one of each choice of additional costs, the modes it must have and what its
        // targets need paid, for one value of X, and with the additional cost `more`. (`spell`:
        // with the cards spliced onto it, whose cost is among `more` then.)
        let conditional = |b: &&Body| b.targets.iter().any(|s| s.condition.is_some());
        let conditional: Vec<&Body> = bodies.iter().copied().filter(conditional).collect();
        let payable_as = |g: &Game, spell: &Characteristics, more: &Cost, x: u32| {
            let mut extras = vec![more.clone()];
            for b in &conditional {
                let costs = for_targets(b, x);
                extras = crate::cost_choices::with_each(&extras, &costs);
            }
            let mut ctx = ctx.clone();
            ctx.x = x as i32;
            let with_mode = |extra: &Cost| {
                crate::cost_choices::with_a_mode(g, card, spell, extra, &ctx, targets)
            };
            extras.iter().flat_map(with_mode).any(|extra| {
                crate::cost_choices::some_choice_payable(spell, &|choice| {
                    let mut extra = extra.clone();
                    add_cost(&mut extra, choice);
                    g.payable_with_x(p, card, spell, opt, &extra, x)
                })
            })
        };
        let targeted = crate::target_costs::depends_on_targets(self, &given, opt);
        let payable_with = |g: &Game, x: u32, more: &Cost| {
            payable_as(g, &given, more, x)
                // The targets of cards spliced onto it may make it cheaper.
                || targeted
                    && crate::splice::payable_with_splices(g, p, card, &given, &|spell, cost| {
                        let mut cost = cost.clone();
                        add_cost(&mut cost, more);
                        payable_as(g, spell, &cost, x)
                    })
        };
        let payable = |x: u32| payable_with(self, x, &Cost::free());
        if !zero {
            return others.any(|x| possible(x) && payable(x));
        }
        if payable(0) {
            return true;
        }
        let cheapest = self.total_costs_with(p, card, &given, opt, 0, &Cost::free());
        self.xs_easier_than_zero(p, card, &given, opt, &Cost::free(), &cheapest, &possible)
            .any(|x| possible(x) && payable(x))
            || (cheapest.iter().any(crate::cost_order::may_leave_no_mana)
                && self.payable_if_dearer(p, card, &given, &|g, more| payable_with(g, 0, more)))
            // "Spells you cast with mana value 4 or greater cost {2} less to cast.": a greater X
            // may cost less (CR 202.3e, 601.2f).
            || crate::spell_costs::depends_on_mana_value(self, &given)
                && crate::default_x::announceable(self, p, card, chars, opt)
                    .any(|x| possible(x) && payable(x))
    }

    /// Whether `card`, a spell with the characteristics `chars` whose cheapest total cost, the
    /// one with the choices that make it cheapest, can't be paid and may leave no mana to pay
    /// ([`may_leave_no_mana`](crate::cost_order::may_leave_no_mana)), could be paid for at a
    /// greater cost: without the reductions that depend on a choice (a green creature for {G},
    /// with Defiler of Vigor), or with an optional additional cost (Everflowing Chalice,
    /// kicked). `payable`: whether it could in the game given, with an additional cost.
    fn payable_if_dearer(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        payable: &dyn Fn(&Game, &Cost) -> bool,
    ) -> bool {
        let mut dearer = self.with_nothing_assumed(card);
        dearer.objects[card.0 as usize].chars = chars.clone();
        if payable(&dearer, &Cost::free()) {
            return true;
        }
        let keywords = crate::keyword_impls::optional_additional_costs(&dearer, card);
        let own = crate::cost_choices::own_choices(chars);
        let offered = crate::kw::offered_costs::offers_for(&dearer, p, card);
        let others = own.into_iter().chain(offered.into_iter().map(|(_, c)| c));
        let others = others.filter_map(|c| match c {
            CostChange::OptionalAdditionalCost { cost, .. } => Some(cost),
            _ => None,
        });
        let mut optional = keywords.into_iter().map(|(_, c, _)| c).chain(others);
        optional.any(|mut c| {
            // ("You may pay any amount of mana": {X}.)
            c.mana = c.mana.map(|m| m.with_x(1));
            c.mana.is_some() && (payable(self, &c) || payable(&dearer, &c))
        })
    }

    /// A copy of the game in which no choice still to be made for the spell (or card) `card` is
    /// assumed to make it cheaper ([`nothing_assumed`](crate::special_actions::SpecialState)).
    fn with_nothing_assumed(&self, card: ObjectId) -> Game {
        let mut g = self.clone();
        g.special.nothing_assumed = Some(card);
        g
    }

    /// Whether the total cost of casting `card` with `opt` and the additional costs `extra`
    /// could be paid (CR 601.2f–h), before X is announced: an optimistic check, never ruling
    /// out a cost that could.
    pub(crate) fn total_cost_payable(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
    ) -> bool {
        self.payable_by(p, card, chars, opt, extra, Self::payable_with_x)
    }

    /// Whether the total cost could be paid with the X that makes that easiest, as `with_x` says
    /// for each. (Where the choices that make it cheapest may leave no mana to pay, it's also
    /// looked at without them.)
    pub(crate) fn payable_by(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        with_x: PayableWithX,
    ) -> bool {
        let payable = |g: &Game, x: u32| with_x(g, p, card, chars, opt, extra, x);
        payable(self, 0) || {
            let cheapest = self.total_costs_with(p, card, chars, opt, 0, extra);
            self.xs_easier_than_zero(p, card, chars, opt, extra, &cheapest, &|_| true)
                .any(|x| payable(self, x))
                || (crate::spell_costs::undecided(self, card)
                    && cheapest.iter().any(crate::cost_order::may_leave_no_mana)
                    && payable(&self.with_nothing_assumed(card), 0))
        }
    }

    /// The values of X other than 0 with which the total cost may be payable though it isn't
    /// with X = 0 (`cheapest`):
    /// * Under a minimum total cost (Trinisphere), the X of a "waterbend {X}" cost can make up
    ///   the mana the minimum adds to X = 0, and artifacts and creatures can pay it (CR
    ///   601.2f, 701.67b): the values of X that do.
    /// * If X = 0 may leave no mana to pay
    ///   ([`may_leave_no_mana`](crate::cost_order::may_leave_no_mana): Stonecoil Serpent
    ///   escaping with Underworld Breach and Lotus Petal): the least of those `possible` that
    ///   leaves some.
    #[allow(clippy::too_many_arguments)]
    fn xs_easier_than_zero(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        cheapest: &[Cost],
        possible: &dyn Fn(u32) -> bool,
    ) -> std::ops::RangeInclusive<u32> {
        use crate::cost_order::may_leave_no_mana;
        if cheapest.iter().any(crate::kwa::bending::waterbends_x) {
            let face_down = matches!(opt.method, CastMethod::FaceDown(_));
            return 1..=crate::cast_rules::minimum_spell_cost(self, p, card, chars, face_down);
        }
        let costs = |x: u32| self.total_costs_with(p, card, chars, opt, x, extra);
        let least = cheapest
            .iter()
            .any(may_leave_no_mana)
            .then(|| crate::default_x::announceable(self, p, card, chars, opt))
            .and_then(|mut xs| {
                xs.find(|x| possible(*x) && !costs(*x).iter().all(may_leave_no_mana))
            });
        least.map_or(1..=0, |x| x..=x)
    }

    /// Whether the total cost of casting `card` with `opt`, the additional costs `extra` and
    /// `x` as its X could be paid ([`Game::total_cost_payable`]), with each of its own
    /// repeatable additional costs still to be announced paid some number of times.
    pub(crate) fn payable_with_x(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        x: u32,
    ) -> bool {
        self.with_some_repeats(p, card, chars, opt, extra, x, Self::payable_with_repeats)
    }

    /// Whether the cost could be paid with each of the spell's own repeatable additional costs
    /// still to be announced ("you may sacrifice any number of creatures") paid some number of
    /// times (CR 601.2b), as `with_repeats` says given those numbers.
    #[allow(clippy::too_many_arguments)]
    fn with_some_repeats(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        x: u32,
        with_repeats: PayableWithX,
    ) -> bool {
        let repeats = crate::kw::spell_cost_grammar::unannounced_repeats(self, card, chars);
        let names = repeats
            .iter()
            .filter(|n| opt.assumed_repeats.iter().all(|(m, _)| m != *n));
        let Some(name) = names.into_iter().next() else {
            return with_repeats(self, p, card, chars, opt, extra, x);
        };
        // Paying it more often can only help while it makes the spell cheaper ("costs {2}
        // less to cast for each creature sacrificed this way").
        let mut least = None;
        for n in 0.. {
            let mut opt = opt.clone();
            opt.assumed_repeats.push((name.clone(), n));
            let mana = self
                .total_costs_with(p, card, chars, &opt, x, extra)
                .into_iter()
                .map(|c| c.mana.as_ref().map_or(0, |m| m.mana_value()))
                .min();
            if n > 0 && mana >= least {
                return false;
            }
            least = mana;
            if self.with_some_repeats(p, card, chars, &opt, extra, x, with_repeats) {
                return true;
            }
        }
        false
    }

    /// [`Self::payable_with_x`] with the numbers of times `opt` says.
    fn payable_with_repeats(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        x: u32,
    ) -> bool {
        self.some_total_cost_payable(card, chars, opt, extra, &spell_cost_ctx(p, card, x))
    }

    /// Whether `cost`, what's left of the total cost of the spell `id` (cast with `opt` and `x` as
    /// its X) once its keywords `by` have paid for part of it (convoke), can be paid: with mana
    /// spent as `spend` allows (CR 106.6) if that's given, else as the checks for castability judge
    /// it.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn rest_payable(
        &self,
        p: PlayerId,
        id: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        x: u32,
        cost: &Cost,
        by: &[KeywordKind],
        spend: Option<SpendContext>,
        ctx: &Ctx,
    ) -> bool {
        let announced = spell_cost_ctx(p, id, x);
        let otherwise = !by.is_empty();
        self.can_pay_spell_cost_with_terms(cost, id, chars, opt, None, otherwise, &announced)
            && spend.is_none_or(|spend| {
                let spend = SpendContext {
                    cost_needs: crate::next_spell::cast_grant_needs(self, p, id, chars, by),
                    relied_on: by.to_vec(),
                    mana_paid_otherwise: otherwise,
                    ..spend
                };
                self.mana_payable(p, cost, Some(id), &spend, ctx)
            })
    }

    /// Whether a total cost of casting `card` with `opt` and the additional costs `extra` could
    /// be paid. (`ctx`: what its parts are read in, with the spell's X.)
    pub(crate) fn some_total_cost_payable(
        &self,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        ctx: &Ctx,
    ) -> bool {
        let p = ctx.controller;
        // The permanent to sacrifice for emerge, say, may still have to be chosen.
        let payable = |opt: &CastOption, extra: &Cost| {
            self.some_total_cost_payable(card, chars, opt, extra, ctx)
        };
        let with_one = crate::kw::chosen_permanent::payable_with_one(
            self, p, card, chars, opt, extra, payable,
        );
        with_one.unwrap_or_else(|| {
            self.some_total_cost(card, chars, opt, extra, ctx, |c, x_left| {
                self.total_cost_payable_as(card, chars, opt, (c, x_left), ctx)
            })
        })
    }

    /// Whether `f` holds for one of the total costs of casting `card` with `opt` and the
    /// additional costs `extra`, given with how much of its generic mana X stands for. (`ctx`: as
    /// for [`Self::some_total_cost_payable`].)
    pub(crate) fn some_total_cost(
        &self,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        ctx: &Ctx,
        f: impl Fn(Cost, u32) -> bool,
    ) -> bool {
        let (p, x) = (ctx.controller, ctx.x.max(0) as u32);
        let ways = self.total_cost_ways(p, card, chars, opt, x, extra);
        ways.into_iter().any(|w| {
            let raised = self.raised_to_minimum_total(p, card, chars, opt, x, &w.cost);
            raised.into_iter().any(|c| f(c, w.x_left))
        })
    }

    /// Whether `cost`, a total cost of casting `card` with `opt`, could be paid, with the other
    /// ways of spending mana and paying that apply to the spell. (`x_left`: how much of its
    /// generic mana X stands for; `ctx`: as for [`Self::some_total_cost_payable`].)
    fn total_cost_payable_as(
        &self,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        (cost, x_left): (Cost, u32),
        ctx: &Ctx,
    ) -> bool {
        let p = ctx.controller;
        let cost = crate::cost_rules::as_announced(self, card, cost);
        let generic = |c: &Cost| c.mana.as_ref().map_or(0, |m| m.generic_amount());
        let before = generic(&cost);
        let (rest, otherwise) = self.with_other_ways_of_paying(p, card, chars, opt, cost);
        // "Spend only black mana on X": convoke and the like pay the X part first.
        let x_left = crate::payment_rules::x_left(x_left, before, generic(&rest));
        let rules = crate::payment_rules::spell_rules_for(chars, &opt.method);
        let x_spend = crate::payment_rules::x_spend(&rules, x_left);
        self.can_pay_spell_cost_with_terms(&rest, card, chars, opt, x_spend, otherwise, ctx)
    }

    /// The mana that may be spent as though it were mana of any color (or type) to cast `card`
    /// with `opt` (CR 609.4b, 118.14), which "Spend only black mana on X" allows too: by the
    /// permission it's cast with, or by an effect that applies to it.
    fn spent_as_any_color(&self, p: PlayerId, card: ObjectId, opt: &CastOption) -> Vec<ManaType> {
        let terms = opt.permission.as_ref().map(|c| &c.terms);
        if terms.is_some_and(|t| t.spend_any_type || t.spend_as_any_color)
            || crate::cost_rules::may_spend_any_type(self, p, card)
            || crate::cost_rules::may_spend_as_any_color(self, p, card)
        {
            return ManaType::ALL.to_vec();
        }
        // "you may spend colorless mana as though it were mana of any color to cast that spell".
        let one_type = terms.and_then(|t| t.spend_type_as_any_color);
        one_type.into_iter().collect()
    }

    /// What's left to pay with mana of `cost`, a total cost of casting `card` with `opt`, as
    /// the other ways of spending mana and paying that apply to the spell could leave it, and
    /// whether they pay any mana ([`SpendContext::mana_paid_otherwise`]).
    fn with_other_ways_of_paying(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        cost: Cost,
    ) -> (Cost, bool) {
        let cost = self.with_other_ways_of_spending(p, card, chars, opt, cost);
        let mut rest = cost.clone();
        crate::kw::payable_otherwise(self, p, card, chars, &opt.method, &mut rest);
        let otherwise = rest.mana != cost.mana;
        (rest, otherwise)
    }

    /// `cost`, a total cost of casting `card` with `opt`, as the other ways of spending mana that
    /// apply to the spell let it be paid ("mana of any type can be spent to cast that spell").
    fn with_other_ways_of_spending(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        mut cost: Cost,
    ) -> Cost {
        let mana_cost = opt
            .alt_cost
            .is_none()
            .then_some(chars.mana_cost.as_ref())
            .flatten();
        crate::cost_rules::spend_any_type(self, p, card, &mut cost);
        crate::permissions::spend_terms(self, p, opt.permission.as_ref(), &mut cost);
        crate::cast_rules::spend_permission(self, p, mana_cost, &mut cost);
        cost
    }

    /// Whether `p` may cast `card` while a spell or ability resolves (CR 608.2g): only the
    /// timing permissions based on its card type are ignored. The spell's own "cast this
    /// spell only ..." restrictions apply (whether written as a condition or as "can't
    /// cast" during a window, e.g. "Cast this spell only during combat"), as do every
    /// other rule or effect that prohibits casting it (CR 601.3: "can't cast", "no more
    /// than one spell each turn", split second), with the CR 601.3a allowance for choices
    /// such as X; and a player who "can cast spells only any time they could cast a
    /// sorcery" can't, as nobody has priority and the resolving object is on the stack
    /// (CR 307.5; Teferi, Mage of Zhalfir). Nor can a card outside a Commander game be
    /// cast (CR 903.11; Spawnsire of Ulamog).
    pub(crate) fn resolution_cast_allowed(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
    ) -> bool {
        crate::combat::spell_cast_restrictions_ok(self, p, card, chars)
            && !self.player_restricted(p, |r| matches!(r, Restriction::SorcerySpeedOnly(_)))
            && !(self.cast_prohibited_at_proposal(p, card, chars))
            && !crate::zones::kept_outside(self, card)
    }

    pub(crate) fn timing_allows_cast(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
    ) -> bool {
        // "Cast this spell only ..." (e.g. combat timing windows, CR 506.8).
        if !crate::combat::spell_cast_restrictions_ok(self, p, card, chars) {
            return false;
        }
        if !self.has_priority(p) {
            return false;
        }
        // CR 601.3d: a spell that would have flash only if a condition is met may be begun
        // as though it had flash if the condition is met. The condition is judged before the
        // card moves to the stack, with the card where it is (Graveyard Shift with five mana
        // values in the graveyard, itself among them), and the casting may continue even if
        // moving it ends the condition (CR 601.6a). (Not for a spell cast face down: it has
        // no abilities, CR 708.2.)
        let before_moving = {
            let o = self.obj(card);
            o.zone != Zone::Stack
                && o.face == opt.face
                && !matches!(opt.method, CastMethod::FaceDown(_))
                && self.would_have_flash_as_it_begins(p, card, chars)
        };
        // An effect that lets spells with certain qualities be cast as though they had flash
        // asks for them as the casting begins and of the spell as proposed (CR 601.3b, 601.2e,
        // 601.6): a card is a Spirit spell only if it's one on the stack too.
        let by_permission = || {
            self.flash_permitted(p, card, chars) && {
                let spell = crate::spell_preview::characteristics_as_proposed(self, p, card, opt);
                self.flash_permitted(p, card, &spell)
            }
        };
        let instant_speed = chars.is(CardType::Instant)
            || chars.has_keyword(KeywordKind::Flash)
            || before_moving
            || opt.flash
            || by_permission();
        if instant_speed {
            return !self.player_restricted(p, |r| matches!(r, Restriction::SorcerySpeedOnly(_)))
                || self.is_sorcery_timing(p);
        }
        self.is_sorcery_timing(p)
    }

    /// CR 601.3d: whether `card`, not yet on the stack, would have flash as the spell
    /// `chars` by an ability of its own ("This spell has flash as long as ...", which
    /// functions only on the stack, CR 113.6e) whose condition is met now, with the card
    /// where it is (CR 601.3: the casting begins there).
    fn would_have_flash_as_it_begins(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
    ) -> bool {
        chars.abilities.iter().any(|a| {
            matches!(&a.kind, AbilityKind::Static(s)
                if s.zone == FunctionZone::Stack
                    && matches!(&s.effect, StaticEffect::Continuous { affected: Filter::Source, mods }
                        if !mods.is_empty()
                            && mods.iter().all(|m| matches!(m,
                                Modification::AddKeyword(k) if k.kind == KeywordKind::Flash)))
                    && s.condition
                        .as_ref()
                        .is_none_or(|c| self.eval_cond(c, &Ctx::new(Some(card), p))))
        })
    }

    /// Whether an effect lets `p` cast `card` as though it had flash, judged by the
    /// characteristics the spell would have given the choices made in its proposal
    /// (CR 601.3b, 601.3e).
    fn flash_permitted(&self, p: PlayerId, card: ObjectId, chars: &Characteristics) -> bool {
        self.flash_permitted_by(p, card, chars, &self.statics.flash_permissions, card)
    }

    /// [`Game::flash_permitted`] by the effects `perms` (source, controller, player, spells),
    /// those that applied as the player began to cast the spell `card`, which was then the
    /// card `began` (an effect of the card's own, whose source was `began`, is the spell's
    /// now). Their conditions were judged then, with the card where it was (CR 601.3:
    /// "A player can begin to cast a spell only if a rule or effect allows that player to
    /// cast it"), and the player may continue to cast it as though it had flash even if
    /// they stop being met (CR 601.6a); only the qualities they ask of the spell are judged
    /// as it's proposed (CR 601.3b, 601.6; interpretation
    /// `flash-permission-conditions-judged-as-casting-begins`).
    fn flash_permitted_by(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        perms: &[(ObjectId, PlayerId, PlayerRel, Filter)],
        began: ObjectId,
    ) -> bool {
        let view = WithChars {
            id: card,
            chars,
            face_down: self.obj(card).face_down,
        };
        perms
            .iter()
            .any(|(s, c, who, what)| {
                let s = if *s == began { card } else { *s };
                let ctx = Ctx::new(Some(s), *c);
                self.player_rel_matches(*who, p, &ctx)
                    && self.matches_view(&view, card, &as_spell_filter(what), &ctx)
                    && {
                        // (The targets are chosen once the card has left its zone, CR 601.2a, 601.2c.)
                        let could = |g: &Game| {
                            crate::spell_costs::could_be_proposed_with(g, card, chars, what, &ctx)
                        };
                        self.obj(card).zone == Zone::Stack
                            || could(self)
                            || crate::card_gone::judge(self, card, &mut Default::default(), could)
                    }
            })
            // "The next creature spell you cast this turn can be cast as though it had
            // flash."
            || self.next_spell_effects.iter().any(|e| {
                e.player == p
                    && crate::next_spell::gives_flash(self, e)
                    && self.matches_view(
                        &view,
                        card,
                        &as_spell_filter(&e.filter),
                        &Ctx::new(e.source, e.player),
                    )
            })
    }

    /// CR 205.4e: a player can't cast a legendary instant or sorcery spell unless they
    /// control a legendary creature or a legendary planeswalker.
    fn legendary_spell_prohibited(&self, p: PlayerId, chars: &Characteristics) -> bool {
        chars.is_legendary()
            && (chars.is(CardType::Instant) || chars.is(CardType::Sorcery))
            && !self.permanents().any(|o| {
                o.controller == p
                    && o.chars.is_legendary()
                    && (o.chars.is(CardType::Creature) || o.chars.is(CardType::Planeswalker))
            })
    }

    pub(crate) fn cast_prohibited(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
    ) -> bool {
        self.cast_prohibited_by_effects(p, card, chars)
            // CR 702.61a split second: no casting while a split-second spell is on the stack.
            || self.split_second_on_stack()
    }

    /// Whether a rule or effect stops the player from beginning to cast the spell (CR
    /// 601.3). The value of X is chosen while the spell is proposed and changes its mana
    /// value (CR 202.3e): if some choice of X would leave the spell unprohibited, the
    /// player may begin to cast it, and the prohibition is checked again with the chosen X
    /// once the proposal is complete (CR 601.3a, 601.2e: Void Winnower's "spells with
    /// even mana values" against Rolling Thunder, the rule's own example). A prohibition
    /// no choice of X lifts ("noncreature spells with {X} in their mana costs can't be
    /// cast", Gaddock Teeg) stops the proposal, so the spell isn't offered as castable.
    pub(crate) fn cast_prohibited_at_proposal(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
    ) -> bool {
        if self.split_second_on_stack() {
            return true;
        }
        // 0 is the first of the values the player could choose.
        if !self.cast_prohibited_with_x(p, card, chars, 0) {
            return false;
        }
        !chars.mana_cost.as_ref().is_some_and(|m| m.has_x())
            || (1..=MAX_PROPOSED_X).all(|x| self.cast_prohibited_with_x(p, card, chars, x))
    }

    /// Whether a rule or effect prohibits casting the spell with `x` as the value of the
    /// {X} in its mana cost (`chars` has X as 0, CR 202.3e).
    fn cast_prohibited_with_x(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        x: u32,
    ) -> bool {
        self.cast_prohibited_by_effects(p, card, &proposed_with_x(chars, x))
    }

    /// CR 601.2e: whether an effect prohibits the spell `id`, proposed with `x` as its X,
    /// from being cast: as the spell it is (its mana value includes X, CR 202.3e, 601.3a),
    /// and as the card `card` in the zone it's cast from with that X ("Players can't cast
    /// spells from graveyards" applies to a spell with {X} proposed from a graveyard).
    pub(crate) fn proposed_cast_prohibited(
        &self,
        p: PlayerId,
        card: ObjectId,
        id: ObjectId,
        x: i64,
    ) -> bool {
        let proposed = &self.obj(id).chars;
        let mut from_zone = proposed.clone();
        if let Some(m) = from_zone.mana_cost.as_mut() {
            *m = m.with_x(x.max(0) as u32);
        }
        self.cast_prohibited_by_effects(p, id, proposed)
            || self.cast_prohibited_by_effects(p, card, &from_zone)
    }

    /// The modes and targets the spell `id`, being cast with `opt`, has to be given (CR
    /// 601.2b, 601.2c): those of its text, what an Aura will enchant, and what its keywords
    /// change.
    pub(crate) fn proposed_body(
        &self,
        id: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
    ) -> Body {
        let mut body = self.spell_body(id);
        if chars.has_subtype("Aura")
            && chars.is(CardType::Enchantment)
            && !opt.method.eq(&CastMethod::FaceDown(KeywordKind::Morph))
        {
            // CR 303.4a / 115.1b: an Aura spell targets what it will enchant.
            if let Some(spec) = crate::attach::aura_target_as_cast(chars) {
                if body.targets.is_empty() {
                    body.targets.push(spec);
                }
            }
        }
        if self.obj(id).face_down {
            body = Body::default();
        }
        crate::keyword_impls::adjust_spell_body(self, id, body)
    }

    /// Runs `f` with the spell `id` on the stack having `x` as its X, as it will once that
    /// value is announced (CR 107.3a), then gives it back the X it had: its mana value
    /// includes that X (CR 202.3e), for the cost changes and prohibitions that look at it
    /// (CR 601.2e, 601.2f).
    pub(crate) fn with_spell_x<R>(
        &mut self,
        id: ObjectId,
        x: i64,
        f: impl FnOnce(&Game) -> R,
    ) -> R {
        let old = self.objects[id.0 as usize]
            .stack
            .as_mut()
            .map(|s| std::mem::replace(&mut s.x, Some(x as i32)));
        let r = f(self);
        if let (Some(old), Some(s)) = (old, self.objects[id.0 as usize].stack.as_mut()) {
            s.x = old;
        }
        r
    }

    /// Rules and effects that prohibit casting a spell with the given characteristics
    /// ("can't cast", "can't cast more than one spell each turn"), CR 601.3.
    fn cast_prohibited_by_effects(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
    ) -> bool {
        if self.legendary_spell_prohibited(p, chars) {
            return true;
        }
        // Rules keywords define (e.g. aftermath, CR 702.127a).
        if crate::kw::cast_prohibited(self, p, card, chars) {
            return true;
        }
        // Rule-modifying effects about casting (`cast_rules`).
        if crate::cast_rules::cast_prohibited(self, p, card, chars) {
            return true;
        }
        let spells_cast = self
            .history
            .spells_cast
            .iter()
            .filter(|(q, _)| *q == p)
            .count() as u32;
        let view = WithChars {
            id: card,
            chars,
            face_down: self.obj(card).face_down,
        };
        let check = |r: &Restriction, s: Option<ObjectId>, c: PlayerId| -> bool {
            let mut ctx = Ctx::new(s, c);
            // The player the restriction is checked for ("from their graveyards").
            ctx.iter_player = Some(p);
            match r {
                Restriction::CantCast { who, what } => {
                    self.player_filter_matches(who, p, &ctx)
                        && self.matches_view(&view, card, &as_spell_filter(what), &ctx)
                }
                Restriction::MaxSpellsPerTurn(who, n) => {
                    self.player_filter_matches(who, p, &ctx) && spells_cast >= *n
                }
                Restriction::MaxSpellsOfKindPerTurn { who, what, n } => {
                    let f = as_spell_filter(what);
                    self.player_filter_matches(who, p, &ctx)
                        && self.matches_view(&view, card, &f, &ctx)
                        && self
                            .history
                            .spells_cast
                            .iter()
                            .filter(|(q, s)| *q == p && self.matches(*s, &f, &ctx))
                            .count() as u32
                            >= *n
                }
                _ => false,
            }
        };
        self.statics
            .restrictions
            .iter()
            .any(|(s, c, r)| check(r, Some(*s), *c))
            || self
                .rule_effects
                .iter()
                .any(|e| check(&e.restriction, e.source, e.controller))
    }

    pub fn split_second_on_stack(&self) -> bool {
        self.stack
            .iter()
            .any(|s| self.obj(*s).is_spell() && self.obj(*s).has_keyword(KeywordKind::SplitSecond))
    }

    // ------------------------------------------------------------------
    // Performing actions
    // ------------------------------------------------------------------

    /// Performs a priority action. Illegal actions leave the game unchanged.
    pub fn perform_action(&mut self, p: PlayerId, action: Action) -> Result<(), Illegal> {
        // One naming an object the game never had, or taken by a player who isn't in it, is
        // no action (`Game::ask` replaces such answers; this is for the other callers).
        if p.idx() >= self.players.len() || !action.names_only_existing(self.objects.len()) {
            return Err(Illegal("no such object or player".into()));
        }
        let r = match action {
            Action::Pass => Ok(()),
            Action::Concede => {
                self.player_loses(p);
                Ok(())
            }
            // CR 401.5: special actions (CR 116.2a) finish before a new top card of a
            // library is revealed.
            Action::PlayLand { card } => {
                crate::zones::during_special_action(self, |g| g.play_land(p, card))
            }
            Action::Cast { card, method } => self.cast_spell(p, card, method).map(|_| ()),
            Action::Activate { source, ability } => {
                self.activate_ability(p, source, ability).map(|_| ())
            }
            Action::Special(sa) => crate::zones::during_special_action(self, |g| {
                crate::keyword_impls::perform_special_action(g, p, sa)
            }),
        };
        self.flush_events();
        r
    }

    /// The first check of the public calls that take an action (`play_land`, `cast_spell`,
    /// `activate_ability`, as `perform_action` does for every action): the player is in the
    /// game and the object exists and hasn't left its zone (CR 400.7: an object that moved
    /// is a new object, named by its new id). Callers outside `Game::ask` (tests, embedders,
    /// mtg-api) can name anything; such a call is refused rather than a panic.
    pub(crate) fn check_actor_and_object(&self, p: PlayerId, id: ObjectId) -> Result<(), Illegal> {
        if p.idx() >= self.players.len() {
            return Err(Illegal(format!("{p:?} isn't in the game")));
        }
        if self.try_obj(id).is_none() {
            return Err(Illegal(format!("{id:?} doesn't exist")));
        }
        if !self.is_live(id) {
            return Err(Illegal(format!("{id:?} no longer exists (CR 400.7)")));
        }
        Ok(())
    }

    /// Plays a land (CR 305.1): a special action that doesn't use the stack.
    pub fn play_land(&mut self, p: PlayerId, card: ObjectId) -> Result<(), Illegal> {
        self.check_actor_and_object(p, card)?;
        if !self.land_play_available(p) || !self.land_play_timing_ok(p, card) {
            return Err(Illegal("can't play a land now".into()));
        }
        if !self.playable_land_cards(p).contains(&card) {
            return Err(Illegal("not a playable land".into()));
        }
        // CR 305.1, 601.3: the player announces which permission they're playing it with.
        let permission = crate::permissions::choose_land_permission(self, p, card);
        self.pay_land_play_cost(p, card)?;
        self.perform_land_play(p, card, permission.as_ref());
        Ok(())
    }

    /// The mana a player pays to play a land card that has a mana cost (Glade of the
    /// Pump Spells: "You have to pay {2}{G} to play this land as your land drop"). Lands
    /// normally have no mana cost; one put onto the battlefield by an effect isn't played,
    /// so nothing is paid.
    fn land_play_cost(&self, card: ObjectId) -> Option<ManaCost> {
        let o = self.try_obj(card)?;
        if !o.chars.is_land() {
            return None;
        }
        o.chars.mana_cost.clone().filter(|m| !m.symbols.is_empty())
    }

    fn can_pay_land_play_cost(&self, p: PlayerId, card: ObjectId) -> bool {
        let Some(m) = self.land_play_cost(card) else {
            return true;
        };
        let spend = SpendContext {
            check_only: true,
            source: Some(card),
            ..Default::default()
        };
        crate::mana_abilities::plan_payment_by(self, p, &m, &spend, Some(card)).is_some()
    }

    fn pay_land_play_cost(&mut self, p: PlayerId, card: ObjectId) -> Result<(), Illegal> {
        let Some(m) = self.land_play_cost(card) else {
            return Ok(());
        };
        let spend = SpendContext {
            source: Some(card),
            ..Default::default()
        };
        let pay = |g: &mut Game| crate::mana_abilities::pay_mana(g, p, &m, &spend, Some(card));
        crate::mana_abilities::payments::of_one_cost(self, pay)
            .map(|_| ())
            .ok_or_else(|| Illegal("can't pay the land's mana cost".into()))
    }

    /// Plays a land during the resolution of a spell or ability that instructs `p` to
    /// play it ("you may play that card"). Normal timing doesn't apply, but a player can
    /// play a land only during their own turn and only if they have a land play left; the
    /// instruction is ignored otherwise (CR 305.2a, 305.2b, 305.3).
    pub fn play_land_during_resolution(
        &mut self,
        p: PlayerId,
        card: ObjectId,
    ) -> Result<(), Illegal> {
        self.check_land_play_during_resolution(p, card)?;
        self.pay_land_play_cost(p, card)?;
        self.perform_land_play(p, card, None);
        Ok(())
    }

    /// Whether [`Game::play_land_during_resolution`] could play `card` now.
    fn check_land_play_during_resolution(
        &self,
        p: PlayerId,
        card: ObjectId,
    ) -> Result<(), Illegal> {
        if !self.is_active_player(p) {
            return Err(Illegal(
                "a player can play a land only during their turn".into(),
            ));
        }
        if self.player(p).lands_played_this_turn >= self.player(p).land_plays {
            return Err(Illegal("no land play left this turn".into()));
        }
        if self.player_restricted(p, |r| matches!(r, Restriction::CantPlayLands(_))) {
            return Err(Illegal("can't play lands".into()));
        }
        if !self.is_live(card) || !self.card_has_land_face(card) {
            return Err(Illegal("not a land card".into()));
        }
        if self.land_play_prohibited(p, card) {
            return Err(Illegal("can't play that land".into()));
        }
        Ok(())
    }

    /// Puts a land being played onto the battlefield with the permission `permission`, if
    /// an effect's; it counts as a land played this turn (CR 305.1, 305.2a).
    fn perform_land_play(
        &mut self,
        p: PlayerId,
        card: ObjectId,
        permission: Option<&crate::permissions::CastPermission>,
    ) {
        // CR 406.3a: a card exiled face down is turned face up just before it's played, so it
        // enters as the land it is, its own replacement effects applying (CR 614.12).
        crate::facedown::turn_exiled_face_up(self, card);
        let o = self.obj(card);
        // CR 712.9: a modal double-faced card whose faces are both lands is played with
        // the face its player chooses.
        let both: Option<Vec<String>> = o.card.as_ref().and_then(|d| {
            (d.layout == crate::card::Layout::ModalDfc
                && !o.face_down
                && d.faces.len() == 2
                && d.faces.iter().all(|f| f.chars.is_land()))
            .then(|| d.faces.iter().map(|f| f.chars.name.to_string()).collect())
        });
        let face = if let Some(names) = both {
            match self.ask_option(p, Some(card), "Choose the face to play", names) {
                1 => FaceState::Back,
                _ => FaceState::Front,
            }
        } else if self.obj(card).chars.is_land() {
            FaceState::Front
        } else {
            FaceState::Back
        };
        self.players[p.idx()].lands_played_this_turn += 1;
        // "The next creature card you play this turn ...": playing it uses that up.
        crate::next_spell::land_played(self, p, card);
        // "Each land played this way enters tapped": a replacement effect (CR 614.1d),
        // ordered with the land's own (CR 616.1).
        let tapped = permission
            .filter(|c| c.terms.lands_enter_tapped)
            .map(|c| crate::kw::play_permission_terms::lands_enter_tapped(self, card, c.source, p));
        crate::permissions::record_use(self, permission);
        self.play_grants.retain(|g| g.object != card);
        let new = self.move_object_ev(MoveEv {
            obj: card,
            to: Zone::Battlefield,
            pos: LibraryPosition::Top,
            cause: MoveCause::PlayLand,
            by: Some(p),
            etb: EtbInfo {
                controller: Some(p),
                face: Some(face),
                ..Default::default()
            },
            source: None,
        });
        if let Some(id) = tapped {
            crate::kw::play_permission_terms::end_lands_enter_tapped(self, id);
        }
        // The land was played wherever a replacement put it instead: by changing where the
        // move goes (Containment Priest's "exile it instead"), by its own instructions ("If
        // you don't, put it into its owner's graveyard"). "Plays a land" abilities trigger and
        // "if you played a land this turn" holds, as the land play is used up (CR 116.2a,
        // 305.2a; register `land-play-replaced-into-another-zone`).
        let Some(new) = new else {
            // It couldn't be moved at all, so no land was played (CR 734.1). A fallback:
            // `land_play_prohibited` keeps such a land from being chosen, and here the land
            // play is spent.
            self.flush_events();
            return;
        };
        // CR 400.7i: grants to lands played this way apply to the new permanent.
        crate::zones::land_played(self, p, card, new);
        crate::permissions::land_played_with(self, permission, new);
        self.emit(Event::LandPlayed {
            player: p,
            land: new,
        });
        self.flush_events();
    }

    /// Casts a spell with the given method (CR 601.2).
    pub fn cast_spell(
        &mut self,
        p: PlayerId,
        card: ObjectId,
        method: CastMethod,
    ) -> Result<ObjectId, Illegal> {
        // An object that changed zones is gone; the card is a new object (CR 400.7), which
        // must be named by its current id.
        self.check_actor_and_object(p, card)?;
        // The ways of casting it with this method, each with the permissions it could be
        // cast with (CR 601.2, 601.3).
        let mut ways: Vec<Vec<CastOption>> = Vec::new();
        for o in self
            .cast_options(p, card)
            .into_iter()
            .filter(|o| o.method == method)
        {
            match ways
                .iter_mut()
                .find(|w| crate::permissions::same_way(&w[0], &o))
            {
                Some(w) => w.push(o),
                None => ways.push(vec![o]),
            }
        }
        // A way the timing rules don't allow now (with a permission that doesn't give flash,
        // during combat) isn't offered when another way is allowed (CR 601.3, 702.8a).
        let timely = |w: &Vec<CastOption>| {
            let o = &w[0];
            o.any_time || {
                let chars = self.option_characteristics(card, o);
                self.timing_allows_cast(p, card, &chars, o)
            }
        };
        if ways.len() > 1 && ways.iter().any(timely) {
            ways.retain(timely);
        }
        let opts: Vec<CastOption> = ways.iter().map(|w| w[0].clone()).collect();
        if opts.is_empty() {
            return Err(Illegal(format!("no such casting method {method:?}")));
        }
        // Several instances of a keyword give several ways to cast it the same way (e.g.
        // two blitz costs): only one may be used, the player's choice (CR 702.152b).
        let i = if opts.len() > 1 {
            // The same way of casting it with different faces (e.g. escape for the
            // creature or its Adventure) is named with the face.
            let faces_differ = opts.iter().any(|o| o.face != opts[0].face);
            let mut options: Vec<String> = opts
                .iter()
                .map(|o| {
                    let way = match (&o.tag, &o.alt_cost, &o.alt_source) {
                        // An alternative cost another object offers, named with it (and
                        // with the way it's combined with, e.g. "prototype").
                        (t, Some(c), Some(s)) => {
                            let l = crate::kw::offered_costs::label(self, &o.method, c, s);
                            match t {
                                Some(t) => format!("{t}, {l}"),
                                None => l,
                            }
                        }
                        // Without paying its mana cost (CR 118.9), worded as an offered
                        // one is: Omniscience's alternative cost combined with one of the
                        // card's own ways of casting it ("prototype", fused, its flash way).
                        (t, Some(c), None) if c.is_free() => {
                            let free = "without paying its mana cost";
                            match (t, &o.method) {
                                (Some(t), _) => format!("{t}, {free}"),
                                (None, CastMethod::Keyword(k)) => format!("{}, {free}", k.name()),
                                (None, _) => free.to_string(),
                            }
                        }
                        (Some(t), _, _) => t.to_string(),
                        (None, Some(c), None) => {
                            format!(
                                "{} {}",
                                crate::prompts::cast_method(&o.method),
                                cost_label(c)
                            )
                        }
                        (None, None, _) => crate::prompts::cast_method(&o.method),
                    };
                    let way = match o.prototyped {
                        true => format!("{way}, {}", crate::kw::prototype::PROTOTYPE),
                        false => way,
                    };
                    if faces_differ {
                        format!("{way}: {}", self.face_characteristics(card, o.face).name)
                    } else {
                        way
                    }
                })
                .collect();
            // Ways that would read the same (a card with two flashback abilities) are
            // told apart by their costs.
            let same: Vec<bool> = options
                .iter()
                .map(|w| options.iter().filter(|x| *x == w).count() > 1)
                .collect();
            for (w, o) in options
                .iter_mut()
                .zip(&opts)
                .zip(same)
                .filter_map(|(x, s)| s.then_some(x))
            {
                if let Some(c) = &o.alt_cost {
                    *w = format!("{w} {}", cost_label(c));
                }
            }
            // Ways that differ by the terms of the permissions they'd be cast with (one
            // giving flash) are told apart by those (CR 601.2, 601.3).
            let same: Vec<bool> = options
                .iter()
                .map(|w| options.iter().filter(|x| *x == w).count() > 1)
                .collect();
            for (w, o) in options
                .iter_mut()
                .zip(&opts)
                .zip(same)
                .filter_map(|(x, s)| s.then_some(x))
            {
                let with = match &o.permission {
                    Some(c) => crate::permissions::label(self, c),
                    None => "its own permission".to_string(),
                };
                *w = format!("{w} (with {with})");
            }
            match self.ask(p, Decision::ChooseCastingMethod { card, options }) {
                Answer::Index(i) if i < opts.len() => i,
                // By default, the first way that could be begun (whose cost could be
                // paid) with one of the permissions it could be cast with.
                _ => ways
                    .iter()
                    .position(|w| w.iter().any(|o| self.can_begin_cast(p, card, o)))
                    .unwrap_or(0),
            }
        } else {
            0
        };
        // CR 601.2, 601.3: with several permissions to cast it this way, the player
        // announces which one they're using.
        let way = ways.swap_remove(i);
        let opt = crate::permissions::choose_cast_permission(self, p, card, way);
        let chars = crate::spell_preview::spell_characteristics(self, p, card, &opt);
        if !opt.any_time && !self.timing_allows_cast(p, card, &chars, &opt) {
            return Err(Illegal("timing".into()));
        }
        // CR 601.3a: if choices made while proposing the spell (such as the value of X)
        // could change the qualities a prohibition looks at, the player may begin to cast
        // it; the prohibition is checked again once the proposal is complete (CR 601.2e).
        if self.cast_prohibited_at_proposal(p, card, &chars) {
            return Err(Illegal("prohibited".into()));
        }
        self.cast_with_option(p, card, opt)
    }

    pub(crate) fn cast_with_option(
        &mut self,
        p: PlayerId,
        card: ObjectId,
        opt: CastOption,
    ) -> Result<ObjectId, Illegal> {
        // A card that has left the zone it was in is another object now (CR 400.7).
        if self.obj(card).next.is_some() {
            return Err(Illegal("that card isn't there anymore".into()));
        }
        // A spell cast while another spell or ability resolves ignores only the timing
        // permissions based on its card type (CR 608.2g); its own "Cast this spell only
        // ..." restrictions still apply (CR 601.3).
        if opt.any_time {
            let chars = self.option_characteristics(card, &opt);
            if !self.resolution_cast_allowed(p, card, &chars) {
                return Err(Illegal("restriction".into()));
            }
        }
        let snapshot = self.clone();
        self.special.casting += 1;
        match self.cast_inner(p, card, &opt) {
            Ok(id) => {
                // CR 601.2i: the spell became cast.
                crate::draw_rules::finish_casting(self);
                Ok(id)
            }
            Err(e) => {
                // CR 734: return to the moment before casting was proposed.
                self.roll_back(snapshot);
                Err(e)
            }
        }
    }

    fn cast_inner(
        &mut self,
        p: PlayerId,
        card: ObjectId,
        opt: &CastOption,
    ) -> Result<ObjectId, Illegal> {
        let from = self.obj(card).zone;
        let from_kind = from.kind();
        // CR 702.37c, 708.4: a card cast face down is turned face down before it's put onto
        // the stack, so a 2/2 creature card is what leaves the graveyard (or exile).
        if matches!(opt.method, CastMethod::FaceDown(_)) && from.is_public() {
            let base = self.option_characteristics(card, opt);
            self.objects[card.0 as usize].base = base;
            self.dirty = true;
            self.recompute();
        }
        // Abilities that trigger when a card leaves a graveyard look back (CR 603.10a).
        let lookback = matches!(from, Zone::Graveyard(_))
            .then(|| std::sync::Arc::new(self.lookback_snapshot()));
        // CR 307.5a: whether a sorcery could have been cast now (checked before the spell
        // is on the stack).
        let sorcery_time = !opt.any_time && self.has_priority(p) && self.is_sorcery_timing(p);
        // Begun as though it had flash only because an effect lets spells with certain
        // qualities be cast that way (CR 601.3b): checked again as proposed (below).
        let by_flash_permission = !sorcery_time && !opt.any_time && !opt.flash && {
            let c = self.option_characteristics(card, opt);
            !c.is(CardType::Instant)
                && !c.has_keyword(KeywordKind::Flash)
                && self.flash_permitted(p, card, &c)
        };
        // The effects that let it be begun that way, with their conditions as they stand
        // now, before the card moves (Swift Reckoning cast from a graveyard counts itself
        // among the instant and sorcery cards there); the casting may continue even if the
        // move ends a condition (CR 601.6a).
        let flash_permissions_begun = if by_flash_permission {
            self.statics.flash_permissions.clone()
        } else {
            Vec::new()
        };
        // The keyword an effect gave the card and it's cast with, which the spell keeps.
        let granted_keyword = self.granted_casting_keyword(card, opt);
        // 601.2a: move the card to the stack.
        if let Some(list) = self.zone_list_mut(from) {
            list.retain(|x| *x != card);
        }
        let id = self.create_incarnation(card, Zone::Stack);
        {
            let o = &mut self.objects[id.0 as usize];
            o.zone = Zone::Stack;
            o.controller = p;
            o.base_controller = p;
            o.face = opt.face;
            if let CastMethod::FaceDown(_) = opt.method {
                o.face_down = true;
            }
            if let Some(d) = o.card.clone() {
                o.base = d.characteristics(opt.face);
            }
        }
        self.stack.push(id);
        // CR 601.2, 601.3: the permission it's cast with (an effect's, if one is used) is
        // used up if it can be used only once each turn.
        let by_grant = matches!(
            opt.permission,
            Some(crate::permissions::CastPermission {
                kind: crate::permissions::PermissionKind::Grant(_),
                ..
            })
        );
        crate::permissions::record_use(self, opt.permission.as_ref());
        crate::permissions::spell_cast_with(self, opt.permission.as_ref(), id);
        // So is a once-each-turn alternative cost another object offers.
        crate::kw::offered_costs::record_use(self, opt.alt_source.as_ref());
        // "A spell cast this way costs {2} more to cast" (CR 601.2f).
        let permission_cost_increase = opt.permission.as_ref().map_or(0, |c| c.terms.cost_increase);
        self.play_grants.retain(|g| g.object != card);
        let mut cast_info = CastInfo {
            method: opt.method.clone(),
            from: from_kind,
            from_hand_of: match from {
                Zone::Hand(q) => Some(q),
                _ => None,
            },
            was_cast: true,
            by: Some(p),
            turn: self.turn.number,
            instant_timing: !sorcery_time,
            main_phase: self.turn.step.is_main() && self.is_active_player(p),
            permission_cost_increase,
            ..Default::default()
        };
        cast_info.paid.extend(opt.recorded());
        if by_grant {
            cast_info.paid.push(CAST_WITH_GRANT.into());
        }
        // Which alternative cost it's cast for ("If the {2}{U} cost was paid").
        if let (CastMethod::Alternative(_), Some(m)) = (
            &opt.method,
            opt.alt_cost.as_ref().and_then(|c| c.mana.as_ref()),
        ) {
            cast_info
                .paid
                .push(crate::spell_costs::alternative_cost_name(m));
        }
        self.objects[id.0 as usize].stack = Some(Box::new(StackInfo {
            kind: StackKind::Spell,
            chosen: vec![],
            x: None,
            cast: cast_info.clone(),
            event: None,
            source_lki: None,
            chosen_values: Default::default(),
            source_attached_to: None,
            window: Default::default(),
            spliced: vec![],
        }));
        self.emit(Event::ZoneChange {
            old: card,
            new: id,
            from,
            to: Zone::Stack,
            cause: MoveCause::Cast,
            by: Some(p),
            lookback,
        });
        // CR 601.2a: effects that apply to the spell as it's cast begin now (CR 610.5,
        // 611.2f, 611.3a).
        crate::next_spell::spell_put_on_stack(self, id, p);
        self.recompute();
        self.keep_granted_casting_keyword(id, granted_keyword);
        let chars = self.obj(id).chars.clone();
        cast_info.announced_colors = Some(chars.colors);
        // Whether the permission it's cast with allows the spell with `x` as its X (CR 601.6).
        let still_permitted = |g: &Game, x: i64| {
            let perm = opt.permission.as_ref();
            perm.is_none_or(|c| {
                crate::permissions::still_allows(g, p, c, card, &g.obj(id).chars, x)
            })
        };
        // Whether a spell begun as though it had flash because an effect lets spells with
        // certain qualities be cast that way ("if X is 3 or less", "if it targets a permanent
        // you control") has them as proposed (CR 601.3b, 601.6). The effects are those that
        // applied as it was begun: moving the card to the stack doesn't end one (CR 601.6a).
        let still_as_though_flash = |g: &Game| {
            let spell = &g.obj(id).chars;
            !by_flash_permission
                || spell.has_keyword(KeywordKind::Flash)
                || g.flash_permitted_by(p, id, spell, &flash_permissions_begun, card)
        };

        // 601.2b: optional additional costs (kicker etc.) and X.
        let mut extra = Cost::free();
        let announcing = crate::cost_choices::Announcing::new(p, id, &chars, opt);
        for (name, cost, repeatable) in crate::keyword_impls::optional_additional_costs(self, id) {
            if repeatable {
                let max = announcing.most_times(self, &extra, &cast_info.paid, &name, &cost);
                if max == Some(0) {
                    announcing.declines(&name);
                    continue;
                }
                let min = announcing.least_times(self, &extra, &cast_info.paid, &name, &cost, max);
                // More times than the player could possibly pay for (each time costs at
                // least one mana or one permanent) is unpayable whatever the number, so the
                // number an agent answers is bounded before the cost is built up from it.
                let most = self
                    .max_mana_available(p)
                    .saturating_add(self.battlefield.len() as u32)
                    .saturating_add(100);
                let n = match self.ask(
                    p,
                    Decision::OptionalCost {
                        source: id,
                        name: name.to_string(),
                        repeatable: true,
                        min,
                        max,
                    },
                ) {
                    // (Bounded before it's cut to 32 bits: 2³² + 1 isn't once.)
                    Answer::Number(n) if n >= 0 => n.min(most as i64) as u32,
                    Answer::Bool(true) => 1,
                    Answer::Default => min,
                    _ => 0,
                };
                for _ in 0..n {
                    add_cost(&mut extra, &cost);
                    cast_info.paid.push(name.clone());
                }
                if n == 0 {
                    announcing.declines(&name);
                }
                // CR 702.33c–d: a multikicker cost is a kicker cost; paying it kicks the
                // spell. (Other repeatable costs, such as replicate, don't.)
                if n > 0 && name.as_str() == "multikicker" {
                    cast_info.times_kicked += n;
                    cast_info.paid.push("kicker".into());
                }
            } else if announcing.offer(self, &extra, &cast_info.paid, &name, &cost, &name) {
                add_cost(&mut extra, &cost);
                cast_info.paid.push(name.clone());
                if name.as_str() == "kicker" || name.as_str() == "multikicker" {
                    cast_info.times_kicked += 1;
                    // CR 607.2i: abilities linked to a specific kicker cost refer to it.
                    if let Some(m) = &cost.mana {
                        cast_info.paid.push(format!("kicker {m}").into());
                    }
                }
            } else {
                announcing.declines(&name);
            }
        }
        // CR 601.2b: the spell's own optional additional costs and choices between
        // additional costs ("you may behold a Dragon", "behold a Kithkin or pay {2}").
        crate::cost_choices::announce(self, &announcing, &mut extra, &mut cast_info.paid)?;
        // CR 601.2b: choices keywords record with the costs (e.g. promising a gift).
        crate::kw::announce_choices(self, &announcing, &extra, &mut cast_info.paid);
        // CR 601.2b: choices the way it's cast calls for (e.g. emerge's sacrifice).
        crate::kw::announce(self, &announcing, &cast_info.paid, &mut extra)?;
        // CR 702.33d: a spell whose controller declared the intention to pay any of its
        // kicker costs (sticker kicker included, CR 702.33h) has been kicked.
        crate::kw::kicker::record_kicked(&mut cast_info.paid);
        // (Additional costs required by the casting method itself are part of
        // `total_cost_reduced`.)
        // The additional costs announced so far count as what's spliced and X are announced:
        // a reduction for each time one is paid ("This spell costs {2} less to cast for each
        // card exiled this way") bounds the X the mana available could pay for (CR 601.2b,
        // 601.2f).
        if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
            si.cast.paid = cast_info.paid.clone();
            si.cast.times_kicked = cast_info.times_kicked;
        }
        // CR 702.47a: splice (the spell gains text, CR 612.10). Splice affordability
        // accounts for the total cost with every additional cost chosen so far, including
        // the casting method's own, and the cost increases and reductions.
        for c in crate::splice::offer_splices(self, &announcing, &extra) {
            add_cost(&mut extra, &c);
        }
        let base_cost_has_x = crate::default_x::cost_has_x(&chars, &opt, &extra);
        // What the spell's text says about its cost ("X can't be 0", "Spend only black
        // mana on X", "You can't spend mana to cast this spell").
        let cost_rules = crate::payment_rules::spell_rules_for(&chars, &opt.method);
        let x_min = crate::payment_rules::x_minimum(&cost_rules);
        // "X can't be greater than ..." (CR 107.3a): determined as X is announced.
        let x_cap = crate::payment_rules::x_maximum(self, &cost_rules, &Ctx::new(Some(id), p));
        // "X is the number of ... in an opponent's graveyard as you cast this spell"
        // (CR 107.3c): one of those values.
        let x_allowed = crate::payment_rules::x_allowed(self, &cost_rules, &Ctx::new(Some(id), p));
        let x_cap = match (&x_allowed, x_cap) {
            (Some(v), c) => Some(
                v.iter()
                    .copied()
                    .max()
                    .unwrap_or(-1)
                    .min(c.unwrap_or(i64::MAX)),
            ),
            (None, c) => c,
        };
        let x_ok = |n: i64| x_allowed.as_ref().is_none_or(|v| v.contains(&n));
        // CR 107.3b: X can then only be 0, also for the spell's additional costs that use X
        // ("As an additional cost to cast this spell, pay X life", Bond of Agony).
        let x_must_be_zero = x_allowed.is_none() && crate::default_x::unpaid_x(&chars, &opt);
        let mut x: i64 = 0;
        if (base_cost_has_x || x_allowed.is_some()) && !x_must_be_zero {
            // Whether mana is paid for X: then the mana available bounds it. Otherwise X is
            // paid some other way ("pay X life", "discard X cards") and what the player has
            // of that bounds it (CR 107.3a, 601.2b; the feasibility check below narrows it).
            let mana_x = match &opt.alt_cost {
                Some(c) => c.mana.as_ref().is_some_and(|m| m.has_x()),
                None => chars.mana_cost.as_ref().is_some_and(|m| m.has_x()),
            } || extra.mana.as_ref().is_some_and(|m| m.has_x())
                || opt
                    .extra_cost
                    .as_ref()
                    .is_some_and(|c| c.mana.as_ref().is_some_and(|m| m.has_x()));
            let mut max = if !base_cost_has_x {
                // The text defines X, and no cost paid includes it ("without paying its mana
                // cost"): it's still that value (CR 107.3c).
                x_cap.unwrap_or(0)
            } else if mana_x {
                // Cost reductions can let X exceed the mana available ("This spell costs
                // {2} less to cast for each card exiled this way", CR 601.2f): the greatest
                // X whose total cost that mana could still cover (looked for up to 64 more
                // than the mana available; the feasibility check below narrows it). Each
                // value is judged with the spell having it as its X (`with_spell_x`), and
                // since a change can apply only from some mana value on ("Creature spells
                // you cast with mana value 6 or greater cost {2} less"), a value may be
                // covered when a smaller one isn't: every one is looked at. So can convoke,
                // improvise and delve, which help pay the total cost determined with X
                // (CR 702.51a, 702.126a, 702.66a; Chord of Calling's ruling: "first choose
                // the value for X ... Then you can tap creatures you control to help pay
                // that cost"): the mana counted is what they leave to pay.
                // Only the generic mana is counted: life may pay for the rest ({B/P}, CR
                // 107.4f; the feasibility check below judges whether it's paid).
                // The targets are chosen after X (CR 601.2b, 601.2c): a reduction that
                // depends on them counts for those that make the spell cheapest ("Spells
                // you cast that target a creature cost {2} less to cast").
                let avail = self.max_mana_available(p) as i64;
                let least = |g: &Game, n: i64| {
                    g.total_costs_with(p, id, &chars, opt, n as u32, &extra)
                        .into_iter()
                        .map(|mut c| {
                            crate::kw::payable_otherwise(g, p, id, &chars, &opt.method, &mut c);
                            c.mana.as_ref().map_or(0, |m| m.generic_amount()) as i64
                        })
                        .min()
                        .unwrap_or(0)
                };
                announcing.undecided(self, |g| {
                    (avail + 1..=avail + 64)
                        .rev()
                        .find(|n| g.with_spell_x(id, *n, |g| least(g, *n)) <= avail)
                        .unwrap_or(avail)
                })
            } else {
                let mut parts: Vec<&CostPart> = extra.parts.iter().collect();
                if let Some(c) = &opt.alt_cost {
                    parts.extend(c.parts.iter());
                }
                if let Some(c) = &opt.extra_cost {
                    parts.extend(c.parts.iter());
                }
                for a in &chars.abilities {
                    if let AbilityKind::Static(StaticAbility {
                        effect:
                            StaticEffect::CostModifier(CostModifier {
                                applies_to: CostTarget::ThisSpell,
                                change: CostChange::AdditionalCost(c),
                                ..
                            }),
                        ..
                    }) = &a.kind
                    {
                        parts.extend(c.parts.iter());
                    }
                }
                self.x_bound_of_parts(p, &parts, x_cap)
            };
            // "Sacrifice a creature with power X or greater" (casualty X): X can be at
            // most the greatest power among the creatures to sacrifice, and if no mana is
            // paid for X, that's the only bound.
            if extra.parts.iter().any(
                |c| matches!(c, CostPart::Sacrifice { filter, .. } if filter_mentions_x(filter)),
            ) {
                let power = self
                    .battlefield
                    .iter()
                    .filter(|o| self.obj(**o).controller == p && self.obj(**o).is_creature())
                    .map(|o| self.obj(*o).power() as i64)
                    .max()
                    .unwrap_or(0);
                max = if mana_x { max.min(power) } else { power };
            }
            // An alternative cost that uses an object described with X ("exile a blue
            // card with mana value X from your hand", CR 107.3a): X must be a value it
            // can be paid with, at most the mana available if mana is paid for X too.
            let x_values = opt
                .alt_cost
                .as_ref()
                .and_then(|c| crate::x_cost_filters::payable_x_values(self, p, Some(id), c));
            if let (Some(vals), Some(c)) = (&x_values, &opt.alt_cost) {
                let bound = vals.iter().copied().max().unwrap_or(0);
                max = if c.mana.as_ref().is_some_and(|m| m.has_x()) {
                    max.min(bound)
                } else {
                    bound
                };
            }
            if let Some(cap) = x_cap {
                max = max.min(cap);
            }
            // The greatest X the spell could be cast with: its total cost, the parts that use
            // X included, could be paid, it would have enough legal targets, no effect
            // prohibits it as proposed, and those that let it be cast still do (CR 601.2b,
            // 601.2c, 601.2e, 601.2h, 601.6). Each value is judged with the spell having it as
            // its X: its mana value includes it (CR 202.3e), for the cost changes, prohibitions
            // and permissions that look at that (Reidane, God of the Worthy's "Noncreature
            // spells your opponents cast with mana value 4 or greater cost {2} more to cast";
            // Void Winnower's even mana values; Lurrus of the Dream-Den's "mana value 2 or
            // less"). A greater one isn't offered.
            // Last, whether some targets it could have leave a cost that could be paid, for a
            // cost that depends on them (`target_costs`).
            let body = self.proposed_body(id, &chars, opt);
            let mut ctx = Ctx::new(Some(id), p);
            ctx.cast = Some(cast_info.clone());
            // (Unless it's the targets, not chosen yet, that let it be cast as though it had
            // flash.)
            let flash_by_x = self.with_spell_x(id, x_min, still_as_though_flash);
            let feasible = |g: &mut Game, n: i64, tries: &mut u32| {
                let could_be = g.with_spell_x(id, n, |g| {
                    let alt_payable = match (&x_values, &opt.alt_cost) {
                        (Some(_), Some(c)) => {
                            crate::x_cost_filters::payable_with_x(g, p, Some(id), c, n)
                        }
                        _ => true,
                    };
                    alt_payable
                        && crate::default_x::spell_x_feasible(
                            g, p, id, &chars, opt, &extra, &cast_info, n,
                        )
                        && !g.proposed_cast_prohibited(p, card, id, n)
                        && still_permitted(g, n)
                        && (!flash_by_x || still_as_though_flash(g))
                });
                could_be && announcing.targets_payable_with_x(g, &extra, &body, &ctx, n, tries)
            };
            let mut tries = 4 * crate::target_costs::TRIES;
            let greatest = announcing.undecided(self, |g| {
                let mut values = (x_min..=max).rev().filter(|n| x_ok(*n));
                values.find(|n| feasible(g, *n, &mut tries))
            });
            if let Some(n) = greatest {
                max = n;
            }
            // (A value the alternative cost can't be paid with isn't a legal choice, nor is
            // one the spell's text forbids: "X can't be 0", CR 107.3a.)
            // The differential harness's record (`costs_export.rs`; off unless enabled).
            crate::costs_export::x_offered(crate::costs_export::XFor::Spell(id), x_min, max);
            if crate::costs_export::recording() {
                let n = max + 1;
                let permitted = self.with_spell_x(id, n, |g| {
                    still_permitted(g, n) && (!flash_by_x || still_as_though_flash(g))
                });
                let allowed = x_ok(n) && x_cap.is_none_or(|c| n <= c) && permitted;
                announcing.undecided(self, |g| {
                    crate::costs_export::x_next_spell(
                        g, p, card, id, &chars, opt, &extra, &cast_info, n, allowed,
                    );
                    let mut tries = 4 * crate::target_costs::TRIES;
                    crate::costs_export::x_next_targets(|| {
                        let ok = announcing
                            .targets_payable_with_x(g, &extra, &body, &ctx, n, &mut tries);
                        (tries > 0).then_some(ok)
                    });
                });
            }
            let answer = self.ask(
                p,
                Decision::ChooseX {
                    source: id,
                    min: x_min,
                    max,
                },
            );
            let payable = |n: i64| match (&x_values, &opt.alt_cost) {
                (Some(_), Some(c)) => {
                    crate::x_cost_filters::payable_with_x(self, p, Some(id), c, n)
                }
                _ => true,
            };
            x = match answer {
                // More than any game could pay (CR 601.2h): the casting is reversed (734.1).
                Answer::Number(n) if n > crate::mana::MAX_X => {
                    return Err(Illegal("X is more than could be paid".into()));
                }
                Answer::Number(n)
                    if n >= x_min && x_cap.is_none_or(|c| n <= c) && payable(n) && x_ok(n) =>
                {
                    n
                }
                // Otherwise the greatest value it could be cast with if its controller makes no
                // choice about paying either. (Those offered count mana that can't be spent on
                // the spell, what an opponent could pay for it, CR 702.132a, and a creature that
                // makes mana as one to convoke it too: register `castability-is-optimistic`.)
                _ => {
                    let paid = |g: &mut Game, n: i64| {
                        g.with_spell_x(id, n, |g| {
                            g.spendable_with_x(p, id, &chars, opt, &extra, n as u32)
                        })
                    };
                    let mut tries = 4 * crate::target_costs::TRIES;
                    let mut legal = |g: &mut Game, n: i64| x_ok(n) && feasible(g, n, &mut tries);
                    let mut greatest_paid = |g: &mut Game| {
                        crate::default_x::greatest_paid(g, p, id, x_min..=max, paid, &mut legal)
                    };
                    let assist = chars.has_keyword(KeywordKind::Assist);
                    let paid = announcing.undecided(self, |g| {
                        let own = greatest_paid(g);
                        if own.is_some() || !assist {
                            return own;
                        }
                        // (None without another player's help.)
                        crate::kw::assist::counting_on_help(g, greatest_paid)
                    });
                    paid.or(greatest).unwrap_or(max.max(x_min))
                }
            };
        }
        // CR 107.3a, 107.3b: "X can't be 0" leaves no legal value for an X that must be 0
        // (the spell is cast without paying a cost that includes it).
        if (x < x_min || x_cap.is_some_and(|c| x > c) || !x_ok(x))
            && (base_cost_has_x || chars.mana_cost.as_ref().is_some_and(|m| m.has_x()))
        {
            return Err(Illegal("no legal value of X".into()));
        }
        // The spell's cast info records X only if a value was chosen for one of its costs:
        // that's the X its permanent's enters abilities use (CR 107.3m).
        cast_info.x = base_cost_has_x.then_some(x as i32);
        if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
            si.x = Some(x as i32);
            si.cast = cast_info.clone();
        }
        // CR 601.2b: how each Phyrexian symbol of the cost will be paid is announced now (in
        // the order the total cost has them, `total_cost_reduced`).
        let mut announced = match &opt.alt_cost {
            Some(c) => c.mana.clone(),
            None => chars.mana_cost.clone(),
        }
        .unwrap_or_default();
        for m in [
            &opt.extra_cost.as_ref().and_then(|c| c.mana.clone()),
            &extra.mana,
        ]
        .into_iter()
        .flatten()
        {
            announced.add(m);
        }
        crate::cost_rules::announce_phyrexian(self, p, id, &announced);
        // So is the half each hybrid symbol will be paid with, where a cost reduction makes
        // it matter (the targets those can depend on aren't chosen yet).
        let announce_halves = |g: &mut Game, targets_chosen: bool, extra: &Cost| {
            crate::hybrid_halves::announce(g, p, id, |g| {
                let x = x as u32;
                let costs = |g: &mut Game| {
                    g.total_cost_reduced(p, id, Some(id), &chars, opt, x, extra, true)
                };
                if targets_chosen {
                    costs(g)
                } else {
                    announcing.undecided(g, costs)
                }
            });
        };
        announce_halves(self, false, &extra);

        // 601.2c–d: modes and targets.
        let body = self.proposed_body(id, &chars, opt);
        let mut ctx = Ctx::new(Some(id), p);
        ctx.x = x as i32;
        ctx.cast = Some(cast_info.clone());
        let costs = Some(Paying::Spell(&announcing, &extra));
        if !self.choose_payable_modes_and_targets(id, &body, &mut ctx, costs) {
            return Err(Illegal("no legal targets / modes".into()));
        }

        // 601.2e: the game checks whether the proposed spell can legally be cast.
        let proposed = self.obj(id).chars.clone();
        if self.proposed_cast_prohibited(p, card, id, x)
            || !crate::combat::spell_cast_restrictions_ok(self, p, id, &proposed)
        {
            return Err(Illegal("the proposed spell can't be cast".into()));
        }
        if !still_as_though_flash(self) {
            return Err(Illegal(
                "the proposed spell can't be cast as though it had flash".into(),
            ));
        }
        // The permission it's cast with must allow the spell as proposed (CR 601.6): "a
        // permanent spell with mana value 2 or less" with the value chosen for X.
        if !still_permitted(self, x) {
            return Err(Illegal(
                "the permission doesn't allow the proposed spell".into(),
            ));
        }

        // 601.2f: total cost. The player chooses halves of hybrid symbols by which the
        // cost is reduced (CR 118.7e).
        crate::cost_rules::choose_reduction_halves(self, p, id);
        // Mode costs (spree, etc.) are additional costs too.
        if let (Some(modal), Some(si)) = (&body.modal, self.obj(id).stack.as_deref()) {
            for cm in &si.chosen {
                if let Some(m) = cm.mode {
                    if let Some(c) = &modal.modes[m].cost {
                        add_cost(&mut extra, c);
                    }
                }
            }
        }
        // (A half that matters only now that the targets are chosen.)
        announce_halves(self, true, &extra);
        crate::costs_export::begin_total();
        let ways = self
            .total_cost_reduced(p, id, Some(id), &chars, opt, x as u32, &extra, true)
            .ways;
        crate::costs_export::end_total();
        // 601.2g–h: how the mana is spent, `x_left` of it on X.
        let spend = |g: &Game, x_left: u32| g.spell_spend(p, id, &chars, opt, &extra, x_left);
        // Whether a total cost could be paid, once the minimum total cost has raised it.
        let raised =
            |g: &Game, c: &Cost| g.raised_to_minimum_total(p, id, &chars, opt, x as u32, c);
        // (`spendable` below looks at what may be spent on X.)
        let as_announced = spell_cost_ctx(p, id, x as u32);
        let payable = |g: &Game, c: &Cost| {
            g.total_cost_payable_as(id, &chars, opt, (c.clone(), 0), &as_announced)
        };
        // The halves left to the automatic payment are settled now: those of the first total
        // cost that can be paid, by default if it can be, or with another player's help.
        let pays = |g: &Game, w: &HalfWay| {
            raised(g, &w.cost)
                .into_iter()
                .any(|c| g.total_spendable(p, id, &chars, opt, &extra, c, w.x_left, &ctx))
        };
        let by_default = |w: &HalfWay| pays(self, w);
        let helped = |w: &HalfWay| {
            chars.has_keyword(KeywordKind::Assist) && {
                let mut g = crate::mana_abilities::looking_ahead(self);
                crate::kw::assist::counting_on_help(&mut g, |g| pays(g, w))
            }
        };
        let spendable = |w: &HalfWay| {
            raised(self, &w.cost).into_iter().any(|c| {
                let announced = crate::cost_rules::as_announced(self, id, c.clone());
                let rest = self.with_other_ways_of_paying(p, id, &chars, opt, announced);
                let spend = SpendContext {
                    mana_paid_otherwise: rest.1,
                    ..spend(self, w.x_left)
                };
                payable(self, &c) && self.mana_payable(p, &rest.0, Some(id), &spend, &ctx)
            })
        };
        let roughly = |w: &HalfWay| raised(self, &w.cost).iter().any(|c| payable(self, c));
        let checks: [&dyn Fn(&HalfWay) -> bool; 4] = [&by_default, &helped, &spendable, &roughly];
        let totals = crate::hybrid_halves::settle(ways, &checks);
        let (mut total, x_left) =
            crate::activation_costs::choose_total(self, p, Some(id), totals, raised, payable);
        if let Some(m) = total.mana.as_mut() {
            *m = m.with_x(x as u32);
        }
        // The differential harness's record: the total cost whatever halves were announced.
        let mut open_total = crate::costs_export::recording().then(|| {
            let g = &*self;
            let r = g.total_cost_reduced(p, id, None, &chars, opt, x as u32, &extra, false);
            r.ways.into_iter().map(|w| w.cost).collect::<Vec<_>>()
        });
        // CR 118.14: mana of any type may be spent to cast it; or mana as though it were
        // mana of any color, as the permission it's cast with allows (CR 609.4b).
        crate::cost_rules::spend_any_type(self, p, id, &mut total);
        crate::permissions::spend_terms(self, p, opt.permission.as_ref(), &mut total);
        // Permissions the player may choose to use for this spell (CR 609.4b).
        let mana_cost = opt
            .alt_cost
            .is_none()
            .then_some(chars.mana_cost.clone())
            .flatten();
        crate::cast_rules::use_spend_permission(self, p, id, mana_cost.as_ref(), &mut total);
        if let Some(open) = open_total.as_mut() {
            for c in open.iter_mut() {
                crate::cost_rules::spend_any_type(self, p, id, c);
                crate::permissions::spend_terms(self, p, opt.permission.as_ref(), c);
            }
            crate::costs_export::total_open(open);
        }
        // CR 118.13a: how symbols that can be paid in more than one way will be paid.
        let with_life =
            crate::cost_rules::choose_payment_ways_for(self, p, Some(id), Some(id), &mut total);
        // CR 601.2f: a minimum total cost (Trinisphere) applies after the increases and
        // reductions, to the mana announced (the ways of paying are announced before the
        // total cost is determined, CR 118.13a).
        let min = crate::cast_rules::minimum_spell_cost(
            self,
            p,
            id,
            &chars,
            matches!(opt.method, CastMethod::FaceDown(_)),
        );
        // (The generic mana of a waterbend cost is part of the total cost, CR 701.67b.)
        let waterbend = crate::kwa::bending::waterbend_generic(self, &total, &ctx);
        crate::cast_rules::apply_minimum(
            self,
            id,
            min.saturating_sub(with_life.mana + waterbend),
            &mut total,
            |g, total| {
                let mut c = total.clone();
                crate::kw::payable_otherwise(g, p, id, &chars, &opt.method, &mut c);
                let spend = SpendContext {
                    mana_paid_otherwise: c.mana != total.mana,
                    life_announced: with_life.life,
                    life_permitted: with_life.mana > 0,
                    ..spend(g, x_left)
                };
                let otherwise = spend.mana_paid_otherwise;
                g.can_pay_spell_cost_with_terms(&c, id, &chars, opt, None, otherwise, &as_announced)
                    && g.mana_payable(p, &c, Some(id), &spend, &ctx)
            },
        );
        // The differential harness's record (`costs_export.rs`; off unless enabled).
        crate::costs_export::cast_determined(self, p, id, opt, &chars, x, &extra, &total);
        let total = (total, with_life);
        let paid = self.pay_for_spell(p, id, &chars, opt, &extra, total, x_left, &ctx)?;
        // Abilities granted depending on the mana spent (CR 601.2i, 611.3a).
        crate::next_spell::grant_after_payment(self, id);
        if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
            // With any mana another player already spent on it (assist, CR 702.132a).
            si.cast.mana_spent.extend(paid.mana_spent.iter().cloned());
            si.cast.cost_objects = paid.objects.clone();
            si.cast.life_paid += paid.life;
        }
        // "The sacrificed creature" (resolution reads the spell's saved context).
        if !paid.sacrificed.is_empty() {
            self.saved_ctx.entry(id).or_default().vars.insert(
                vars::SACRIFICED,
                paid.sacrificed.iter().map(|o| Entity::Object(*o)).collect(),
            );
        }
        // CR 400.7j: "the exiled card" — what the cost moved to a public zone.
        let mut moved = std::collections::BTreeMap::new();
        crate::zones::record_cost_moved(self, &paid, &mut moved);
        if !moved.is_empty() {
            self.saved_ctx.entry(id).or_default().vars.extend(moved);
        }
        // Amounts to divide that the costs set (CR 601.2d, 601.2h).
        self.divide_after_costs(id)?;
        // CR 700.14: the player expends N for each N reached by this payment.
        let spent = paid.mana_spent.len() as u32;
        if spent > 0 {
            let total = self.history.spell_mana_spent.entry(p).or_insert(0);
            let before = *total;
            *total += spent;
            for n in before + 1..=before + spent {
                self.emit(Event::Custom {
                    name: "expend".into(),
                    player: Some(p),
                    obj: None,
                    amount: n as i32,
                });
            }
        }
        if matches!(from, Zone::Command) && self.obj(id).is_commander {
            let key = crate::kw::partner::commander_key(self, id);
            *self.players[p.idx()]
                .commander_casts
                .entry(key)
                .or_insert(0) += 1;
            // "For each time you've cast your commander from the command zone" statics
            // change as it becomes cast (CR 611.3a).
            self.dirty = true;
        }
        // 601.2i: the spell becomes cast. A prepared permanent whose prepare-spell copy
        // this is loses the designation now (CR 723.3c).
        if from == Zone::Exile && self.obj(card).kind == ObjKind::CardCopy {
            crate::designations::prepare_spell_cast(self, card, id);
            crate::designations::prepared_copy_left_exile(self, card);
        }
        crate::next_spell::recheck_static_cast_grants(self, id);
        self.log(|g| format!("{p} casts {}", g.describe(id)));
        crate::structure::record_cast(self, id);
        self.emit(Event::SpellCast {
            spell: id,
            player: p,
            from: from_kind,
        });
        self.flush_events();
        Ok(id)
    }

    /// Pays `total`, the total cost of the spell `id` cast with `opt` and the additional costs
    /// `extra` (with what's paid with life for its symbols), `x_left` of its generic mana being
    /// for X (CR 601.2g–h): convoke and the like pay their part of it, and mana abilities are
    /// activated for the rest.
    #[allow(clippy::too_many_arguments)]
    fn pay_for_spell(
        &mut self,
        p: PlayerId,
        id: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        (mut total, with_life): (Cost, crate::cost_rules::PaidWithLife),
        x_left: u32,
        ctx: &Ctx,
    ) -> Result<PaidCost, Illegal> {
        // A {2/W} left to the automatic payment is paid with {2} if convoke, improvise, delve or
        // assist must pay some of that, and if the spell has several of those, they pay in an
        // order that leaves a rest that can be paid.
        let generic = |c: &Cost| c.mana.as_ref().map_or(0, |m| m.generic_amount());
        let before = generic(&total);
        let how = crate::kw::settle_payment(self, p, id, &mut total, |g, c, by, strictly| {
            let x_left = crate::payment_rules::x_left(x_left, before, generic(c));
            let spend = strictly.then(|| SpendContext {
                life_announced: with_life.life,
                life_permitted: with_life.mana > 0,
                ..g.spell_spend(p, id, chars, opt, extra, x_left)
            });
            let x = ctx.x.max(0) as u32;
            g.rest_payable(p, id, chars, opt, x, c, by, spend, ctx)
        });
        // CR 702.51a–b: once the total cost is determined, keywords such as convoke may
        // pay part of it other than with mana (the X part first, as for reductions).
        // (Delve may exile what a mana ability sacrifices, CR 601.2g–h: what those activated
        // for it tap is tapped for mana, not to pay for the spell.)
        crate::kw::activate_mana_abilities_first(self, p, id, &total);
        let before = generic(&total);
        let untapped: Vec<ObjectId> = self
            .battlefield
            .iter()
            .copied()
            .filter(|o| !self.obj(*o).tapped)
            .collect();
        // Paying its cost, the spell causes what the payment does (`Game::event_cause`).
        let outer = self.perform(Some(crate::event_causes::Performing {
            obj: Some(id),
            by: Some(p),
            paying: true,
        }));
        let whole = total.mana.clone();
        let relied_on = crate::kw::pay_mana_otherwise(self, p, id, &how, &mut total);
        self.perform(outer);
        if let Err(e) = &relied_on {
            crate::costs_export::paid(self, Err(&e.0), &[]);
        }
        let relied_on = relied_on?;
        // What convoke, improvise and the like tapped (CR 702.51a, 702.126a).
        let paid_otherwise: Vec<ObjectId> = untapped
            .into_iter()
            .filter(|o| self.is_in_zone(*o, Zone::Battlefield) && self.obj(*o).tapped)
            .collect();
        let x_left = x_left.saturating_sub(before.saturating_sub(generic(&total)));
        // 601.2g–h: activate mana abilities and pay.
        let spend = SpendContext {
            life_announced: with_life.life,
            life_permitted: with_life.mana > 0,
            ..self.spell_spend(p, id, chars, opt, extra, x_left)
        };
        let mut ctx = ctx.clone();
        ctx.cost_of = Some(crate::rule_statics::payment::CostOf::Spell);
        // CR 601.2g–h: mana abilities are activated before the total cost is paid, so a
        // creature sacrificed for mana (Wild Cantor) isn't there to be tapped for convoke:
        // the automatic payment doesn't plan those mana abilities (`Game::paid_otherwise`),
        // and a payment that removed such a permanent anyway (sacrificing it to another
        // permanent's mana ability) can't be made (`Game::pay_total_cost`). The spell's own
        // costs may still sacrifice it: those are paid together with the tapping (CR 601.2h).
        // A spell cast "if able" during a resolution: activating mana abilities for it is
        // still the player's choice (CR 601.2g).
        if !crate::cost_rules::agrees_to_activate_mana_abilities(self, p, id, &total, &spend) {
            crate::costs_export::paid(self, Err("declined mana abilities"), &paid_otherwise);
            return Err(Illegal(crate::cost_rules::DECLINED_MANA_ABILITIES.into()));
        }
        // The spell must still have the keywords that paid part of its cost.
        let spend = SpendContext {
            cost_needs: crate::next_spell::cast_grant_needs(self, p, id, chars, &relied_on),
            relied_on,
            mana_paid_otherwise: total.mana != whole,
            ..spend
        };
        let prev_otherwise = std::mem::replace(&mut self.paid_otherwise, paid_otherwise.clone());
        let outer = self.perform(Some(crate::event_causes::Performing {
            obj: Some(id),
            by: Some(p),
            paying: true,
        }));
        let paid = self.pay_total_cost(p, &total, Some(id), &spend, &ctx);
        self.perform(outer);
        self.paid_otherwise = prev_otherwise;
        crate::costs_export::paid(
            self,
            paid.as_ref().map_err(|e| e.0.as_str()),
            &paid_otherwise,
        );
        paid
    }

    /// Mana cost (or alternative cost) plus cost modifiers (CR 601.2f). Does not include
    /// optional additional costs chosen during casting.
    pub fn base_total_costs(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        x: u32,
    ) -> Vec<Cost> {
        self.total_costs_with(p, card, chars, opt, x, &Cost::free())
    }

    /// The total cost (CR 601.2f): the mana cost or alternative cost, plus `extra` (the
    /// additional costs announced as the spell is cast, such as kicker and mode costs)
    /// and the other additional costs and cost increases, minus the cost reductions, which
    /// apply after every increase. One cost, unless the way its hybrid or Phyrexian symbols
    /// are paid changes it, as a cost reduction applies (`hybrid_halves`) or a minimum total
    /// cost does (Trinisphere, [`crate::cast_rules::raised_to_minimum`]): then one for each
    /// way; the spell can be cast if any of them can be paid.
    pub fn total_costs_with(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        x: u32,
        extra: &Cost,
    ) -> Vec<Cost> {
        self.total_cost_ways(p, card, chars, opt, x, extra)
            .into_iter()
            .flat_map(|w| self.raised_to_minimum_total(p, card, chars, opt, x, &w.cost))
            .collect()
    }

    /// `cost`, a total cost of the spell `card`, with the minimum total cost that applies to
    /// it (Trinisphere), for each way of paying it depends on.
    pub(crate) fn raised_to_minimum_total(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        x: u32,
        cost: &Cost,
    ) -> Vec<Cost> {
        let min = crate::cast_rules::minimum_spell_cost(
            self,
            p,
            card,
            chars,
            matches!(opt.method, CastMethod::FaceDown(_)),
        );
        // The generic mana of a waterbend cost is part of the total cost (CR 701.67b).
        let mut ctx = Ctx::new(Some(card), p);
        ctx.x = x as i32;
        let waterbend = crate::kwa::bending::waterbend_generic(self, cost, &ctx);
        crate::cast_rules::raised_to_minimum(cost, min.saturating_sub(waterbend))
            .into_iter()
            .map(|(c, _)| c)
            .collect()
    }

    /// The total costs before a minimum total cost applies (that one depends on how the
    /// cost's symbols are paid, [`crate::cast_rules::apply_minimum`]): one for each way of
    /// paying its hybrid symbols the cost reductions make different, as far as the
    /// announcements for the spell `card` leave them open (`hybrid_halves`). With each, how
    /// much of its generic mana X (`x`) still represents once the reductions apply: a
    /// reduction may reduce the X part, and is applied there first ("Spend only black mana
    /// on X", see `payment_rules::x_left`).
    pub fn total_cost_ways(
        &self,
        p: PlayerId,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        x: u32,
        extra: &Cost,
    ) -> Vec<HalfWay> {
        self.total_cost_reduced(p, card, Some(card), chars, opt, x, extra, false)
            .ways
    }

    /// [`Self::total_cost_ways`], with the hybrid symbols paid as announced for `announced`
    /// (the spell, if any), and with `every_order` also the total costs the reductions give
    /// in other orders (CR 601.2f, see `CostChanges::totals`).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn total_cost_reduced(
        &self,
        p: PlayerId,
        card: ObjectId,
        announced: Option<ObjectId>,
        chars: &Characteristics,
        opt: &CastOption,
        x: u32,
        extra: &Cost,
        every_order: bool,
    ) -> crate::hybrid_halves::Reduced {
        let mut cost = match &opt.alt_cost {
            Some(c) => c.clone(),
            None => Cost {
                // CR 118.6: an object with no mana cost has an unpayable cost.
                mana: Some(
                    chars
                        .mana_cost
                        .clone()
                        .unwrap_or_else(crate::cost_rules::unpayable),
                ),
                parts: vec![],
            },
        };
        // Additional costs required by the casting method (e.g. CR 601.3c).
        if let Some(e) = &opt.extra_cost {
            add_cost(&mut cost, e);
        }
        // Additional costs announced as it's cast (CR 601.2b).
        add_cost(&mut cost, extra);
        // CR 903.8: the commander tax (each commander separately, CR 702.124d).
        let tax = crate::kw::partner::commander_tax(self, p, card);
        if tax > 0 {
            if let Some(life) = crate::game_rules::commander_tax_in_life(self, card) {
                // "Rather than pay {2} for each previous time ..., pay 2 life that many
                // times.": one payment of the total (register
                // `commander-tax-in-life-one-payment`).
                let total = life.saturating_mul(tax / 2);
                let total = i32::try_from(total).unwrap_or(i32::MAX);
                add_cost(
                    &mut cost,
                    &Cost {
                        mana: None,
                        parts: vec![CostPart::PayLife(Value::Const(total))],
                    },
                );
            } else {
                add_cost(&mut cost, &Cost::mana(ManaCost::generic(tax)));
            }
        }
        // "A spell cast this way costs {2} more to cast": an increase that comes with the
        // permission it's cast with.
        let more = match &opt.permission {
            Some(c) => {
                // "if you pay {1} more to cast it for each other creature card in your
                // graveyard" (counted as the cost is determined).
                let each = c.terms.cost_increase_each.as_ref().map_or(0, |v| {
                    let ctx = Ctx::new(c.source, p);
                    self.eval_value(v, &ctx).max(0) as u32
                });
                // "If that spell doesn't target a creature you control, it costs {8} more
                // to cast this way" (its targets are chosen by now, CR 601.2c, unless it's
                // only being judged whether it could be paid for).
                let unless = c
                    .terms
                    .cost_increase_unless_targets
                    .as_ref()
                    .map_or(0, |(n, f)| {
                        let ctx = Ctx::new(c.source, p);
                        let targets = Filter::Targets(Box::new(f.clone()));
                        if crate::spell_costs::undecided(self, card)
                            || self.matches(card, &targets, &ctx)
                        {
                            0
                        } else {
                            *n
                        }
                    });
                c.terms.cost_increase + each + unless
            }
            None => crate::kw::play_permission_terms::cost_increase(self, card),
        };
        if more > 0 {
            add_cost(&mut cost, &Cost::mana(ManaCost::generic(more)));
        }
        // X has its announced value before cost reductions apply (CR 601.2f, 107.3b).
        // The generic mana the X symbols represent ({X}{X}: twice X).
        let x_part = cost.mana.as_ref().map_or(0, |m| m.x_amount(x));
        if let Some(m) = cost.mana.as_mut() {
            *m = m.with_x(x);
        }
        // An {X} the text defines ("You may pay {X} rather than pay the mana cost for
        // Samurai spells you cast, where X is that spell's mana value"): that much generic
        // mana, which the reductions apply to too (CR 107.3c, 601.2f).
        if crate::defined_x_costs::has_defined_x(&cost) {
            cost = crate::defined_x_costs::fold(self, &cost, &Ctx::new(Some(card), p)).0;
        }
        // CR 601.2f: increases apply as they're found, reductions after all of them.
        let mut changes = crate::activation_costs::CostChanges::default();
        // Own additional costs ("As an additional cost to cast this spell, ...").
        for a in &chars.abilities {
            if let AbilityKind::Static(s) = &a.kind {
                if let StaticEffect::CostModifier(cm) = &s.effect {
                    if let CostTarget::ThisSpell = cm.applies_to {
                        let mut ctx = Ctx::new(Some(card), p);
                        // A card considered for casting counts as on the stack already
                        // (CR 601.2a): not among the cards of its zone.
                        if self.obj(card).zone != Zone::Stack {
                            ctx.casting_card = Some(card);
                        }
                        crate::kw::spell_cost_grammar::assume_repeats(&mut ctx, opt);
                        // "This spell costs {2} less to cast if ..." (CR 601.2f).
                        if !crate::spell_costs::own_change_applies(self, card, chars, s, cm, &ctx) {
                            continue;
                        }
                        match &cm.change {
                            // A repeated part ("{1}{G} more for each target beyond the
                            // first") is part of the total before reductions apply.
                            CostChange::AdditionalCost(c) => {
                                let c = crate::kw::cumulative_upkeep::expand_repeated(
                                    self,
                                    &crate::cost_sets::unannounced_repeats_left_out(
                                        self,
                                        card,
                                        &crate::spell_costs::with_evidence_of_targets(
                                            self, card, c,
                                        ),
                                        &ctx,
                                    ),
                                    &ctx,
                                );
                                crate::costs_export::own_additional(&c);
                                add_cost(&mut cost, &c)
                            }
                            // Alternative and optional costs are announced as the spell
                            // is cast (see `cost_choices`).
                            other => {
                                changes.add(self, &mut cost, other, &ctx);
                            }
                        }
                    }
                }
            }
        }
        // (With the X considered, which counts for the mana value of the spell the card would
        // be, CR 202.3e: "with mana value 4 or greater".)
        let proposed = proposed_with_x(chars, x);
        // Static cost modifiers from other permanents: increases first, then reductions.
        for (src, ctl, cm) in &self.statics.cost_modifiers {
            let mut ctx = Ctx::new(Some(*src), *ctl);
            if self.obj(card).zone != Zone::Stack {
                ctx.casting_card = Some(card);
            }
            // "it" is the spell and "that player" its caster (see `kw/spell_cost_grammar`).
            ctx.event = Some(crate::object::EventInfo {
                object: Some(card),
                spell: Some(card),
                player: Some(p),
                ..Default::default()
            });
            // (A card being considered for casting is judged as the spell it would be: with
            // the characteristics of the face, half or way it would be cast, CR 601.3e,
            // 702.103b. A spell being cast has those already.)
            let applies = match &cm.applies_to {
                CostTarget::Spells(f) => {
                    self.player_rel_matches(cm.who, p, &ctx)
                        && if self.obj(card).zone == Zone::Stack {
                            crate::spell_costs::spells_change_applies(
                                self, card, f, &cm.change, &ctx,
                            )
                        } else {
                            crate::spell_costs::spells_change_applies_as(
                                self,
                                card,
                                &proposed,
                                &opt.method,
                                f,
                                &cm.change,
                                &ctx,
                            )
                        }
                }
                _ => false,
            };
            if applies {
                crate::kw::cost_modifier_values::note_undecided_targets(
                    self,
                    card,
                    chars,
                    &opt.method,
                    &cm.change,
                    &mut ctx,
                );
                changes.add(self, &mut cost, &cm.change, &ctx);
            }
        }
        // "Dash costs you pay cost {2} less": the cost increases are part of the
        // alternative cost the spell is cast for (CR 118.9d), so the reduction comes off
        // after them, as the total cost's other reductions do (`kw::set_alternative_keyword_cost`).
        if opt.alt_cost.is_some() && opt.alt_cost_reduction > 0 {
            changes
                .reductions
                .push(crate::activation_costs::Reduction::Generic(
                    opt.alt_cost_reduction,
                ));
        }
        // "Spells you cast this way cost {2} less to cast": a reduction that comes with the
        // permission it's cast with.
        // So does one an effect casting the spell as it resolves gives ("That copy costs
        // {2} less to cast").
        let during_resolution = if opt.any_time {
            self.resolution_cost_reduction
        } else {
            0
        };
        if let Some(n) = Some(
            opt.permission
                .as_ref()
                .map_or(0, |c| c.terms.cost_reduction)
                + during_resolution,
        )
        .filter(|n| *n > 0)
        {
            changes
                .reductions
                .push(crate::activation_costs::Reduction::Generic(n));
        }
        // That of "waterbend {X}" is part of the total cost too (CR 701.67b; X = 0 is left as
        // it's written, for what asks whether the cost has one).
        if x > 0 {
            cost = crate::kwa::bending::with_waterbend_x(cost, x);
        }
        let generic = |c: &Cost| c.mana.as_ref().map_or(0, |m| m.generic_amount());
        // A Phyrexian symbol announced to be paid with 2 life isn't mana to reduce, and a
        // hybrid one announced as a color is mana of that color (CR 601.2b, 601.2f).
        let held = crate::cost_rules::hold_announced(self, card, &mut cost);
        let half = |i: usize, cur: &ManaCost, s: ManaSymbol| {
            crate::cost_rules::chosen_half(self, card, i, cur, s)
        };
        let finish = |before: u32, mut cost: Cost| {
            crate::keyword_impls::cost_reductions_from_keywords(
                self, p, card, chars, opt, &mut cost, x,
            );
            if let Some(h) = held.clone() {
                h.put_back(&mut cost);
            }
            let x_left = crate::payment_rules::x_left(x_part, before, generic(&cost));
            // Changes applied after all others.
            crate::kw::global_spell_cost(self, p, card, &mut cost);
            (cost, x_left)
        };
        crate::hybrid_halves::reduced(self, announced, &cost, &|cost| {
            let reduced = if every_order {
                changes.totals(cost, half)
            } else {
                vec![changes.least(cost, half)]
            };
            let before = generic(cost);
            // (The harness captures the keywords' reductions once.)
            let mut reduced = reduced.into_iter();
            let least = reduced.next().map(|c| finish(before, c));
            let others = crate::costs_export::uncaptured(|| {
                reduced.map(|c| finish(before, c)).collect::<Vec<_>>()
            });
            least.into_iter().chain(others).collect()
        })
    }

    // ------------------------------------------------------------------
    // Activated abilities (CR 602)
    // ------------------------------------------------------------------

    /// Activated abilities the player may activate now: (source, ability). None for a
    /// player id the game doesn't have.
    pub fn activatable_abilities(&mut self, p: PlayerId) -> Vec<(ObjectId, Ability)> {
        if p.idx() >= self.players.len() {
            return vec![];
        }
        let mut out = Vec::new();
        for id in self.live_objects() {
            let o = self.obj(id);
            for a in o.chars.abilities.clone() {
                let AbilityKind::Activated(act) = &a.kind else {
                    continue;
                };
                if self.can_activate(p, id, &a, act) {
                    out.push((id, a.clone()));
                }
            }
        }
        out
    }

    /// Whether it's the turn and step an ability `p` activates may be activated in ("Activate
    /// only during your turn", "only during combat", CR 602.5b). Not whether a sorcery or an
    /// instant could be cast (CR 602.5d-e).
    pub(crate) fn is_activation_turn_and_step(
        &self,
        p: PlayerId,
        timing: ActivationTiming,
    ) -> bool {
        match timing {
            ActivationTiming::Instant | ActivationTiming::Sorcery | ActivationTiming::AsInstant => {
                true
            }
            ActivationTiming::YourUpkeep => {
                self.is_active_player(p) && self.turn.step == crate::turn::Step::Upkeep
            }
            ActivationTiming::Combat => self.turn.step.is_combat(),
            ActivationTiming::YourTurn => self.is_active_player(p),
            ActivationTiming::OpponentsTurn => self.is_opponents_turn(p),
            // CR 506.8, 506.8g: combat timing windows.
            ActivationTiming::CombatWindow(t) => crate::combat::combat_timing_ok(self, t),
            // CR 506.8b, 506.8d–e, 506.8g: "only before blockers are declared".
            ActivationTiming::BeforeBlockers => crate::combat::combat_timing_ok(
                self,
                CombatTiming {
                    point: CombatPoint::BlockersDeclared,
                    after: false,
                    during_combat: false,
                },
            ),
        }
    }

    pub fn can_activate(
        &self,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        act: &ActivatedAbility,
    ) -> bool {
        // CR 602.2, 605.3a: abilities are activated by a player with priority; mana
        // abilities also while a mana payment is being made (casting, activating, or an
        // effect asking for a payment).
        (self.has_priority(p) || (act.is_mana_ability && self.mana_hint.is_some()))
            && self.can_activate_when_told(p, src, a, act)
    }

    /// [`can_activate`](Self::can_activate), whoever has priority: whether `p` could activate
    /// the ability if an effect told them to (CR 605.3a).
    pub(crate) fn can_activate_when_told(
        &self,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        act: &ActivatedAbility,
    ) -> bool {
        let o = self.obj(src);
        if !self.ability_functions(o, act.zone, false) {
            return false;
        }
        // Who can activate (CR 602.2): the controller (or owner for cards in hidden zones).
        let who = match o.zone {
            Zone::Battlefield | Zone::Stack => o.controller,
            _ => o.owner,
        };
        // "Only the controller of the enchanted creature may activate this ability."
        if let Some(f) = &act.activator {
            if !self.player_filter_matches(f, p, &Ctx::new(Some(src), who)) {
                return false;
            }
        } else if who != p
            && !act.any_player
            && !act.only_opponents
            && !(act.is_mana_ability
                && o.zone == Zone::Battlefield
                && crate::cast_rules::may_activate_others_mana_ability(self, p, src, a))
        {
            return false;
        }
        // "Only your opponents may activate this ability" (CR 602.2).
        if act.only_opponents && !self.are_opponents(who, p) {
            return false;
        }
        // CR 801.6: not the abilities of an object outside the player's range of influence.
        if who != p && !crate::multiplayer::range::object_in_range(self, p, src) {
            return false;
        }
        // Timing (an effect may let it be activated any time its controller could cast an
        // instant, CR 602.5d, 606.3).
        let sorcery = act.timing == ActivationTiming::Sorcery || act.is_loyalty;
        if sorcery
            && !self.is_sorcery_timing(p)
            && !crate::activation_costs::instant_timing_allowed(self, p, src, a, act)
        {
            return false;
        }
        // CR 602.5e: "Activate only as an instant" — not in the middle of a payment.
        if act.timing == ActivationTiming::AsInstant
            && !crate::activation_costs::as_instant_ok(self, p)
        {
            return false;
        }
        if !self.is_activation_turn_and_step(p, act.timing) {
            return false;
        }
        // Loyalty abilities: once per turn per permanent (CR 606.3), unless an effect
        // allows more.
        if act.is_loyalty {
            if !crate::activation_costs::loyalty_activation_left(self, p, src, a, act) {
                return false;
            }
        }
        let used = crate::ability_origin::counted_as(a.uid);
        if let Some(max) = act.max_per_turn {
            if o.activations_this_turn.get(&used).copied().unwrap_or(0) >= max {
                return false;
            }
        }
        // "Activate no more times each turn than [value]" (CR 602.5b).
        if let Some(v) = &act.max_per_turn_value {
            let max = self.eval_value(v, &Ctx::new(Some(src), p));
            if o.activations_this_turn.get(&used).copied().unwrap_or(0) as i64 >= max {
                return false;
            }
        }
        // "Activate only once": over the object's existence (CR 400.7).
        if let Some(max) = act.max_total {
            if o.activations.get(&used).copied().unwrap_or(0) >= max {
                return false;
            }
        }
        // A condition on X ("X can't be 0", CR 107.3a) holds if it does for some value that
        // could be announced (CR 602.2b): the least such value, at which the cost must
        // then be payable.
        let mut least_x: Option<i32> = None;
        if let Some(c) = &act.condition {
            // The ability's own link: "exiled with ~" and the like refer to the abilities
            // linked to it (CR 607.2, 607.5; a copy's abilities have links of their own,
            // CR 707.7).
            let mut ctx = Ctx::new(Some(src), p);
            ctx.link = a.link;
            if !crate::defending_player::condition_holds(self, c, &ctx) {
                let has_x = act.cost.mana.as_ref().is_some_and(|m| m.has_x())
                    || act.cost.parts.iter().any(cost_part_has_x);
                // (More than the mana available would pay for: a reduction can cover it.)
                let max_x = crate::activation_costs::x_bound(self, p, act)
                    + o.counter(counters::LOYALTY) as i64;
                let max_x = max_x.max(MAX_PROPOSED_X as i64);
                least_x = has_x
                    .then(|| {
                        (1..=max_x as i32).find(|x| {
                            let mut ctx = ctx.clone();
                            ctx.x = *x;
                            ctx.x_defined = true;
                            self.eval_cond(c, &ctx)
                        })
                    })
                    .flatten();
                if least_x.is_none() {
                    return false;
                }
            }
        }
        if self.activation_prohibited(p, src, act.is_mana_ability)
            || !crate::kw::activation_allowed(self, p, src, a)
        {
            return false;
        }
        // Split second (CR 702.61b): only mana abilities.
        if self.split_second_on_stack() && !act.is_mana_ability {
            return false;
        }
        let with_x = |ctx: &Ctx, x: i32| {
            let mut c = ctx.clone();
            c.x = x;
            c.x_defined = true;
            c
        };
        let condition_holds = |c: &Ctx| {
            act.condition
                .as_ref()
                .is_none_or(|cond| self.eval_cond(cond, c))
        };
        // A modal ability needs as many modes that can be chosen as it must have (CR 700.2a).
        let targets =
            |c: &Ctx| crate::mode_players::ability_targets_possible(self, &act.body, c, src, a.uid);
        let mut ctx = Ctx::new(Some(src), p);
        ctx.link = a.link;
        ctx.activating = true;
        if let Some(x) = least_x {
            ctx = with_x(&ctx, x);
        }
        // CR 602.2b, 601.2b: the value of X is announced before targets are chosen, so targets
        // that depend on X ("target creature card with mana value X") are possible if they
        // are for some value the player could choose, with which the cost must then be
        // payable. A cost that uses an object described with X ("Discard a card with mana
        // value X") is payable only with some values, 0 being like any other.
        let described = crate::x_cost_filters::has_x_filter(&act.cost);
        let one_x_for_all = described || !targets(&ctx);
        if one_x_for_all
            && !act.cost.mana.as_ref().is_some_and(|m| m.has_x())
            && !act.cost.parts.iter().any(cost_part_has_x)
        {
            return false;
        }
        let x = least_x.unwrap_or(0);
        let mut pay_ctx = Ctx::new(Some(src), p);
        pay_ctx.link = a.link;
        pay_ctx.cost_of = Some(if act.is_mana_ability {
            crate::rule_statics::payment::CostOf::ManaAbility
        } else {
            crate::rule_statics::payment::CostOf::Ability
        });
        if least_x.is_some() {
            pay_ctx = with_x(&pay_ctx, x);
        }
        pay_ctx.ability_uid = a.uid;
        let chars = o.chars.clone();
        let payable_at = |x: i32, pay_ctx: &Ctx| {
            let costs = self.ability_total_costs_with(p, src, a, act, None, x as u32, None);
            self.activation_payable(p, src, a, &chars, costs, None, pay_ctx)
                // CR 118.9: or an alternative cost it could be activated for.
                || crate::activation_costs::alternative_costs(self, p, src, a, act)
                    .iter()
                    .any(|(_, alt)| {
                        self.ability_total_costs_with(p, src, a, act, None, x as u32, Some(alt))
                            .iter()
                            .any(|c| {
                                self.can_pay_cost_optimistic_in(p, c, Some(src), &chars, pay_ctx)
                            })
                    })
        };
        let payable_with_x = |x: i32| {
            let c = with_x(&pay_ctx, x);
            condition_holds(&c) && payable_at(x, &c)
        };
        if one_x_for_all {
            let bound = crate::activation_costs::x_bound(self, p, act)
                + o.counter(counters::LOYALTY) as i64;
            let bound = bound.max(MAX_PROPOSED_X as i64);
            let rules = crate::payment_rules::ability_rules(act);
            let cap = crate::payment_rules::x_maximum(self, &rules, &ctx).unwrap_or(bound);
            let first = if described { x } else { x + 1 };
            return (first..=bound.min(cap) as i32)
                .any(|x| targets(&with_x(&ctx, x)) && payable_with_x(x));
        }
        if payable_at(x, &pay_ctx) {
            return true;
        }
        // CR 602.2b: X is announced before the cost is paid; a cost whose objects must
        // reach a total ("exile any number of cards with total mana value 8 or greater")
        // can be paid for some larger value.
        let max_x = || crate::activation_costs::x_bound(self, p, act).min(40) as i32;
        if least_x.is_none() && act.cost.parts.iter().any(cost_part_has_x) {
            return (1..=max_x()).any(payable_with_x);
        }
        // CR 601.2g: X = 0 may leave no mana to pay, and so no mana ability to gain the life a
        // Phyrexian symbol takes (Hex Parasite, at 1 life with Pristine Talisman): the least X
        // that leaves some.
        if least_x.is_none() && act.cost.mana.as_ref().is_some_and(|m| m.has_x()) {
            let no_mana = |x: i32| {
                let costs = self.ability_total_costs_with(p, src, a, act, None, x as u32, None);
                costs.iter().all(crate::cost_order::may_leave_no_mana)
            };
            return no_mana(0)
                && (1..=max_x())
                    .find(|x| !no_mana(*x))
                    .is_some_and(payable_with_x);
        }
        false
    }

    pub(crate) fn activation_prohibited(&self, p: PlayerId, src: ObjectId, is_mana: bool) -> bool {
        let check = |r: &Restriction,
                     s: Option<ObjectId>,
                     c: PlayerId,
                     locked: &Option<Vec<ObjectId>>|
         -> bool {
            if let Restriction::CantActivate {
                who,
                sources,
                include_mana,
            } = r
            {
                let ctx = Ctx::new(s, c);
                (!is_mana || *include_mana)
                    && self.player_filter_matches(who, p, &ctx)
                    && self.restriction_applies(src, sources, &ctx, locked)
            } else {
                false
            }
        };
        self.statics
            .restrictions
            .iter()
            .any(|(s, c, r)| check(r, Some(*s), *c, &None))
            || self
                .rule_effects
                .iter()
                .any(|e| check(&e.restriction, e.source, e.controller, &e.objects))
    }

    /// Total cost of an activated ability including modifiers (CR 602.2b, 601.2f).
    pub fn ability_total_cost(
        &self,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        act: &ActivatedAbility,
    ) -> Cost {
        self.ability_total_cost_with(p, src, a, act, None, 0, None)
    }

    /// Total cost of an activated ability (CR 602.2b, 601.2f): its activation cost, or
    /// the alternative cost `alt` announced for it (CR 118.9), with X announced as `x`,
    /// plus every cost increase and minus every reduction, which apply after all the
    /// increases. `stack`: the ability on the stack once its targets are chosen, for
    /// changes that depend on them; before that (`None`) such a reduction is assumed to
    /// apply and such an increase not to. The least mana, when the halves its hybrid symbols
    /// are paid with change it ([`Self::ability_total_costs_with`]).
    #[allow(clippy::too_many_arguments)]
    pub fn ability_total_cost_with(
        &self,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        act: &ActivatedAbility,
        stack: Option<ObjectId>,
        x: u32,
        alt: Option<&Cost>,
    ) -> Cost {
        self.ability_total_costs_with(p, src, a, act, stack, x, alt)
            .swap_remove(0)
    }

    /// The total costs of an activated ability ([`Self::ability_total_cost_with`]): one for
    /// each way of paying its hybrid symbols that a cost reduction makes different, as far as
    /// the announcements for the ability `stack` leave them open (`hybrid_halves`), the least
    /// mana first. It can be activated if any of them can be paid.
    #[allow(clippy::too_many_arguments)]
    pub fn ability_total_costs_with(
        &self,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        act: &ActivatedAbility,
        stack: Option<ObjectId>,
        x: u32,
        alt: Option<&Cost>,
    ) -> Vec<Cost> {
        self.ability_total_cost_reduced(p, src, a, act, stack, stack, x, alt, false)
            .ways
            .into_iter()
            .map(|w| w.cost)
            .collect()
    }

    /// The total costs of an activated ability, with its hybrid symbols paid as announced for
    /// `announced` (the ability on the stack, if any); `stack`: the same once its targets are
    /// chosen. With each, how much of its generic mana X still represents once the reductions
    /// apply (see `payment_rules::x_left`). With `every_order`, also the total costs the
    /// reductions give in other orders (CR 601.2f, see `CostChanges::totals`).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ability_total_cost_reduced(
        &self,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        act: &ActivatedAbility,
        announced: Option<ObjectId>,
        stack: Option<ObjectId>,
        x: u32,
        alt: Option<&Cost>,
        every_order: bool,
    ) -> crate::hybrid_halves::Reduced {
        let written = crate::activation_costs::with_mana_costs_written(self, p, src, act);
        let act = written.as_ref().unwrap_or(act);
        let mut cost = match alt {
            Some(c) => crate::activation_costs::with_alternative(self, src, a, act, c),
            None => act.cost.clone(),
        };
        // X has its announced value before cost reductions apply (CR 601.2f, 107.3b).
        // The generic mana the X symbols represent ({X}{X}: twice X).
        let x_part = cost.mana.as_ref().map_or(0, |m| m.x_amount(x));
        if let Some(m) = cost.mana.as_mut() {
            *m = m.with_x(x);
        }
        // That of "waterbend {X}" is part of the total cost too (CR 701.67b; X = 0 is left as
        // it's written, for what asks whether the cost has one).
        if x > 0 {
            cost = crate::kwa::bending::with_waterbend_x(cost, x);
        }
        let mut changes = crate::activation_costs::CostChanges::default();
        let mut any_type = false;
        for (s, ctl, cm) in &self.statics.cost_modifiers {
            let mut ctx = Ctx::new(Some(*s), *ctl);
            // The ability whose cost this is ("for each black mana symbol in their
            // activation costs", see `kw::cost_modifier_values`).
            crate::kw::cost_modifier_values::note_ability(&mut ctx, src, a.uid);
            if crate::activation_costs::modifier_applies(self, cm, p, src, a, act, stack, &ctx) {
                // "Mana of any type can be spent to activate ~'s abilities" (CR 118.14).
                any_type |= matches!(cm.change, CostChange::SpendAnyType);
                // Its amount may depend on the ability's targets ("{X} less, where X is
                // the power of the creature it targets").
                crate::activation_costs::add_change_for_targets(
                    self,
                    act,
                    ctx,
                    stack,
                    None,
                    &cm.change,
                    &mut cost,
                    &mut changes,
                );
            }
        }
        crate::activation_costs::add_own_cost_changes(
            self,
            p,
            src,
            act,
            stack,
            &mut cost,
            &mut changes,
        );
        // Those a keyword's rules make (power-up, CR 702.193a).
        let ctx = Ctx::new(Some(src), p);
        for change in crate::kw::activation_cost_changes(self, p, src, a) {
            changes.add(self, &mut cost, &change, &ctx);
        }
        // CR 606.5: multiple costs to add or remove loyalty counters combine into one.
        let loyalty: Vec<i32> = cost
            .parts
            .iter()
            .filter_map(|c| match c {
                CostPart::Loyalty(n) => Some(*n),
                _ => None,
            })
            .collect();
        if loyalty.len() > 1 {
            cost.parts.retain(|c| !matches!(c, CostPart::Loyalty(_)));
            cost.parts
                .insert(0, CostPart::Loyalty(loyalty.iter().sum()));
        }
        let generic = |c: &Cost| c.mana.as_ref().map_or(0, |m| m.generic_amount());
        // What was announced for its Phyrexian symbols, as for a spell (CR 602.2b, 601.2b).
        let held = stack
            .or(announced)
            .and_then(|id| crate::cost_rules::hold_announced(self, id, &mut cost));
        let half =
            |_: usize, cur: &ManaCost, s: ManaSymbol| crate::cost_rules::default_half(cur, s);
        let reduced = match changes.keep_one_mana() {
            true => crate::hybrid_halves::reduced_to_one_mana,
            false => crate::hybrid_halves::reduced,
        };
        let mut costs = reduced(self, announced, &cost, &|cost| {
            let reduced = if every_order {
                changes.totals(cost, half)
            } else {
                vec![changes.least(cost, half)]
            };
            let before = generic(cost);
            let finish = |mut cost: Cost| {
                if let Some(h) = held.clone() {
                    h.put_back(&mut cost);
                }
                let x_left = crate::payment_rules::x_left(x_part, before, generic(&cost));
                (cost, x_left)
            };
            reduced.into_iter().map(finish).collect()
        });
        if any_type {
            for w in &mut costs.ways {
                crate::cost_rules::pay_with_any_mana(self, p, &mut w.cost, true);
            }
        }
        costs
    }

    /// Whether the total cost of activating `a` of `src`, one of `costs`, could be paid with
    /// what's announced in `ctx` and, once it's on the stack, for it there (`announced`: how its
    /// Phyrexian symbols are paid).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn activation_payable(
        &self,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        chars: &Characteristics,
        costs: Vec<Cost>,
        announced: Option<ObjectId>,
        ctx: &Ctx,
    ) -> bool {
        let terms = SpendContext {
            life_announced: announced.map_or(0, |id| crate::cost_rules::life_announced(self, id)),
            ..Default::default()
        };
        let payable = |g: &Game, c: &Cost| {
            let terms = terms.clone();
            g.can_pay_cost_optimistic_spending(p, c, Some(src), chars, ctx, terms, false)
        };
        costs.into_iter().any(|c| {
            let c = match announced {
                Some(id) => crate::cost_rules::as_announced(self, id, c),
                None => c,
            };
            crate::cast_rules::payable_with_taps(self, p, src, a, &c, payable)
        })
    }

    /// Whether the activation cost of `a` of `src`, or `alt` paid rather than it, could be
    /// paid with `x` as its X, spending on X only the mana its text allows ("Spend only white
    /// mana on X.", CR 107.3a, 602.2b, 601.2h).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn activation_payable_with_x(
        &self,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        act: &ActivatedAbility,
        x: i64,
        alt: Option<&Cost>,
        ctx: &Ctx,
    ) -> bool {
        let mut ctx = ctx.clone();
        ctx.x = x as i32;
        ctx.x_defined = true;
        ctx.cost_of = Some(if act.is_mana_ability {
            crate::rule_statics::payment::CostOf::ManaAbility
        } else {
            crate::rule_statics::payment::CostOf::Ability
        });
        let chars = self.obj(src).chars.clone();
        let rules = crate::payment_rules::ability_rules(act);
        let generic = |c: &Cost| c.mana.as_ref().map_or(0, |m| m.generic_amount());
        let ways = self
            .ability_total_cost_reduced(p, src, a, act, None, None, x as u32, alt, false)
            .ways;
        ways.into_iter().any(|mut w| {
            let before = generic(&w.cost);
            crate::cast_rules::activation_payable_otherwise(self, p, src, a, &mut w.cost);
            let x_left = crate::payment_rules::x_left(w.x_left, before, generic(&w.cost));
            let spend = SpendContext {
                x_spend: crate::payment_rules::x_spend(&rules, x_left),
                ..Default::default()
            };
            self.can_pay_cost_optimistic_spending(p, &w.cost, Some(src), &chars, &ctx, spend, false)
        })
    }

    /// Activates an ability (CR 602.2) or mana ability (CR 605.3).
    pub fn activate_ability(
        &mut self,
        p: PlayerId,
        src: ObjectId,
        uid: u64,
    ) -> Result<Option<ObjectId>, Illegal> {
        // An object that has left its zone is gone (CR 400.7): what's left of it is last
        // known information, whose abilities can't be activated.
        self.check_actor_and_object(p, src)?;
        if self.dirty {
            self.recompute();
        }
        let a = self
            .obj(src)
            .chars
            .abilities
            .iter()
            .find(|a| a.uid == uid)
            .cloned()
            .ok_or_else(|| Illegal("no such ability".into()))?;
        let AbilityKind::Activated(act) = &a.kind else {
            return Err(Illegal("not an activated ability".into()));
        };
        let act = crate::activation_costs::with_mana_costs_written(self, p, src, act)
            .unwrap_or_else(|| act.clone());
        if !self.can_activate(p, src, &a, &act) {
            return Err(Illegal("can't activate".into()));
        }
        self.begin_activation(p, src, &a, &act)
    }

    /// [`Game::activate_ability`] without asking first whether the ability can be activated
    /// ([`Game::can_activate`], which the list of legal actions asks too): whether it can be
    /// completed, as far as its targets, choices and cost go. For the property that checks that
    /// list (`mtg_api::exact`), not for playing.
    #[doc(hidden)]
    pub fn activate_ability_unchecked(
        &mut self,
        p: PlayerId,
        src: ObjectId,
        uid: u64,
    ) -> Result<Option<ObjectId>, Illegal> {
        self.check_actor_and_object(p, src)?;
        if self.dirty {
            self.recompute();
        }
        let a = self.obj(src).chars.abilities.iter().find(|a| a.uid == uid);
        let a = a
            .cloned()
            .ok_or_else(|| Illegal("no such ability".into()))?;
        let AbilityKind::Activated(act) = &a.kind else {
            return Err(Illegal("not an activated ability".into()));
        };
        let act = crate::activation_costs::with_mana_costs_written(self, p, src, act)
            .unwrap_or_else(|| act.clone());
        self.begin_activation(p, src, &a, &act)
    }

    fn begin_activation(
        &mut self,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        act: &ActivatedAbility,
    ) -> Result<Option<ObjectId>, Illegal> {
        let snapshot = self.clone();
        self.special.casting += 1;
        self.special.activating.push((p, src, a.uid));
        if act.is_mana_ability {
            crate::kept_mana_abilities::begin(self, p, src, a.uid);
        }
        let result = self.activate_inner(p, src, a, act);
        self.special.activating.pop();
        match result {
            Ok(r) => {
                // CR 602.2e: the ability became activated.
                crate::draw_rules::finish_casting(self);
                if act.is_mana_ability {
                    crate::kept_mana_abilities::finish(self);
                }
                Ok(r)
            }
            Err(e) => {
                self.roll_back(snapshot);
                Err(e)
            }
        }
    }

    fn activate_inner(
        &mut self,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        act: &ActivatedAbility,
    ) -> Result<Option<ObjectId>, Illegal> {
        let src_chars = self.obj(src).chars.clone();
        // CR 602.2: `p` began to activate it (undone with the rest if it's reversed).
        self.history.activations_begun.push((p, src, a.clone()));
        // CR 602.2a: an ability activated from a hidden zone reveals the card.
        if matches!(self.obj(src).zone, Zone::Hand(_) | Zone::Library(_)) {
            self.emit(Event::Custom {
                name: "revealed".into(),
                player: Some(p),
                obj: Some(src),
                amount: 0,
            });
        }
        let mut ctx = Ctx::new(Some(src), p);
        ctx.ability_uid = a.uid;
        ctx.link = a.link;
        // CR 602.2b, 601.2b, 118.9a: an alternative cost to pay rather than the activation
        // cost (at most one) is announced, before the value of X.
        let alt = self.announce_alternative_activation_cost(p, src, a, act);
        // X in the cost that will be paid: the activation cost, or the alternative cost
        // with the parts a keyword adds to it. With an alternative cost that has no {X}
        // paid rather than a cost with {X}, X is 0 (Gavi, Nest Warden's ruling; the
        // abilities' counterpart of CR 107.3b).
        let alt_cost = alt
            .as_ref()
            .map(|c| crate::activation_costs::with_alternative(self, src, a, act, c));
        let paid_cost = alt_cost.as_ref().unwrap_or(&act.cost);
        let has_x = paid_cost.mana.as_ref().is_some_and(|m| m.has_x())
            || paid_cost.parts.iter().any(cost_part_has_x);
        let mut x = 0i64;
        // The value planned, for a mana ability activated as another cost is paid.
        let planned = self.mana_planned.as_ref().filter(|_| act.is_mana_ability);
        if let Some(n) = planned.and_then(|m| m.x) {
            x = i64::from(n);
        } else if has_x {
            let with_x = |n: i64| {
                let mut c = ctx.clone();
                c.x = n as i32;
                c.x_defined = true;
                c.cost_of = Some(if act.is_mana_ability {
                    crate::rule_statics::payment::CostOf::ManaAbility
                } else {
                    crate::rule_statics::payment::CostOf::Ability
                });
                c
            };
            let mut max = crate::activation_costs::x_bound(self, p, act);
            // Cost reductions, and paying mana otherwise ("you may tap an untapped creature
            // you control rather than pay that mana"), can let X exceed the mana available
            // (Training Grounds' ruling: "If you control Training Grounds and you activate
            // the ability with X equal to 5, you'll have to pay only {3}{B}{B}"): the
            // greatest X whose total cost the mana available could still cover is offered
            // too (looked for up to 64 more), as for a spell's X (`default-numbers`).
            if paid_cost.mana.as_ref().is_some_and(|m| m.has_x()) {
                let avail = self.max_mana_available(p) as i64;
                for n in avail + 1..=avail + 64 {
                    let costs =
                        self.ability_total_costs_with(p, src, a, act, None, n as u32, alt.as_ref());
                    let mut c = costs[0].clone();
                    crate::cast_rules::activation_payable_otherwise(self, p, src, a, &mut c);
                    let m = c.mana.unwrap_or_default();
                    // Life may pay for what isn't generic ({B/P}, CR 107.4f; K'rrik, Son of
                    // Yawgmoth's {B}): then the check whether it's paid tells.
                    if m.mana_value() as i64 <= avail
                        || m.generic_amount() as i64 <= avail
                            && self.activation_payable(
                                p,
                                src,
                                a,
                                &src_chars,
                                costs,
                                None,
                                &with_x(n),
                            )
                    {
                        max = max.max(n);
                    }
                }
            }
            let rules = crate::payment_rules::ability_rules(act);
            if let Some(cap) = crate::payment_rules::x_maximum(self, &rules, &ctx) {
                max = max.min(cap);
            }
            // CR 107.3a, 602.2b: the announced value must satisfy a condition on X ("X
            // can't be 0"): the least value that does is the least that may be announced,
            // and the one announced otherwise.
            let least = crate::payment_rules::x_minimum(&crate::payment_rules::ability_rules(act));
            let holds = |g: &Game, x: i64| {
                x >= least
                    && act.condition.as_ref().is_none_or(|c| {
                        let mut ctx = ctx.clone();
                        ctx.x = x as i32;
                        ctx.x_defined = true;
                        g.eval_cond(c, &ctx)
                    })
            };
            let min = (0..=max)
                .find(|x| holds(self, *x))
                .ok_or_else(|| Illegal("no legal value of X".into()))?;
            // CR 107.3c: when the ability's text defines X ("X is the mana value of the
            // exiled card"), the one value that holds is the only one offered.
            let max = if act.condition.is_some() && !(min + 1..=max).any(|x| holds(self, x)) {
                min
            } else {
                max
            };
            // The greatest value offered is the greatest at which the cost could be paid (an
            // optimistic check, ruling out only values that can't work), as for a spell's X
            // (`default-numbers`): with a greater one the cost can't be paid and the
            // activation is reversed (CR 601.2h, 602.2b, 734.1). Its other parts may use X
            // ("Reveal X green cards from your hand", Martyr of Spores) or take what makes the
            // mana, and the mana that may be spent on X may be restricted ("Spend only white
            // mana on X.", Atalya, Samite Master).
            let x_payable = |g: &Game, x: &i64| {
                holds(g, *x) && g.activation_payable_with_x(p, src, a, act, *x, alt.as_ref(), &ctx)
            };
            let greatest = (min..=max).rev().find(|x| x_payable(self, x));
            let max = greatest.unwrap_or(max);
            // The differential harness's record (`costs_export.rs`; off unless enabled).
            crate::costs_export::x_offered(
                crate::costs_export::XFor::Ability(src, a.uid),
                min,
                max,
            );
            if crate::costs_export::recording() {
                let n = max + 1;
                let allowed = holds(self, n)
                    && crate::payment_rules::x_maximum(self, &rules, &ctx).is_none_or(|c| n <= c);
                crate::costs_export::x_next_ability(
                    self,
                    p,
                    src,
                    a,
                    act,
                    alt.as_ref(),
                    &ctx,
                    n,
                    allowed,
                );
            }
            x = match self.ask(
                p,
                Decision::ChooseX {
                    source: src,
                    min,
                    max,
                },
            ) {
                // More than any game could pay (CR 602.2b, 601.2h): the activation is
                // reversed (734.1).
                Answer::Number(n) if n > crate::mana::MAX_X => {
                    return Err(Illegal("X is more than could be paid".into()));
                }
                Answer::Number(n) if n >= min && holds(self, n) => n,
                // The least value the ability could be activated with (an optimistic check):
                // its cost can be paid ("exile any number of cards with total mana value 8 or
                // greater"), and its targets chosen ("target creature card with mana value
                // X").
                _ => (min..=max.min(min + 40))
                    .find(|x| {
                        let mut c = ctx.clone();
                        c.x = *x as i32;
                        c.x_defined = true;
                        c.activating = true;
                        crate::mode_players::ability_targets_possible(
                            self, &act.body, &c, src, a.uid,
                        ) && x_payable(self, x)
                    })
                    .unwrap_or(min),
            };
        }
        ctx.x = x as i32;
        if act.is_mana_ability {
            // CR 605.3: pay costs, then resolve immediately without using the stack.
            // (Its hybrid symbols whose half matters are settled as the automatic payment
            // would: the first total cost that can be paid.)
            ctx.cost_of = Some(crate::rule_statics::payment::CostOf::ManaAbility);
            let ways = self
                .ability_total_cost_reduced(
                    p,
                    src,
                    a,
                    act,
                    None,
                    None,
                    x as u32,
                    alt.as_ref(),
                    true,
                )
                .ways;
            let spend = |g: &Game, x_left: u32| SpendContext {
                x_spend: crate::payment_rules::x_spend(
                    &crate::payment_rules::ability_rules(act),
                    x_left,
                ),
                ..g.mana_ability_spend(p, src, act)
            };
            let payable = |w: &HalfWay| {
                self.activation_payable(p, src, a, &src_chars, vec![w.cost.clone()], None, &ctx)
            };
            let spendable = |w: &HalfWay| {
                payable(w) && self.mana_payable(p, &w.cost, Some(src), &spend(self, w.x_left), &ctx)
            };
            let totals = crate::hybrid_halves::settle(ways, &[&spendable, &payable]);
            let (cost, x_left) = crate::activation_costs::choose_total(
                self,
                p,
                Some(src),
                totals,
                |_, c| vec![c.clone()],
                |_, _| true,
            );
            let spend = spend(self, x_left);
            // The mana ability causes what paying its cost does, and what it does (CR
            // 109.4a; `Game::event_cause`).
            let performing = |paying| {
                Some(crate::event_causes::Performing {
                    obj: None,
                    by: Some(p),
                    paying,
                })
            };
            let performer = self.perform(performing(true));
            let paid = self.pay_total_cost(p, &cost, Some(src), &spend, &ctx);
            self.perform(performer);
            ctx.cost_of = None;
            let paid = paid?;
            // "the sacrificed land" (Squandered Resources).
            if !paid.sacrificed.is_empty() {
                ctx.vars.insert(
                    vars::SACRIFICED,
                    paid.sacrificed.iter().map(|o| Entity::Object(*o)).collect(),
                );
            }
            crate::cost_sets::record_untapped(&paid, &mut ctx.vars);
            // "the exiled creature's mana value" (Food Chain): what the cost moved, as the
            // objects it became (CR 400.7j).
            crate::zones::record_cost_moved(self, &paid, &mut ctx.vars);
            self.record_activation(p, src, a);
            self.emit(Event::AbilityActivated {
                ability: None,
                source: src,
                player: p,
                is_mana: true,
            });
            let tapped_for_mana = act.cost.has_tap();
            self.mana_ability_resolving = tapped_for_mana.then_some(src);
            let pools_before: Vec<usize> = self
                .players
                .iter()
                .map(|pl| pl.mana_pool.mana.len())
                .collect();
            let body = act.body.clone();
            let outer = crate::player_control::begin_activation(self, p);
            self.perform(performing(false));
            self.exec(&body.effect, &mut ctx);
            self.perform(performer);
            self.player_control.current_activation = outer;
            crate::structure::record(a, &src_chars.name, "mana");
            self.mana_ability_resolving = None;
            // The types left to choose are of the triggered mana abilities (CR 605.4a).
            if let Some(planned) = self.mana_planned.take() {
                self.mana_hint = Some(planned.triggered);
            }
            let added: Vec<(PlayerId, Vec<crate::mana::ManaType>)> = self
                .players
                .iter()
                .zip(pools_before)
                .enumerate()
                .map(|(i, (pl, n))| {
                    (
                        PlayerId(i as u8),
                        pl.mana_pool.mana.iter().skip(n).map(|m| m.ty).collect(),
                    )
                })
                .collect();
            let mana: Vec<crate::mana::ManaType> =
                added.iter().flat_map(|(_, m)| m.iter().copied()).collect();
            crate::costs_export::mana_activated(src, a.uid, &mana);
            // CR 605.1b: the mana each player added because of it.
            for (player, m) in added {
                if !m.is_empty() {
                    self.emit(Event::AbilityAddedMana {
                        obj: src,
                        player,
                        mana: m,
                    });
                }
            }
            // "Whenever a mana ability of [this creature] resolves, ... the amount of mana
            // [it] produced" (CR 605.3b).
            self.emit(Event::Custom {
                name: MANA_ABILITY_RESOLVED.into(),
                player: Some(p),
                obj: Some(src),
                amount: mana.len() as i32,
            });
            // CR 106.12a: "tapped for mana" triggers when such an ability resolves and
            // produces mana.
            if tapped_for_mana {
                if !mana.is_empty() {
                    self.emit(Event::TappedForMana {
                        obj: src,
                        player: p,
                        mana,
                    });
                }
            }
            self.flush_events();
            return Ok(None);
        }
        // 602.2a: create the ability on the stack.
        let id = crate::stack::create_stack_ability(
            self,
            src,
            p,
            a.clone(),
            StackKind::Activated {
                source: src,
                ability: a.clone(),
            },
            None,
            Some(Box::new(src_chars.clone())),
        );
        if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
            si.x = Some(x as i32);
        }
        // CR 602.2a, 701.20a: a card whose ability is activated from a hidden zone stays
        // revealed until that ability leaves the stack.
        if matches!(self.obj(src).zone, Zone::Hand(_) | Zone::Library(_)) {
            crate::reveal::prune(self);
            self.reveals.revealed.push(crate::reveal::Revealed {
                card: src,
                by: p,
                stack_obj: Some(id),
                opening_hand: false,
                inside: None,
            });
        }
        // CR 602.2b, 601.2b: how each Phyrexian symbol of the cost that will be paid
        // (the activation cost or the alternative cost) will be paid.
        let announced = match &alt {
            Some(c) => &c.mana,
            None => &act.cost.mana,
        };
        // "Spend this mana only on costs that contain {X}" (CR 107.3).
        let cost_has_x = announced.as_ref().is_some_and(|m| m.has_x());
        if let Some(m) = announced {
            crate::cost_rules::announce_phyrexian(self, p, id, m);
        }
        // And the half each hybrid symbol will be paid with, where a cost reduction makes it
        // matter.
        crate::hybrid_halves::announce(self, p, id, |g| {
            let x = x as u32;
            g.ability_total_cost_reduced(p, src, a, act, Some(id), None, x, alt.as_ref(), true)
        });
        // 602.2b: modes, targets (`target_costs`: those the ability could be paid for with).
        let mut paying_ctx = ctx.clone();
        paying_ctx.cost_of = Some(crate::rule_statics::payment::CostOf::Ability);
        let activating = Activating {
            p,
            id,
            src,
            a,
            act,
            alt: alt.as_ref(),
            chars: &src_chars,
            ctx: paying_ctx,
        };
        let costs = Some(Paying::Ability(&activating));
        if !self.choose_payable_modes_and_targets(id, &act.body, &mut ctx, costs) {
            return Err(Illegal("no legal targets".into()));
        }
        // An amount to divide that what a cost will unattach sets (CR 601.2d, 601.5).
        let mut held = act.clone();
        self.divide_before_costs(id, &mut held.cost, &ctx)?;
        let act = &held;
        // Costs (CR 601.2f: with the targets chosen).
        let total = |g: &Game, announced: Option<ObjectId>| {
            g.ability_total_cost_reduced(
                p,
                src,
                a,
                act,
                announced,
                Some(id),
                x as u32,
                alt.as_ref(),
                true,
            )
        };
        // (A half that matters only now that the targets are chosen.)
        crate::hybrid_halves::announce(self, p, id, |g| total(g, Some(id)));
        crate::costs_export::begin_total();
        let ways = total(self, Some(id)).ways;
        crate::costs_export::end_total();
        let payable = |g: &Game, c: &Cost| {
            let mut ctx = ctx.clone();
            ctx.cost_of = Some(crate::rule_statics::payment::CostOf::Ability);
            g.activation_payable(p, src, a, &src_chars, vec![c.clone()], Some(id), &ctx)
        };
        // CR 602.1e: a modification of how the activation cost may be paid applies to the
        // total cost.
        let spend = |g: &Game, cost: &Cost, x_left: u32| SpendContext {
            is_ability: true,
            card_types: src_chars.card_types,
            source: Some(src),
            any_color: own_any_color_mana(act),
            any_color_by: g.any_color_by(p, src, true),
            class_level: crate::classes::gains_a_level(act),
            has_x: cost_has_x,
            cost_of: Some(crate::rule_statics::payment::CostOf::Ability),
            // "Spend only black mana on X" (see `payment_rules`); "Spend only mana of the
            // chosen color to activate this ability".
            x_spend: crate::payment_rules::x_spend(
                &crate::payment_rules::ability_rules(act),
                x_left,
            )
            .or_else(|| {
                crate::payment_rules::chosen_color_spend(
                    g,
                    src,
                    &crate::payment_rules::ability_rules(act),
                    cost.mana.as_ref().map_or(0, |m| m.generic_amount()),
                )
            }),
            // "When you spend this mana to ... activate an ability" (CR 106.6).
            ability_on_stack: Some(id),
            life_announced: crate::cost_rules::life_announced(g, id),
            // "Spend this mana only to activate equip abilities" (CR 106.6).
            purpose: crate::keyword_impls::ability_from_keyword(a)
                .map(crate::mana::SpendPurpose::Keyword),
            ..Default::default()
        };
        // The halves left to the automatic payment are settled now: those of the first total
        // cost that can be paid.
        let spendable = |w: &HalfWay| {
            let spendable =
                |g: &Game, c: &Cost| g.mana_payable(p, c, Some(src), &spend(g, c, w.x_left), &ctx);
            let announced = || crate::cost_rules::as_announced(self, id, w.cost.clone());
            payable(self, &w.cost)
                && crate::cast_rules::payable_with_taps(self, p, src, a, &announced(), spendable)
        };
        let roughly = |w: &HalfWay| payable(self, &w.cost);
        let totals = crate::hybrid_halves::settle(ways, &[&spendable, &roughly]);
        let (mut cost, x_left) = crate::activation_costs::choose_total(
            self,
            p,
            Some(id),
            totals,
            |_, c| vec![c.clone()],
            payable,
        );
        if crate::costs_export::recording() {
            let open = total(self, None).ways.into_iter().map(|w| w.cost);
            crate::costs_export::total_open(&open.collect::<Vec<_>>());
        }
        // CR 118.13a: how symbols that can be paid in more than one way will be paid.
        let with_life =
            crate::cost_rules::choose_payment_ways_for(self, p, Some(src), Some(id), &mut cost);
        let spend = |g: &Game, cost: &Cost| SpendContext {
            life_announced: with_life.life,
            life_permitted: with_life.mana > 0,
            ..spend(g, cost, x_left)
        };
        // The differential harness's record (`costs_export.rs`; off unless enabled).
        crate::costs_export::ability_determined(self, p, src, id, a, act, alt.as_ref(), x, &cost);
        // Paying part of it other than with mana ("you may tap an untapped creature you
        // control rather than pay that mana").
        let untapped: Vec<ObjectId> = self
            .battlefield
            .iter()
            .copied()
            .filter(|o| !self.obj(*o).tapped)
            .collect();
        // (What the costs tap: `TurnHistory::tapped_for_costs`, below.)
        let untapped_before = untapped.clone();
        // Paying its cost, the ability causes what the payment does (`Game::event_cause`).
        let performing = Some(crate::event_causes::Performing {
            obj: Some(id),
            by: Some(p),
            paying: true,
        });
        let outer = self.perform(performing);
        crate::cast_rules::pay_activation_otherwise(self, p, src, a, &mut cost, |g, c| {
            g.mana_price(p, c, Some(src), &spend(g, c), &ctx)
        });
        self.perform(outer);
        // What it tapped is tapped as the total cost is paid, after mana abilities are
        // activated (CR 601.2g–h): it can't also be sacrificed for mana (Heirloom Epic's
        // rulings), as for convoke (`Game::paid_otherwise`).
        let paid_otherwise: Vec<ObjectId> = untapped
            .into_iter()
            .filter(|o| self.is_in_zone(*o, Zone::Battlefield) && self.obj(*o).tapped)
            .collect();
        let spend = spend(self, &cost);
        // The costs are paid for the ability on the stack: a card revealed to pay them
        // stays revealed until the ability leaves the stack (CR 701.20a).
        let before = ctx.stack_obj.replace(id);
        ctx.cost_of = Some(crate::rule_statics::payment::CostOf::Ability);
        let outer = self.perform(performing);
        let paid = self.with_paid_otherwise(&paid_otherwise, |g| {
            g.pay_total_cost(p, &cost, Some(src), &spend, &ctx)
        });
        self.perform(outer);
        crate::costs_export::paid(
            self,
            paid.as_ref().map_err(|e| e.0.as_str()),
            &paid_otherwise,
        );
        ctx.cost_of = None;
        ctx.stack_obj = before;
        let paid = paid?;
        // "{6}, Roll a d8: Monstrosity X, where X is the result.": the results of a die
        // rolled to pay the cost (CR 118.1, 602.2b).
        for (k, v) in &paid.nums {
            ctx.nums.insert(*k, *v);
        }
        ctx.nums.insert(vars::USER + 90, paid.objects.len() as i64);
        // "tapped this turn to pay for its abilities" (`Filter::TappedToPayForAbilitiesOf`):
        // the permanents the costs tapped, not those a cost used otherwise (a counter
        // removed from a tapped creature) nor the sources of mana abilities activated to
        // pay them.
        for o in paid.objects.iter().chain(&paid_otherwise) {
            if untapped_before.contains(o)
                && self.is_in_zone(*o, Zone::Battlefield)
                && self.obj(*o).tapped
                && !self.history.tapped_for_costs.contains(&(src, *o))
            {
                self.history.tapped_for_costs.push((src, *o));
            }
        }
        if !paid.objects.is_empty() {
            ctx.vars.insert(
                vars::USER + 91,
                paid.objects.iter().map(|o| Entity::Object(*o)).collect(),
            );
        }
        if !paid.sacrificed.is_empty() {
            ctx.vars.insert(
                vars::SACRIFICED,
                paid.sacrificed.iter().map(|o| Entity::Object(*o)).collect(),
            );
        }
        // CR 400.7j: "the exiled card" — what the cost moved to a public zone.
        crate::zones::record_cost_moved(self, &paid, &mut ctx.vars);
        crate::cost_sets::record_untapped(&paid, &mut ctx.vars);
        // What was paid to activate it (Phyrexian life is recorded as the mana is paid).
        if let Some(si) = self.objects[id.0 as usize].stack.as_mut() {
            si.cast.life_paid += paid.life;
            si.cast.loyalty_removed = paid.loyalty_removed;
        }
        crate::noted_mana::choose_paid(self, id, src, act);
        self.saved_ctx.insert(id, ctx.clone());
        // Amounts to divide that the costs set (CR 601.2d, 601.2h).
        self.divide_after_costs(id)?;
        self.record_activation(p, src, a);
        // CR 702.29c: discarding a card to pay a cycling ability's cost is cycling it.
        if a.text == "Cycling"
            && act
                .cost
                .parts
                .iter()
                .any(|c| matches!(c, CostPart::DiscardSelf))
        {
            let card = self.current(src);
            self.emit(Event::Cycled {
                player: p,
                card,
                x: has_x.then_some(x as i32),
                ability: Some(id),
            });
        }
        // 602.2i: becomes activated.
        self.log(|g| format!("{p} activates {}", g.describe(src)));
        self.emit(Event::AbilityActivated {
            ability: Some(id),
            source: src,
            player: p,
            is_mana: false,
        });
        self.flush_events();
        Ok(Some(id))
    }

    /// CR 118.9, 601.2b: offers `p` the alternative costs they may pay rather than the
    /// activation cost of `a`; returns the one chosen, if any.
    fn announce_alternative_activation_cost(
        &mut self,
        p: PlayerId,
        src: ObjectId,
        a: &Ability,
        act: &ActivatedAbility,
    ) -> Option<Cost> {
        let alts = crate::activation_costs::alternative_costs(self, p, src, a, act);
        if alts.is_empty() {
            return None;
        }
        let mut options = vec!["pay the activation cost".to_string()];
        for (s, c) in &alts {
            options.push(format!(
                "{} rather than pay the activation cost ({})",
                crate::prompts::cost_as_instruction(c),
                self.describe(*s)
            ));
        }
        match self.ask(
            p,
            Decision::ChooseOption {
                source: Some(src),
                prompt: "Pay the activation cost or an alternative cost?".into(),
                options,
            },
        ) {
            Answer::Index(i) if i >= 1 && i <= alts.len() => Some(alts[i - 1].1.clone()),
            _ => None,
        }
    }

    /// Records that `p` activated the ability `a` of `src` (CR 602.2i): this turn, and
    /// over the object's existence ("Activate only once", CR 702.177a).
    fn record_activation(&mut self, p: PlayerId, src: ObjectId, a: &Ability) {
        let loyalty = matches!(&a.kind, AbilityKind::Activated(x) if x.is_loyalty);
        let used = crate::ability_origin::counted_as(a.uid);
        let o = &mut self.objects[src.0 as usize];
        *o.activations_this_turn.entry(used).or_insert(0) += 1;
        if loyalty {
            *o.loyalty_activations_this_turn.entry(used).or_insert(0) += 1;
        }
        *o.activations.entry(used).or_insert(0) += 1;
        self.history.activated.push((p, src, a.clone()));
    }

    /// Mana types `p` may spend as though they were mana of any color to pay for the
    /// spell `src` (`ability == false`) or the activated abilities of `src` (CR 602.1e).
    pub fn any_color_mana(&self, p: PlayerId, src: ObjectId, ability: bool) -> Vec<ManaType> {
        let by = self.any_color_by(p, src, ability).into_iter();
        by.flat_map(|(_, types)| types).collect()
    }

    /// [`Self::any_color_mana`] with the source of each static ability that lets it be spent so
    /// ([`SpendContext::any_color_by`]).
    pub(crate) fn any_color_by(
        &self,
        p: PlayerId,
        src: ObjectId,
        ability: bool,
    ) -> Vec<(ObjectId, Vec<ManaType>)> {
        let mut out = Vec::new();
        for (s, c, e) in &self.statics.other {
            let StaticEffect::SpendAsAnyColor { applies_to, types } = e else {
                continue;
            };
            if *c != p {
                continue;
            }
            let ctx = Ctx::new(Some(*s), *c);
            let applies = match applies_to {
                CostTarget::Abilities(f) => ability && self.matches(src, f, &ctx),
                CostTarget::Spells(f) => !ability && self.matches(src, f, &ctx),
                CostTarget::ThisSpell => !ability && src == *s,
                CostTarget::Keyword(_)
                | CostTarget::KeywordAbilitiesOf(..)
                | CostTarget::LoyaltyAbilities(_)
                | CostTarget::ActivatedAbilities(_) => false,
            };
            if applies {
                out.push((*s, any_color_types(types)));
            }
        }
        out
    }

    /// [`Self::any_color_mana`] for activating `act` of `src`, with the mana its own
    /// activation instructions let be spent so ("You may spend mana as though it were
    /// mana of any color to activate those abilities", CR 113.10a, 609.4b).
    pub fn ability_any_color_mana(
        &self,
        p: PlayerId,
        src: ObjectId,
        act: &ActivatedAbility,
    ) -> Vec<ManaType> {
        let mut v = self.any_color_mana(p, src, true);
        v.extend(own_any_color_mana(act));
        v
    }

    /// What the mana for the cost of the mana ability `act` of `src` is spent on, for mana that
    /// may be spent only so (CR 106.6: "... or activate abilities of artifacts"), and as what mana
    /// it may be spent (CR 609.4b).
    pub(crate) fn mana_ability_spend(
        &self,
        p: PlayerId,
        src: ObjectId,
        act: &ActivatedAbility,
    ) -> SpendContext {
        SpendContext {
            is_ability: true,
            card_types: self.obj(src).chars.card_types,
            source: Some(src),
            any_color: own_any_color_mana(act),
            any_color_by: self.any_color_by(p, src, true),
            cost_of: Some(crate::rule_statics::payment::CostOf::ManaAbility),
            ..Default::default()
        }
    }

    // ------------------------------------------------------------------
    // Costs (CR 118)
    // ------------------------------------------------------------------

    /// Optimistic check that a cost could be paid (counts potential mana from untapped
    /// sources without solving colors exactly).
    pub fn can_pay_cost_optimistic(
        &self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        chars: &Characteristics,
    ) -> bool {
        // The costs of casting a spell (CR 601.2f–h).
        let mut ctx = Ctx::new(src, p);
        ctx.cost_of = Some(crate::rule_statics::payment::CostOf::Spell);
        self.can_pay_cost_optimistic_in(p, cost, src, chars, &ctx)
    }

    /// [`Self::can_pay_cost_optimistic`] for the spell `card` cast with `opt`, with what may be
    /// spent on it: mana may be spent as though it were mana of any color (CR 609.4b), some
    /// permissions say only mana of one type or from snow sources, and the spell's text can say
    /// what must be (`x_spend`: "Spend only black mana on X"). (`mana_paid_otherwise`:
    /// [`SpendContext::mana_paid_otherwise`].)
    #[allow(clippy::too_many_arguments)]
    fn can_pay_spell_cost_with_terms(
        &self,
        cost: &Cost,
        card: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        x_spend: Option<crate::mana::XSpend>,
        mana_paid_otherwise: bool,
        ctx: &Ctx,
    ) -> bool {
        let mut ctx = ctx.clone();
        ctx.cost_of = Some(crate::rule_statics::payment::CostOf::Spell);
        let terms = opt.permission.as_ref().map(|c| &c.terms);
        let rules = crate::payment_rules::spell_rules_for(chars, &opt.method);
        let spend = SpendContext {
            any_color: self.spent_as_any_color(ctx.controller, card, opt),
            rules: crate::mana::SpendRules {
                snow_any_color: terms.is_some_and(|t| t.snow_as_any_color),
                ..Default::default()
            },
            x_spend,
            only_from: crate::payment_rules::only_from(&rules),
            mana_paid_otherwise,
            life_announced: crate::cost_rules::life_announced(self, card),
            ..Default::default()
        };
        self.can_pay_cost_optimistic_spending(
            ctx.controller,
            cost,
            Some(card),
            chars,
            &ctx,
            spend,
            false,
        )
    }

    /// [`Self::can_pay_cost_optimistic`] with the parts' values read in `ctx` (e.g. with
    /// the value announced for X: "Remove X +1/+1 counters from ~").
    pub fn can_pay_cost_optimistic_in(
        &self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        chars: &Characteristics,
        ctx: &Ctx,
    ) -> bool {
        let spend = SpendContext::default();
        self.can_pay_cost_optimistic_spending(p, cost, src, chars, ctx, spend, false)
    }

    /// [`Self::can_pay_cost_optimistic_in`], where mana is spent as `terms` says (what it may be
    /// spent as though it were, CR 609.4b, and which mana may pay for X). With `keep_source`, no
    /// mana ability may sacrifice the source, whatever the cost ([`SpendContext::keep_source`]).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn can_pay_cost_optimistic_spending(
        &self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        chars: &Characteristics,
        ctx: &Ctx,
        terms: SpendContext,
        keep_source: bool,
    ) -> bool {
        let cost = &crate::kw::cumulative_upkeep::expand_repeated(self, cost, ctx);
        // "{X}, where X is ...": that much generic mana.
        let cost = &crate::defined_x_costs::fold(self, cost, ctx).0;
        // CR 701.67a-b: the generic mana of a "waterbend {N}" part is paid with the cost's other
        // mana or by tapping artifacts and creatures.
        if let Some(ways) = crate::kwa::bending::ways_to_pay(self, p, cost, src, ctx) {
            return ways.iter().any(|c| {
                let terms = terms.clone();
                self.can_pay_cost_optimistic_spending(p, c, src, chars, ctx, terms, keep_source)
            });
        }
        // How many of its symbols are paid with life, where another payment of life matters to it.
        if let Some(ways) = crate::life_payments::symbol_ways(self, p, cost, &terms, ctx) {
            return ways.iter().any(|w| {
                let (c, terms) = (&w.cost, w.spend(&terms));
                self.can_pay_cost_optimistic_spending(p, c, src, chars, ctx, terms, keep_source)
            });
        }
        // CR 107.3a: parts that use an object described with X can be paid if they could be
        // with the value X has, or before it has one, for some value of X.
        let described_payable = if ctx.x_defined {
            crate::x_cost_filters::payable_with_x(self, p, src, cost, ctx.x as i64)
        } else {
            crate::x_cost_filters::payable_x_values(self, p, src, cost)
                .is_none_or(|v| !v.is_empty())
        };
        if !described_payable {
            return false;
        }
        // "Exile ... from your graveyard" is judged with the other parts, which may put cards
        // there first (`cost_order.rs`): with the mana, below.
        let parts: Vec<&CostPart> = cost.parts.iter().collect();
        let together = parts.iter().any(|c| crate::cost_order::judged_together(c));
        let mana = terms.mana_paid_otherwise || cost.mana.as_ref().is_some_and(|m| !m.is_zero());
        let gained = match mana {
            true => crate::cost_needs::life_gained_meanwhile(self, p, cost, src, ctx),
            false => 0,
        };
        // (Payments of life one of which may change what another needs are judged together, below.)
        let life_apart =
            gained == 0 && !crate::life_payments::judged_together(self, p, &cost.parts, ctx);
        for part in &cost.parts {
            if !crate::x_cost_filters::part_has_x_filter(part)
                && !crate::cost_order::judged_together(part)
                && (life_apart || !matches!(part, CostPart::PayLife(_)))
                && !self.cost_part_payable(p, part, src, cost.has_tap(), cost.has_untap(), ctx)
                && !(cost.mana.is_some()
                    && crate::cost_rules::payable_once_tapped(
                        self,
                        p,
                        part,
                        src,
                        cost.has_untap(),
                        ctx,
                    ))
            {
                return false;
            }
        }
        let all: Vec<&CostPart> = cost.parts.iter().collect();
        if !crate::cost_rules::sacrifices_jointly_payable(self, p, cost, src, ctx)
            || !crate::joint_costs::jointly_payable(self, p, &all, src, ctx)
        {
            return false;
        }
        // Life payments of several costs: each from what the earlier ones left (CR 119.4), and
        // what mana abilities gain first.
        if !crate::life_totals::life_payments_payable(self, p, cost, ctx, gained) {
            return false;
        }
        if let Some(m) = &cost.mana {
            let need = m.with_x(0);
            if gained == 0
                && need.mana_value() == 0
                && !need
                    .symbols
                    .iter()
                    .any(|s| matches!(s, ManaSymbol::Colorless | ManaSymbol::Colored(_)))
            {
                return !together || crate::cost_order::payable_together(self, p, &parts, src, ctx);
            }
            // (What the player may do for any cost, the planner adds: `plan_payment_by`.)
            let spend = SpendContext {
                any_color: src
                    .map(|s| {
                        let mut v = terms.any_color.clone();
                        // The activation instructions of the ability being checked.
                        if ctx.ability_uid != 0 {
                            if let Some(AbilityKind::Activated(act)) = self
                                .try_obj(s)
                                .and_then(|o| {
                                    o.chars.abilities.iter().find(|a| a.uid == ctx.ability_uid)
                                })
                                .map(|a| &a.kind)
                            {
                                v.extend(own_any_color_mana(act));
                            }
                        }
                        v
                    })
                    .unwrap_or_default(),
                any_color_by: src
                    .map(|s| {
                        let each = [true, false].into_iter();
                        each.flat_map(|ability| self.any_color_by(p, s, ability))
                            .collect()
                    })
                    .unwrap_or_default(),
                check_only: true,
                cost_of: ctx.cost_of,
                beginning: src
                    .filter(|_| ctx.ability_uid != 0)
                    .map(|s| (s, ctx.ability_uid)),
                casting: src.filter(|s| {
                    ctx.cost_of == Some(crate::rule_statics::payment::CostOf::Spell)
                        && self.obj(*s).zone != Zone::Stack
                }),
                // "You can't spend mana to cast this spell" (see `payment_rules`).
                no_mana: ctx.cost_of == Some(crate::rule_statics::payment::CostOf::Spell)
                    && crate::payment_rules::no_mana(&crate::payment_rules::spell_rules(chars)),
                ..terms
            };
            // As when paying: only a cost that uses the source itself keeps the source's own
            // mana abilities from paying the mana (Midnight Clock's "{T}: Add {U}" pays for
            // its "{2}{U}: Put an hour counter on this artifact").
            let reserve = if reserves_source(cost) || keep_source {
                src
            } else {
                None
            };
            let mut spend = SpendContext {
                reserve_may_tap: !cost.has_tap(),
                // (What it exiles from the graveyard: `cost_order::spend_with_fed_cards`.)
                totals_needed: {
                    let parts = cost.parts.iter();
                    let parts = parts.filter(|c| !crate::cost_order::judged_together(c));
                    crate::cost_needs::totals_needed(self, p, parts, src, ctx)
                },
                life_needed: crate::cost_needs::life_needed(self, p, &cost.parts, ctx),
                energy_kept: crate::cost_needs::energy_needed(self, &cost.parts, ctx),
                ..spend
            };
            if together {
                return crate::cost_order::spend_with_fed_cards(
                    self, p, &need, &parts, src, chars, &spend, reserve, ctx,
                )
                .is_some();
            }
            // What the cost's other parts take once the mana abilities are activated
            // (CR 601.2g–h): Bone Splinters' creature isn't also sacrificed for {B}.
            spend.cost_needs = crate::cost_needs::cost_needs(self, p, &cost.parts, src, ctx);
            let plan = crate::mana_abilities::plan_payment_by(self, p, &need, &spend, reserve);
            // With a creature tapped for it, if the cost takes one that's tapped.
            let tapping = |g: &Game, then: &Game, o: ObjectId| {
                let spend = SpendContext {
                    cost_needs: crate::cost_needs::cost_needs(then, p, &cost.parts, src, ctx),
                    ..spend.clone()
                };
                crate::mana_abilities::plan_tapping(g, p, o, &need, &spend, reserve)
            };
            let planned = plan.map(|plan| crate::mana_abilities::tapped_by(&plan));
            return crate::cost_rules::payable_tapping_first(
                self, p, cost, src, ctx, planned, &tapping,
            );
        }
        !together || crate::cost_order::payable_together(self, p, &parts, src, ctx)
    }

    pub fn can_pay_cost(&self, p: PlayerId, cost: &Cost, src: Option<ObjectId>, ctx: &Ctx) -> bool {
        self.can_pay_cost_with(p, cost, src, ctx, false)
    }

    /// [`Self::can_pay_cost`] for the cost of a special action that acts on `src` once
    /// it's paid, which the payment keeps where it is: no mana ability may sacrifice it
    /// (`special_actions::pay_keeping_source`, [`SpendContext::keep_source`]).
    pub fn can_pay_cost_keeping_source(
        &self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        ctx: &Ctx,
    ) -> bool {
        self.can_pay_cost_with(p, cost, src, ctx, true)
    }

    fn can_pay_cost_with(
        &self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        ctx: &Ctx,
        keep_source: bool,
    ) -> bool {
        let chars = src.map(|s| self.obj(s).chars.clone()).unwrap_or_default();
        let cost = &crate::kw::cumulative_upkeep::expand_repeated(self, cost, ctx);
        // What the cost's parts name ("you may pay {1} and exile it": the object the
        // trigger is about, a target, an object an earlier instruction stored).
        let mut c = Ctx::new(src, p);
        c.stack_obj = ctx.stack_obj;
        c.targets = ctx.targets.clone();
        c.vars = ctx.vars.clone();
        c.event = ctx.event.clone();
        c.iter_player = ctx.iter_player;
        // An X chosen for the payment ("sacrifice any number of creatures ...").
        c.x = ctx.x;
        c.x_defined = ctx.x_defined;
        // What paying it does is caused by the resolving spell or ability and its
        // controller, also when another player pays (`event_causes::payer_ctx`).
        c.resolving_controller = ctx
            .resolving_controller
            .or((ctx.controller != p).then_some(ctx.controller));
        let spend = SpendContext::default();
        self.can_pay_cost_optimistic_spending(p, cost, src, &chars, &c, spend, keep_source)
    }

    /// Pays a cost during resolution ("you may pay ..."). Returns true if paid.
    pub fn pay_cost(&mut self, p: PlayerId, cost: &Cost, src: Option<ObjectId>, ctx: &Ctx) -> bool {
        // A cost is written from the paying player's point of view: when another player
        // pays it ("counter it unless that player pays [cost]", CR 702.21a), "you" in it
        // ("sacrifice a permanent" — one you control) is that player, as when checking
        // whether it can be paid; what paying it does is still caused by the resolving
        // spell or ability (Sigarda, Host of Herons).
        let payer_ctx;
        let ctx = if ctx.controller == p {
            ctx
        } else {
            payer_ctx = crate::event_causes::payer_ctx(ctx, p);
            &payer_ctx
        };
        let snapshot = self.clone();
        // CR 118.13b: the choice of how to pay hybrid and Phyrexian symbols is made
        // immediately before paying.
        let mut cost = cost.clone();
        let with_life = crate::cost_rules::choose_payment_ways(self, p, src, &mut cost);
        let cost = &cost;
        // Paying a cost while a spell or ability resolves (or an attack tax, or turning a
        // permanent face up) isn't casting a spell or activating an ability: mana that may
        // be spent only on those can't pay it (CR 106.6).
        let spend = SpendContext {
            source: src,
            // "Spend this mana only to pay cumulative upkeep costs": the cost the resolving
            // keyword ability asks for (CR 702.24a).
            purpose: crate::keyword_impls::resolving_keyword_purpose(self, ctx),
            // "Spend this mana only on costs that contain {X}": a cost with {X} asked for
            // as a spell or ability resolves (Power Sink's "unless its controller pays
            // {X}"), whose X already has its value.
            has_x: ctx.cost_has_x,
            life_announced: with_life.life,
            life_permitted: with_life.mana > 0,
            ..Default::default()
        };
        match self.pay_total_cost(p, cost, src, &spend, ctx) {
            Ok(paid) => {
                self.last_paid = Some(paid);
                true
            }
            Err(_) => {
                self.roll_back(snapshot);
                false
            }
        }
    }

    /// Whether `part` of a cost could be paid. `taps_src`: the cost also has {T}, so the
    /// source will be tapped and can't be one of the untapped permanents tapped for
    /// "Tap an untapped [permanent] you control" (CR 118.3). `untaps_src`: likewise, the
    /// cost also has {Q}, so the source can't be one of the tapped permanents untapped for
    /// "Untap a tapped [permanent] you control".
    pub(crate) fn cost_part_payable(
        &self,
        p: PlayerId,
        part: &CostPart,
        src: Option<ObjectId>,
        taps_src: bool,
        untaps_src: bool,
        ctx: &Ctx,
    ) -> bool {
        let so = src.map(|s| self.obj(s));
        match part {
            CostPart::And => true,
            CostPart::Tap | CostPart::Untap => {
                let Some(o) = so else { return false };
                if o.zone != Zone::Battlefield {
                    return false;
                }
                let want_tapped = matches!(part, CostPart::Untap);
                if o.tapped != want_tapped
                    || (want_tapped && !crate::counter_rules::can_untap_for_cost(self, o.id))
                {
                    return false;
                }
                // CR 302.6: {T}/{Q} abilities of creatures need haste or no summoning
                // sickness (or a permission to activate them as though it had haste,
                // CR 609.4).
                !crate::as_though::summoning_sick(self, p, o)
            }
            CostPart::PayLife(v) => {
                self.may_pay_life_for_cost(p, self.eval_value(v, ctx).max(0) as u32, ctx)
            }
            CostPart::Loyalty(n) => {
                let Some(o) = so else { return false };
                *n >= 0 || o.loyalty() >= -*n
            }
            // CR 614.17b: a cost that includes an event that can't happen can't be paid.
            CostPart::SacrificeSelf => so.is_some_and(|o| {
                o.zone == Zone::Battlefield
                    && o.controller == p
                    && self.may_sacrifice_for_cost(o.id, ctx)
            }),
            CostPart::Sacrifice { filter, count } => {
                let n = self.eval_value(count, ctx).max(0) as usize;
                let cands: Vec<ObjectId> = self
                    .objects_matching(filter, ctx)
                    .into_iter()
                    .filter(|o| {
                        self.obj(*o).controller == p && self.may_sacrifice_for_cost(*o, ctx)
                    })
                    .filter(|o| !crate::zones::changing_zones_with_entering(self, *o))
                    .collect();
                crate::target_groups::can_choose_together(self, filter, &cands, n, ctx)
            }
            // "... can't cause you to discard cards": nor choose to, to pay a cost such a
            // spell or ability asks for (Tamiyo, Collector of Tales rulings).
            CostPart::DiscardSelf | CostPart::Discard { .. } | CostPart::DiscardHand
                if !crate::rule_statics::caused_actions::may_discard_for_cost(self, p, ctx) =>
            {
                false
            }
            CostPart::DiscardSelf => so.is_some_and(|o| o.zone == Zone::Hand(p)),
            CostPart::Discard { filter, count, .. } => {
                let n = self.eval_value(count, ctx).max(0) as usize;
                let cands: Vec<ObjectId> = self
                    .player(p)
                    .hand
                    .iter()
                    .copied()
                    .filter(|c| {
                        Some(*c) != src && crate::draw_rules::usable_for_cost(self, *c, filter, ctx)
                    })
                    .filter(|c| !crate::zones::changing_zones_with_entering(self, *c))
                    .collect();
                crate::target_groups::can_choose_together(self, filter, &cands, n, ctx)
            }
            CostPart::DiscardHand => true,
            CostPart::ExileSelf => so.is_some(),
            CostPart::Exile {
                filter,
                zone,
                count,
            } => {
                let n = self.eval_value(count, ctx).max(0) as usize;
                let cands: Vec<ObjectId> = self
                    .exile_cost_cards(p, *zone, filter, ctx)
                    .into_iter()
                    .filter(|c| {
                        cost_may_use_source(*c, src, ctx)
                            && crate::draw_rules::usable_for_cost(self, *c, filter, ctx)
                            && !crate::zones::changing_zones_with_entering(self, *c)
                    })
                    .collect();
                crate::target_groups::can_choose_together(self, filter, &cands, n, ctx)
            }
            CostPart::ReturnToHand { filter, count } => {
                let n = self.eval_value(count, ctx).max(0) as usize;
                self.objects_matching(filter, ctx)
                    .into_iter()
                    .filter(|o| self.obj(*o).controller == p)
                    .filter(|o| !crate::zones::changing_zones_with_entering(self, *o))
                    .count()
                    >= n
            }
            CostPart::ReturnSelfToHand => so.is_some_and(|o| o.zone == Zone::Battlefield),
            CostPart::RemoveCounters { kind, count } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                so.is_some_and(|o| {
                    crate::counter_rules::removable_from(self, o.id, Some(kind)) >= n
                })
            }
            CostPart::RemoveCountersFromAmong {
                kind,
                filter,
                count,
            } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let total: u32 = self
                    .objects_matching(filter, ctx)
                    .into_iter()
                    .map(|o| crate::counter_rules::removable_from(self, o, kind.as_ref()))
                    .sum();
                total >= n
            }
            // CR 614.17b: counters that can't be put on the source can't be a cost.
            CostPart::AddCounters { kind, .. } => {
                so.is_some_and(|o| !crate::counter_rules::counters_prevented(self, o.id, kind))
            }
            // Summoning sickness doesn't matter: this isn't {T} (CR 302.6).
            CostPart::TapUntapped { filter, count } => {
                let n = self.eval_value(count, ctx).max(0) as usize;
                let cands: Vec<ObjectId> = self
                    .objects_matching(filter, ctx)
                    .into_iter()
                    .filter(|o| {
                        let ob = self.obj(*o);
                        (ob.controller == p || filter_names_other_controller(filter))
                            && !ob.tapped
                            && !(taps_src && Some(*o) == src)
                    })
                    .collect();
                crate::target_groups::can_choose_together(self, filter, &cands, n, ctx)
            }
            CostPart::UntapTapped { filter, count } => {
                let n = self.eval_value(count, ctx).max(0) as usize;
                self.objects_matching(filter, ctx)
                    .into_iter()
                    // Whose permanents is the filter's ("an opponent controls").
                    .filter(|o| {
                        let ob = self.obj(*o);
                        ob.tapped
                            && !(untaps_src && Some(*o) == src)
                            && crate::counter_rules::can_untap_for_cost(self, *o)
                    })
                    .count()
                    >= n
            }
            // Crew (CR 702.122a): see `kw/crew.rs`.
            CostPart::TapTotalPower {
                filter,
                power,
                keyword,
            } => crate::kw::crew::total_power_payable(self, p, src, filter, power, *keyword, ctx),
            CostPart::PayEnergy(v) => {
                self.player(p).counter(counters::ENERGY) as i64 >= self.eval_value(v, ctx)
            }
            CostPart::PayPlayerCounters { kind, count } => {
                self.player(p).counter(kind) as i64 >= self.eval_value(count, ctx)
            }
            CostPart::Mill(v) => self.player(p).library.len() as i64 >= self.eval_value(v, ctx),
            CostPart::RevealFromHand { filter, count } => {
                let n = self.eval_value(count, ctx).max(0) as usize;
                let cands: Vec<ObjectId> = self
                    .player(p)
                    .hand
                    .iter()
                    .copied()
                    .filter(|c| {
                        Some(*c) != src && crate::draw_rules::usable_for_cost(self, *c, filter, ctx)
                    })
                    .collect();
                crate::target_groups::can_choose_together(self, filter, &cands, n, ctx)
            }
            CostPart::RevealSelf => so.is_some_and(|o| o.zone == Zone::Hand(p)),
            CostPart::RemoveCountersFromOne {
                kind,
                filter,
                count,
            } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                self.objects_matching(filter, ctx).into_iter().any(|o| {
                    self.obj(o).controller == p
                        && crate::counter_rules::removable_from(self, o, kind.as_ref()) >= n
                })
            }
            CostPart::ExertSelf => so.is_some(),
            CostPart::CollectEvidence(n) => {
                // Not the card being cast: it's on the stack by the time costs are paid
                // (CR 601.2a; Conspiracy Unraveler ruling).
                let total: u32 = self
                    .player(p)
                    .graveyard
                    .iter()
                    .filter(|c| Some(**c) != src)
                    .map(|c| self.mana_value_of(*c))
                    .sum();
                total >= *n
            }
            CostPart::CollectEvidenceOf(v) => {
                let n = self.eval_value(v, ctx).max(0) as u32;
                let total: u32 = self
                    .player(p)
                    .graveyard
                    .iter()
                    .filter(|c| Some(**c) != src)
                    .map(|c| self.mana_value_of(*c))
                    .sum();
                total >= n
            }
            CostPart::Forage => {
                let (cards, foods) = crate::kwa::evidence_forage::forageable(self, p, ctx);
                let cards = cards.iter();
                cards.filter(|c| cost_may_use_source(**c, src, ctx)).count() >= 3
                    || !foods.is_empty()
            }
            CostPart::PutFromHandOnLibrary { filter, count, .. } => {
                let n = self.eval_value(count, ctx).max(0) as usize;
                self.player(p)
                    .hand
                    .iter()
                    .filter(|c| {
                        Some(**c) != src
                            && crate::draw_rules::usable_for_cost(self, **c, filter, ctx)
                            && !crate::zones::changing_zones_with_entering(self, **c)
                    })
                    .count()
                    >= n
            }
            // CR 121.2b: a cost that includes drawing more cards than the player may draw
            // can't be paid.
            CostPart::Effect(e) => {
                // The player paying the cost performs the action ("you" is that player).
                let mut c = ctx.clone();
                c.controller = p;
                crate::draw_rules::as_cost(&mut c);
                crate::cost_effects::payable(self, e, &c).unwrap_or(true)
                    && crate::draw_rules::can_choose(self, e, &c)
                    && crate::life_totals::cost_life_gain_possible(self, e, &c)
            }
            CostPart::PayManaCostOf(s) => {
                crate::mana_abilities::can_pay_mana_cost_of(self, p, s, src, ctx)
            }
            CostPart::PayManaCostOfLess(s, n) => {
                crate::mana_abilities::can_pay_mana_cost_of_less(self, p, s, *n, src, ctx)
            }
            CostPart::Repeated { .. } => {
                let one = Cost {
                    mana: None,
                    parts: vec![part.clone()],
                };
                let flat = crate::kw::cumulative_upkeep::expand_repeated(self, &one, ctx);
                let chars = so.map(|o| o.chars.clone()).unwrap_or_default();
                let mut c = Ctx::new(src, p);
                c.cost_of = ctx.cost_of;
                c.ability_uid = ctx.ability_uid;
                self.can_pay_cost_optimistic_in(p, &flat, src, &chars, &c)
            }
            CostPart::OneOf(costs) => {
                let chars = so.map(|o| o.chars.clone()).unwrap_or_default();
                costs
                    .iter()
                    .any(|c| self.can_pay_cost_optimistic_in(p, c, src, &chars, ctx))
            }
            // See `cost_sets.rs`.
            CostPart::AnyNumberOf { part, min } => self.any_number_payable(p, part, *min, src, ctx),
            CostPart::AndPayItsManaCost(part) => {
                self.and_pay_its_mana_cost_payable(p, part, src, ctx)
            }
            // A part on its own (the total cost folds it into its mana): that much mana.
            CostPart::DefinedX(_) => {
                let one = Cost::free().with(part.clone());
                let chars = so.map(|o| o.chars.clone()).unwrap_or_default();
                self.can_pay_cost_optimistic_in(p, &one, src, &chars, ctx)
            }
        }
    }

    /// The cards an exile cost of `p`'s with the filter `filter` may exile from `zone`: from
    /// `p`'s own, unless the filter says whose they are ("Exile a Fungus card from a
    /// graveyard": owned by any player, `Filter::OwnedBy` among its parts), then from that
    /// zone of each such player (CR 118.3, 404.1).
    pub(crate) fn exile_cost_cards(
        &self,
        p: PlayerId,
        zone: ZoneKind,
        filter: &Filter,
        ctx: &Ctx,
    ) -> Vec<ObjectId> {
        let owner = match filter {
            Filter::And(v) => v.iter().find_map(|f| match f {
                Filter::OwnedBy(r) => Some(*r),
                _ => None,
            }),
            Filter::OwnedBy(r) => Some(*r),
            _ => None,
        };
        match (zone, owner) {
            (ZoneKind::Graveyard | ZoneKind::Hand | ZoneKind::Library, Some(rel))
                if rel != PlayerRel::You =>
            {
                self.players_in_game()
                    .into_iter()
                    .filter(|q| self.player_rel_matches(rel, *q, ctx))
                    .flat_map(|q| self.cost_zone_cards(q, zone))
                    .collect()
            }
            _ => self.cost_zone_cards(p, zone),
        }
    }

    fn cost_zone_cards(&self, p: PlayerId, zone: ZoneKind) -> Vec<ObjectId> {
        match zone {
            ZoneKind::Graveyard => self.player(p).graveyard.clone(),
            ZoneKind::Hand => self.player(p).hand.clone(),
            ZoneKind::Library => self.player(p).library.clone(),
            ZoneKind::Battlefield => self.permanents_controlled_by(p),
            // "Exile a spell you control".
            ZoneKind::Stack => self
                .stack
                .iter()
                .copied()
                .filter(|o| self.obj(*o).controller == p)
                .collect(),
            ZoneKind::Exile => self
                .exile
                .iter()
                .copied()
                .filter(|c| self.obj(*c).owner == p)
                .collect(),
            _ => vec![],
        }
    }

    /// Runs `f` with `tapped` among the permanents tapped to pay part of a total cost other
    /// than with mana (`Game::paid_otherwise`): they're tapped as that cost is paid, after
    /// mana abilities are activated (CR 601.2g–h), so the mana `f` pays can't come from
    /// sacrificing, exiling or returning them.
    pub fn with_paid_otherwise<T>(
        &mut self,
        tapped: &[ObjectId],
        f: impl FnOnce(&mut Game) -> T,
    ) -> T {
        let prev = self.paid_otherwise.clone();
        self.paid_otherwise.extend_from_slice(tapped);
        let r = f(self);
        self.paid_otherwise = prev;
        r
    }

    /// Pays a total cost: mana (activating mana abilities as needed) and all other parts
    /// (CR 601.2g–h). Errors leave partial state; callers roll back.
    pub fn pay_total_cost(
        &mut self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        spend: &SpendContext,
        ctx: &Ctx,
    ) -> Result<PaidCost, Illegal> {
        crate::mana_abilities::payments::of_one_cost(self, |g| {
            // Symbols left to the automatic payment, where another payment of life matters to it,
            // or is one with it.
            let settled = crate::life_payments::settle_symbols(g, p, cost, src, spend, ctx);
            let (cost, spend) = settled.as_ref().map_or((cost, spend), |(c, s)| (c, s));
            g.pay_total_cost_in_some_order(p, cost, src, spend, ctx)
        })
    }

    /// Takes back an attempt to pay a cost, whose parts are then paid in another order: with the
    /// payment of its mana the player chose, if they were asked.
    fn roll_back_payment(&mut self, snapshot: Game) {
        let chosen = self.special.payment_chosen.take();
        self.roll_back(snapshot);
        self.special.payment_chosen = chosen;
    }

    fn pay_total_cost_in_some_order(
        &mut self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        spend: &SpendContext,
        ctx: &Ctx,
    ) -> Result<PaidCost, Illegal> {
        // CR 601.2h: the costs may be paid in any order. If paying the mana tapped
        // permanents a "Tap an untapped [permanent] you control" part needs (a single
        // Desert can't pay both {1} and "Tap an untapped Desert you control"), choose
        // the permanents to tap first, then pay the mana with the others.
        let has_tap_untapped = cost.mana.is_some()
            && cost
                .parts
                .iter()
                .any(|c| matches!(c, CostPart::TapUntapped { .. }));
        // "Untap a tapped creature you control", "return a tapped creature you control to its
        // owner's hand" with a mana payment: if the tapped creatures don't suffice, or are needed
        // for the mana, tap untapped ones for mana first (Halo Fountain's and Spider-Sense's
        // rulings, CR 601.2g).
        let takes_tapped =
            cost.mana.is_some() && cost.parts.iter().any(crate::cost_rules::takes_tapped);
        if takes_tapped && !has_tap_untapped {
            let snapshot = self.clone();
            let nothing_first = crate::costs_export::attempt(|| {
                self.pay_total_cost_ordered(p, cost, src, spend, ctx, BeforeMana::Nothing)
            });
            return match nothing_first {
                Ok(paid) => Ok(paid),
                Err(_) => {
                    self.roll_back_payment(snapshot);
                    let how = |g: &Game, then: &Game, o: ObjectId| {
                        let (m, parts) = (cost.mana.as_ref()?, cost.parts.iter());
                        let mut ctx = ctx.clone();
                        ctx.cost_of = spend.cost_of;
                        let (spend, reserve) =
                            then.mana_payment(p, cost, m, parts, src, spend, &ctx);
                        crate::mana_abilities::plan_tapping(g, p, o, m, &spend, reserve)
                    };
                    crate::cost_rules::tap_for_mana_first(self, p, cost, src, ctx, &how);
                    self.pay_total_cost_ordered(p, cost, src, spend, ctx, BeforeMana::Nothing)
                }
            };
        }
        if !has_tap_untapped && self.pays_mana_last(p, cost, src, spend, ctx)? {
            return self.pay_total_cost_ordered(p, cost, src, spend, ctx, BeforeMana::OtherParts);
        }
        if !has_tap_untapped {
            return self.pay_total_cost_ordered(p, cost, src, spend, ctx, BeforeMana::Nothing);
        }
        let snapshot = self.clone();
        let nothing_first = crate::costs_export::attempt(|| {
            self.pay_total_cost_ordered(p, cost, src, spend, ctx, BeforeMana::Nothing)
        });
        match nothing_first {
            Ok(paid) => Ok(paid),
            Err(_) => {
                self.roll_back_payment(snapshot);
                self.pay_total_cost_ordered(p, cost, src, spend, ctx, BeforeMana::Taps)
            }
        }
    }

    /// [`Self::pay_total_cost`] with some parts of the cost paid before the mana.
    fn pay_total_cost_ordered(
        &mut self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        spend: &SpendContext,
        ctx: &Ctx,
        before_mana: BeforeMana,
    ) -> Result<PaidCost, Illegal> {
        let mut paid = PaidCost::default();
        // CR 702.24a: a repeated cost's total is determined as it's paid.
        let cost = &crate::kw::cumulative_upkeep::expand_repeated(self, cost, ctx);
        // "{X}, where X is ...": X generic mana, in a cost that contains {X} (CR 106.6).
        let (cost, defined_x) = crate::defined_x_costs::fold(self, cost, ctx);
        let cost = &cost;
        let spend = &SpendContext {
            has_x: spend.has_x || defined_x,
            ..spend.clone()
        };
        // "Waterbend {N}": what's tapped for it pays that much of its generic mana, and the rest is
        // paid with the cost's other mana (CR 701.67a-b).
        let waterbent = match crate::kwa::bending::waterbends(cost) {
            true => {
                let payable = |g: &Game, c: &Cost, need: crate::mana::CostNeed| {
                    g.mana_payable_leaving(p, c, src, spend, ctx, need, true)
                };
                let chosen = crate::kwa::bending::choose_tapped(self, p, cost, src, ctx, payable);
                Some(chosen.ok_or_else(|| Illegal("can't waterbend".into()))?)
            }
            false => None,
        };
        let cost = waterbent.as_ref().map_or(cost, |w| &w.cost);
        let mut spend = spend.clone();
        spend
            .cost_needs
            .extend(waterbent.as_ref().map(|w| w.needs()));
        let spend = &spend;
        let untaps_src = cost.has_untap();
        let (first, rest): (Vec<Instruction>, Vec<Instruction>) =
            crate::cost_order::instructions(&cost.parts)
                .into_iter()
                .partition(|i| match before_mana {
                    BeforeMana::Nothing => false,
                    // (With the source's own {T}, paid first of them: it can't be tapped for
                    // the others, CR 118.3.)
                    BeforeMana::Taps => i
                        .iter()
                        .any(|c| matches!(c, CostPart::TapUntapped { .. } | CostPart::Tap)),
                    BeforeMana::OtherParts => !crate::cost_order::pays_last(i),
                });
        match before_mana {
            BeforeMana::Nothing => {}
            BeforeMana::Taps => {
                for part in first.iter().flatten() {
                    if !self.cost_part_payable(p, part, src, cost.has_tap(), untaps_src, ctx) {
                        return Err(Illegal(format!("can't pay {part:?}")));
                    }
                }
                self.pay_parts(p, first, src, untaps_src, ctx, &mut paid)?;
            }
            BeforeMana::OtherParts => {
                // (The mana abilities have been activated.)
                self.check_relied_on(src, spend)?;
                let all: Vec<&CostPart> = cost.parts.iter().collect();
                self.check_parts_payable(p, cost, &all, src, ctx)?;
                self.pay_parts(p, first, src, untaps_src, ctx, &mut paid)?;
            }
        }
        let parts: Vec<&CostPart> = rest.iter().flatten().copied().collect();
        let together = parts.iter().any(|c| crate::cost_order::judged_together(c));
        // Mana first (mana abilities must be activated before costs are paid, 601.2g),
        // but a source the cost taps can't also be tapped for mana, and one the cost
        // untaps, sacrifices, exiles or returns can't be sacrificed for mana: reserve it.
        if let Some(m) = &cost.mana {
            if m.symbols.contains(&crate::mana::ManaSymbol::Infinity) {
                return Err(Illegal(
                    "unpayable cost: an object with no mana cost (CR 118.6)".into(),
                ));
            }
            let without_needs = spend.cost_needs.clone();
            let (spend, reserve) =
                self.mana_payment(p, cost, m, parts.iter().copied(), src, spend, ctx);
            let spend = &spend;
            // What the "Tap an untapped [permanent]" parts tapped first is tapped as the
            // total cost is paid, after the mana abilities (CR 601.2g–h): none of them may
            // be sacrificed for this mana (two Wild Cantors can't both pay {2} and be
            // tapped as Humans). Nor may what convoke and the like tapped. (Another part of the
            // cost may sacrifice it afterwards, as they're paid in any order.)
            let tapped_first = paid.tapped.clone();
            let tapped = self.paid_otherwise.iter().chain(&tapped_first).copied();
            let tapped = tapped.filter(|o| self.is_in_zone(*o, Zone::Battlefield));
            let tapped: Vec<ObjectId> = tapped.collect();
            let spent = self
                .with_paid_otherwise(&tapped_first, |g| {
                    // CR 601.2g-h: a permanent sacrificed for this mana first may be one of
                    // the cards an "exile ... from your graveyard" part then takes (Vault
                    // Robber with a Reckless Barbarian).
                    if !together || m.is_zero() {
                        return crate::mana_abilities::pay_mana(g, p, m, spend, reserve);
                    }
                    let chars = src.map(|s| g.obj(s).chars.clone()).unwrap_or_default();
                    let without = SpendContext {
                        cost_needs: without_needs,
                        ..spend.clone()
                    };
                    let fed = crate::cost_order::spend_with_fed_cards(
                        g, p, m, &parts, src, &chars, &without, reserve, ctx,
                    );
                    let way = fed.as_ref().unwrap_or(spend);
                    let others = |g: &Game| {
                        crate::cost_order::other_ways_with_fed_cards(
                            g, p, m, &parts, src, &chars, &without, reserve, ctx, way,
                        )
                    };
                    crate::mana_abilities::pay_mana_one_way(g, p, m, (way, &others), reserve)
                })
                .ok_or_else(|| Illegal("can't pay mana".into()))?;
            if tapped
                .iter()
                .any(|o| !self.is_in_zone(*o, Zone::Battlefield))
            {
                return Err(Illegal(
                    "a permanent tapped to pay the cost was removed for mana".into(),
                ));
            }
            self.players[p.idx()].mana_spent_this_turn += spent.len() as u32;
            paid.mana_spent = spent;
        }
        if waterbent.as_ref().is_some_and(|w| !w.pay(self, p)) {
            return Err(Illegal("can't tap what was to pay for waterbend".into()));
        }
        // Check all other parts are payable before paying any of them. (Mana abilities
        // activated above may have changed what's available, CR 121.8; callers roll back
        // a failed payment.)
        if before_mana != BeforeMana::OtherParts {
            self.check_relied_on(src, spend)?;
            self.check_parts_payable(p, cost, &parts, src, ctx)?;
        }
        self.pay_parts(p, rest, src, untaps_src, ctx, &mut paid)?;
        Ok(paid)
    }

    /// CR 601.2g–h: mana abilities are activated before the total cost of the spell `src` is
    /// paid. If one of them removed what gave the spell convoke (sacrificing Dazzling
    /// Theater), it doesn't have that when the cost is paid, and convoke can't have paid part
    /// of it ([`SpendContext::relied_on`]). (The parts of the cost are paid in any order: one
    /// of them may sacrifice Inspiring Statuary after it was tapped for improvise.)
    fn check_relied_on(
        &mut self,
        src: Option<ObjectId>,
        spend: &SpendContext,
    ) -> Result<(), Illegal> {
        let Some(spell) = src.filter(|_| !spend.relied_on.is_empty()) else {
            return Ok(());
        };
        // Abilities static abilities gave the spell as it was cast are lost if those no
        // longer apply (its source was sacrificed).
        crate::next_spell::recheck_static_cast_grants(self, spell);
        let has = |k: &KeywordKind| self.obj(spell).chars.has_keyword(*k);
        match spend.relied_on.iter().find(|k| !has(k)) {
            Some(k) => Err(Illegal(format!(
                "the spell no longer has {k:?} when its total cost is paid"
            ))),
            None => Ok(()),
        }
    }

    /// Pays instructions of a cost, one after another, in an order they can be paid in (CR
    /// 601.2h). What one instruction does is one event ("Sacrifice a Swamp and a Forest", CR
    /// 608.2f), but a land discarded for one and a land sacrificed for another aren't put into
    /// the graveyard together (CR 603.2c), and what the first does is seen by a creature that
    /// the next sacrifices (CR 603.10), also for a spell cast as another one resolves. (What
    /// players pay at the same time, or as permanents enter, is held together as one event:
    /// [`Game::batch_hold`].)
    fn pay_parts(
        &mut self,
        p: PlayerId,
        mut instructions: Vec<Instruction>,
        src: Option<ObjectId>,
        untaps_src: bool,
        ctx: &Ctx,
        paid: &mut PaidCost,
    ) -> Result<(), Illegal> {
        crate::cost_order::order_parts(&mut instructions);
        let mut order: Vec<&CostPart> = instructions.iter().flatten().copied().collect();
        let mut at = 0;
        let casting = ctx.cost_of == Some(crate::rule_statics::payment::CostOf::Spell);
        for i in 0..instructions.len() {
            if self.choose_life_payment(p, &mut instructions, i, src, ctx) {
                order = instructions.iter().flatten().copied().collect();
            }
            let instruction = &instructions[i];
            if casting {
                self.sequential_step();
            } else {
                self.action_boundary();
            }
            let mut pay = |g: &mut Game| -> Result<(), Illegal> {
                for part in instruction {
                    at += 1;
                    g.pay_cost_part(p, part, &order[at..], src, untaps_src, ctx, paid)?;
                }
                Ok(())
            };
            if instruction.len() == 1 || !matches!(instruction[0], CostPart::Effect(_)) {
                pay(self)?;
                continue;
            }
            // What's done for each of several age counters is one event, though each is an
            // action of its own (CR 702.24a; `cumulative_upkeep::expand_repeated`).
            let chosen = crate::for_each_events::chosen_for_each(instruction);
            self.batch_hold += 1;
            self.atomically(|g| {
                let result = match &chosen {
                    Some(e) => crate::for_each_events::pay_for_those_chosen(g, p, e, ctx),
                    None => pay(g),
                };
                g.batch_hold -= 1;
                g.run_post_replacement_effects();
                result
            })?;
            at += chosen.map_or(0, |e| e.len());
        }
        if !instructions.is_empty() {
            self.end_event_batch();
        }
        Ok(())
    }

    /// Of the payments of life among the instructions from the `i`th on, if that's one, puts the
    /// one the player makes first in its place ([`crate::life_payments::choose_first`]).
    /// Whether that's another.
    fn choose_life_payment(
        &mut self,
        p: PlayerId,
        instructions: &mut [Instruction],
        i: usize,
        src: Option<ObjectId>,
        ctx: &Ctx,
    ) -> bool {
        let life = |g: &Game, x: &Instruction| match x[..] {
            [CostPart::PayLife(v)] => Some(g.eval_value(v, ctx).max(0) as u32),
            _ => None,
        };
        if life(self, &instructions[i]).is_none() {
            return false;
        }
        let payments: Vec<(usize, u32)> = (i..instructions.len())
            .filter_map(|j| Some((j, life(self, &instructions[j])?)))
            .collect();
        let amounts: Vec<u32> = payments.iter().map(|(_, n)| *n).collect();
        let first = crate::life_payments::choose_first(self, p, &amounts, src, ctx);
        let first = payments.get(first).map_or(i, |(j, _)| *j);
        instructions.swap(i, first);
        first != i
    }

    /// Whether `parts` of `cost` can all be paid, each and together ("Partial payments are
    /// not allowed", CR 601.2h, 702.24a).
    fn check_parts_payable(
        &self,
        p: PlayerId,
        cost: &Cost,
        parts: &[&CostPart],
        src: Option<ObjectId>,
        ctx: &Ctx,
    ) -> Result<(), Illegal> {
        let all = || parts.iter().copied();
        let life_together = crate::life_payments::judged_together(self, p, all(), ctx);
        for part in parts {
            if !crate::cost_order::judged_together(part)
                && !(life_together && matches!(part, CostPart::PayLife(_)))
                && !self.cost_part_payable(p, part, src, cost.has_tap(), cost.has_untap(), ctx)
            {
                return Err(Illegal(format!("can't pay {part:?}")));
            }
        }
        if !crate::life_payments::payable(self, p, all(), ctx, 0) {
            return Err(Illegal("the payments of life can't all be made".into()));
        }
        if parts.iter().any(|c| crate::cost_order::judged_together(c))
            && !crate::cost_order::payable_together(self, p, parts, src, ctx)
        {
            return Err(Illegal("can't pay every part of the cost".into()));
        }
        if !crate::joint_costs::jointly_payable(self, p, parts, src, ctx) {
            return Err(Illegal("the parts of the cost can't all be paid".into()));
        }
        Ok(())
    }

    /// Whether the player pays the mana of `cost` after its other parts, which they may pay
    /// in any order (CR 601.2h). They're asked where it shows: a permanent's
    /// characteristics count its controller's unspent mana (Omnath, Locus of Mana), the
    /// mana is already in the pool (mana abilities are activated before any cost is paid,
    /// CR 601.2g) and another part may use that permanent.
    fn pays_mana_last(
        &mut self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        spend: &SpendContext,
        ctx: &Ctx,
    ) -> Result<bool, Illegal> {
        let Some(m) = &cost.mana else {
            return Ok(false);
        };
        if self.player(p).mana_pool.total() == 0
            || cost.parts.iter().all(cost_part_pays_last)
            || !crate::kw::unspent_mana_value::shapes_a_permanent_of(self, p)
        {
            return Ok(false);
        }
        let parts: Vec<&CostPart> = cost.parts.iter().collect();
        let (paid, reserve) = self.mana_payment(p, cost, m, parts.iter().copied(), src, spend, ctx);
        if m.is_zero() || !crate::mana_abilities::pool_pays(self, p, m, &paid) {
            return Ok(false);
        }
        let ask_order = |g: &mut Game| {
            let options = vec!["Pay the mana first".into(), "Pay the mana last".into()];
            g.ask_option(p, src, "Choose the order to pay the cost in", options) == 1
        };
        // Mana abilities are activated all the same for what the other parts take.
        let chars = src.map(|s| self.obj(s).chars.clone()).unwrap_or_default();
        let without = SpendContext {
            cost_needs: spend.cost_needs.clone(),
            ..paid.clone()
        };
        let together = parts.iter().any(|c| crate::cost_order::judged_together(c));
        let fed = together.then(|| {
            crate::cost_order::spend_with_fed_cards(
                self, p, m, &parts, src, &chars, &without, reserve, ctx,
            )
        });
        let way = fed.flatten().unwrap_or(paid);
        if !crate::mana_abilities::payments::activates_for_the_rest(self, p, &way) {
            return Ok(ask_order(self));
        }
        let others = |g: &Game| {
            crate::cost_order::other_ways_with_fed_cards(
                g, p, m, &parts, src, &chars, &without, reserve, ctx, &way,
            )
        };
        crate::mana_abilities::activate_and_order(self, p, m, (&way, &others), reserve, ask_order)
            .ok_or_else(|| Illegal("can't pay mana".into()))
    }

    /// How the mana `m` of `cost` is paid (with `parts` of it paid after): how mana may be spent on
    /// it, and the source, if the cost uses it itself.
    #[allow(clippy::too_many_arguments)]
    fn mana_payment<'a>(
        &self,
        p: PlayerId,
        cost: &Cost,
        m: &ManaCost,
        parts: impl Iterator<Item = &'a CostPart> + Clone,
        src: Option<ObjectId>,
        spend: &SpendContext,
        ctx: &Ctx,
    ) -> (SpendContext, Option<ObjectId>) {
        let reserve = if reserves_source(cost) || spend.keep_source {
            src
        } else {
            None
        };
        let spend = SpendContext {
            reserve_may_tap: !cost.has_tap(),
            // "Spend this mana only to ... pay a cost that contains {C}" (still {C}
            // when mana of any type may pay it, CR 609.4b).
            cost_has_colorless: m.symbols.iter().any(|s| {
                matches!(
                    s,
                    crate::mana::ManaSymbol::Colorless | crate::mana::ManaSymbol::AnyTypeColorless
                )
            }),
            // What the other parts take once the mana abilities are activated (CR
            // 601.2g–h), and what the caller needs then: the mana abilities keep
            // enough of it.
            cost_needs: {
                let mut needs = spend.cost_needs.clone();
                needs.extend(crate::cost_needs::cost_needs(
                    self,
                    p,
                    parts.clone(),
                    src,
                    ctx,
                ));
                needs
            },
            // (What they exile from the graveyard: `cost_order::spend_with_fed_cards`.)
            totals_needed: {
                let mut needed = spend.totals_needed.clone();
                let parts = parts.clone();
                let parts = parts.filter(|c| !crate::cost_order::judged_together(c));
                needed.extend(crate::cost_needs::totals_needed(self, p, parts, src, ctx));
                needed
            },
            life_needed: spend.life_needed
                + crate::cost_needs::life_needed(self, p, parts.clone(), ctx),
            energy_kept: spend.energy_kept + crate::cost_needs::energy_needed(self, parts, ctx),
            ..spend.clone()
        };
        (spend, reserve)
    }

    /// How the mana of the spell `id`'s total cost may be spent as it's cast with `opt` and the
    /// additional costs `extra` (CR 601.2g–h), restricted mana only if it may be spent on it (CR
    /// 106.6); `x_left`: how much of it is spent on X.
    pub(crate) fn spell_spend(
        &self,
        p: PlayerId,
        id: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        x_left: u32,
    ) -> SpendContext {
        let cost_rules = crate::payment_rules::spell_rules_for(chars, &opt.method);
        let terms = opt.permission.as_ref().map(|c| &c.terms);
        let defined_x = crate::defined_x_costs::has_defined_x;
        SpendContext {
            is_spell: true,
            is_ability: false,
            card_types: chars.card_types,
            subtypes: chars.subtypes.to_vec(),
            all_creature_types: crate::kw::changeling::every_creature_type(chars),
            // An {X} the text of the alternative cost defines counts too (CR 106.6:
            // "Spend this mana only on costs that contain {X}").
            has_x: crate::default_x::cost_has_x(chars, opt, extra)
                || opt.alt_cost.as_ref().is_some_and(defined_x)
                || defined_x(extra)
                || opt.extra_cost.as_ref().is_some_and(defined_x),
            source: Some(id),
            any_color: self.spent_as_any_color(p, id, opt),
            any_color_by: self.any_color_by(p, id, false),
            // "you may spend mana from snow sources as though it were mana of any color to
            // cast those spells".
            rules: crate::mana::SpendRules {
                snow_any_color: terms.is_some_and(|t| t.snow_as_any_color),
                ..Default::default()
            },
            check_only: false,
            class_level: false,
            cost_of: Some(crate::rule_statics::payment::CostOf::Spell),
            // "Spend only black mana on X".
            x_spend: crate::payment_rules::x_spend(&cost_rules, x_left),
            // "You can't spend mana to cast this spell": what's left is paid only with what
            // may pay mana symbols other than mana (life, CR 118.3).
            no_mana: crate::payment_rules::no_mana(&cost_rules),
            // "Spend only mana produced by basic lands to cast ~".
            only_from: crate::payment_rules::only_from(&cost_rules),
            life_announced: crate::cost_rules::life_announced(self, id),
            ..Default::default()
        }
    }

    /// Whether the total cost of the spell `id`, cast with `opt` and the additional costs `extra`
    /// and with `x` as its X, can be paid: with mana that may be spent on the spell (CR 106.6), and
    /// without a permanent that's both tapped for mana and to convoke or improvise it, which
    /// [`Self::payable_with_x`] doesn't look at (`castability-is-optimistic`).
    pub(crate) fn spendable_with_x(
        &self,
        p: PlayerId,
        id: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        x: u32,
    ) -> bool {
        self.with_some_repeats(p, id, chars, opt, extra, x, Self::spendable_with_repeats)
    }

    /// [`Self::spendable_with_x`] with the numbers of times `opt` says.
    fn spendable_with_repeats(
        &self,
        p: PlayerId,
        id: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        x: u32,
    ) -> bool {
        // The permanent to sacrifice for emerge, say, may still have to be chosen.
        let spendable = |opt: &CastOption, extra: &Cost| {
            self.spendable_with_repeats(p, id, chars, opt, extra, x)
        };
        let with_one = crate::kw::chosen_permanent::payable_with_one(
            self, p, id, chars, opt, extra, spendable,
        );
        if let Some(ok) = with_one {
            return ok;
        }
        let mut ctx = Ctx::new(Some(id), p);
        ctx.x = x as i32;
        let ways = self.total_cost_ways(p, id, chars, opt, x, extra);
        ways.into_iter().any(|w| {
            let raised = self.raised_to_minimum_total(p, id, chars, opt, x, &w.cost);
            raised
                .into_iter()
                .any(|c| self.total_spendable(p, id, chars, opt, extra, c, w.x_left, &ctx))
        })
    }

    /// [`Self::spendable_with_x`] for `total`, one of the total costs there are (with `x_left` of
    /// its generic mana for X), read in `ctx`: whether the casting pays it with the default choices.
    #[allow(clippy::too_many_arguments)]
    fn total_spendable(
        &self,
        p: PlayerId,
        id: ObjectId,
        chars: &Characteristics,
        opt: &CastOption,
        extra: &Cost,
        total: Cost,
        x_left: u32,
        ctx: &Ctx,
    ) -> bool {
        let as_announced = spell_cost_ctx(p, id, ctx.x.max(0) as u32);
        let cost = (total.clone(), x_left);
        if !self.total_cost_payable_as(id, chars, opt, cost, &as_announced) {
            return false;
        }
        let total = crate::cost_rules::as_announced(self, id, total);
        let total = self.with_other_ways_of_spending(p, id, chars, opt, total);
        // (With each way of paying its {2/C} symbols: mana that can't be spent on the spell
        // counted as the first that could be payable was looked for.)
        let mut rests = crate::kw::rests_otherwise(self, p, id, chars, &opt.method, &total);
        let generic = |c: &Cost| c.mana.as_ref().map_or(0, |m| m.generic_amount());
        let payable = |rest: &Cost| {
            // (Convoke and the like pay for X first, as when the cost is paid.)
            let otherwise = generic(&total).saturating_sub(generic(rest));
            let x_left = x_left.saturating_sub(otherwise);
            let spend = SpendContext {
                mana_paid_otherwise: rest.mana != total.mana,
                ..self.spell_spend(p, id, chars, opt, extra, x_left)
            };
            self.mana_payable(p, rest, Some(id), &spend, ctx)
        };
        // What convoke and the like pay is settled by paying, on a copy of the game.
        let paid = || {
            let mut g = crate::mana_abilities::looking_ahead(self);
            let with_life = crate::cost_rules::PaidWithLife {
                life: crate::cost_rules::life_announced(self, id),
                mana: 0,
            };
            let total = (total.clone(), with_life);
            g.pay_for_spell(p, id, chars, opt, extra, total, x_left, ctx)
                .is_ok()
        };
        // (With mana alone first: it may take what gives the spell improvise.)
        if payable(&total) {
            return true;
        }
        if rests.iter().any(|rest| rest.mana == total.mana) {
            // (A creature may be tapped for mana first, to be returned for web-slinging.)
            let tapped_first = total.parts.iter().any(crate::cost_rules::takes_tapped);
            if tapped_first && paid() {
                return true;
            }
        }
        // (Delve may exile more cards than it counted on, with mana that can't be spent on the
        // spell: those of permanents sacrificed for their mana.)
        let fed = crate::kw::delve::could_be_fed(self, p, chars, &opt.method);
        for m in rests.iter_mut().filter_map(|rest| rest.mana.as_mut()) {
            m.reduce_generic(fed);
        }
        rests.retain(|rest| rest.mana != total.mana);
        rests.iter().any(payable) && paid()
    }

    /// Whether the mana of `cost`, the total cost of `src` or of an ability of it, could be
    /// paid with the mana `spend` allows (CR 106.6), which the optimistic checks don't look
    /// at.
    pub(crate) fn mana_payable(
        &self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        spend: &SpendContext,
        ctx: &Ctx,
    ) -> bool {
        if let Some(ways) = crate::kwa::bending::ways_to_pay(self, p, cost, src, ctx) {
            let mut ways = ways.iter();
            return ways.any(|c| self.mana_payable(p, c, src, spend, ctx));
        }
        if let Some(ways) = crate::life_payments::symbol_ways(self, p, cost, spend, ctx) {
            let mut ways = ways.iter();
            return ways.any(|w| self.mana_payable(p, &w.cost, src, &w.spend(spend), ctx));
        }
        let need = crate::mana::CostNeed::default();
        self.mana_payable_leaving(p, cost, src, spend, ctx, need, false)
            .is_some()
    }

    /// [`Self::mana_payable`], and what the payment planned costs besides permanents tapped for
    /// mana.
    fn mana_price(
        &self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        spend: &SpendContext,
        ctx: &Ctx,
    ) -> Option<Price> {
        if crate::kwa::bending::waterbends(cost) {
            let payable = self.mana_payable(p, cost, src, spend, ctx);
            return payable.then(Price::default);
        }
        if let Some(ways) = crate::life_payments::symbol_ways(self, p, cost, spend, ctx) {
            let ways = self.ways_with_life(p, &ways, src, spend, ctx).into_iter();
            let ways: Vec<_> = ways.map(|(_, way)| way).collect();
            return crate::mana_abilities::life_for_symbols::price(self, p, &ways);
        }
        let need = crate::mana::CostNeed::default();
        let paid = self.mana_payable_leaving(p, cost, src, spend, ctx, need, true)?;
        Some(paid.1)
    }

    /// The `ways` to pay for the symbols of a cost of `src` ([`crate::life_payments::symbol_ways`])
    /// as its mana is planned in each, with which of them it is; not those for which there can't be
    /// the cards another part of the cost exiles from the graveyard.
    pub(crate) fn ways_with_life(
        &self,
        p: PlayerId,
        ways: &[crate::life_payments::SymbolWay],
        src: Option<ObjectId>,
        spend: &SpendContext,
        ctx: &Ctx,
    ) -> Vec<(usize, crate::mana_abilities::life_for_symbols::WithLife)> {
        let mut ctx = ctx.clone();
        ctx.cost_of = spend.cost_of;
        let with_life = |way: &crate::life_payments::SymbolWay| {
            let (cost, mana) = (&way.cost, way.cost.mana.as_ref()?);
            let parts: Vec<&CostPart> = cost.parts.iter().collect();
            let before = way.spend(spend);
            let (mut spend, reserve) =
                self.mana_payment(p, cost, mana, parts.iter().copied(), src, &before, &ctx);
            if !mana.is_zero() && parts.iter().any(|c| crate::cost_order::judged_together(c)) {
                let chars = src.map(|s| self.obj(s).chars.clone()).unwrap_or_default();
                spend.cost_needs = before.cost_needs;
                spend = crate::cost_order::spend_with_fed_cards(
                    self, p, mana, &parts, src, &chars, &spend, reserve, &ctx,
                )?;
            }
            Some(crate::mana_abilities::life_for_symbols::WithLife {
                mana: mana.clone(),
                spend,
                reserve,
                life: way.life,
                announced: way.announced,
            })
        };
        let ways = ways.iter().enumerate();
        ways.filter_map(|(i, way)| Some((i, with_life(way)?)))
            .collect()
    }

    /// [`Self::mana_payable`], leaving what `need`s to be there once the mana abilities are
    /// activated: what the payment planned would leave for it, and what that costs if it's
    /// `priced`.
    #[allow(clippy::too_many_arguments)]
    fn mana_payable_leaving(
        &self,
        p: PlayerId,
        cost: &Cost,
        src: Option<ObjectId>,
        spend: &SpendContext,
        ctx: &Ctx,
        need: crate::mana::CostNeed,
        priced: bool,
    ) -> Option<(Vec<ObjectId>, Price)> {
        let Some(m) = &cost.mana else {
            let left = need.pool.get(..need.count)?;
            return Some((left.to_vec(), Price::default()));
        };
        let mut ctx = ctx.clone();
        ctx.cost_of = spend.cost_of;
        let mut spend = spend.clone();
        spend.cost_needs.insert(0, need);
        let parts: Vec<&CostPart> = cost.parts.iter().collect();
        let without_needs = spend.cost_needs.clone();
        let (mut spend, reserve) =
            self.mana_payment(p, cost, m, parts.iter().copied(), src, &spend, &ctx);
        // A permanent sacrificed for this mana may be one of the cards a graveyard-exile part
        // takes (CR 601.2g-h), as in `pay_total_cost`.
        if !m.is_zero() && parts.iter().any(|c| crate::cost_order::judged_together(c)) {
            let chars = src.map(|s| self.obj(s).chars.clone()).unwrap_or_default();
            spend.cost_needs = without_needs;
            spend = crate::cost_order::spend_with_fed_cards(
                self, p, m, &parts, src, &chars, &spend, reserve, &ctx,
            )?;
            if spend.cost_needs[0].count == 0 && !priced {
                return Some((Vec::new(), Price::default()));
            }
        }
        if spend.cost_needs[0].count == 0 && !priced {
            // (Whichever payment it is.)
            let payable = crate::mana_abilities::payable_by(self, p, m, &spend, reserve);
            return payable.then(|| (Vec::new(), Price::default()));
        }
        let plan = crate::mana_abilities::plan_payment_by(self, p, m, &spend, reserve)?;
        let price = Price::of(self, p, &plan, &spend);
        let left = crate::mana_abilities::left_for_needs(self, &plan, &spend);
        Some((left.into_iter().next()?, price))
    }

    /// Pays one part of a cost, the parts `later` after it. `untaps_src`: the cost also has
    /// {Q}, so the source isn't one of the permanents untapped for "Untap a tapped
    /// [permanent] you control" (even if a stun counter kept it tapped, CR 122.1d).
    #[allow(clippy::too_many_arguments)]
    fn pay_cost_part(
        &mut self,
        p: PlayerId,
        part: &CostPart,
        later: &[&CostPart],
        src: Option<ObjectId>,
        untaps_src: bool,
        ctx: &Ctx,
        paid: &mut PaidCost,
    ) -> Result<(), Illegal> {
        let bad = |s: &str| Err(Illegal(s.to_string()));
        // CR 601.2h: the parts of a cost are paid one after another; what paying one
        // changed (a +1/+1 counter removed) is seen by the next ("sacrifice a creature
        // with power 1 or greater", Falco Spara's ruling).
        if self.dirty {
            self.recompute();
        }
        // A part paid with the source can't be paid once the source has left (sacrificed
        // for mana as the cost was being paid): it's a new object (CR 400.7, 601.2h).
        if uses_source(part) && src.is_some_and(|s| !self.is_live(s)) {
            return bad("its source has left");
        }
        match part {
            CostPart::And => {}
            CostPart::Tap => {
                let s = src.ok_or_else(|| Illegal("no source".into()))?;
                if !self.tap_with(s, false, Some(p), false) {
                    return bad("can't tap");
                }
            }
            CostPart::Untap => {
                let s = src.ok_or_else(|| Illegal("no source".into()))?;
                let o = self.obj(s);
                if o.zone != Zone::Battlefield
                    || !o.tapped
                    || !crate::counter_rules::can_untap_for_cost(self, s)
                {
                    return bad("can't untap");
                }
                // A stun counter's replacement effect may replace the untap (the counter is
                // removed and the permanent stays tapped); the cost is still paid
                // (CR 122.1d).
                self.untap(s);
            }
            CostPart::PayLife(v) => {
                let n = self.eval_value(v, ctx).max(0) as u32;
                if !self.may_pay_life_for_cost(p, n, ctx) || !self.pay_life(p, n) {
                    return bad("can't pay life");
                }
                paid.life += n;
            }
            CostPart::Loyalty(n) => {
                let s = src.ok_or_else(|| Illegal("no source".into()))?;
                if *n > 0 {
                    self.put_counters(
                        Entity::Object(s),
                        counters::LOYALTY,
                        *n as u32,
                        crate::event_causes::CounterPut::cost(p, Some(s), ctx),
                    );
                } else if *n < 0 {
                    let removed = self.remove_counters_by(
                        Entity::Object(s),
                        counters::LOYALTY,
                        (-*n) as u32,
                        Some(p),
                    );
                    if removed < (-*n) as u32 {
                        return bad("not enough loyalty");
                    }
                    paid.loyalty_removed += removed;
                }
            }
            CostPart::SacrificeSelf => {
                let s = src.ok_or_else(|| Illegal("no source".into()))?;
                paid.objects.push(s);
                paid.sacrificed.push(s);
                paid.moved_self.push(s);
                if self.sacrifice(s, p).is_none() && self.is_live(s) {
                    return bad("can't sacrifice");
                }
            }
            CostPart::Sacrifice { filter, count } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let cands: Vec<ObjectId> = self
                    .objects_matching(filter, ctx)
                    .into_iter()
                    .filter(|o| {
                        self.obj(*o).controller == p && self.may_sacrifice_for_cost(*o, ctx)
                    })
                    // A mana ability activated to pay another cost doesn't sacrifice the
                    // object that cost is for (see `Game::mana_reserve`), nor what the
                    // payment's later mana abilities need (`Game::mana_keep`).
                    .filter(|o| Some(*o) != self.mana_reserve && !self.mana_keep.contains(o))
                    // Nor what convoke or improvise tapped for the spell being cast: that's
                    // tapped after mana abilities are activated (CR 601.2g–h).
                    .filter(|o| {
                        !(self.paid_otherwise.contains(o)
                            && src.is_some_and(|s| self.is_in_zone(s, Zone::Battlefield)))
                    })
                    .filter(|o| !crate::zones::changing_zones_with_entering(self, *o))
                    .collect();
                if !crate::target_groups::can_choose_together(self, filter, &cands, n as usize, ctx)
                {
                    return bad("not enough to sacrifice");
                }
                let prompt = "Choose permanents to sacrifice (cost)";
                let pick = crate::cost_order::choose(
                    self, p, src, prompt, part, filter, cands, n, later, ctx,
                );
                // The permanents one cost sacrifices leave the battlefield together, so
                // their leaves-the-battlefield abilities see each other (CR 603.10a):
                // "Sacrifice three white creatures" with Teysa, Orzhov Scion among them.
                paid.objects.extend(pick.iter().copied());
                paid.sacrificed.extend(pick.iter().copied());
                let what: Vec<(ObjectId, PlayerId)> = pick.iter().map(|o| (*o, p)).collect();
                self.sacrifice_simultaneously(&what);
            }
            CostPart::DiscardSelf => {
                let s = src.ok_or_else(|| Illegal("no source".into()))?;
                paid.objects.push(s);
                paid.moved_self.push(s);
                if self.discard_for_cost(p, s, src).is_none() {
                    return bad("can't discard");
                }
            }
            CostPart::Discard {
                filter,
                count,
                random,
            } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let cands: Vec<ObjectId> = self
                    .player(p)
                    .hand
                    .iter()
                    .copied()
                    .filter(|c| {
                        Some(*c) != src && crate::draw_rules::usable_for_cost(self, *c, filter, ctx)
                    })
                    // Nor, for a mana ability activated to pay another cost, the card that
                    // cost is for or what the payment needs later (`Game::mana_keep`).
                    .filter(|c| Some(*c) != self.mana_reserve && !self.mana_keep.contains(c))
                    // CR 614.13a: nor, as a permanent enters (Mox Diamond), a card entering or
                    // being discarded at the same time.
                    .filter(|c| !crate::zones::changing_zones_with_entering(self, *c))
                    .collect();
                if !crate::target_groups::can_choose_together(self, filter, &cands, n as usize, ctx)
                {
                    return bad("not enough cards");
                }
                let pick = if *random {
                    use rand::seq::SliceRandom;
                    let mut c = cands.clone();
                    c.shuffle(&mut self.rng);
                    c.into_iter().take(n as usize).collect()
                } else {
                    let prompt = "Choose cards to discard (cost)";
                    crate::cost_order::choose(
                        self, p, src, prompt, part, filter, cands, n, later, ctx,
                    )
                };
                let mut discarded = 0;
                for c in pick {
                    paid.objects.push(c);
                    discarded += usize::from(self.discard_for_cost(p, c, src).is_some());
                }
                if *random {
                    let what = crate::random_acts::DISCARDED_AT_RANDOM;
                    crate::random_acts::acted(self, p, what, src, discarded);
                }
            }
            CostPart::DiscardHand => {
                for c in self.player(p).hand.clone() {
                    paid.objects.push(c);
                    self.discard_for_cost(p, c, src);
                }
            }
            CostPart::ExileSelf => {
                let s = src.ok_or_else(|| Illegal("no source".into()))?;
                paid.objects.push(s);
                paid.moved_self.push(s);
                self.exile_object(s, src);
            }
            CostPart::Exile {
                filter,
                zone,
                count,
            } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let cands: Vec<ObjectId> = self
                    .exile_cost_cards(p, *zone, filter, ctx)
                    .into_iter()
                    .filter(|c| {
                        cost_may_use_source(*c, src, ctx)
                            && crate::draw_rules::usable_for_cost(self, *c, filter, ctx)
                            && Some(*c) != self.mana_reserve
                            && !self.mana_keep.contains(c)
                            && !crate::zones::changing_zones_with_entering(self, *c)
                    })
                    .collect();
                // ("Exile two cards from a single graveyard": they must be chosen together,
                // see `target_groups::choose_together`.)
                if !crate::target_groups::can_choose_together(self, filter, &cands, n as usize, ctx)
                {
                    return bad("not enough cards to exile");
                }
                let prompt = "Choose cards to exile (cost)";
                let pick = crate::cost_order::choose(
                    self, p, src, prompt, part, filter, cands, n, later, ctx,
                );
                for c in pick {
                    paid.objects.push(c);
                    paid.exiled.push(c);
                    self.exile_object(c, src);
                }
            }
            CostPart::ReturnToHand { filter, count } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let cands: Vec<ObjectId> = self
                    .objects_matching(filter, ctx)
                    .into_iter()
                    .filter(|o| self.obj(*o).controller == p)
                    .filter(|o| !crate::zones::changing_zones_with_entering(self, *o))
                    .collect();
                let prompt = "Choose permanents to return (cost)";
                let pick = crate::cost_order::choose(
                    self, p, src, prompt, part, filter, cands, n, later, ctx,
                );
                for o in pick {
                    let owner = self.obj(o).owner;
                    paid.objects.push(o);
                    self.move_object(o, Zone::Hand(owner), MoveCause::Cost, Some(p));
                }
            }
            CostPart::ReturnSelfToHand => {
                let s = src.ok_or_else(|| Illegal("no source".into()))?;
                let owner = self.obj(s).owner;
                self.move_object(s, Zone::Hand(owner), MoveCause::Cost, Some(p));
            }
            CostPart::RemoveCounters { kind, count } => {
                let s = src.ok_or_else(|| Illegal("no source".into()))?;
                let n = self.eval_value(count, ctx).max(0) as u32;
                if self.remove_counters_by(Entity::Object(s), kind, n, Some(p)) < n {
                    return bad("not enough counters");
                }
            }
            CostPart::RemoveCountersFromAmong {
                kind,
                filter,
                count,
            } => {
                // The player chooses each counter: which permanent, then which kind
                // (CR 118.3).
                let n = self.eval_value(count, ctx).max(0) as u32;
                for _ in 0..n {
                    let kinds_on = |g: &Game, o: ObjectId| -> Vec<CounterKind> {
                        let there = Entity::Object(o);
                        let there =
                            crate::counter_rules::removable_counters(g, there, kind.as_ref());
                        there.into_iter().map(|(k, _)| k).collect()
                    };
                    let cands: Vec<ObjectId> = self
                        .objects_matching(filter, ctx)
                        .into_iter()
                        .filter(|o| !kinds_on(self, *o).is_empty())
                        .collect();
                    if cands.is_empty() {
                        return bad("not enough counters");
                    }
                    let Some(o) = self
                        .ask_objects(
                            p,
                            src,
                            "Choose a permanent to remove a counter from (cost)",
                            cands,
                            1,
                            1,
                        )
                        .into_iter()
                        .next()
                    else {
                        return bad("not enough counters");
                    };
                    let kinds = kinds_on(self, o);
                    let names = kinds.iter().map(|k| k.to_string()).collect();
                    let i =
                        self.ask_option(p, src, "Choose a kind of counter to remove (cost)", names);
                    let k = kinds[i.min(kinds.len() - 1)].clone();
                    if self.remove_counters_by(Entity::Object(o), &k, 1, Some(p)) < 1 {
                        return bad("not enough counters");
                    }
                }
            }
            CostPart::AddCounters { kind, count } => {
                let s = src.ok_or_else(|| Illegal("no source".into()))?;
                let n = self.eval_value(count, ctx).max(0) as u32;
                self.put_counters(
                    Entity::Object(s),
                    kind,
                    n,
                    crate::event_causes::CounterPut::cost(p, src, ctx),
                );
            }
            CostPart::TapUntapped { filter, count } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let cands: Vec<ObjectId> = self
                    .objects_matching(filter, ctx)
                    .into_iter()
                    // Yours, unless the filter says whose ("an opponent controls").
                    .filter(|o| {
                        (self.obj(*o).controller == p || filter_names_other_controller(filter))
                            && !self.obj(*o).tapped
                    })
                    // A mana ability activated to pay another cost doesn't tap the object
                    // that cost is for, unless that cost allows it, nor what the payment
                    // needs later (`Game::mana_keep`).
                    .filter(|o| {
                        let may = |m: &crate::mana_abilities::PlannedMana| m.taps_reserve;
                        (Some(*o) != self.mana_reserve
                            || self.mana_planned.as_ref().is_some_and(may))
                            && !self.mana_keep.contains(o)
                    })
                    .collect();
                if !crate::target_groups::can_choose_together(self, filter, &cands, n as usize, ctx)
                {
                    return bad("not enough untapped permanents");
                }
                let cands = crate::mana_abilities::best_to_tap(self, p, cands);
                let pick =
                    crate::joint_costs::choose_to_tap(self, p, src, filter, cands, n, later, ctx);
                for o in pick {
                    paid.objects.push(o);
                    paid.tapped.push(o);
                    self.tap_with(o, false, Some(p), false);
                }
            }
            // Crew (CR 702.122a): see `kw/crew.rs`.
            CostPart::TapTotalPower {
                filter,
                power,
                keyword,
            } => {
                let tapped = crate::kw::crew::pay_total_power(
                    self, p, src, filter, power, *keyword, later, ctx,
                )?;
                paid.objects.extend(tapped);
            }
            CostPart::UntapTapped { filter, count } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let cands: Vec<ObjectId> = self
                    .objects_matching(filter, ctx)
                    .into_iter()
                    // Whose permanents is the filter's ("an opponent controls").
                    .filter(|o| {
                        let ob = self.obj(*o);
                        ob.tapped
                            && !(untaps_src && Some(*o) == src)
                            && !self.mana_keep.contains(o)
                            && crate::counter_rules::can_untap_for_cost(self, *o)
                    })
                    .collect();
                if (cands.len() as u32) < n {
                    return bad("not enough tapped permanents");
                }
                let pick =
                    self.ask_objects(p, src, "Choose permanents to untap (cost)", cands, n, n);
                // A stun counter's replacement effect may replace an untap; the cost is still
                // paid (CR 122.1d).
                for o in pick {
                    paid.untapped.push(o);
                    self.untap(o);
                }
            }
            CostPart::PayEnergy(v) => {
                let n = self.eval_value(v, ctx).max(0) as u32;
                if self.remove_counters_by(Entity::Player(p), counters::ENERGY, n, Some(p)) < n {
                    return bad("not enough energy");
                }
            }
            CostPart::PayPlayerCounters { kind, count } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                if self.remove_counters_by(Entity::Player(p), kind, n, Some(p)) < n {
                    return bad("not enough counters");
                }
            }
            CostPart::Mill(v) => {
                let n = self.eval_value(v, ctx).max(0) as u32;
                // "the milled card" (Charmed Pendant): what the cost moved.
                let milled = self.mill_seen(p, n);
                paid.objects
                    .extend((milled.found.iter()).filter_map(|o| self.obj(*o).prev));
                paid.objects.extend(milled.seen);
            }
            CostPart::RevealFromHand { filter, count } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let cands: Vec<ObjectId> = self
                    .player(p)
                    .hand
                    .iter()
                    .copied()
                    .filter(|c| {
                        Some(*c) != src && crate::draw_rules::usable_for_cost(self, *c, filter, ctx)
                    })
                    .collect();
                if !crate::target_groups::can_choose_together(self, filter, &cands, n as usize, ctx)
                {
                    return bad("not enough cards to reveal");
                }
                let pick = crate::target_groups::choose_together(
                    self,
                    p,
                    src,
                    "Choose cards to reveal (cost)",
                    filter,
                    cands,
                    n,
                    n,
                    ctx,
                );
                // CR 701.20a: revealed until the spell or ability leaves the stack.
                crate::reveal::reveal_in(self, p, &pick, Some(ctx));
                paid.objects.extend(pick);
            }
            CostPart::RevealSelf => {
                let s = src.ok_or_else(|| Illegal("no source".into()))?;
                if self.obj(s).zone != Zone::Hand(p) {
                    return bad("not in hand");
                }
                crate::reveal::reveal_in(self, p, &[s], Some(ctx));
            }
            CostPart::RemoveCountersFromOne {
                kind,
                filter,
                count,
            } => {
                // One permanent, then each counter's kind (CR 118.3).
                let n = self.eval_value(count, ctx).max(0) as u32;
                let total = |g: &Game, o: ObjectId| {
                    crate::counter_rules::removable_from(g, o, kind.as_ref())
                };
                let cands: Vec<ObjectId> = self
                    .objects_matching(filter, ctx)
                    .into_iter()
                    .filter(|o| self.obj(*o).controller == p && total(self, *o) >= n)
                    .collect();
                if cands.is_empty() {
                    return bad("not enough counters");
                }
                let o = self
                    .ask_objects(
                        p,
                        src,
                        "Choose a permanent to remove counters from (cost)",
                        cands.clone(),
                        1,
                        1,
                    )
                    .into_iter()
                    .next()
                    .filter(|o| cands.contains(o))
                    .unwrap_or(cands[0]);
                for _ in 0..n {
                    let kinds: Vec<CounterKind> = match kind {
                        Some(k) => vec![k.clone()],
                        None => {
                            let there = Entity::Object(o);
                            let there = crate::counter_rules::removable_counters(self, there, None);
                            there.into_iter().map(|(k, _)| k).collect()
                        }
                    };
                    if kinds.is_empty() {
                        return bad("not enough counters");
                    }
                    let i = if kinds.len() == 1 {
                        0
                    } else {
                        let names = kinds.iter().map(|k| k.to_string()).collect();
                        self.ask_option(p, src, "Choose a kind of counter to remove (cost)", names)
                    };
                    let k = kinds[i.min(kinds.len() - 1)].clone();
                    if self.remove_counters_by(Entity::Object(o), &k, 1, Some(p)) < 1 {
                        return bad("not enough counters");
                    }
                }
                paid.objects.push(o);
            }
            CostPart::ExertSelf => {
                if let Some(s) = src {
                    crate::kwa::exert::exert(self, s, p);
                }
            }
            CostPart::CollectEvidence(_) | CostPart::CollectEvidenceOf(_) => {
                let n = crate::cost_order::evidence_of(self, part, ctx);
                // The cards that foraging or other evidence takes after it aren't these too.
                let fits = |g: &Game, evidence: &[ObjectId]| {
                    crate::cost_order::payable_without(g, p, later, src, ctx, evidence)
                };
                if !crate::kwa::evidence_forage::collect_evidence_without(
                    self,
                    p,
                    n,
                    src,
                    &[],
                    &fits,
                ) {
                    return bad("can't collect evidence");
                }
            }
            CostPart::Forage => {
                if !crate::kwa::evidence_forage::forage(self, p, src, ctx) {
                    return bad("can't forage");
                }
            }
            CostPart::PutFromHandOnLibrary { filter, count, top } => {
                let n = self.eval_value(count, ctx).max(0) as u32;
                let cands: Vec<ObjectId> = self
                    .player(p)
                    .hand
                    .iter()
                    .copied()
                    .filter(|c| {
                        Some(*c) != src
                            && crate::draw_rules::usable_for_cost(self, *c, filter, ctx)
                            && !crate::zones::changing_zones_with_entering(self, *c)
                    })
                    .collect();
                // They're put there in the order chosen (CR 401.4).
                let pick = self.ask_objects_in_order(
                    p,
                    src,
                    "Choose cards to put on your library (cost)",
                    cands,
                    n,
                    n,
                );
                for c in pick {
                    self.move_object_ev(MoveEv {
                        obj: c,
                        to: Zone::Library(p),
                        pos: if *top {
                            LibraryPosition::Top
                        } else {
                            LibraryPosition::Bottom
                        },
                        cause: MoveCause::Cost,
                        by: Some(p),
                        etb: EtbInfo::default(),
                        source: src,
                    });
                }
            }
            CostPart::Effect(e) => {
                // The player paying the cost performs the action ("you" is that player).
                let mut c = ctx.clone();
                c.controller = p;
                // Counters it puts are put as a cost, not by an effect (CR 118, 602.2b), unless
                // the cost is part of one.
                c.paying_cost = !ctx.cost_is_part_of_an_effect();
                let restricted = crate::cost_effects::as_paid(self, e, &c);
                crate::cost_effects::note_able_opponents(self, e, &mut c);
                self.exec(restricted.as_ref().unwrap_or(e), &mut c);
                // "Unattach an Equipment from ~": the Equipment ("that Equipment's mana
                // value") and what it was attached to.
                if let Some(v) = c.vars.get(&crate::zones::UNATTACHED) {
                    let from = c.vars.get(&crate::zones::UNATTACHED_FROM);
                    for (i, o) in v.iter().filter_map(|x| x.object()).enumerate() {
                        let h = from.and_then(|f| f.get(i)).copied();
                        paid.unattached.push((o, h));
                    }
                }
                crate::dice::note_cost_roll(e, &c, paid);
                // CR 607.2q: cards the action exiled ("behold a Goblin and exile it") were
                // exiled to pay the cost.
                if let Some(v) = c.vars.get(&vars::IT) {
                    for o in v.iter().filter_map(|x| x.object()) {
                        if self.obj(o).zone == Zone::Exile && !paid.objects.contains(&o) {
                            paid.objects.push(o);
                        } else if let (Effect::Move { .. }, true, Some(prev)) =
                            (&**e, self.obj(o).zone.is_public(), self.obj(o).prev)
                        {
                            // CR 400.7j: a card the cost put into a graveyard ("Put a card
                            // exiled with ~ into its owner's graveyard: Counter target
                            // spell if it has the same name as that card") is found there.
                            if !paid.objects.contains(&prev) {
                                paid.objects.push(prev);
                            }
                        }
                    }
                }
                // CR 119.7: a cost that has a player who can't gain life gain life can't be
                // paid — "have an opponent gain 3 life" with an opponent chosen as it's
                // paid who can't.
                if !crate::life_totals::cost_life_gain_possible(self, e, &c) {
                    return bad("that player can't gain life");
                }
            }
            CostPart::PayManaCostOf(s) => {
                if !crate::mana_abilities::pay_mana_cost_of(self, p, s, src, ctx) {
                    return bad("can't pay mana cost");
                }
            }
            CostPart::PayManaCostOfLess(s, n) => {
                if !crate::mana_abilities::pay_mana_cost_of_less(self, p, s, *n, src, ctx) {
                    return bad("can't pay mana cost");
                }
            }
            CostPart::Repeated { .. } => {
                let one = Cost {
                    mana: None,
                    parts: vec![part.clone()],
                };
                let flat = crate::kw::cumulative_upkeep::expand_repeated(self, &one, ctx);
                let spend = SpendContext {
                    is_ability: true,
                    source: src,
                    cost_of: ctx.cost_of,
                    purpose: crate::keyword_impls::resolving_keyword_purpose(self, ctx),
                    ..Default::default()
                };
                let sub = self.pay_total_cost(p, &flat, src, &spend, ctx)?;
                paid.mana_spent.extend(sub.mana_spent);
            }
            CostPart::OneOf(costs) => {
                // The player chooses one of the costs they can pay (CR 118.3).
                let chars = src.map(|s| self.obj(s).chars.clone()).unwrap_or_default();
                let payable: Vec<&Cost> = costs
                    .iter()
                    .filter(|c| self.can_pay_cost_optimistic_in(p, c, src, &chars, ctx))
                    .collect();
                if payable.is_empty() {
                    return bad("no cost can be paid");
                }
                let i = if payable.len() == 1 {
                    0
                } else {
                    let names = payable
                        .iter()
                        .map(|c| crate::prompts::cost_to_pay(c))
                        .collect();
                    self.ask_option(p, src, "Choose which cost to pay", names)
                        .min(payable.len() - 1)
                };
                let chosen = payable[i].clone();
                let spend = SpendContext {
                    is_ability: true,
                    source: src,
                    cost_of: ctx.cost_of,
                    purpose: crate::keyword_impls::resolving_keyword_purpose(self, ctx),
                    ..Default::default()
                };
                let sub = self.pay_total_cost(p, &chosen, src, &spend, ctx)?;
                paid.mana_spent.extend(sub.mana_spent);
                paid.objects.extend(sub.objects);
                paid.sacrificed.extend(sub.sacrificed);
                paid.exiled.extend(sub.exiled);
                paid.moved_self.extend(sub.moved_self);
                paid.tapped.extend(sub.tapped);
                paid.untapped.extend(sub.untapped);
            }
            // See `cost_sets.rs`.
            CostPart::AnyNumberOf { part, min } => {
                self.pay_any_number(p, part, *min, src, ctx, paid)?;
            }
            CostPart::AndPayItsManaCost(part) => {
                self.pay_and_its_mana_cost(p, part, src, ctx, paid)?;
            }
            // A part on its own (the total cost folds it into its mana): that much mana, in
            // a cost that contains {X} (CR 106.6).
            CostPart::DefinedX(_) => {
                let one = Cost::free().with(part.clone());
                let spend = SpendContext {
                    is_ability: true,
                    source: src,
                    cost_of: ctx.cost_of,
                    purpose: crate::keyword_impls::resolving_keyword_purpose(self, ctx),
                    ..Default::default()
                };
                let sub = self.pay_total_cost(p, &one, src, &spend, ctx)?;
                paid.mana_spent.extend(sub.mana_spent);
            }
        }
        Ok(())
    }

    /// Discards `card` to pay a cost (CR 701.9a). A cost isn't an effect, wherever it's
    /// paid ("unless you discard a card" as an ability resolves, CR 118.12, too):
    /// `discard_rules::DISCARDED_BY_EFFECT` doesn't match it.
    fn discard_for_cost(
        &mut self,
        p: PlayerId,
        card: ObjectId,
        src: Option<ObjectId>,
    ) -> Option<ObjectId> {
        self.special.cost_discards += 1;
        let new = self.discard(p, card, src);
        self.special.cost_discards -= 1;
        new
    }

    /// Rough upper bound of mana the player could produce now (for choosing X).
    pub fn max_mana_available(&self, p: PlayerId) -> u32 {
        self.player(p).mana_pool.total() as u32
            + crate::mana_abilities::potential_mana_count(self, p, None)
    }

    /// The greatest value of X worth considering for the parts of a cost that use X other
    /// than as mana (CR 107.3a, 601.2b): the life `p` has for "pay X life", their energy
    /// for "pay X {E}", the cards in their library for "mill X", how many objects or
    /// counters there are for the parts that discard, sacrifice, exile, return, tap or
    /// remove counters from X things, and the mana available plus the artifacts and
    /// creatures that could be tapped for "waterbend {X}". A part with no limit of its own
    /// ("blight X") takes the spell's "X can't be greater than ..." (`cap`), if it has one.
    /// Whether each value can actually be paid is checked one by one
    /// (`default_x::spell_x_feasible`); parts that describe their objects with X ("with
    /// power X or greater") are bounded elsewhere. (For an activated ability's X too,
    /// `activation_costs::x_bound`.)
    pub(crate) fn x_bound_of_parts(
        &self,
        p: PlayerId,
        parts: &[&CostPart],
        cap: Option<i64>,
    ) -> i64 {
        let pl = self.player(p);
        let objects =
            || (self.permanents_controlled_by(p).len() + pl.graveyard.len() + pl.hand.len()) as i64;
        let counters = || {
            self.permanents()
                .map(|o| o.counters.values().sum::<u32>() as i64)
                .sum::<i64>()
        };
        let is_x = |v: &Value| matches!(v, Value::X);
        parts
            .iter()
            .map(|part| match part {
                // With what mana abilities activated for the cost's mana gain (CR 601.2g–h).
                CostPart::PayLife(v) if is_x(v) => {
                    let sources = crate::mana_abilities::mana_sources(self, p, None);
                    let gained: u32 = sources.iter().map(|s| s.gains).sum();
                    pl.life.max(0) as i64 + gained as i64
                }
                CostPart::PayEnergy(v) if is_x(v) => pl.counter(counters::ENERGY) as i64,
                // "Pay X {E}" (Chthonian Nightmare): the player's own counters of that kind,
                // not those on permanents.
                CostPart::PayPlayerCounters { kind, count } if is_x(count) => {
                    pl.counter(kind) as i64
                }
                CostPart::Mill(v) if is_x(v) => pl.library.len() as i64,
                CostPart::Discard { count, .. }
                | CostPart::Exile { count, .. }
                | CostPart::ReturnToHand { count, .. }
                | CostPart::TapUntapped { count, .. }
                | CostPart::UntapTapped { count, .. }
                | CostPart::Sacrifice { count, .. }
                | CostPart::RevealFromHand { count, .. }
                | CostPart::PutFromHandOnLibrary { count, .. }
                    if is_x(count) =>
                {
                    objects()
                }
                CostPart::RemoveCounters { count, .. }
                | CostPart::RemoveCountersFromAmong { count, .. }
                | CostPart::RemoveCountersFromOne { count, .. }
                | CostPart::AddCounters { count, .. }
                    if is_x(count) =>
                {
                    counters().max(objects())
                }
                CostPart::AnyNumberOf { part, .. } | CostPart::AndPayItsManaCost(part) => {
                    self.x_bound_of_parts(p, &[&**part], cap)
                }
                // "Waterbend {X}": each generic mana of it may be paid by tapping an untapped
                // artifact or creature `p` controls instead (CR 701.67a).
                CostPart::Effect(e)
                    if matches!(&**e, Effect::KeywordAction {
                        action: crate::ability::KeywordAction::Waterbend,
                        n,
                        ..
                    } if is_x(n)) =>
                {
                    crate::kwa::bending::most_payable(self, p) as i64
                }
                // A keyword action with a variable number ("blight X") or any other part
                // that uses X: no limit of its own but the spell's "X can't be greater than
                // ..." (Soul Immolation's greatest toughness among creatures you control),
                // else a practical one; the feasibility check narrows it.
                other if cost_part_has_x(other) => {
                    cap.unwrap_or((self.max_mana_available(p) as i64).max(20))
                }
                _ => 0,
            })
            .max()
            .unwrap_or(0)
    }
}

/// Whether `card` matches `f` with the characteristics `chars` it would have as the
/// spell being proposed (CR 601.3e).
pub(crate) fn matches_with_chars(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    f: &Filter,
    ctx: &Ctx,
) -> bool {
    matches_with_chars_as(g, card, chars, g.obj(card).face_down, f, ctx)
}

/// [`matches_with_chars`] for a card that would be cast face down (`face_down`, CR 702.37c,
/// 708.4: "Face-down creature spells you cast cost {1} less to cast") or face up.
pub(crate) fn matches_with_chars_as(
    g: &Game,
    card: ObjectId,
    chars: &Characteristics,
    face_down: bool,
    f: &Filter,
    ctx: &Ctx,
) -> bool {
    g.matches_view(
        &WithChars {
            id: card,
            chars,
            face_down,
        },
        card,
        f,
        ctx,
    )
}

/// A view of the game in which one object has substitute characteristics — used to check
/// rules and effects against the characteristics a card would have as the spell being
/// proposed (CR 601.3a–e), and whether it would be face down (CR 708.4).
struct WithChars<'c> {
    id: ObjectId,
    chars: &'c Characteristics,
    face_down: bool,
}

impl crate::eval::View for WithChars<'_> {
    fn chars<'a>(&'a self, g: &'a Game, id: ObjectId) -> &'a Characteristics {
        if id == self.id {
            self.chars
        } else {
            &g.obj(id).chars
        }
    }
    fn controller(&self, g: &Game, id: ObjectId) -> PlayerId {
        g.obj(id).controller
    }
    fn face_down(&self, g: &Game, id: ObjectId) -> bool {
        if id == self.id {
            self.face_down
        } else {
            g.obj(id).face_down
        }
    }
}

/// A filter describing spells ("creature spells", "spells with mana value 3") applied to
/// a card that would become such a spell: the "is on the stack" parts are dropped.
pub(crate) fn as_spell_filter(f: &Filter) -> Filter {
    match f {
        Filter::Spell | Filter::SpellOnStack | Filter::InZone(ZoneKind::Stack) => Filter::Any,
        // "Spells you cast from exile": a card about to be cast from exile is still there.
        Filter::CastFrom(z) => Filter::Or(vec![f.clone(), Filter::InZone(*z)]),
        // "Spells you cast": a card about to be cast by that player.
        Filter::CastBy(rel) => Filter::ControlledBy(*rel),
        Filter::And(v) => Filter::And(v.iter().map(as_spell_filter).collect()),
        Filter::Or(v) => Filter::Or(v.iter().map(as_spell_filter).collect()),
        Filter::Not(x) => match **x {
            // "nonspell" stays as written.
            Filter::Spell | Filter::SpellOnStack | Filter::InZone(ZoneKind::Stack) => f.clone(),
            _ => Filter::Not(Box::new(as_spell_filter(x))),
        },
        other => other.clone(),
    }
}

/// The largest value of X tried for a spell with {X} in its mana cost when deciding
/// whether a prohibition stops its proposal (CR 601.3a): no prohibition compares mana
/// values beyond it.
pub(crate) const MAX_PROPOSED_X: u32 = 20;

/// A cost as a player reads it: its mana cost ("{2}{U}"), with any other parts.
pub(crate) fn cost_label(c: &Cost) -> String {
    crate::prompts::cost(c)
}

/// What was paid for a cost.
#[derive(Clone, Debug, Default)]
pub struct PaidCost {
    pub mana_spent: Vec<ManaType>,
    pub objects: Vec<ObjectId>,
    /// The permanents among `objects` that were sacrificed.
    pub sacrificed: Vec<ObjectId>,
    /// The cards among `objects` that an exile cost exiled ("the exiled card",
    /// CR 400.7j).
    pub exiled: Vec<ObjectId>,
    /// The source, when a cost part about the source itself moved it ("Sacrifice ~",
    /// "Discard this card", "Exile ~ from your hand"): the instructions about the source
    /// follow it to the zone that part put it in (CR 400.7j; see
    /// [`crate::zones::COST_MOVED_SELF`]).
    pub moved_self: Vec<ObjectId>,
    /// The permanents among `objects` that a "tap an untapped [permanent]" cost tapped
    /// ("the creature tapped this way").
    pub tapped: Vec<ObjectId>,
    /// The permanents an "untap a tapped [permanent]" cost untapped ("that land").
    pub untapped: Vec<ObjectId>,
    /// The life a life payment cost paid (CR 119.4).
    pub life: u32,
    /// The loyalty counters a loyalty cost removed (CR 606.4).
    pub loyalty_removed: u32,
    /// The permanents an "Unattach [an Equipment] from ~" cost unattached ("that
    /// Equipment", CR 400.7j), with what each was attached to.
    pub unattached: Vec<(ObjectId, Option<Entity>)>,
    /// Values a cost's action noted for the ability's effect (a die rolled to pay the
    /// cost: "the result", see `dice::note_cost_roll`).
    pub nums: Vec<(Var, i64)>,
}

/// Adds one cost to another.
pub fn add_cost(total: &mut Cost, c: &Cost) {
    if let Some(m) = &c.mana {
        match total.mana.as_mut() {
            Some(t) => t.add(m),
            None => total.mana = Some(m.clone()),
        }
    }
    total.parts.extend(c.parts.iter().cloned());
}

/// What [`Game::pay_total_cost`] pays before the mana (CR 601.2h: in any order).
#[derive(Clone, Copy, PartialEq, Eq)]
enum BeforeMana {
    Nothing,
    /// The "Tap an untapped [permanent] you control" parts, and {T}.
    Taps,
    /// Every other part but those that are always paid last ([`cost_part_pays_last`]).
    OtherParts,
}

/// Cost parts involving random elements or moving objects from a library to a public
/// zone (CR 601.2h): paid after every other part of the cost. (Public for the CR 734.1
/// reachability scan, `tests/cr/r733_001_reversal_reachability.rs`.)
pub fn cost_part_pays_last(c: &CostPart) -> bool {
    matches!(
        c,
        CostPart::Discard { random: true, .. }
            | CostPart::Mill(_)
            | CostPart::Exile {
                zone: ZoneKind::Library,
                ..
            }
    ) || matches!(c, CostPart::Effect(e) if matches!(&**e, Effect::Move { what: Sel::TopOfLibrary(..), .. } | Effect::RollDice(_)))
}

pub(crate) fn cost_part_has_x(c: &CostPart) -> bool {
    let is_x = |v: &Value| matches!(v, Value::X);
    match c {
        CostPart::PayLife(v) | CostPart::PayEnergy(v) | CostPart::Mill(v) => is_x(v),
        // "Sacrifice a creature with power X or greater" (casualty X, CR 702.153a).
        CostPart::Sacrifice { count, filter } => is_x(count) || filter_mentions_x(filter),
        // "Exile a blue card with mana value X from your hand" (CR 107.3a).
        CostPart::Discard { count, filter, .. }
        | CostPart::Exile { count, filter, .. }
        | CostPart::ReturnToHand { count, filter }
        | CostPart::TapUntapped { count, filter } => is_x(count) || filter_mentions_x(filter),
        CostPart::RemoveCounters { count, .. }
        | CostPart::RemoveCountersFromAmong { count, .. }
        | CostPart::RemoveCountersFromOne { count, .. }
        | CostPart::AddCounters { count, .. }
        | CostPart::UntapTapped { count, .. }
        | CostPart::PayPlayerCounters { count, .. }
        // "Reveal X green cards from your hand" (Martyr of Spores).
        | CostPart::RevealFromHand { count, .. }
        | CostPart::PutFromHandOnLibrary { count, .. } => is_x(count),
        CostPart::Loyalty(_) => false,
        // A keyword action as a cost with a variable number ("waterbend {X}", CR 701.67a).
        CostPart::Effect(e) => matches!(&**e, Effect::KeywordAction { n, .. } if is_x(n)),
        CostPart::AnyNumberOf { part, .. } | CostPart::AndPayItsManaCost(part) => {
            cost_part_has_x(part)
        }
        _ => false,
    }
}

/// Whether a filter compares a characteristic with X ("power X or greater").
/// Whether a cost's filter names a controller other than the player paying it ("Tap an
/// untapped land an opponent controls"): the objects are then that player's, as the filter
/// says, rather than the payer's (CR 118.3).
pub(crate) fn filter_names_other_controller(f: &Filter) -> bool {
    match f {
        Filter::ControlledBy(r) => *r != PlayerRel::You,
        Filter::And(fs) => fs.iter().any(filter_names_other_controller),
        _ => false,
    }
}

pub(crate) fn filter_mentions_x(f: &Filter) -> bool {
    match f {
        Filter::Power(_, v) | Filter::Toughness(_, v) | Filter::ManaValue(_, v) => {
            matches!(**v, Value::X)
        }
        Filter::And(fs) | Filter::Or(fs) => fs.iter().any(filter_mentions_x),
        Filter::Not(f) => filter_mentions_x(f),
        // "with total mana value X" (CR 107.3a).
        Filter::Together(
            TargetGroup::TotalExactly(_, v)
            | TargetGroup::TotalAtMost(_, v)
            | TargetGroup::TotalAtLeast(_, v),
        ) => matches!(**v, Value::X),
        _ => false,
    }
}

#[allow(dead_code)]
fn _unused(_: SpecialAction) {}

/// The mana types a permission to spend mana as though it were of any color names (none: all).
fn any_color_types(named: &[ManaType]) -> Vec<ManaType> {
    if named.is_empty() {
        ManaType::ALL.to_vec()
    } else {
        named.to_vec()
    }
}

/// The mana that the activation instructions of `act` let be spent as though it were mana of any
/// color ("You may spend mana as though it were mana of any color to activate this ability.").
fn own_any_color_mana(act: &ActivatedAbility) -> Vec<ManaType> {
    let named = act.spend_as_any_color.as_ref();
    named.map_or(Vec::new(), |t| any_color_types(t))
}

/// Whether a cost uses its source itself ({T}, {Q}, "sacrifice/exile/return ~", "remove
/// a counter from ~", loyalty, "exert ~"), so the payment must keep the source available: a
/// {T} cost keeps all its own mana abilities from paying, the others only those that
/// sacrifice it (and no mana ability may sacrifice it). Mana abilities are activated before
/// costs are paid (CR 601.2g-h, 602.2b), so a source whose cost doesn't use it may pay for
/// it freely, while one sacrificed for the mana is a new object the cost can't use (CR
/// 400.7).
fn reserves_source(cost: &Cost) -> bool {
    cost.parts.iter().any(uses_source)
}

/// Whether a cost part is paid with the cost's source itself (see [`reserves_source`]).
fn uses_source(p: &CostPart) -> bool {
    matches!(
        p,
        CostPart::Tap
            | CostPart::Untap
            | CostPart::Loyalty(_)
            | CostPart::SacrificeSelf
            | CostPart::DiscardSelf
            | CostPart::ExileSelf
            | CostPart::ReturnSelfToHand
            | CostPart::RemoveCounters { .. }
            | CostPart::AddCounters { .. }
            | CostPart::RevealSelf
            | CostPart::ExertSelf
    )
}

/// Whether a cost whose source is `src` may take or use card `c` where it is: the source of
/// an activated ability may pay for its own ability ("To pay this ability's cost, you
/// may exile any three artifact cards from your graveyard—including Salvage Titan
/// itself", CR 602.2b); a spell can't pay for itself (it's on the stack, CR 601.2a).
pub(crate) fn cost_may_use_source(c: ObjectId, src: Option<ObjectId>, ctx: &Ctx) -> bool {
    use crate::rule_statics::payment::CostOf;
    Some(c) != src || matches!(ctx.cost_of, Some(CostOf::Ability | CostOf::ManaAbility))
}
