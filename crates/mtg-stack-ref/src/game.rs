//! The game state, zone moves, target legality (CR 115, 702.11, 702.16b, 702.18) and
//! announcing spells and abilities (CR 601.2b–d, 602.2b, 603.3d).

use std::collections::{BTreeSet, VecDeque};

use crate::model::*;

/// How decisions made while resolving are answered: `First` takes option 0 (for a "may"
/// choice that is "leave the targets unchanged"); `Scripted` replays indices in order and
/// falls back to 0 when they run out or are out of range.
#[derive(Clone, Debug, Default)]
pub enum Policy {
    #[default]
    First,
    Scripted(VecDeque<usize>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DecisionKind {
    /// "You may choose new targets" for a spell (115.7d); option 0 leaves them unchanged.
    ChooseNewTargets,
    /// "You may choose new targets for the copy" (707.10c); option 0 leaves them unchanged.
    CopyNewTargets,
    /// "Change the target(s)" (115.7a): which legal new targets.
    ChangeTheTargets,
    /// "Change a target ... to this" (115.7b): which target is changed.
    ChangeATarget,
}

#[derive(Clone, PartialEq, Debug)]
pub struct DecisionRecord {
    pub kind: DecisionKind,
    pub item: ObjId,
    pub options: Vec<Vec<Chosen>>,
    pub answer: usize,
    /// The scripted answer was missing or out of range and option 0 was used.
    pub fallback: bool,
}

/// The choices made while announcing a spell or ability (CR 601.2b–d).
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Announcement {
    pub modes: Vec<usize>,
    pub x: i32,
    pub kicks: u32,
    /// The creature sacrificed as a cost, by the id it had on the battlefield: the caller
    /// sacrifices it (costs aren't modelled) and the spell reads its last known information.
    pub sacrificed: Option<ObjId>,
    /// One list per target instance, in the order [`Game::instances`] gives.
    pub targets: Vec<Vec<TargetRef>>,
    /// One list per target instance (empty for instances that don't divide).
    pub division: Vec<Vec<i32>>,
}

impl Announcement {
    pub fn targets(targets: Vec<Vec<TargetRef>>) -> Self {
        Announcement {
            targets,
            ..Default::default()
        }
    }
    pub fn modes(mut self, modes: &[usize]) -> Self {
        self.modes = modes.to_vec();
        self
    }
    pub fn x(mut self, x: i32) -> Self {
        self.x = x;
        self
    }
    pub fn kicks(mut self, k: u32) -> Self {
        self.kicks = k;
        self
    }
    pub fn sacrificed(mut self, creature: ObjId) -> Self {
        self.sacrificed = Some(creature);
        self
    }
    pub fn division(mut self, d: Vec<Vec<i32>>) -> Self {
        self.division = d;
        self
    }
}

pub fn p(player: PlayerId) -> TargetRef {
    TargetRef::Player(player)
}
pub fn o(obj: ObjId) -> TargetRef {
    TargetRef::Object(obj)
}

#[derive(Clone, Debug, Default)]
pub struct Game {
    pub players: Vec<Player>,
    pub objects: Vec<Object>,
    /// Bottom to top.
    pub stack: Vec<ObjId>,
    pub policy: Policy,
    pub decisions: Vec<DecisionRecord>,
    pub events: Vec<Event>,
}

impl Game {
    pub fn new(players: usize) -> Self {
        Game {
            players: vec![Player::default(); players],
            ..Default::default()
        }
    }

    pub fn obj(&self, id: ObjId) -> &Object {
        &self.objects[id.0]
    }
    pub fn obj_mut(&mut self, id: ObjId) -> &mut Object {
        &mut self.objects[id.0]
    }
    pub fn item(&self, id: ObjId) -> &StackItem {
        self.obj(id)
            .item
            .as_ref()
            .expect("object is not a spell or ability on the stack")
    }

    /// Adds an object to a zone, owned and controlled by `owner`.
    pub fn add(&mut self, owner: PlayerId, zone: Zone, chars: Characteristics) -> ObjId {
        let id = ObjId(self.objects.len());
        self.objects.push(Object {
            id,
            exists: true,
            zone,
            owner,
            controller: owner,
            chars,
            tapped: false,
            damage: 0,
            counters: 0,
            pt_mod: (0, 0),
            gained_keywords: Vec::new(),
            attached_to: None,
            item: None,
            previous: None,
        });
        id
    }
    pub fn add_permanent(&mut self, controller: PlayerId, chars: Characteristics) -> ObjId {
        self.add(controller, Zone::Battlefield, chars)
    }

    /// Moves an object to another zone: a new object with a new id (CR 400.7). The old
    /// record keeps the last known information. A spell copy or an ability leaving the
    /// stack ceases to exist instead (CR 707.10a), and `None` is returned.
    pub fn move_to(&mut self, id: ObjId, zone: Zone) -> Option<ObjId> {
        self.stack.retain(|s| *s != id);
        let old = self.obj(id).clone();
        self.obj_mut(id).exists = false;
        let ceases = old
            .item
            .as_ref()
            .is_some_and(|it| it.is_copy || it.kind != ItemKind::Spell);
        if ceases && zone != Zone::Battlefield {
            return None;
        }
        let new = ObjId(self.objects.len());
        self.objects.push(Object {
            id: new,
            exists: true,
            zone,
            owner: old.owner,
            controller: if zone == Zone::Battlefield {
                old.controller
            } else {
                old.owner
            },
            chars: old.chars.clone(),
            tapped: false,
            damage: 0,
            counters: 0,
            pt_mod: (0, 0),
            gained_keywords: Vec::new(),
            attached_to: None,
            item: None,
            previous: Some(id),
        });
        Some(new)
    }

    /// The opponents of a player still in the game, in turn order starting after them.
    pub fn opponents(&self, player: PlayerId) -> Vec<PlayerId> {
        let n = self.players.len();
        (1..n)
            .map(|k| (player + k) % n)
            .filter(|q| self.players[*q].in_game)
            .collect()
    }

    // ----- target legality ------------------------------------------------------------

    /// The characteristics protection, "hexproof from" and bans look at: a spell's own; an
    /// ability's source's (its last known information if it has left its zone, CR 608.2b).
    pub fn source_chars(&self, item: ObjId) -> &Characteristics {
        let it = self.item(item);
        match it.kind {
            ItemKind::Spell => &self.obj(item).chars,
            _ => &self.obj(it.source).chars,
        }
    }

    /// Whether a ban applies to this spell or ability (a spell, or an ability, whose
    /// qualities are `src`).
    fn ban_applies(b: &TargetBan, is_spell: bool, src: &Characteristics) -> bool {
        (if is_spell { b.spells } else { b.abilities })
            && b.qualities.iter().any(|q| q.matches(src))
    }

    /// Whether a target can be the target of this spell or ability: shroud, hexproof,
    /// "hexproof from", protection and "can't be the target of" abilities (CR 702.18a,
    /// 702.11b–d, 702.16b), and a spell or ability can't target itself (115.5). An object
    /// in another zone has none of its own (its abilities function only on the
    /// battlefield, 113.6), but a permanent's "cards in [zone] can't be the targets of
    /// spells or abilities" applies to it (Dennick, Pious Apprentice).
    pub fn can_be_targeted_by(&self, item: ObjId, t: TargetRef) -> bool {
        let it = self.item(item);
        let ctl = it.controller;
        let src = self.source_chars(item);
        let is_spell = it.kind == ItemKind::Spell;
        match t {
            TargetRef::Player(pl) => {
                let pd = &self.players[pl];
                !(pd.shroud
                    || (pd.hexproof && pl != ctl)
                    || pd.protection.iter().any(|q| q.matches(src)))
            }
            TargetRef::Object(id) => {
                if id == item {
                    return false;
                }
                let ob = self.obj(id);
                if ob.zone != Zone::Battlefield {
                    return !self.objects.iter().any(|p| {
                        p.exists
                            && p.zone == Zone::Battlefield
                            && p.chars.zone_bans.iter().any(|zb| {
                                zb.zone == ob.zone && Self::ban_applies(&zb.ban, is_spell, src)
                            })
                    });
                }
                let c = &ob.chars;
                let opp = ob.controller != ctl;
                !(ob.has_shroud()
                    || (ob.has_hexproof() && opp)
                    || (opp && c.hexproof_from.iter().any(|q| q.matches(src)))
                    || c.protection.iter().any(|q| q.matches(src))
                    || c.bans.iter().any(|b| Self::ban_applies(b, is_spell, src)))
            }
        }
    }

    fn pred(&self, item: ObjId, pred: &Pred, bound: Option<PlayerId>, ob: &Object) -> bool {
        let ctl = self.item(item).controller;
        match pred {
            Pred::Any => true,
            Pred::Type(t) => ob.chars.is(*t),
            Pred::Subtype(s) => ob.chars.subtypes.iter().any(|x| x == s),
            Pred::Color(c) => ob.chars.colors.contains(c),
            Pred::PowerAtLeast(n) => ob.power() >= *n,
            Pred::Flying => ob.has_flying(),
            Pred::YouControl => ob.controller == ctl,
            Pred::ControlledByBound => Some(ob.controller) == bound,
            Pred::SingleTarget => ob.item.as_ref().is_some_and(|i| i.all_targets().len() == 1),
            Pred::Not(p) => !self.pred(item, p, bound, ob),
            Pred::And(ps) => ps.iter().all(|p| self.pred(item, p, bound, ob)),
            Pred::Or(ps) => ps.iter().any(|p| self.pred(item, p, bound, ob)),
        }
    }

    /// Whether a target fits a filter (CR 115.2, 115.4) for this spell or ability.
    pub fn matches_filter(
        &self,
        item: ObjId,
        filter: &Filter,
        bound: Option<PlayerId>,
        t: TargetRef,
    ) -> bool {
        let ctl = self.item(item).controller;
        match (filter, t) {
            (Filter::Or(fs), _) => fs.iter().any(|f| self.matches_filter(item, f, bound, t)),
            (Filter::AnyTarget, TargetRef::Player(pl)) => self.players[pl].in_game,
            (Filter::Player(pp), TargetRef::Player(pl)) => {
                self.players[pl].in_game && (*pp == PlayerPred::Any || pl != ctl)
            }
            (_, TargetRef::Player(_)) => false,
            (f, TargetRef::Object(id)) => {
                let ob = self.obj(id);
                if !ob.exists {
                    return false;
                }
                match f {
                    Filter::AnyTarget => {
                        ob.zone == Zone::Battlefield
                            && (ob.chars.is(CardType::Creature)
                                || ob.chars.is(CardType::Planeswalker)
                                || ob.chars.is(CardType::Battle))
                    }
                    Filter::Permanent(pr) => {
                        ob.zone == Zone::Battlefield && self.pred(item, pr, bound, ob)
                    }
                    Filter::Spell(pr) => {
                        ob.zone == Zone::Stack
                            && ob.item.as_ref().is_some_and(|i| i.kind == ItemKind::Spell)
                            && self.pred(item, pr, bound, ob)
                    }
                    Filter::SpellOrAbility(pr) => {
                        ob.zone == Zone::Stack && self.pred(item, pr, bound, ob)
                    }
                    Filter::CardInGraveyard { yours, pred } => {
                        ob.zone == Zone::Graveyard
                            && (!*yours || ob.owner == ctl)
                            && self.pred(item, pred, bound, ob)
                    }
                    Filter::Player(_) | Filter::Or(_) => false,
                }
            }
        }
    }

    /// Whether `t` is a legal target for one instance (slot) of this spell or ability, on
    /// its own: it exists where the filter looks, fits the filter, and can be targeted.
    pub fn target_ok(
        &self,
        item: ObjId,
        slot: usize,
        bound: Option<PlayerId>,
        t: TargetRef,
    ) -> bool {
        let f = &self.item(item).def.slots[slot].filter;
        self.matches_filter(item, f, bound, t) && self.can_be_targeted_by(item, t)
    }

    /// Positions (instance, index) that break a requirement among targets: the same target
    /// twice for one instance (CR 115.3), "another target" (the later slot's target is the
    /// one marked), "controlled by different players" and "that share a card type" (both
    /// targets of a failing pair are marked). Targets that no longer exist are skipped.
    pub fn relational_violations(
        &self,
        item: ObjId,
        chosen: &[Chosen],
    ) -> BTreeSet<(usize, usize)> {
        let def = &self.item(item).def;
        let mut bad = BTreeSet::new();
        for (i, c) in chosen.iter().enumerate() {
            for j in 0..c.targets.len() {
                if c.targets[..j].contains(&c.targets[j]) {
                    bad.insert((i, j));
                }
                for s2 in &def.slots[c.slot].other_than {
                    if chosen
                        .iter()
                        .any(|c2| c2.slot == *s2 && c2.targets.contains(&c.targets[j]))
                    {
                        bad.insert((i, j));
                    }
                }
            }
            if let Some(rel) = &def.slots[c.slot].relation {
                let live: Vec<(usize, &Object)> = c
                    .targets
                    .iter()
                    .enumerate()
                    .filter_map(|(j, t)| match t {
                        TargetRef::Object(id) if self.obj(*id).exists => Some((j, self.obj(*id))),
                        _ => None,
                    })
                    .collect();
                for (a, (ja, oa)) in live.iter().enumerate() {
                    for (jb, ob) in live.iter().skip(a + 1) {
                        let fails = match rel {
                            Relation::DifferentControllers => oa.controller == ob.controller,
                            Relation::ShareCardType => {
                                !oa.chars.types.iter().any(|t| ob.chars.types.contains(t))
                            }
                        };
                        if fails {
                            bad.insert((i, *ja));
                            bad.insert((i, *jb));
                        }
                    }
                }
            }
        }
        bad
    }

    /// For each instance and position: whether the target is legal now (CR 608.2b).
    pub fn legal_now(&self, item: ObjId) -> Vec<Vec<bool>> {
        let chosen = &self.item(item).chosen;
        let bad = self.relational_violations(item, chosen);
        chosen
            .iter()
            .enumerate()
            .map(|(i, c)| {
                c.targets
                    .iter()
                    .enumerate()
                    .map(|(j, t)| {
                        self.target_ok(item, c.slot, c.bound, *t) && !bad.contains(&(i, j))
                    })
                    .collect()
            })
            .collect()
    }

    /// Every object and player that is a legal target for one instance, on its own.
    pub fn candidates(&self, item: ObjId, slot: usize, bound: Option<PlayerId>) -> Vec<TargetRef> {
        let mut out: Vec<TargetRef> = (0..self.players.len()).map(TargetRef::Player).collect();
        out.extend(
            self.objects
                .iter()
                .filter(|o| o.exists)
                .map(|o| TargetRef::Object(o.id)),
        );
        out.retain(|t| self.target_ok(item, slot, bound, *t));
        out
    }

    /// The target instances a spell or ability has for these modes and kicks: slots whose
    /// mode wasn't chosen or that need a kicker that wasn't paid are left out (CR 601.2c,
    /// 700.2c); a "for each opponent" slot gives one instance per opponent.
    pub fn instances(
        &self,
        def: &SpellDef,
        modes: &[usize],
        kicks: u32,
        controller: PlayerId,
    ) -> Vec<(usize, Option<PlayerId>)> {
        let mut out = Vec::new();
        for (s, slot) in def.slots.iter().enumerate() {
            if slot.mode.is_some_and(|m| !modes.contains(&m)) || (slot.only_if_kicked && kicks == 0)
            {
                continue;
            }
            if slot.for_each_opponent {
                for q in self.opponents(controller) {
                    out.push((s, Some(q)));
                }
            } else {
                out.push((s, None));
            }
        }
        out
    }

    /// How many targets an instance takes.
    pub fn count_range(&self, slot: &TargetSlot, kicks: u32) -> (usize, Option<usize>) {
        if slot.one_plus_kicks {
            let n = 1 + kicks as usize;
            (n, Some(n))
        } else {
            (slot.min, slot.max)
        }
    }

    // ----- putting things on the stack --------------------------------------------------

    fn push_item(
        &mut self,
        controller: PlayerId,
        chars: Characteristics,
        kind: ItemKind,
        source: Option<ObjId>,
        def: SpellDef,
    ) -> ObjId {
        let id = self.add(controller, Zone::Stack, chars);
        let item = StackItem {
            kind,
            def,
            controller,
            source: source.unwrap_or(id),
            is_copy: false,
            modes: Vec::new(),
            x: 0,
            kicks: 0,
            sacrificed: None,
            chosen: Vec::new(),
        };
        self.obj_mut(id).item = Some(item);
        self.stack.push(id);
        id
    }

    /// Undoes `push_item` of the most recent object (an illegal announcement is reversed,
    /// CR 601.2, 734).
    fn pop_item(&mut self, id: ObjId) {
        assert_eq!(id.0 + 1, self.objects.len());
        self.objects.pop();
        self.stack.retain(|s| *s != id);
    }

    /// Checks an announcement for the item (whose modes, X and kicks are set) and returns
    /// the chosen targets (CR 601.2b–d).
    fn validate(&self, id: ObjId, ann: &Announcement) -> Result<Vec<Chosen>, String> {
        let it = self.item(id);
        let def = &it.def;
        if def.modes > 0 {
            let n = ann.modes.len();
            if n < def.mode_min || n > def.mode_max {
                return Err(format!("{n} modes chosen"));
            }
            let set: BTreeSet<_> = ann.modes.iter().collect();
            if set.len() != n || ann.modes.iter().any(|m| *m >= def.modes) {
                return Err("modes must be different modes of the spell (700.2d)".into());
            }
        } else if !ann.modes.is_empty() {
            return Err("not modal".into());
        }
        let insts = self.instances(def, &ann.modes, ann.kicks, it.controller);
        if ann.targets.len() != insts.len() {
            return Err(format!(
                "{} target instances, announced {}",
                insts.len(),
                ann.targets.len()
            ));
        }
        let mut chosen = Vec::new();
        for (i, (s, bound)) in insts.iter().enumerate() {
            let slot = &def.slots[*s];
            let tg = &ann.targets[i];
            let (min, max) = self.count_range(slot, ann.kicks);
            if tg.len() < min || max.is_some_and(|m| tg.len() > m) {
                return Err(format!(
                    "slot {s}: {} targets, needs {min}..{max:?}",
                    tg.len()
                ));
            }
            for t in tg {
                if !self.target_ok(id, *s, *bound, *t) {
                    return Err(format!("slot {s}: {t:?} is not a legal target"));
                }
            }
            let division = ann.division.get(i).cloned().unwrap_or_default();
            if let Some(a) = &slot.divided {
                let Some(total) = division_total(a, ann.x) else {
                    return Err("unsupported divided amount".into());
                };
                if tg.is_empty() {
                    if !division.is_empty() {
                        return Err("division without targets".into());
                    }
                } else if division.len() != tg.len()
                    || division.iter().any(|d| *d < 1)
                    || division.iter().sum::<i32>() != total
                {
                    return Err(format!(
                        "slot {s}: division {division:?} must give each target at least 1 and total {total} (601.2d)"
                    ));
                }
            } else if !division.is_empty() {
                return Err(format!("slot {s} doesn't divide"));
            }
            chosen.push(Chosen {
                slot: *s,
                bound: *bound,
                targets: tg.clone(),
                division,
            });
        }
        let bad = self.relational_violations(id, &chosen);
        if let Some((i, j)) = bad.iter().next() {
            return Err(format!(
                "instance {i} target {j} breaks a requirement among targets (115.3)"
            ));
        }
        Ok(chosen)
    }

    fn set_choices(&mut self, id: ObjId, ann: &Announcement) {
        let it = self.obj_mut(id).item.as_mut().unwrap();
        it.modes = ann.modes.clone();
        it.x = ann.x;
        it.kicks = ann.kicks;
        it.sacrificed = ann.sacrificed;
    }

    fn announce(&mut self, id: ObjId, ann: &Announcement) -> Result<ObjId, String> {
        self.set_choices(id, ann);
        match self.validate(id, ann) {
            Ok(chosen) => {
                self.obj_mut(id).item.as_mut().unwrap().chosen = chosen;
                let all = self.item(id).all_targets();
                self.became_targets(id, &all);
                Ok(id)
            }
            Err(e) => {
                self.pop_item(id);
                Err(e)
            }
        }
    }

    /// Casts a spell with these characteristics and text (CR 601.2a–d). An illegal
    /// announcement is reversed and reported.
    pub fn cast(
        &mut self,
        controller: PlayerId,
        chars: Characteristics,
        def: SpellDef,
        ann: Announcement,
    ) -> Result<ObjId, String> {
        let id = self.push_item(controller, chars, ItemKind::Spell, None, def);
        self.announce(id, &ann)
    }

    /// Activates an ability of `source` (CR 602.2b); its controller is the source's.
    pub fn activate(
        &mut self,
        source: ObjId,
        def: SpellDef,
        ann: Announcement,
    ) -> Result<ObjId, String> {
        let ctl = self.obj(source).controller;
        let chars = Characteristics::new(&def.name, &[], &[]);
        let id = self.push_item(ctl, chars, ItemKind::Activated, Some(source), def);
        self.announce(id, &ann)
    }

    /// Puts a triggered ability of `source` on the stack (CR 603.3d). If it has no legal
    /// choices (for a modal one, no mode it could choose, 700.2b) it is removed from the
    /// stack, and so is a modal one announced with no mode when it may choose none ("choose
    /// up to one", 700.2b, 603.3c); otherwise an illegal announcement is refused like an
    /// illegal cast.
    pub fn trigger(
        &mut self,
        source: ObjId,
        controller: PlayerId,
        def: SpellDef,
        ann: Announcement,
    ) -> Result<ObjId, String> {
        let chars = Characteristics::new(&def.name, &[], &[]);
        let id = self.push_item(controller, chars, ItemKind::Triggered, Some(source), def);
        self.set_choices(id, &ann);
        if !self.has_any_legal_choice(id) {
            self.pop_item(id);
            self.events.push(Event::RemovedFromStack(id));
            return Err("no legal targets: removed from the stack (603.3d)".into());
        }
        let def = &self.item(id).def;
        let no_mode = def.modes > 0 && def.mode_min == 0 && ann.modes.is_empty();
        if no_mode {
            self.pop_item(id);
            self.events.push(Event::RemovedFromStack(id));
            return Err("no mode chosen: removed from the stack (700.2b)".into());
        }
        self.announce(id, &ann)
    }

    /// The "becomes the target" events for newly chosen targets, and the triggers they
    /// fire: once per spell or ability per object, however many times it is targeted
    /// (CR 603.2c).
    pub(crate) fn became_targets(&mut self, item: ObjId, targets: &[TargetRef]) {
        let it = self.item(item).clone();
        let mut seen = BTreeSet::new();
        for t in targets {
            if !seen.insert(*t) {
                continue;
            }
            self.events.push(Event::BecameTarget { item, target: *t });
            if let TargetRef::Object(id) = t {
                let ob = self.obj(*id).clone();
                if ob.zone != Zone::Battlefield || !ob.exists {
                    continue;
                }
                for tr in &ob.chars.target_triggers {
                    if (!tr.opponents_only || ob.controller != it.controller)
                        && (!tr.spells_only || it.kind == ItemKind::Spell)
                    {
                        self.events.push(Event::TargetTriggered {
                            permanent: *id,
                            trigger: tr.name.clone(),
                            item,
                        });
                    }
                }
            }
        }
    }

    // ----- what could be chosen -----------------------------------------------------------

    /// Whether some legal choice of targets exists for the item's modes and kicks.
    pub fn has_legal_choice(&self, id: ObjId) -> bool {
        self.first_legal_choice(id).is_some()
    }

    /// Whether some legal choice of modes and targets exists for the item's kicks: for a
    /// modal item, some combination of different modes it may choose (CR 700.2a–b). For a
    /// modal triggered ability, choosing no mode isn't such a choice: the ability would be
    /// removed from the stack (700.2b).
    pub fn has_any_legal_choice(&self, id: ObjId) -> bool {
        let it = self.item(id);
        let def = &it.def;
        if def.modes == 0 {
            return self.has_legal_choice(id);
        }
        let all: Vec<usize> = (0..def.modes).collect();
        let fewest = if it.kind == ItemKind::Triggered {
            def.mode_min.max(1)
        } else {
            def.mode_min
        };
        (fewest..=def.mode_max.min(def.modes)).any(|k| {
            combinations(&all, k)
                .iter()
                .any(|modes| self.first_legal_choice_with(id, modes).is_some())
        })
    }

    /// The first legal choice of targets (each instance with its minimum count) for the
    /// item's modes, X and kicks, if any. An instance that divides an amount gets a legal
    /// division: 1 to each target and the rest to its first (601.2d).
    pub fn first_legal_choice(&self, id: ObjId) -> Option<Vec<Chosen>> {
        self.first_legal_choice_with(id, &self.item(id).modes)
    }

    fn first_legal_choice_with(&self, id: ObjId, modes: &[usize]) -> Option<Vec<Chosen>> {
        let it = self.item(id);
        let insts = self.instances(&it.def, modes, it.kicks, it.controller);
        let mut acc = Vec::new();
        if self.search(id, &insts, &mut acc) {
            Some(acc)
        } else {
            None
        }
    }

    fn search(
        &self,
        id: ObjId,
        insts: &[(usize, Option<PlayerId>)],
        acc: &mut Vec<Chosen>,
    ) -> bool {
        let i = acc.len();
        if i == insts.len() {
            return self.relational_violations(id, acc).is_empty();
        }
        let (s, bound) = insts[i];
        let it = self.item(id);
        let slot = &it.def.slots[s];
        let (need, _) = self.count_range(slot, it.kicks);
        // 601.2d: each target of a divided amount gets at least one, so an instance dividing
        // N takes at most N targets.
        let total = slot.divided.as_ref().and_then(|a| division_total(a, it.x));
        let division = match total {
            Some(n) if need > 0 => {
                if (need as i32) > n {
                    return false;
                }
                let mut d = vec![1; need];
                d[0] = n - (need as i32 - 1);
                d
            }
            _ => Vec::new(),
        };
        let cands = self.candidates(id, s, bound);
        for combo in combinations(&cands, need) {
            acc.push(Chosen {
                slot: s,
                bound,
                targets: combo,
                division: division.clone(),
            });
            if self.search(id, insts, acc) {
                return true;
            }
            acc.pop();
        }
        false
    }

    /// Runs `f` with a temporary spell on the stack (removed afterwards).
    pub fn with_spell<R>(
        &mut self,
        controller: PlayerId,
        chars: Characteristics,
        def: SpellDef,
        modes: &[usize],
        kicks: u32,
        f: impl FnOnce(&Game, ObjId) -> R,
    ) -> R {
        let id = self.push_item(controller, chars, ItemKind::Spell, None, def);
        {
            let it = self.obj_mut(id).item.as_mut().unwrap();
            it.modes = modes.to_vec();
            it.kicks = kicks;
        }
        let r = f(self, id);
        self.pop_item(id);
        r
    }

    /// Whether the spell could be cast with these modes and kicks as far as targets go.
    pub fn can_cast(
        &mut self,
        controller: PlayerId,
        chars: Characteristics,
        def: SpellDef,
        modes: &[usize],
        kicks: u32,
    ) -> bool {
        self.with_spell(controller, chars, def, modes, kicks, |g, id| {
            g.has_legal_choice(id)
        })
    }

    /// The modes that could be chosen on their own (CR 700.2a: a mode without legal
    /// targets can't be chosen).
    pub fn legal_modes(
        &mut self,
        controller: PlayerId,
        chars: Characteristics,
        def: SpellDef,
    ) -> Vec<usize> {
        (0..def.modes)
            .filter(|m| self.can_cast(controller, chars.clone(), def.clone(), &[*m], 0))
            .collect()
    }

    /// The legal targets of each instance of a spell about to be cast, on their own.
    pub fn spell_candidates(
        &mut self,
        controller: PlayerId,
        chars: Characteristics,
        def: SpellDef,
        modes: &[usize],
        kicks: u32,
    ) -> Vec<Vec<TargetRef>> {
        self.with_spell(controller, chars, def, modes, kicks, |g, id| {
            let it = g.item(id);
            g.instances(&it.def, &it.modes, it.kicks, it.controller)
                .into_iter()
                .map(|(s, b)| g.candidates(id, s, b))
                .collect()
        })
    }

    // ----- decisions ------------------------------------------------------------------------

    pub(crate) fn ask(
        &mut self,
        kind: DecisionKind,
        item: ObjId,
        options: Vec<Vec<Chosen>>,
    ) -> Vec<Chosen> {
        let n = options.len();
        let (answer, fallback) = match &mut self.policy {
            Policy::First => (0, false),
            Policy::Scripted(q) => match q.pop_front() {
                Some(a) if a < n => (a, false),
                _ => (0, true),
            },
        };
        let picked = options[answer].clone();
        self.decisions.push(DecisionRecord {
            kind,
            item,
            options,
            answer,
            fallback,
        });
        picked
    }

    // ----- 115.9: what other objects see ------------------------------------------------

    /// "[spell or ability] with [N] targets" (CR 115.9a): times any object or player was
    /// chosen as a target.
    pub fn number_of_targets(&self, item: ObjId) -> usize {
        self.item(item).all_targets().len()
    }

    /// "[spell or ability] that targets [something]" (CR 115.9b): the targets still in the
    /// zone they were expected in (players still in the game), with current information.
    pub fn current_targets(&self, item: ObjId) -> Vec<TargetRef> {
        let mut out: Vec<TargetRef> = Vec::new();
        for t in self.item(item).all_targets() {
            let live = match t {
                TargetRef::Player(pl) => self.players[pl].in_game,
                TargetRef::Object(id) => self.obj(id).exists,
            };
            if live && !out.contains(&t) {
                out.push(t);
            }
        }
        out
    }

    /// "[spell or ability] that targets only [something]" (CR 115.9c): the one different
    /// object or player chosen, if exactly one was (and it is still there, 115.9b).
    pub fn only_target(&self, item: ObjId) -> Option<TargetRef> {
        let all: BTreeSet<TargetRef> = self.item(item).all_targets().into_iter().collect();
        if all.len() != 1 {
            return None;
        }
        let t = *all.iter().next().unwrap();
        self.current_targets(item).contains(&t).then_some(t)
    }
}

/// The total of an amount divided as the spell is cast (CR 601.2d): fixed, or X. Other
/// amounts can't be divided in this model.
fn division_total(a: &Amount, x: i32) -> Option<i32> {
    match a {
        Amount::Fixed(n) => Some(*n),
        Amount::X => Some(x),
        _ => None,
    }
}

/// All `k`-element combinations of `items`, in order.
pub fn combinations<T: Clone>(items: &[T], k: usize) -> Vec<Vec<T>> {
    if k == 0 {
        return vec![Vec::new()];
    }
    if items.len() < k {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (i, first) in items.iter().enumerate() {
        for mut rest in combinations(&items[i + 1..], k - 1) {
            rest.insert(0, first.clone());
            out.push(rest);
        }
    }
    out
}
