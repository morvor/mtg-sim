//! "Whenever you cast a permanent spell with a mana cost that contains {X}, double the
//! value of X." (Unbound Flourishing): the instruction [`DOUBLE_X`] doubles the X of the
//! spell the ability triggered on while it's still on the stack — its mana value there
//! (CR 202.3e, register `changed-x-on-the-stack-counts-in-mana-value`, provisional) and the
//! X its permanent enters with (CR 107.3m) — without any more mana being paid (rulings).
//! If the spell has left the stack, nothing happens. Several instances multiply (×4, ×8,
//! ...). Parsed in `oracle/patterns/cast_double_x.rs`.

use crate::ability::Sel;
use crate::eval::Ctx;
use crate::game::Game;
use crate::keywords::KeywordKind;
use crate::kw::{KeywordRegistration, KeywordRules};
use crate::object::Zone;

/// `Effect::Custom`: double the value of X of the spell the ability triggered on.
pub const DOUBLE_X: &str = "spell: double the value of X of that spell";

struct DoubleX;

impl KeywordRules for DoubleX {
    fn kinds(&self) -> &'static [KeywordKind] {
        &[]
    }
    fn custom_effect(&self, g: &mut Game, name: &str, ctx: &mut Ctx) -> bool {
        if name != DOUBLE_X {
            return false;
        }
        for s in g.resolve_objects(&Sel::TriggerObject, ctx) {
            if !g.is_live(s) || g.obj(s).zone != Zone::Stack {
                continue;
            }
            let o = &mut g.objects[s.0 as usize];
            if let Some(si) = o.stack.as_mut() {
                if let Some(x) = si.x.as_mut() {
                    *x = x.saturating_mul(2);
                }
                if let Some(x) = si.cast.x.as_mut() {
                    *x = x.saturating_mul(2);
                }
            }
            let x = g.obj(s).stack.as_ref().and_then(|si| si.x);
            g.log(|g| format!("{}: X is now {:?}", g.describe(s), x));
            g.dirty = true;
        }
        true
    }
}

inventory::submit! { KeywordRegistration(&DoubleX) }
