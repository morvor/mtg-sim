//! Resolving spells and abilities (CR 608.2b–c, 608.2n, 608.3) and countering (701.6).

use crate::game::Game;
use crate::model::*;

/// The targets of one resolving item that are legal, by instance and position (608.2b).
struct Legal {
    chosen: Vec<Chosen>,
    ok: Vec<Vec<bool>>,
}

impl Legal {
    /// The legal targets of every instance of a slot, in order, without repeats.
    fn of(&self, slot: usize) -> Vec<TargetRef> {
        let mut out = Vec::new();
        for (i, c) in self.chosen.iter().enumerate() {
            if c.slot != slot {
                continue;
            }
            for (j, t) in c.targets.iter().enumerate() {
                if self.ok[i][j] && !out.contains(t) {
                    out.push(*t);
                }
            }
        }
        out
    }
    /// The legal targets of a slot with the part of the announced division each receives.
    fn divided(&self, slot: usize) -> Vec<(TargetRef, i32)> {
        let mut out = Vec::new();
        for (i, c) in self.chosen.iter().enumerate() {
            if c.slot != slot {
                continue;
            }
            for (j, t) in c.targets.iter().enumerate() {
                if self.ok[i][j] {
                    out.push((*t, c.division.get(j).copied().unwrap_or(0)));
                }
            }
        }
        out
    }
    /// The object a part of the effect needs information about: the slot's first legal
    /// target. None when it is illegal (or none was chosen): that part fails (608.2b).
    fn info(&self, slot: usize) -> Option<TargetRef> {
        self.of(slot).first().copied()
    }
}

impl Game {
    /// Resolves the top of the stack.
    pub fn resolve_top(&mut self) -> Vec<Event> {
        let top = *self.stack.last().expect("empty stack");
        self.resolve(top)
    }

    /// Resolves a spell or ability on the stack and returns the events it produced.
    pub fn resolve(&mut self, id: ObjId) -> Vec<Event> {
        let start = self.events.len();
        let it = self.item(id).clone();
        let legal = Legal {
            chosen: it.chosen.clone(),
            ok: self.legal_now(id),
        };
        let any_legal = legal.ok.iter().flatten().any(|b| *b);
        if it.is_targeted() && !any_legal {
            // 608.2b, 608.3b: every target is illegal.
            self.events.push(Event::DidNotResolve(id));
            self.leave_stack(id);
            return self.events[start..].to_vec();
        }
        if it.def.aura {
            // 608.3c: enters attached to its target.
            let target = legal.info(0);
            if let Some(new) = self.move_to(id, Zone::Battlefield) {
                self.obj_mut(new).controller = it.controller;
                self.obj_mut(new).attached_to = target;
                self.events.push(Event::EnteredBattlefield {
                    obj: new,
                    attached_to: target,
                });
            }
            self.events.push(Event::Resolved(id));
            return self.events[start..].to_vec();
        }
        if it.def.permanent {
            // 608.3a.
            if let Some(new) = self.move_to(id, Zone::Battlefield) {
                self.obj_mut(new).controller = it.controller;
                self.events.push(Event::EnteredBattlefield {
                    obj: new,
                    attached_to: None,
                });
            }
            self.events.push(Event::Resolved(id));
            return self.events[start..].to_vec();
        }
        for instr in &it.def.instrs {
            self.exec(id, &it, &legal, instr);
        }
        self.events.push(Event::Resolved(id));
        self.leave_stack(id);
        self.events[start..].to_vec()
    }

    /// A spell goes to its owner's graveyard; a copy or an ability ceases to exist (608.2n,
    /// 707.10a).
    fn leave_stack(&mut self, id: ObjId) {
        if self.obj(id).exists && self.obj(id).zone == Zone::Stack {
            self.move_to(id, Zone::Graveyard);
        }
    }

    /// The amount, or None when it needs information about an illegal target (608.2b). A
    /// negative result is 0 (CR 107.1b: a creature's power can be negative).
    fn amount(&self, it: &StackItem, legal: &Legal, a: &Amount) -> Option<i32> {
        let info_obj = |slot: usize| match legal.info(slot) {
            Some(TargetRef::Object(o)) => Some(self.obj(o)),
            _ => None,
        };
        let n = match a {
            Amount::Fixed(n) => Some(*n),
            Amount::X => Some(it.x),
            Amount::SacrificedPower => it.sacrificed.map(|o| self.obj(o).power()),
            Amount::ManaValueOf(s) => info_obj(*s).map(|o| o.chars.mana_value),
            Amount::PowerOf(s) => info_obj(*s).map(|o| o.power()),
        };
        n.map(|n| n.max(0))
    }

    fn who(&self, it: &StackItem, legal: &Legal, w: &Who) -> Vec<TargetRef> {
        match w {
            Who::You => vec![TargetRef::Player(it.controller)],
            Who::Slot(s) => legal.of(*s),
            Who::ControllerOf(s) => match legal.info(*s) {
                Some(TargetRef::Object(o)) => vec![TargetRef::Player(self.obj(o).controller)],
                Some(TargetRef::Player(pl)) => vec![TargetRef::Player(pl)],
                None => Vec::new(),
            },
        }
    }

    /// Deals damage. Dealing 0 damage is dealing no damage at all (CR 120.8), and an object that
    /// has left the zone it was in (an earlier part of this effect may have moved it) is a new
    /// object that isn't dealt the damage (400.7).
    fn deal_damage(&mut self, source: ObjId, to: TargetRef, amount: i32) {
        if amount <= 0 {
            return;
        }
        match to {
            TargetRef::Player(pl) => self.players[pl].life -= amount,
            TargetRef::Object(o) if self.obj(o).exists => self.obj_mut(o).damage += amount,
            TargetRef::Object(_) => return,
        }
        self.events.push(Event::Damage { source, to, amount });
    }

    /// The objects among these targets that are still where they were: one moved by an earlier
    /// part of this effect is a new object the later parts can't act on (CR 400.7, 608.2c).
    fn objects_of(&self, targets: Vec<TargetRef>) -> Vec<ObjId> {
        targets
            .into_iter()
            .filter_map(|t| match t {
                TargetRef::Object(o) if self.obj(o).exists => Some(o),
                _ => None,
            })
            .collect()
    }

    fn exec(&mut self, id: ObjId, it: &StackItem, legal: &Legal, instr: &Instr) {
        match instr {
            Instr::InMode(m, i) => {
                if it.modes.contains(m) {
                    self.exec(id, it, legal, i);
                }
            }
            Instr::IfKicked(i) => {
                if it.kicks > 0 {
                    self.exec(id, it, legal, i);
                }
            }
            Instr::Damage { to, amount } => {
                let Some(n) = self.amount(it, legal, amount) else {
                    return;
                };
                for t in self.who(it, legal, to) {
                    self.deal_damage(it.source, t, n);
                }
            }
            Instr::DamageDivided { slot } => {
                for (t, n) in legal.divided(*slot) {
                    self.deal_damage(it.source, t, n);
                }
            }
            Instr::DamageDividedEvenly { slot, amount } => {
                let targets = legal.of(*slot);
                let Some(total) = self.amount(it, legal, amount) else {
                    return;
                };
                if targets.is_empty() {
                    return;
                }
                let each = total / targets.len() as i32;
                if each > 0 {
                    for t in targets {
                        self.deal_damage(it.source, t, each);
                    }
                }
            }
            Instr::Destroy { slots } => {
                let mut objs = Vec::new();
                for s in slots {
                    for o in self.objects_of(legal.of(*s)) {
                        if !objs.contains(&o) {
                            objs.push(o);
                        }
                    }
                }
                for o in objs {
                    // Each is checked as it is destroyed: one object can be several targets.
                    if self.obj(o).exists {
                        self.move_to(o, Zone::Graveyard);
                        self.events.push(Event::Destroyed(o));
                    }
                }
            }
            Instr::Exile { slot } => {
                for o in self.objects_of(legal.of(*slot)) {
                    self.move_to(o, Zone::Exile);
                    self.events.push(Event::Exiled(o));
                }
            }
            Instr::ReturnToHand { slot } => {
                for o in self.objects_of(legal.of(*slot)) {
                    self.move_to(o, Zone::Hand);
                    self.events.push(Event::ReturnedToHand(o));
                }
            }
            Instr::GainControl { slot } => {
                for o in self.objects_of(legal.of(*slot)) {
                    self.obj_mut(o).controller = it.controller;
                    self.events.push(Event::ControlChanged {
                        obj: o,
                        to: it.controller,
                    });
                }
            }
            Instr::Pump {
                slot,
                power,
                toughness,
            } => {
                for o in self.objects_of(legal.of(*slot)) {
                    let ob = self.obj_mut(o);
                    ob.pt_mod.0 += power;
                    ob.pt_mod.1 += toughness;
                    self.events.push(Event::Pumped {
                        obj: o,
                        power: *power,
                        toughness: *toughness,
                    });
                }
            }
            Instr::DistributeCounters { slot } => {
                for (t, n) in legal.divided(*slot) {
                    for o in self.objects_of(vec![t]) {
                        self.obj_mut(o).counters += n;
                        self.events.push(Event::Counters { obj: o, n });
                    }
                }
            }
            Instr::Untap { slot } => {
                // Only tapped permanents can be untapped (701.26b).
                for o in self.objects_of(legal.of(*slot)) {
                    if self.obj(o).tapped {
                        self.obj_mut(o).tapped = false;
                        self.events.push(Event::Untapped(o));
                    }
                }
            }
            Instr::TapAll(pred) => {
                let objs: Vec<ObjId> = self
                    .objects
                    .iter()
                    .filter(|ob| ob.exists && ob.zone == Zone::Battlefield)
                    .map(|ob| ob.id)
                    .collect();
                for o in objs {
                    // Only untapped permanents can be tapped (701.26a).
                    if !self.obj(o).tapped
                        && self.matches_filter(
                            id,
                            &Filter::Permanent(pred.clone()),
                            None,
                            TargetRef::Object(o),
                        )
                    {
                        self.obj_mut(o).tapped = true;
                        self.events.push(Event::Tapped(o));
                    }
                }
            }
            Instr::GainKeywordAll { pred, keyword } => {
                let objs: Vec<ObjId> = self
                    .objects
                    .iter()
                    .filter(|ob| ob.exists && ob.zone == Zone::Battlefield)
                    .map(|ob| ob.id)
                    .collect();
                for o in objs {
                    if self.matches_filter(
                        id,
                        &Filter::Permanent(pred.clone()),
                        None,
                        TargetRef::Object(o),
                    ) {
                        self.obj_mut(o).gained_keywords.push(keyword.clone());
                        self.events.push(Event::GainedKeyword {
                            obj: o,
                            keyword: keyword.clone(),
                        });
                    }
                }
            }
            Instr::GainLife { who, amount } => {
                let Some(n) = self.amount(it, legal, amount) else {
                    return;
                };
                if n == 0 {
                    return; // gaining 0 life is no life gain event (119.9)
                }
                for t in self.who(it, legal, who) {
                    if let TargetRef::Player(pl) = t {
                        self.players[pl].life += n;
                        self.events.push(Event::LifeGained { player: pl, n });
                    }
                }
            }
            Instr::LoseLife { who, amount } => {
                let Some(n) = self.amount(it, legal, amount) else {
                    return;
                };
                if n == 0 {
                    return; // losing 0 life is no event either
                }
                for t in self.who(it, legal, who) {
                    if let TargetRef::Player(pl) = t {
                        self.players[pl].life -= n;
                        self.events.push(Event::LifeLost { player: pl, n });
                    }
                }
            }
            Instr::ExchangeControl { slot } => {
                let all: usize = legal
                    .chosen
                    .iter()
                    .filter(|c| c.slot == *slot)
                    .map(|c| c.targets.len())
                    .sum();
                let objs = self.objects_of(legal.of(*slot));
                if all != 2 || objs.len() != 2 {
                    return;
                }
                let (a, b) = (objs[0], objs[1]);
                let (ca, cb) = (self.obj(a).controller, self.obj(b).controller);
                if ca == cb {
                    return;
                }
                self.obj_mut(a).controller = cb;
                self.obj_mut(b).controller = ca;
                self.events.push(Event::ControlChanged { obj: a, to: cb });
                self.events.push(Event::ControlChanged { obj: b, to: ca });
            }
            Instr::Draw { who, n } => {
                for t in self.who(it, legal, who) {
                    if let TargetRef::Player(pl) = t {
                        self.players[pl].cards_drawn += n;
                        self.events.push(Event::Drew { player: pl, n: *n });
                    }
                }
            }
            Instr::Counter { slot } => {
                for o in self.objects_of(legal.of(*slot)) {
                    if self.obj(o).zone == Zone::Stack {
                        self.events.push(Event::Countered(o));
                        self.move_to(o, Zone::Graveyard);
                    }
                }
            }
            Instr::ChangeTargets { slot, kind } => {
                for o in self.objects_of(legal.of(*slot)) {
                    self.change_targets(o, kind, it.source);
                }
            }
            Instr::Copy {
                slot,
                new_targets,
                color,
            } => {
                for o in self.objects_of(legal.of(*slot)) {
                    self.copy_spell(o, it.controller, *new_targets, *color);
                }
            }
            Instr::Note(s) => self.events.push(Event::Note(s.clone())),
        }
    }
}
