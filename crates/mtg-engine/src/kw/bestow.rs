//! CR 702.103 Bestow: "Bestow [cost]" means "As you cast this spell, you may choose to cast
//! it bestowed. If you do, you pay [cost] rather than its mana cost." (CR 702.103a), an
//! alternative cost (CR 601.2b, 601.2f–h) from any zone the card could be cast from.
//!
//! * As a spell cast bestowed is put onto the stack it becomes an Aura enchantment with
//!   enchant creature, a bestowed Aura spell (CR 702.103b): the change is made to the
//!   spell's characteristics while its cast information says it was cast bestowed (see
//!   [`KeywordRules::spell_text_change`]), which is also how legality is checked as it's
//!   cast (only the characteristics as modified by bestow count, CR 702.103d). A copy of
//!   the spell copies how it was cast, so it's bestowed too (CR 702.103c).
//! * As it begins resolving, a bestowed Aura spell whose target is illegal ceases to be
//!   bestowed and resolves as a creature spell (CR 702.103e, [`KeywordRules::unbestow`]).
//! * The permanent it becomes is a bestowed Aura: an effect ([`is_bestowed`]) makes it an
//!   Aura enchantment with enchant creature until it ceases to be bestowed. It does when it
//!   becomes unattached — including as the creature it enchants leaves the battlefield,
//!   which counts as its becoming unattached (CR 701.3d) — or phases in unattached
//!   (CR 702.103f–g), right then; and when it's attached to an illegal object or player, as
//!   a state-based action (it becomes unattached instead of being put into its owner's
//!   graveyard, an exception to CR 704.5m). It's then the creature it would otherwise be.
//!
//! A permanent with bestow put onto the battlefield other than by resolving as a bestowed
//! Aura spell is simply a creature.

use super::{KeywordRegistration, KeywordRules};
use crate::ability::*;
use crate::casting::CastOption;
use crate::game::{Affected, ContinuousEffect, Game};
use crate::keywords::{Keyword, KeywordKind};
use crate::object::*;
use crate::types::*;
use smol_str::SmolStr;

/// The name recorded in `CastInfo::paid` when a spell is cast bestowed (also read by
/// `stack.rs` for CR 702.103e).
pub const BESTOW: &str = "bestow";
/// `StaticEffect::Custom`, functioning in a graveyard: "You may cast this card from your
/// graveyard using its bestow ability." (Detective's Phoenix).
pub const CAST_BESTOWED_FROM_GRAVEYARD: &str =
    "bestow:you may cast this card from your graveyard using its bestow ability";

/// Whether `card` in its owner's graveyard lets its owner cast it bestowed from there.
fn castable_bestowed_from_graveyard(g: &Game, p: PlayerId, card: ObjectId) -> bool {
    let o = g.obj(card);
    o.zone == Zone::Graveyard(p)
        && o.owner == p
        && o.chars.abilities.iter().any(|a| {
            matches!(&a.kind, AbilityKind::Static(s)
                if s.zone == FunctionZone::Graveyard
                    && matches!(&s.effect, StaticEffect::Custom(n)
                        if n.as_str() == CAST_BESTOWED_FROM_GRAVEYARD))
        })
}
/// The text of the enchant creature ability a bestowed Aura gains, marking the effect that
/// makes a permanent a bestowed Aura.
const BESTOWED: &str = "enchant creature (bestowed)";

/// The enchant creature ability bestow gives.
fn enchant_creature() -> Keyword {
    Keyword::with_filter(KeywordKind::Enchant, Filter::creature()).text(BESTOWED)
}

/// How being bestowed modifies an object: it becomes an Aura enchantment (and nothing
/// else, CR 205.1b) and gains enchant creature.
fn bestowed_mods() -> Vec<Modification> {
    vec![
        Modification::SetTypes {
            types: vec![CardType::Enchantment],
            subtypes: vec![SmolStr::new("Aura")],
        },
        Modification::AddKeyword(enchant_creature()),
    ]
}

fn is_bestow_effect(e: &ContinuousEffect) -> bool {
    e.mods.iter().any(|m| {
        matches!(m, Modification::AddKeyword(k)
            if k.kind == KeywordKind::Enchant && k.text.as_deref() == Some(BESTOWED))
    })
}

/// Whether the permanent is a bestowed Aura (CR 702.103b).
pub fn is_bestowed(g: &Game, id: ObjectId) -> bool {
    g.effects.iter().any(|e| {
        is_bestow_effect(e) && matches!(&e.affected, Affected::Objects(v) if v.contains(&id))
    })
}

/// The permanent ceases to be bestowed: the effect making it an Aura ends.
pub fn cease_to_be_bestowed(g: &mut Game, id: ObjectId) {
    let before = g.effects.len();
    g.effects.retain(|e| {
        !(is_bestow_effect(e) && matches!(&e.affected, Affected::Objects(v) if v.contains(&id)))
    });
    if g.effects.len() != before {
        g.dirty = true;
        g.log(|g| format!("{} is no longer bestowed", g.describe(id)));
    }
}

pub struct Bestow;

impl KeywordRules for Bestow {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[KeywordKind::Bestow]
    }

    fn cast_options(&self, g: &Game, p: PlayerId, card: ObjectId, kw: &Keyword) -> Vec<CastOption> {
        let o = g.obj(card);
        let Some(cost) = kw.cost.clone() else {
            return vec![];
        };
        let mut opt = CastOption::normal(FaceState::Front);
        opt.method = CastMethod::Keyword(KeywordKind::Bestow);
        opt.tag = Some(BESTOW);
        // Only from a zone the card could be cast from as the Aura spell it would be
        // (CR 702.103d): an effect letting its owner cast creature spells from elsewhere
        // doesn't let them cast it bestowed.
        if o.zone != Zone::Hand(p) && !castable_bestowed_from_graveyard(g, p, card) {
            let chars = crate::spell_preview::characteristics_as_begun(g, p, card, &opt);
            if !g.permitted_cards(p).contains(&card) || !g.permission_allows(p, card, &chars, false)
            {
                return vec![];
            }
        }
        super::set_alternative_keyword_cost(g, p, KeywordKind::Bestow, &cost, &mut opt);
        vec![opt]
    }

    fn spell_text_change(
        &self,
        _g: &Game,
        _spell: ObjectId,
        _kw: &Keyword,
        paid: &[SmolStr],
        chars: &mut Characteristics,
    ) {
        if !paid.iter().any(|p| p == BESTOW) {
            return;
        }
        chars.card_types = [CardType::Enchantment].into_iter().collect();
        chars.subtypes = [SmolStr::new("Aura")].into_iter().collect();
        chars.all_creature_types = false;
        let kw = enchant_creature();
        chars.abilities.push(AbilityDef::new(
            AbilityKind::Keyword(kw.clone()),
            kw.kind.name(),
        ));
    }

    /// CR 702.103e: the spell ceases to be bestowed and resolves as a creature spell.
    fn unbestow(&self, g: &mut Game, spell: ObjectId) -> bool {
        let Some(si) = g.objects[spell.0 as usize].stack.as_deref_mut() else {
            return false;
        };
        if !si.cast.paid.iter().any(|p| p == BESTOW) {
            return false;
        }
        si.cast.paid.retain(|p| p != BESTOW);
        g.dirty = true;
        g.recompute();
        g.log(|g| format!("{} resolves as a creature spell", g.describe(spell)));
        true
    }

    /// The permanent a bestowed Aura spell becomes is a bestowed Aura (CR 702.103b): the
    /// effect making the spell an Aura is carried over to the permanent, so it enters as
    /// an Aura, not a creature. Which replacement effects apply to it as it enters are
    /// determined with that effect applied (CR 614.12).
    fn before_permanent_enters(&self, g: &mut Game, spell: ObjectId) {
        let bestowed = g
            .obj(spell)
            .stack
            .as_deref()
            .is_some_and(|si| si.cast.paid.iter().any(|p| p == BESTOW));
        if !bestowed || is_bestowed(g, spell) {
            return;
        }
        let id = g.new_effect_id();
        let o = g.obj(spell);
        let (timestamp, controller) = (o.timestamp, o.controller);
        let turn = g.turn.number;
        g.effects.push(ContinuousEffect {
            id,
            source: Some(spell),
            controller,
            timestamp,
            duration: Duration::Permanent,
            affected: Affected::Objects(vec![spell]),
            mods: bestowed_mods(),
            layer1: None,
            created_turn: turn,
        });
        // It follows the spell to the permanent it becomes (see `Game::perform_move`).
        g.carried_effects.push(id);
        g.dirty = true;
    }

    fn keeps_unattached_aura(&self, g: &Game, aura: ObjectId) -> bool {
        is_bestowed(g, aura)
    }

    /// CR 702.103f: "If a bestowed Aura becomes unattached, it ceases to be bestowed." —
    /// whatever unattached it: an effect, a state-based action, or the creature it enchanted
    /// leaving the battlefield (CR 701.3d, `attach::detach_orphans`).
    fn became_unattached(&self, g: &mut Game, obj: ObjectId) {
        if is_bestowed(g, obj) {
            cease_to_be_bestowed(g, obj);
        }
    }

    /// CR 701.3d, 702.103f–g: a bestowed Aura that has become unattached has ceased to be
    /// bestowed. Its creature leaving the battlefield (or the player it enchants leaving the
    /// game) counts as its becoming unattached (701.3d), so it's then the creature it would
    /// otherwise be, not as a state-based action. The engine catches up with an Aura whose
    /// creature left before a check (destroyed by a spell, sacrificed as a cost) as the
    /// check begins, before its state-based actions are found, so they see the creature
    /// (`attach::detach_orphans` unattaches it first and [`Self::became_unattached`] makes
    /// it cease; this also covers one that phased in unattached, 702.103g).
    fn static_state_checks(&self, g: &mut Game) {
        cease_if_unattached(g);
    }

    /// CR 702.103f, second sentence: a bestowed Aura attached to an illegal object or
    /// player (one still there: not a creature any more, protection) becomes unattached
    /// and ceases to be bestowed, as an exception to 704.5m. A state-based action: the check
    /// finds the Auras that rule would put into the graveyard in the game state as the
    /// check begins (CR 704.3), so an attachment the check's own actions make illegal is
    /// undone by the next check.
    fn state_based_actions(&self, g: &mut Game) -> bool {
        let found: Vec<ObjectId> = g
            .battlefield
            .iter()
            .copied()
            .filter(|id| !g.obj(*id).phased_out && is_bestowed(g, *id))
            .filter(|id| {
                let o = g.obj(*id);
                match o.attached_to {
                    Some(t) if !host_left(g, t) => {
                        o.is_creature()
                            || o.is(CardType::Battle)
                            || !crate::attach::legal_attachment(g, *id, t)
                    }
                    _ => false,
                }
            })
            .collect();
        let performed = !found.is_empty();
        g.zones.sba_unbestow = found;
        performed
    }

    /// Performs what [`Self::state_based_actions`] found, after the check's zone changes:
    /// a creature dying in the same check dies with the Aura's effects (CR 704.8). Then a
    /// bestowed Aura whose creature this check moved has ceased to be bestowed, as that
    /// creature left (CR 701.3d, 702.103f): the check that puts the enchanted creature
    /// into a graveyard leaves the Aura an enchantment creature.
    fn state_based_actions_after_moves(&self, g: &mut Game) -> bool {
        let found = std::mem::take(&mut g.zones.sba_unbestow);
        let mut performed = false;
        for id in found {
            if !g.is_live(id) || g.obj(id).zone != Zone::Battlefield || !is_bestowed(g, id) {
                continue;
            }
            if g.obj(id).attached_to.is_some() {
                g.unattach(id);
            }
            cease_to_be_bestowed(g, id);
            performed = true;
        }
        if performed {
            g.recompute();
        }
        cease_if_unattached(g) || performed
    }
}

/// Whether the object or player `to` has left: the object its zone (the battlefield), the
/// player the game. An Aura attached to it has become unattached (CR 701.3d).
fn host_left(g: &Game, to: Entity) -> bool {
    match to {
        Entity::Object(h) => !g.is_live(h) || g.obj(h).zone != Zone::Battlefield,
        Entity::Player(p) => !g.player(p).in_game(),
    }
}

/// CR 701.3d, 702.103f–g: every bestowed Aura on the battlefield that has become unattached
/// (its creature left, an effect unattached it, it phased in unattached) ceases to be
/// bestowed. Returns whether any did.
fn cease_if_unattached(g: &mut Game) -> bool {
    let unattached: Vec<ObjectId> = g
        .battlefield
        .iter()
        .copied()
        .filter(|id| !g.obj(*id).phased_out && is_bestowed(g, *id))
        .filter(|id| g.obj(*id).attached_to.is_none_or(|t| host_left(g, t)))
        .collect();
    for id in &unattached {
        if g.obj(*id).attached_to.is_some() {
            g.unattach(*id);
        }
        cease_to_be_bestowed(g, *id);
    }
    if !unattached.is_empty() {
        g.recompute();
    }
    !unattached.is_empty()
}

inventory::submit! { KeywordRegistration(&Bestow) }
