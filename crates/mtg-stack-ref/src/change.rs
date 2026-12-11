//! Changing the targets of a spell or ability (CR 115.7) and copying spells (707.10).

use crate::game::{DecisionKind, Game};
use crate::model::*;

impl Game {
    /// Whether `after` is an acceptable final set of targets for the item, given `before`
    /// (CR 115.7d–e): only the final set is evaluated; every changed target must be legal,
    /// and an unchanged target that was legal must still be legal. An unchanged target that
    /// was already illegal may stay.
    pub fn change_ok(&self, item: ObjId, before: &[Chosen], after: &[Chosen]) -> bool {
        let bad_before = self.relational_violations(item, before);
        let bad_after = self.relational_violations(item, after);
        for (i, (b, a)) in before.iter().zip(after).enumerate() {
            for (j, (tb, ta)) in b.targets.iter().zip(&a.targets).enumerate() {
                let legal_after =
                    self.target_ok(item, a.slot, a.bound, *ta) && !bad_after.contains(&(i, j));
                if tb != ta {
                    if !legal_after {
                        return false;
                    }
                } else {
                    let legal_before =
                        self.target_ok(item, b.slot, b.bound, *tb) && !bad_before.contains(&(i, j));
                    if legal_before && !legal_after {
                        return false;
                    }
                }
            }
        }
        true
    }

    fn positions(chosen: &[Chosen]) -> Vec<(usize, usize)> {
        chosen
            .iter()
            .enumerate()
            .flat_map(|(i, c)| (0..c.targets.len()).map(move |j| (i, j)))
            .collect()
    }

    /// Every acceptable final set of targets where each position is either kept (when
    /// `keep_allowed`) or changed to another legal target; the unchanged set first when it
    /// is allowed.
    pub fn new_target_options(&self, item: ObjId, keep_allowed: bool) -> Vec<Vec<Chosen>> {
        let before = self.item(item).chosen.clone();
        let pos = Self::positions(&before);
        let per_pos: Vec<Vec<Option<TargetRef>>> = pos
            .iter()
            .map(|(i, j)| {
                let c = &before[*i];
                let mut v: Vec<Option<TargetRef>> = Vec::new();
                if keep_allowed {
                    v.push(None);
                }
                for t in self.candidates(item, c.slot, c.bound) {
                    if t != c.targets[*j] {
                        v.push(Some(t));
                    }
                }
                v
            })
            .collect();
        let mut out = Vec::new();
        let mut idx = vec![0usize; pos.len()];
        if per_pos.iter().any(|v| v.is_empty()) {
            return out;
        }
        loop {
            let mut after = before.clone();
            for (k, (i, j)) in pos.iter().enumerate() {
                if let Some(t) = per_pos[k][idx[k]] {
                    after[*i].targets[*j] = t;
                }
            }
            if self.change_ok(item, &before, &after) {
                out.push(after);
            }
            // next index tuple
            let mut k = 0;
            loop {
                if k == pos.len() {
                    return out;
                }
                idx[k] += 1;
                if idx[k] < per_pos[k].len() {
                    break;
                }
                idx[k] = 0;
                k += 1;
            }
        }
    }

    /// Changes the targets of a spell or ability on the stack as `kind` says; `source` is
    /// the object of the effect (the new target for "change a target ... to this").
    pub fn change_targets(&mut self, item: ObjId, kind: &ChangeKind, source: ObjId) {
        let before = self.item(item).chosen.clone();
        let after = match kind {
            ChangeKind::ChooseNew => {
                // 115.7d: option 0 leaves every target unchanged.
                let opts = self.new_target_options(item, true);
                if opts.len() <= 1 {
                    return;
                }
                self.ask(DecisionKind::ChooseNewTargets, item, opts)
            }
            ChangeKind::TheTargets => {
                // 115.7a: every target changes to another legal target, or none does.
                let opts = self.new_target_options(item, false);
                match opts.len() {
                    0 => return,
                    1 => opts.into_iter().next().unwrap(),
                    _ => self.ask(DecisionKind::ChangeTheTargets, item, opts),
                }
            }
            ChangeKind::ATargetToSource => {
                // 115.7b: one target becomes the source, if that is a legal change.
                let mut opts = Vec::new();
                for (i, j) in Self::positions(&before) {
                    let t = TargetRef::Object(source);
                    if before[i].targets[j] == t {
                        continue;
                    }
                    let mut after = before.clone();
                    after[i].targets[j] = t;
                    if self.change_ok(item, &before, &after) {
                        opts.push(after);
                    }
                }
                match opts.len() {
                    0 => return,
                    1 => opts.into_iter().next().unwrap(),
                    _ => self.ask(DecisionKind::ChangeATarget, item, opts),
                }
            }
        };
        if after == before {
            return;
        }
        let new_targets: Vec<TargetRef> = before
            .iter()
            .zip(&after)
            .flat_map(|(b, a)| {
                b.targets
                    .iter()
                    .zip(&a.targets)
                    .filter(|(x, y)| x != y)
                    .map(|(_, y)| *y)
                    .collect::<Vec<_>>()
            })
            .collect();
        self.obj_mut(item).item.as_mut().unwrap().chosen = after.clone();
        self.events.push(Event::TargetsChanged {
            item,
            before,
            after,
        });
        self.became_targets(item, &new_targets);
    }

    /// Puts a copy of a spell or ability on the stack under `controller` (CR 707.10): the
    /// same text, modes, X, kicks, cost information, targets and division; a copy of an
    /// ability has the same source (707.10b). With `new_targets` the controller may choose
    /// new targets for it (707.10c). Returns the copy.
    pub fn copy_spell(
        &mut self,
        original: ObjId,
        controller: PlayerId,
        new_targets: bool,
        color: Option<Color>,
    ) -> ObjId {
        let id = self.make_copy(original, controller, color);
        if new_targets {
            let opts = self.new_target_options(id, true);
            if opts.len() > 1 {
                let after = self.ask(DecisionKind::CopyNewTargets, id, opts);
                self.obj_mut(id).item.as_mut().unwrap().chosen = after;
            }
        }
        self.events.push(Event::Copied { original, copy: id });
        let all = self.item(id).all_targets();
        self.became_targets(id, &all);
        id
    }

    fn make_copy(&mut self, original: ObjId, controller: PlayerId, color: Option<Color>) -> ObjId {
        let ob = self.obj(original).clone();
        let mut chars = ob.chars.clone();
        if let Some(c) = color {
            chars.colors = vec![c];
        }
        let id = self.add(controller, Zone::Stack, chars);
        let mut it = ob
            .item
            .clone()
            .expect("copying something that isn't on the stack");
        it.is_copy = true;
        it.controller = controller;
        if it.kind == ItemKind::Spell {
            it.source = id;
        }
        self.obj_mut(id).item = Some(it);
        self.stack.push(id);
        id
    }

    /// Copies a spell or ability with a specified new target (CR 707.10e): every target of
    /// the copy is that object or player; if it isn't a legal target for each instance of
    /// "target", the copy isn't created.
    pub fn copy_with_target(
        &mut self,
        original: ObjId,
        controller: PlayerId,
        target: TargetRef,
    ) -> Option<ObjId> {
        let id = self.make_copy(original, controller, None);
        let mut chosen = self.item(id).chosen.clone();
        for c in &mut chosen {
            for t in &mut c.targets {
                *t = target;
            }
        }
        let ok = chosen
            .iter()
            .all(|c| self.target_ok(id, c.slot, c.bound, target) || c.targets.is_empty());
        if !ok {
            self.objects.pop();
            self.stack.retain(|s| *s != id);
            self.events.push(Event::CopyNotCreated { original });
            return None;
        }
        self.obj_mut(id).item.as_mut().unwrap().chosen = chosen;
        self.events.push(Event::Copied { original, copy: id });
        self.became_targets(id, &[target]);
        Some(id)
    }
}
