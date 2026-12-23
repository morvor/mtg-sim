//! CR 701.69: heal.
//!
//! To heal damage already dealt to a permanent is to remove that marked damage from it;
//! damage that "is healed" is all of it (CR 701.69a). The keyword action heals N damage
//! from each object (all of it if N is negative).
//!
//! "If damage would be dealt to [this], instead that damage is dealt, but all other damage
//! already dealt to him is healed" (Wolverine) heals all the damage marked on it just before
//! that damage is dealt (`ReplacementAction::AlsoFirst`).

use super::*;

/// Heals `n` damage marked on `obj` (all of it if `None`). Returns the damage healed.
pub fn heal(g: &mut Game, obj: ObjectId, n: Option<u32>) -> u32 {
    if !on_battlefield(g, obj) {
        return 0;
    }
    let marked = g.obj(obj).damage;
    let healed = n.map_or(marked, |n| n.min(marked));
    if healed == 0 {
        return 0;
    }
    let o = &mut g.objects[obj.0 as usize];
    o.remove_damage(healed);
    g.dirty = true;
    g.log(|g| format!("{healed} damage on {} is healed", g.describe(obj)));
    healed
}

pub struct Heal;

impl KeywordActionRules for Heal {
    fn actions(&self) -> &'static [KeywordAction] {
        &[KeywordAction::Heal]
    }

    fn perform(&self, g: &mut Game, a: &Args, ctx: &mut Ctx) {
        let n = g.eval_value(a.n, ctx);
        let n = (n >= 0).then_some(n as u32);
        for o in g.resolve_objects(a.what, ctx) {
            heal(g, o, n);
        }
    }
}

inventory::submit! { KeywordActionRegistration(&Heal) }
