//! Which objects the text of an ability refers to, for "any object referred to by an object
//! on the stack [...] or by a delayed triggered ability that's waiting to trigger (even if
//! that object is no longer in the zone it used to be in)" (CR 609.7a): besides its source
//! and its targets, the objects its trigger event was about, the permanent it calls
//! "enchanted" or "equipped creature", the objects an earlier instruction or its cost
//! stored for it, those a granted ability was given by name (CR 201.5a), the described
//! targets of the spell it triggered on ("a spell that targets a creature"), the creatures
//! that convoked it and the permanents sacrificed to activate the ability it triggered on. A
//! card in a graveyard that the object it was became is another object (CR 400.7), referred to
//! only by an instruction that moves it.

use crate::ability::{Filter, Sel, Var};
use crate::eval::Ctx;
use crate::game::{DelayedTrigger, Game};
use crate::object::{StackKind, Zone};
use crate::types::*;
use serde_json::Value as J;

/// The objects `id`, a spell or ability on the stack, refers to, other than its targets.
pub fn by_stack_object(g: &Game, id: ObjectId) -> Vec<ObjectId> {
    let Some(si) = &g.obj(id).stack else {
        return vec![];
    };
    let ctx = g.stack_ctx(id);
    let mut found = Found {
        g,
        host: si.source_attached_to.and_then(|e| e.object()),
        ctx,
        out: vec![],
    };
    match &si.kind {
        StackKind::Spell => {
            for a in &g.obj(id).chars.abilities {
                if matches!(a.kind, crate::ability::AbilityKind::Spell(_)) {
                    found.text(&a.kind);
                }
            }
        }
        StackKind::Activated { ability, .. } => found.text(&ability.kind),
        StackKind::Triggered { ability, .. } => {
            found.event();
            found.text(&ability.kind);
        }
    }
    found.out
}

/// The objects a delayed triggered ability waiting to trigger refers to.
pub fn by_delayed_trigger(g: &Game, d: &DelayedTrigger) -> Vec<ObjectId> {
    let mut found = Found {
        g,
        host: None,
        ctx: d.ctx.clone(),
        out: vec![],
    };
    found.ctx.source = d.source.or(found.ctx.source);
    found.text(&d.trigger);
    found.text(&d.body);
    found.out
}

struct Found<'a> {
    g: &'a Game,
    /// What the source was attached to as the ability was put onto the stack.
    host: Option<ObjectId>,
    ctx: Ctx,
    out: Vec<ObjectId>,
}

impl Found<'_> {
    fn push(&mut self, o: ObjectId) {
        if !self.out.contains(&o) {
            self.out.push(o);
        }
    }

    /// The objects of the event a triggered ability triggered on: its trigger condition,
    /// part of its text on the stack, describes them.
    fn event(&mut self) {
        let Some(e) = self.ctx.event.clone() else {
            return;
        };
        for o in e.lki.or(e.object).into_iter().chain(e.other).chain(e.spell) {
            self.push(o);
        }
        for o in e.objects {
            let left = self.g.obj(o).prev;
            let left = left.filter(|p| e.lki.is_some() && self.permanent(*p));
            self.push(left.unwrap_or(o));
        }
    }

    fn permanent(&self, o: ObjectId) -> bool {
        self.g.obj(o).zone == Zone::Battlefield
    }

    fn text<T: serde::Serialize>(&mut self, t: &T) {
        if let Ok(j) = serde_json::to_value(t) {
            self.walk(&j);
        }
    }

    fn walk(&mut self, v: &J) {
        match v {
            J::String(s) => self.word(s),
            J::Array(a) => a.iter().for_each(|x| self.walk(x)),
            J::Object(m) => {
                if let Some(n) = m.get("Var").and_then(J::as_u64) {
                    self.selection(&Sel::Var(n as Var));
                }
                if let Some(J::Array(ids)) = m.get("Objects") {
                    for id in ids {
                        if let Ok(o) = serde_json::from_value(id.clone()) {
                            self.push(o);
                        }
                    }
                }
                if let Some(J::Array(all)) = m.get("And") {
                    if all.iter().any(names_spells_target) {
                        self.targets_of_the_spell(rest_of(all));
                        return;
                    }
                }
                if names_spells_target(v) {
                    self.targets_of_the_spell(Some(Filter::Any));
                }
                for (k, x) in m {
                    match k.as_str() {
                        "Targets" | "Only" => self.targets_of_the_spell(described(x)),
                        // ("A spell with a single target".)
                        "StackTargets" if x.get("Count").is_some() => {
                            self.targets_of_the_spell(Some(Filter::Any))
                        }
                        "Custom" => {
                            if let J::String(s) = x {
                                self.custom(s);
                            }
                        }
                        "Move" => self.moved(x),
                        "text" => continue,
                        _ => {}
                    }
                    self.walk(x);
                }
                // (What an earlier instruction stores is there for the later ones.)
                if let Some(s) = m.get("Store") {
                    self.store(s);
                }
            }
            _ => {}
        }
    }

    fn word(&mut self, s: &str) {
        match s {
            "AttachedTo" | "AttachedToSource" => self.host(),
            "TriggerSpellTargets" => self.targets_of_the_spell(Some(Filter::Any)),
            _ => {}
        }
    }

    fn custom(&mut self, s: &str) {
        if s.contains("equipped creature") || s.contains("enchanted creature") {
            self.host();
        }
        if s == crate::kw::trigger_modifiers::SACRIFICED_TO_ACTIVATE {
            for e in crate::kw::trigger_modifiers::sacrificed_to_activate(self.g, &self.ctx) {
                if let Some(o) = e.object() {
                    self.push(o);
                }
            }
        }
        if s.contains("convoked it") {
            let cast = self.ctx.cast.as_ref();
            for o in cast.map(|c| c.convoked.clone()).unwrap_or_default() {
                self.push(o);
            }
        }
    }

    /// "Enchanted creature": what the source is attached to, or was as the ability was put
    /// onto the stack or as the source left the battlefield.
    fn host(&mut self) {
        self.selection(&Sel::AttachedTo);
        if let Some(h) = self.host {
            self.push(h);
        }
    }

    fn selection(&mut self, s: &Sel) {
        for e in self.g.eval_sel(s, &self.ctx) {
            if let Some(o) = e.object() {
                self.push(o);
            }
        }
    }

    /// The triggering spell's targets that match the text's description of them.
    fn targets_of_the_spell(&mut self, f: Option<Filter>) {
        let Some(f) = f else { return };
        let targets = self.ctx.event.as_ref().map(|e| e.spell_targets.clone());
        for o in targets.unwrap_or_default() {
            if self.g.matches(o, &f, &self.ctx) {
                self.push(o);
            }
        }
    }

    /// An instruction that moves an object follows it to where it went (CR 400.7).
    fn moved(&mut self, m: &J) {
        let Some(sel) = m.get("what") else { return };
        let Ok(sel) = serde_json::from_value::<Sel>(sel.clone()) else {
            return;
        };
        for o in self.fixed(&sel) {
            let now = self.g.current(o);
            let public = matches!(
                self.g.obj(now).zone,
                Zone::Battlefield | Zone::Graveyard(_) | Zone::Exile | Zone::Command
            );
            if public && self.g.is_live(now) {
                self.push(now);
            }
        }
    }

    /// The objects of a selection that names certain objects, not all that match something.
    fn fixed(&self, sel: &Sel) -> Vec<ObjectId> {
        match sel {
            Sel::Union(v) => v.iter().flat_map(|s| self.fixed(s)).collect(),
            Sel::This | Sel::TriggerObject | Sel::TriggerLki | Sel::Var(_) => self
                .g
                .eval_sel(sel, &self.ctx)
                .into_iter()
                .filter_map(|e| e.object())
                .collect(),
            _ => vec![],
        }
    }

    fn store(&mut self, s: &J) {
        let var = s.get("var").and_then(J::as_u64);
        let sel = s.get("sel").cloned().map(serde_json::from_value::<Sel>);
        if let (Some(var), Some(Ok(sel))) = (var, sel) {
            let found = self.fixed(&sel).into_iter().map(Entity::Object).collect();
            self.ctx.vars.entry(var as Var).or_insert(found);
        }
    }
}

/// "A creature that spell targets": a description by the triggering spell's targets.
fn names_spells_target(v: &J) -> bool {
    matches!(v, J::Object(m) if m.contains_key("TargetOf"))
}

/// The rest of a description that also says "that spell targets".
fn rest_of(all: &[J]) -> Option<Filter> {
    let rest: Vec<J> = all
        .iter()
        .filter(|x| !names_spells_target(x))
        .cloned()
        .collect();
    serde_json::from_value(serde_json::json!({ "And": rest })).ok()
}

/// The description of a spell's object targets: a filter, or the filter of a condition on
/// all of its targets (`TargetsCond`).
fn described(x: &J) -> Option<Filter> {
    let f = match x {
        J::Object(m) if m.contains_key("objects") => m.get("objects")?,
        _ => x,
    };
    serde_json::from_value(f.clone()).ok()
}
