//! The characteristics a card not yet on the stack would have as the spell it's proposed
//! as (CR 601.3e): "the spell's characteristics are determined as if it were on the stack,
//! including effects that would apply to it there".
//!
//! [`Game::option_characteristics`] gives the printed characteristics of the face, half,
//! Adventure or face-down spell it would be cast as. When a continuous effect that applies
//! to spells is in play (Celestial Dawn's "spells you control are white", Encroaching
//! Mycosynth's "permanent spells you control are artifacts"), those may differ from the
//! spell's: [`spell_characteristics`] then computes them on a copy of the game with the
//! card put on the stack the way it would be cast (CR 601.2a), all layers applied.
//!
//! An effect's permission to cast "creature spells with power or toughness 1 or less" from a
//! graveyard is judged twice. As the player begins to cast the card, it's judged by the card
//! where it is (CR 601.3), but for what CR 601.3a-f has considered: the choices to be made, the
//! other set of characteristics it would be cast with, and the effects that would apply to it
//! then ([`characteristics_as_begun`]). Once the spell is proposed, it's judged by the spell
//! (CR 601.2e, 601.6; [`characteristics_as_proposed`]). `permissions.rs` asks both.

use crate::ability::*;
use crate::casting::CastOption;
use crate::eval::Ctx;
use crate::game::{Affected, ContinuousEffect, Game};
use crate::object::*;
use crate::types::*;
use std::sync::Arc;

/// The characteristics `card` would have as a spell `p` casts with `opt` (CR 601.3e).
pub fn spell_characteristics(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    opt: &CastOption,
) -> Characteristics {
    let printed = g.option_characteristics(card, opt);
    if g.obj(card).zone == Zone::Stack
        || !(spell_effects_in_play(g)
            || own_effects_on_the_stack(&printed)
            || defines_its_own(&printed))
    {
        return printed;
    }
    on_the_stack(g, p, card, opt)
}

/// The characteristics of `card` on the stack as the spell `p` casts with `opt`, with every
/// effect that applies to it there, and the keyword it's cast with if an effect gave it that
/// one (CR 400.7g).
fn on_the_stack(g: &Game, p: PlayerId, card: ObjectId, opt: &CastOption) -> Characteristics {
    let granted_keyword = g.granted_casting_keyword(card, opt);
    let mut h = g.clone();
    // CR 601.2a, as `cast_inner` does: the card moves to the stack (a new object).
    let from = h.obj(card).zone;
    if let Some(list) = h.zone_list_mut(from) {
        list.retain(|x| *x != card);
    }
    let id = h.create_incarnation(card, Zone::Stack);
    {
        let o = &mut h.objects[id.0 as usize];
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
        let mut cast = CastInfo {
            method: opt.method.clone(),
            from: from.kind(),
            was_cast: true,
            by: Some(p),
            turn: g.turn.number,
            ..Default::default()
        };
        cast.paid.extend(opt.recorded());
        o.stack = Some(Box::new(StackInfo {
            kind: StackKind::Spell,
            chosen: vec![],
            x: None,
            cast,
            event: None,
            source_lki: None,
            chosen_values: Default::default(),
            source_attached_to: None,
            window: Default::default(),
            spliced: vec![],
        }));
    }
    h.stack.push(id);
    // Effects waiting for the next spell apply to it as it's put on the stack (CR 601.2a).
    crate::next_spell::spell_put_on_stack(&mut h, id, p);
    h.recompute();
    h.keep_granted_casting_keyword(id, granted_keyword);
    h.obj(id).chars.clone()
}

/// The context `p` would choose the targets of `card` in, cast as a spell with the
/// characteristics `chars`. If it isn't one yet, it's judged as on the stack already (CR
/// 601.2a, 601.2c), with those characteristics.
pub(crate) fn choosing_targets(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    chars: Arc<Characteristics>,
) -> Ctx {
    let mut ctx = Ctx::new(Some(card), p);
    if g.obj(card).zone != Zone::Stack {
        ctx.casting_card = Some(card);
        ctx.casting_as = Some(chars);
    }
    ctx
}

/// Whether a continuous effect that may apply to spells is in play: a static ability of a
/// permanent (or an object in the command zone, or a spell on the stack) whose affected
/// objects include spells or that grants abilities to spells cast with a permission
/// (CR 611.3d), an effect of a resolved spell or ability that applies to spells, or an
/// effect waiting for the next spell cast. Otherwise a spell has its printed
/// characteristics.
pub fn spell_effects_in_play(g: &Game) -> bool {
    !g.next_spell_effects.is_empty()
        || g.effects
            .iter()
            .any(|e| matches!(&e.affected, Affected::Filter(f) if mentions_spells(f)))
        || g.battlefield
            .iter()
            .chain(g.command.iter())
            .chain(g.stack.iter())
            .any(|id| {
                g.obj(*id).chars.abilities.iter().any(|a| {
                    matches!(&a.kind, AbilityKind::Static(s)
                    if match &s.effect {
                        StaticEffect::Continuous { affected, .. } => mentions_spells(affected),
                        StaticEffect::CastGrant { .. } => true,
                        _ => false,
                    })
                })
            })
}

/// The static abilities of `c` with a continuous effect.
fn continuous_statics(c: &Characteristics) -> impl Iterator<Item = &StaticAbility> {
    c.abilities.iter().filter_map(|a| match &a.kind {
        AbilityKind::Static(s) if matches!(s.effect, StaticEffect::Continuous { .. }) => Some(s),
        _ => None,
    })
}

/// Whether the spell's own characteristics include a static ability with a continuous effect
/// about the spell on the stack ("as long as this spell is on the stack", "this spell ...
/// wherever it is"): one its printed characteristics don't show applied.
fn own_effects_on_the_stack(c: &Characteristics) -> bool {
    continuous_statics(c).any(|s| {
        !s.is_cda
            && matches!(
                s.zone,
                FunctionZone::Stack | FunctionZone::Anywhere | FunctionZone::AnywhereExcept(_)
            )
    })
}

/// Whether a characteristic-defining ability among those of `c` defines some of its
/// characteristics (CR 604.3): on the stack they may differ from those of the card where it
/// was (Tarmogoyf no longer counts itself among the cards in graveyards).
fn defines_its_own(c: &Characteristics) -> bool {
    continuous_statics(c).any(|s| s.is_cda)
}

/// The characteristics by which an effect's permission to cast spells with certain qualities is
/// judged as `p` begins to cast `card` with `opt` (CR 601.3; register
/// `permission-judges-defined-power-on-the-stack`): those of the card where it is, so that a
/// power that counts cards in a graveyard counts it too, but with the other set of
/// characteristics it would be cast with (a face, a half, an Adventure, a prototype's, a
/// face-down spell's) in place of its own, and with what the effects that apply to spells would
/// make of it (CR 601.3e). (The values of X are tried by `permissions.rs`.)
pub fn characteristics_as_begun(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    opt: &CastOption,
) -> Characteristics {
    let there = characteristics_where_it_is(g, card, opt);
    if g.obj(card).zone == Zone::Stack
        || !(spell_effects_in_play(g) || own_effects_on_the_stack(&there))
    {
        return there;
    }
    let printed = printed_characteristics(g, card, opt);
    let spell = spell_characteristics(g, p, card, opt);
    let mut c = with_changes(&printed, &spell, there.clone());
    if defines_its_own(&printed) {
        (c.power, c.toughness) = (there.power, there.toughness);
    }
    c
}

/// The characteristics `card` would have as the spell `p` proposes with `opt`, but for the
/// choices made for it (CR 601.2a): [`spell_characteristics`], without what effects on the cards
/// of the zone it's cast from make of it there. A card that Ashes of the Fallen makes a Zombie
/// in a graveyard isn't a Zombie spell, and one that Yixlid Jailer takes the abilities of there
/// has them on the stack. By these a permission to cast spells with certain qualities is judged
/// again (CR 601.2e, 601.6; [`characteristics_as_begun`]), and targets and costs are found.
pub fn characteristics_as_proposed(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    opt: &CastOption,
) -> Characteristics {
    without_effects_where_it_is(g, p, card, opt)
        .unwrap_or_else(|| spell_characteristics(g, p, card, opt))
}

/// [`characteristics_as_proposed`], if an effect on the cards of the zone `card` is cast from may
/// make them differ from [`spell_characteristics`].
pub(crate) fn without_effects_where_it_is(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    opt: &CastOption,
) -> Option<Characteristics> {
    (g.obj(card).zone != Zone::Stack && cast_as_it_is(g, card, opt) && reached_where_it_is(g, card))
        .then(|| on_the_stack(g, p, card, opt))
}

/// [`without_effects_where_it_is`] for `card` cast normally.
pub(crate) fn cast_normally(g: &Game, p: PlayerId, card: ObjectId) -> Option<Characteristics> {
    without_effects_where_it_is(g, p, card, &CastOption::normal(FaceState::Front))
}

/// The abilities `card` would have as the spell `spell` ([`cast_normally`]) that an effect takes
/// from the cards where it is ("Cards in graveyards lose all abilities."). As the first step of
/// casting it is to move it to the stack, its alternative costs apply all the same (CR 113.6d,
/// 601.2a; Yixlid Jailer's ruling), though none of them lets it be cast from there: without
/// another effect that may let `p` do so, they're left out as of no use.
pub(crate) fn abilities_regained(
    g: &Game,
    p: PlayerId,
    card: ObjectId,
    spell: Option<&Characteristics>,
) -> Vec<Ability> {
    let Some(spell) = spell.filter(|_| crate::permissions::may_be_permitted(g, p, card)) else {
        return vec![];
    };
    let there = &g.obj(card).chars.abilities;
    let gone = |a: &&Ability| !there.iter().any(|b| b.uid == a.uid);
    spell.abilities.iter().filter(gone).cloned().collect()
}

/// Whether `card` is a face-up card (or copy) that would be cast with `opt` as what it is where
/// it is, not with a face, half or face-down characteristics of its own.
fn cast_as_it_is(g: &Game, card: ObjectId, opt: &CastOption) -> bool {
    let o = g.obj(card);
    opt.face == FaceState::Front
        && !matches!(opt.method, CastMethod::FaceDown(_))
        && !o.face_down
        && !o
            .card
            .as_ref()
            .is_some_and(|d| d.layout == crate::card::Layout::Split)
}

/// The characteristics `card` would be cast with using `opt`, without what any effect does.
fn printed_characteristics(g: &Game, card: ObjectId, opt: &CastOption) -> Characteristics {
    if !cast_as_it_is(g, card, opt) {
        return g.option_characteristics(card, opt);
    }
    let mut c = g.obj(card).base.clone();
    let recorded = opt.recorded();
    if !recorded.is_empty() {
        crate::kw::apply_spell_text_changes(g, card, &recorded, &mut c);
    }
    c
}

/// The characteristics of `card` in the zone it's in, with those it would be cast with using
/// `opt` in place of its own: the effects that apply to cards there apply to it, and its
/// characteristic-defining abilities function there (CR 601.3e, 604.3).
fn characteristics_where_it_is(g: &Game, card: ObjectId, opt: &CastOption) -> Characteristics {
    let c = g.option_characteristics(card, opt);
    let zone = g.obj(card).zone;
    if zone == Zone::Stack
        || cast_as_it_is(g, card, opt)
        || !(defines_its_own(&c)
            || crate::keyword_impls::derives_ability_functioning_everywhere(&c.abilities)
            || reached_where_it_is(g, card))
    {
        return c;
    }
    let mut h = g.clone();
    let o = &mut h.objects[card.0 as usize];
    o.base = c;
    o.face_down = false;
    h.dirty = true;
    h.recompute();
    h.obj(card).chars.clone()
}

/// Whether a static ability of a permanent (or an object in the command zone), or an effect of
/// a resolved spell or ability, may change the characteristics of `card` in the zone it's in.
fn reached_where_it_is(g: &Game, card: ObjectId) -> bool {
    let Some(z) = g.obj(card).zone.kind() else {
        return false;
    };
    let reaches = |f: &Filter| {
        f.zone() == Some(z)
            || crate::eval::alternative_zones_or_battlefield(f).is_some_and(|v| v.contains(&z))
    };
    g.effects.iter().any(|e| match &e.affected {
        Affected::Filter(f) => reaches(f),
        Affected::Objects(v) => v.contains(&card),
    }) || g.battlefield.iter().chain(g.command.iter()).any(|id| {
        continuous_statics(&g.obj(*id).chars).any(
            |s| matches!(&s.effect, StaticEffect::Continuous { affected, .. } if reaches(affected)),
        )
    })
}

/// `c` with what turned `from` into `to`: the colors, types and abilities it added added, those
/// it removed removed, and the name, mana cost, power and toughness it changed changed.
fn with_changes(
    from: &Characteristics,
    to: &Characteristics,
    mut c: Characteristics,
) -> Characteristics {
    fn changed<T: PartialEq + Clone>(from: &T, to: &T, c: &mut T) {
        if from != to {
            *c = to.clone();
        }
    }
    let bits = |from: u16, to: u16, c: u16| (c | (to & !from)) & !(from & !to);
    c.colors.0 = bits(from.colors.0.into(), to.colors.0.into(), c.colors.0.into()) as u8;
    c.supertypes.0 = bits(
        from.supertypes.0.into(),
        to.supertypes.0.into(),
        c.supertypes.0.into(),
    ) as u8;
    c.card_types.0 = bits(from.card_types.0, to.card_types.0, c.card_types.0);
    c.subtypes
        .retain(|s| to.subtypes.contains(s) || !from.subtypes.contains(s));
    for s in &to.subtypes {
        if !from.subtypes.contains(s) && !c.subtypes.contains(s) {
            c.subtypes.push(s.clone());
        }
    }
    let has = |c: &Characteristics, a: &Ability| c.abilities.iter().any(|b| b.uid == a.uid);
    c.abilities.retain(|a| has(to, a) || !has(from, a));
    for a in &to.abilities {
        if !has(from, a) && !has(&c, a) {
            c.abilities.push(a.clone());
        }
    }
    changed(
        &from.all_creature_types,
        &to.all_creature_types,
        &mut c.all_creature_types,
    );
    changed(
        &from.all_creature_names,
        &to.all_creature_names,
        &mut c.all_creature_names,
    );
    changed(&from.name, &to.name, &mut c.name);
    changed(&from.mana_cost, &to.mana_cost, &mut c.mana_cost);
    changed(&from.power, &to.power, &mut c.power);
    changed(&from.toughness, &to.toughness, &mut c.toughness);
    c
}

/// Whether a static ability of a permanent (or of a spell on the stack, or an object in the
/// command zone), or an effect of a resolved spell or ability, may read the cards of `zone`, a
/// hand, a library, a graveyard or exile: a card leaving it to be cast may change the permanents
/// and spells then (CR 601.2a), or what the spell's costs can be paid with. What reads only other
/// zones is the same without the card.
pub(crate) fn zone_read_in_play(g: &Game, zone: Zone) -> bool {
    let Some(words) = words_for(zone) else {
        return false;
    };
    std::thread_local! {
        /// Which of the zones each ability may read, by its uid: a bit for each entry of `ZONES`.
        static READS: std::cell::RefCell<std::collections::HashMap<u64, u8>> =
            std::cell::RefCell::new(std::collections::HashMap::new());
    }
    let named = |a: &Ability, s: &StaticAbility| {
        READS.with_borrow_mut(|m| {
            if m.len() > 50_000 {
                m.clear();
            }
            *m.entry(a.uid).or_insert_with(|| zones_read(s))
        })
    };
    let reads = |id: &ObjectId| {
        let o = g.obj(*id);
        o.chars.abilities.iter().any(|a| {
            matches!(&a.kind, AbilityKind::Static(s)
                if named(a, s) & words != 0 && g.ability_functions(o, s.zone, s.is_cda))
        })
    };
    let mut in_play = g.battlefield.iter().chain(&g.command).chain(&g.stack);
    let effect_reads = |e: &ContinuousEffect| !fixed_effect(e) && zones_named(e) & words != 0;
    in_play.any(reads) || g.effects.iter().any(effect_reads)
}

/// The zones of [`ZONES`] whose cards, or how many there are, a static ability may read, a bit
/// for each: none if its effect can't change whether another card can be cast
/// ([`bears_on_casting`]).
///
/// An effect that replaces a move between zones (Rest in Peace) only names those the object would
/// go from and to and the one it goes to instead. It can decide whether a spell can be paid for
/// (a creature sacrificed for mana can be exiled for delve only if it gets to the graveyard,
/// `cost_order::put_elsewhere`), so when it applies, to what, and what else happens still count.
fn zones_read(s: &StaticAbility) -> u8 {
    if !bears_on_casting(&s.effect) {
        return 0;
    }
    let condition = s.condition.as_ref().map_or(0, zones_named);
    let effect = match &s.effect {
        StaticEffect::Replacement(d) => {
            let mut d = d.clone();
            match &mut d.event {
                ReplacementEvent::ZoneChange { from, to, .. } => (*from, *to) = (None, None),
                // (Where a discarded card goes instead: Library of Leng.)
                ReplacementEvent::Discard(..) | ReplacementEvent::DiscardCausedBy { .. } => {
                    return condition
                }
                _ => {}
            }
            if let ReplacementAction::MoveInstead(to)
            | ReplacementAction::RevealAndMoveInstead(to) = &mut d.action
            {
                to.zone = ZoneKind::Battlefield;
            }
            zones_named(&d)
        }
        e => zones_named(e),
    };
    effect | condition
}

/// Whether a static ability's effect can change whether another card can be cast at all: not
/// what its own spell costs, a player's maximum hand size, or a delayed trigger a permanent
/// enters with ("return it to its owner's hand").
fn bears_on_casting(effect: &StaticEffect) -> bool {
    match effect {
        StaticEffect::CostModifier(m) => !matches!(m.applies_to, CostTarget::ThisSpell),
        StaticEffect::PlayerEffect { effect, .. } => !matches!(
            effect,
            PlayerModification::MaxHandSize(_) | PlayerModification::HandSizeDelta(_)
        ),
        StaticEffect::DelayedTriggerAsEnters { .. } => false,
        _ => true,
    }
}

/// Whether an effect of a resolved spell or ability plainly reads nothing: it changes given objects
/// in a way fixed when it began, for a time that depends on nothing. (A quick answer for the
/// common ones: writing an effect out to look for the zones it reads takes much longer.)
fn fixed_effect(e: &ContinuousEffect) -> bool {
    let fixed = |m: &Modification| {
        matches!(
            m,
            Modification::ChangeText { .. }
                | Modification::AddTypes(_)
                | Modification::AddSubtypes(_)
                | Modification::SetColors(_)
                | Modification::AddColors(_)
                | Modification::SetChosenColors
                | Modification::ModifyPT(Value::Const(_), Value::Const(_))
        )
    };
    matches!(e.affected, Affected::Objects(_))
        && matches!(e.duration, Duration::Permanent | Duration::EndOfTurn)
        && e.layer1.is_none()
        && e.mods.iter().all(fixed)
}

/// The words that name the zones a card is cast from, in an ability's or effect's definition
/// (in lower case, as in the name of a custom value: "chroma:graveyard:B").
const ZONES: [&[&str]; 4] = [
    &["hand", "hellbent"],
    &["graveyard"],
    &["librar"],
    &["exile"],
];

/// The bit of [`ZONES`] for `zone`.
fn words_for(zone: Zone) -> Option<u8> {
    match zone {
        Zone::Hand(_) => Some(1),
        Zone::Graveyard(_) => Some(2),
        Zone::Library(_) => Some(4),
        Zone::Exile => Some(8),
        _ => None,
    }
}

/// The zones of [`ZONES`] the definition names, a bit for each.
fn zones_named(definition: &impl std::fmt::Debug) -> u8 {
    let text = format!("{definition:?}").to_lowercase();
    let named = |i: &usize| ZONES[*i].iter().any(|w| text.contains(w));
    (0..ZONES.len()).filter(named).map(|i| 1 << i).sum()
}

/// Whether a filter of affected objects can match spells.
fn mentions_spells(f: &Filter) -> bool {
    match f {
        Filter::Spell
        | Filter::SpellOnStack
        | Filter::InZone(ZoneKind::Stack)
        | Filter::CastBy(_)
        | Filter::CastFrom(_)
        | Filter::CastWithCost(_)
        | Filter::Targets(_)
        | Filter::StackTargets(_) => true,
        Filter::And(v) | Filter::Or(v) => v.iter().any(mentions_spells),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::zone_read_in_play;
    use crate::object::Zone;
    use crate::testing::{TestGame, P0, P1};

    /// Whether a hand, a library, a graveyard or exile is read with these permanents in play.
    fn read_by(names: &[&str]) -> bool {
        let mut t = TestGame::new(2);
        for name in names {
            t.battlefield(P0, name);
        }
        any_zone_read(&t)
    }

    fn any_zone_read(t: &TestGame) -> bool {
        [
            Zone::Hand(P0),
            Zone::Library(P0),
            Zone::Graveyard(P0),
            Zone::Exile,
        ]
        .iter()
        .any(|z| zone_read_in_play(&t.g, *z))
    }

    /// Permanents that name a hand, a library, a graveyard or exile only to replace moves or to
    /// set a maximum hand size don't read them, whatever that size depends on; those that count
    /// their cards do, also where the engine's own names say so (Umbra Stalker, Isleback Spawn).
    #[test]
    fn replaced_moves_and_hand_sizes_read_no_zone() {
        assert!(!read_by(&[
            "Rest in Peace",
            "Wheel of Sun and Moon",
            "Blightsteel Colossus",
            "Reliquary Tower",
            "Recycle",
            "Winter, Misanthropic Guide",
        ]));
        for reader in [
            "Maro",
            "Tarmogoyf",
            "Umbra Stalker",
            "Isleback Spawn",
            "Cosmogoyf",
        ] {
            assert!(read_by(&[reader]), "{reader}");
        }
    }

    /// An effect of a resolved spell that's fixed (+3/+3 until end of turn) reads nothing.
    #[test]
    fn a_fixed_effect_reads_no_zone() {
        let mut t = TestGame::new(2);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let growth = t.hand(P0, "Giant Growth");
        t.lands(P0, "Forest", 1);
        t.cast(P0, growth).target(bears).go();
        t.resolve_all();
        assert_eq!(t.pt(bears), (5, 5));
        assert!(!t.g.effects.is_empty() && !any_zone_read(&t));
    }
}
