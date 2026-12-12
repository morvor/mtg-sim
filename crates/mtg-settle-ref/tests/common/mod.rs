//! Builders for test states.
#![allow(dead_code, unused_imports)]

pub use mtg_settle_ref::policy::{Answer, Decision};
pub use mtg_settle_ref::*;

pub const P1: PlayerId = 1;
pub const P2: PlayerId = 2;
pub const P3: PlayerId = 3;
pub const P4: PlayerId = 4;

/// A game with `n` players (ids 1..=n, 20 life each), player 1 active.
pub fn game(n: u32) -> State {
    State {
        players: (1..=n)
            .map(|id| Player {
                id,
                ..Player::default()
            })
            .collect(),
        active_player: P1,
        ..State::default()
    }
}

/// A Two-Headed Giant game: team 1 = players 1 and 2, team 2 = players 3 and 4.
pub fn two_headed_giant() -> State {
    let mut s = game(4);
    for p in &mut s.players {
        p.team = Some(if p.id <= 2 { 1 } else { 2 });
    }
    s.variant.two_headed_giant = true;
    s.teams = vec![
        TeamTotals {
            team: 1,
            life: 30,
            poison: 0,
        },
        TeamTotals {
            team: 2,
            life: 30,
            poison: 0,
        },
    ];
    s
}

pub fn permanent(id: ObjId, name: &str, controller: PlayerId, types: &[CardType]) -> Object {
    Object {
        id,
        name: name.into(),
        owner: controller,
        controller,
        card_types: types.to_vec(),
        timestamp: id as u64,
        ..Object::default()
    }
}

pub fn creature(id: ObjId, name: &str, controller: PlayerId, p: i64, t: i64) -> Object {
    let mut o = permanent(id, name, controller, &[CardType::Creature]);
    o.power = p;
    o.toughness = t;
    o
}

pub fn legendary(mut o: Object) -> Object {
    o.supertypes.push(Supertype::Legendary);
    o
}

pub fn with_counters(mut o: Object, kind: &str, n: u32) -> Object {
    o.counters.insert(kind.into(), n);
    o
}

pub fn planeswalker(id: ObjId, name: &str, controller: PlayerId, loyalty: u32) -> Object {
    let mut o = permanent(id, name, controller, &[CardType::Planeswalker]);
    o.counters.insert("loyalty".into(), loyalty);
    o
}

pub fn statics(mut o: Object, effects: Vec<StaticEffect>) -> Object {
    o.statics
        .extend(effects.into_iter().map(|effect| StaticAbility {
            effect,
            condition: None,
        }));
    o
}

pub fn trigger(mut o: Object, label: &str, event: TriggerEvent) -> Object {
    o.triggers.push(TriggeredAbility {
        label: label.into(),
        event,
        ..TriggeredAbility::default()
    });
    o
}

pub fn filter() -> Filter {
    Filter::default()
}

pub fn creatures() -> Filter {
    Filter {
        types: vec![CardType::Creature],
        ..Filter::default()
    }
}

pub fn creatures_you_control() -> Filter {
    Filter {
        types: vec![CardType::Creature],
        controller: Rel::You,
        ..Filter::default()
    }
}

pub fn this() -> Filter {
    Filter {
        this: Some(true),
        ..Filter::default()
    }
}

pub fn aura(
    id: ObjId,
    name: &str,
    controller: PlayerId,
    enchant: Enchant,
    to: Attachment,
) -> Object {
    let mut o = permanent(id, name, controller, &[CardType::Enchantment]);
    o.subtypes.push("Aura".into());
    o.enchant = Some(enchant);
    o.attached_to = Some(to);
    o
}

pub fn equipment(id: ObjId, name: &str, controller: PlayerId, to: Option<Attachment>) -> Object {
    let mut o = permanent(id, name, controller, &[CardType::Artifact]);
    o.subtypes.push("Equipment".into());
    o.attached_to = to;
    o
}

pub fn settle_with(state: &mut State, answers: Vec<Answer>) -> SettleResult {
    let mut p = Scripted::new(answers);
    let r = settle(state, &mut p);
    assert!(r.error.is_none(), "{:?}", r.error);
    r
}

pub fn run(state: &mut State) -> SettleResult {
    settle_with(state, Vec::new())
}

/// The object named `name` (the only one, or the first).
pub fn named<'a>(state: &'a State, name: &str) -> &'a Object {
    state
        .objects
        .iter()
        .find(|o| o.name == name)
        .unwrap_or_else(|| panic!("no object named {name}"))
}

pub fn zone(state: &State, name: &str) -> Zone {
    named(state, name).zone
}

pub fn zones_of(state: &State, name: &str) -> Vec<Zone> {
    state
        .objects
        .iter()
        .filter(|o| o.name == name)
        .map(|o| o.zone)
        .collect()
}

pub fn exists(state: &State, name: &str) -> bool {
    state.objects.iter().any(|o| o.name == name)
}

pub fn player(state: &State, id: PlayerId) -> &Player {
    state.players.iter().find(|p| p.id == id).unwrap()
}

/// The checks the loop performed, in order.
pub fn checks(r: &SettleResult) -> Vec<Vec<Performed>> {
    r.log
        .iter()
        .filter_map(|e| match e {
            LogEntry::Check { performed, .. } => Some(performed.clone()),
            _ => None,
        })
        .collect()
}

/// Every triggered ability that triggered, in the order listed.
pub fn triggered(r: &SettleResult) -> Vec<PendingTrigger> {
    r.log
        .iter()
        .filter_map(|e| match e {
            LogEntry::Triggered { triggers } => Some(triggers.clone()),
            _ => None,
        })
        .flatten()
        .collect()
}

/// The labels of the stack, bottom first.
pub fn stack_labels(state: &State) -> Vec<String> {
    state.stack.iter().map(|s| s.label.clone()).collect()
}

/// Rules of the events in one check.
pub fn rules(check: &[Performed]) -> Vec<String> {
    check.iter().map(|p| p.rule.clone()).collect()
}

/// The lki names of objects that changed zones in one check.
pub fn moved(check: &[Performed]) -> Vec<String> {
    check
        .iter()
        .filter_map(|p| match &p.event {
            Event::ZoneChange { lki, .. } => Some(lki.name.clone()),
            _ => None,
        })
        .collect()
}

pub fn lost(r: &SettleResult) -> Vec<PlayerId> {
    checks(r)
        .iter()
        .flatten()
        .filter_map(|p| match &p.event {
            Event::PlayerLost { player, .. } => Some(*player),
            _ => None,
        })
        .collect()
}

/// A zone-change input event for an object that left the battlefield.
pub fn left_battlefield(state: &mut State, name: &str, to: Zone, sacrificed: bool) -> Event {
    let id = named(state, name).id;
    mtg_settle_ref::sba::move_object(state, id, to, sacrificed).unwrap()
}
