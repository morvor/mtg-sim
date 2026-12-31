//! Which mana ability was activated, for what asks about it afterwards.
//!
//! Activating a mana ability is activating an ability (CR 602.2, 605.3): it triggers "whenever
//! you activate an ability" and "when you next activate an ability with {X} in its activation
//! cost" unless they say "that isn't a mana ability" (Elrond, Moon-Reader's ruling of
//! 2026-06-29). But it never goes on the stack (CR 605.3b), so there's no object to ask what it
//! cost or what was spent on it. One whose activation cost includes mana gets such an object
//! here, in no zone, as an ability that has left the stack has: "if that ability's activation
//! cost contains {X}" (Unbound Flourishing), "if mana from a Treasure was spent to activate it"
//! (Vazi, Keen Negotiator). For the others, which are most of them, nothing asks more than what
//! its source has recorded ([`crate::kw::activated_ability_kind`]).
//!
//! A mana ability can't be copied ([`crate::rule_statics::cant_be_copied`]).

use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::game::Game;
use crate::object::{Characteristics, StackKind, Zone};
use crate::types::{ObjectId, PlayerId};

/// The object that stands for the mana ability `a` of `src`, which `p` activates with the
/// value `x` for X, if its activation cost or its total cost (`total`) includes mana.
pub(crate) fn begin(
    g: &mut Game,
    p: PlayerId,
    src: ObjectId,
    (a, act): (&Ability, &ActivatedAbility),
    src_chars: &Characteristics,
    x: i32,
    total: &Cost,
) -> Option<ObjectId> {
    if act.cost.mana.is_none() && total.mana.is_none() {
        return None;
    }
    let kind = StackKind::Activated {
        source: src,
        ability: a.clone(),
    };
    let lki = Some(Box::new(src_chars.clone()));
    let id = crate::stack::create_stack_ability(g, src, p, a.clone(), kind, None, lki);
    g.stack.retain(|o| *o != id);
    let o = &mut g.objects[id.0 as usize];
    o.zone = Zone::Nowhere;
    if let Some(si) = o.stack.as_mut() {
        si.x = Some(x);
    }
    Some(id)
}

/// Whether `id` stands for a mana ability that was activated.
pub fn is_mana_ability(g: &Game, id: ObjectId) -> bool {
    match g.obj(id).stack.as_deref().map(|s| &s.kind) {
        Some(StackKind::Activated { ability, .. }) => ability.is_mana_ability(),
        _ => false,
    }
}
