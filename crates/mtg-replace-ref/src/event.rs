//! Events: the things replacement and prevention effects watch for (CR 614.1, 615.1).
//!
//! Most variants are single game events. A few are *instructions* that expand into
//! events when they happen (`draw` with a count above 1, `mill`, `sacrifice`, `discard`,
//! `move_chosen`, `exile_top`, `look_at_top_put_one_in_hand`): the reference first offers
//! the instruction itself to replacement effects (a draw replacement sees each draw),
//! then expands it, offering each resulting event in turn.

use crate::effect::ObjFilter;
use crate::model::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A damage recipient or counter holder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Player(PlayerId),
    Object(ObjectId),
}

/// The counters one player puts, of the counters several players put on one object or player
/// at the same time (README reading 6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounterPart {
    pub by: PlayerId,
    pub amount: u32,
    /// Whether an effect puts these (CR 614.16). Left out: as the event's `by_effect` says.
    /// Of counters a permanent enters with it means nothing: an effect puts them all.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by_effect: Option<bool>,
}

impl CounterPart {
    pub fn new(by: PlayerId, amount: u32) -> Self {
        CounterPart {
            by,
            amount,
            by_effect: None,
        }
    }
}

/// One part for each player who puts counters, in the order of the players' ids; players who
/// put none have no part. Each says whether an effect puts it, `by_effect` standing for what a
/// given part leaves out; a player's several parts are an effect's only if each of them is.
fn tidy_parts(parts: &[CounterPart], by_effect: bool) -> Vec<CounterPart> {
    let mut by_player: BTreeMap<PlayerId, (u32, bool)> = BTreeMap::new();
    for p in parts.iter().filter(|p| p.amount > 0) {
        let (n, effect) = by_player.entry(p.by).or_insert((0, true));
        *n = n.saturating_add(p.amount);
        *effect &= p.by_effect.unwrap_or(by_effect);
    }
    let part = |(by, (amount, effect))| CounterPart {
        by_effect: Some(effect),
        ..CounterPart::new(by, amount)
    };
    by_player.into_iter().map(part).collect()
}

pub(crate) fn total(parts: &[CounterPart]) -> u32 {
    parts.iter().fold(0, |n, p| n.saturating_add(p.amount))
}

/// How a zone change comes about. Replacement effects that say "destroyed", "sacrifice"
/// or "discard" look at this, and it survives a change of destination (a card discarded
/// into exile by Rest in Peace was still discarded).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cause {
    /// Destroyed by a spell or ability (CR 701.8): "as the result of an effect" (122.1c).
    Destroy,
    /// Destroyed by a state-based action: lethal damage or deathtouch damage (CR 704.5g–h).
    /// Still a destruction (regeneration replaces it, 701.19a), but not the result of an
    /// effect: a shield counter doesn't stop it (CR 122.1c; Protection Magic's and Summon:
    /// Magus Sisters' rulings, "A creature with a shield counter on it may still be
    /// destroyed by state-based actions ...").
    StateBasedDestroy,
    Sacrifice,
    Discard,
    Mill,
    /// A state-based action that isn't a destruction (0 toughness, legend rule ...).
    /// Destruction by lethal damage or deathtouch (CR 704.5g–h) is `state_based_destroy`.
    StateBased,
    /// A spell or permanent spell resolving (to the battlefield or the graveyard).
    Resolve,
    PlayLand,
    /// A cost being paid.
    Cost,
    /// A token being created (enters from outside the game).
    TokenCreation,
    #[default]
    Effect,
}

/// How a permanent would enter the battlefield (CR 614.1c–d, 614.12). Replacement
/// effects that modify how a permanent enters change these fields.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EnterStatus {
    /// Who it would enter under the control of (default: the player putting it there,
    /// else its owner).
    pub controller: Option<PlayerId>,
    pub tapped: bool,
    pub counters: BTreeMap<String, u32>,
    /// Who puts the counters of a kind it enters with, when the effect giving them names
    /// a player (CR 122.6a); a kind not listed: the permanent's controller.
    pub counters_by: BTreeMap<String, PlayerId>,
    /// For a kind whose counters several players put (or when only these are put by the player
    /// named, and what effects add isn't): who puts how many. `counters` has their total,
    /// which the parts determine. What an effect adds is put by the player `counters_by` names
    /// for the kind, else by the permanent's controller, and joins or becomes that player's
    /// part.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub counter_parts: BTreeMap<String, Vec<CounterPart>>,
    /// It enters as a copy of this object (CR 707, 616.1c).
    pub copy_of: Option<ObjectId>,
    /// Types the copy effect adds ("except it's an artifact in addition ...").
    pub copy_add_types: Vec<CardType>,
    pub back_face_up: bool,
    /// It is a spell resolving (it "was cast").
    pub cast: bool,
    pub attacking: bool,
    /// The characteristics it would have on the battlefield when the caller knows they
    /// differ from its current ones (CR 614.12: an effect that would apply once it's on
    /// the battlefield, such as March of the Machines). `None`: its current ones.
    pub chars: Option<Chars>,
    /// "As this enters, choose ..." results, label → value.
    pub choices: BTreeMap<String, String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ZoneChange {
    pub object: ObjectId,
    pub from: Zone,
    pub to: Zone,
    #[serde(default)]
    pub cause: Cause,
    /// The player putting it there (Land Equilibrium: "would put a land onto the
    /// battlefield").
    #[serde(default)]
    pub by: Option<PlayerId>,
    /// Only meaningful when `to` is the battlefield.
    #[serde(default)]
    pub enter: EnterStatus,
    /// "It can't be regenerated" (CR 701.19c).
    #[serde(default)]
    pub cant_be_regenerated: bool,
    /// Counters the object has in its new zone when that isn't the battlefield ("exile it
    /// with a void counter on it", CR 122.1); it has no others (it's a new object, 400.7).
    /// (Counters a permanent enters the battlefield with are `enter.counters`.)
    #[serde(default)]
    pub with_counters: BTreeMap<String, u32>,
    /// The resolving spell or ability whose instruction this is (for its
    /// self-replacement effects, CR 614.15).
    #[serde(default)]
    pub produced_by: Option<ObjectId>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TokenSpec {
    pub chars: Chars,
    /// The token is a copy of this object.
    pub copy_of: Option<ObjectId>,
    pub tapped: bool,
    pub attacking: bool,
}

fn yes() -> bool {
    true
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Event {
    ZoneChange(ZoneChange),
    Damage {
        source: ObjectId,
        recipient: Target,
        amount: u32,
        #[serde(default)]
        combat: bool,
        /// False for damage that "can't be prevented" (CR 615.12).
        #[serde(default = "yes")]
        preventable: bool,
        #[serde(default)]
        produced_by: Option<ObjectId>,
    },
    GainLife {
        player: PlayerId,
        amount: u32,
        #[serde(default)]
        source: Option<ObjectId>,
    },
    LoseLife {
        player: PlayerId,
        amount: u32,
        /// The life loss is the result of damage (CR 120.3a).
        #[serde(default)]
        from_damage: bool,
    },
    /// A payment of life: the player loses that much life by it (CR 119.4), with no
    /// `lose_life` event besides. If an effect changes how much life they lose, a `lose_life`
    /// takes its place (README reading 33).
    PayLife {
        player: PlayerId,
        amount: u32,
    },
    PutCounters {
        target: Target,
        counter: String,
        /// All of them (with `parts`: their total, which they determine).
        #[serde(default)]
        amount: u32,
        /// Put by an effect (a resolving spell or ability, or a replacement or prevention
        /// effect), not as a cost, by a turn-based action or as a result of damage (CR 614.16).
        /// A replacement effect that changes the number puts them from then on (README reading
        /// 5). With `parts`: what holds for the parts that don't say.
        #[serde(default = "yes")]
        by_effect: bool,
        /// The player putting them (Vorinclex, Monstrous Raider). Left out: the player
        /// who controls the object they're put on, or the player they're put on (README
        /// reading 16).
        #[serde(default)]
        by: Option<PlayerId>,
        /// When several players put them at the same time: who puts how many (README reading
        /// 6). `by` is then none. An event in which one player puts them has none, and `by`.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        parts: Vec<CounterPart>,
    },
    RemoveCounters {
        target: Target,
        counter: String,
        amount: u32,
    },
    /// The result of damage dealt to a creature by a source without wither or infect
    /// (CR 120.3e).
    MarkDamage {
        object: ObjectId,
        amount: u32,
    },
    Draw {
        player: PlayerId,
        #[serde(default = "one")]
        count: u32,
        #[serde(default)]
        produced_by: Option<ObjectId>,
    },
    CreateTokens {
        controller: PlayerId,
        count: u32,
        #[serde(default)]
        token: TokenSpec,
        /// Created by an effect, not as a cost (CR 614.16), as `put_counters`' `by_effect`.
        #[serde(default = "yes")]
        by_effect: bool,
    },
    Tap {
        object: ObjectId,
    },
    Untap {
        object: ObjectId,
    },
    /// The permanent is turned face down and becomes a 2/2 creature without a name, subtypes
    /// or abilities (CR 708.2a). Nothing happens to one that is face down (708.2b).
    TurnFaceDown {
        object: ObjectId,
    },
    RemoveAllDamage {
        object: ObjectId,
    },
    RemoveFromCombat {
        object: ObjectId,
    },
    /// A step is about to begin for the active player (skip effects, CR 614.10).
    BeginStep {
        player: PlayerId,
        step: Step,
    },
    BeginTurn {
        player: PlayerId,
    },
    WinGame {
        player: PlayerId,
    },
    LoseGame {
        player: PlayerId,
    },
    // ---- instructions that expand into events ----
    /// Mill: the top `count` cards go to the graveyard at once (CR 701.17a).
    Mill {
        player: PlayerId,
        count: u32,
    },
    ExileTop {
        player: PlayerId,
        count: u32,
    },
    /// "Look at the top N cards of your library, then put one into your hand and the
    /// rest into your graveyard."
    LookAtTopPutOneInHand {
        player: PlayerId,
        count: u32,
    },
    /// The player sacrifices `count` permanents of their choice matching `filter`
    /// (`None`: every matching permanent). The filter's "you" is `player`.
    Sacrifice {
        player: PlayerId,
        #[serde(default)]
        filter: ObjFilter,
        #[serde(default)]
        count: Option<u32>,
    },
    /// The player discards `count` cards of their choice matching `filter`.
    Discard {
        player: PlayerId,
        #[serde(default)]
        filter: ObjFilter,
        #[serde(default = "one")]
        count: u32,
    },
    /// The player chooses `count` objects in `zone` matching `filter` and moves them to
    /// `to` ("returns a permanent they control to its owner's hand").
    MoveChosen {
        player: PlayerId,
        zone: Zone,
        #[serde(default)]
        filter: ObjFilter,
        #[serde(default = "one")]
        count: u32,
        to: Zone,
    },
    /// The player's life total becomes `amount`: they gain or lose the necessary amount of
    /// life (CR 119.5), worked out after everything else in the step (README reading 25).
    SetLife {
        player: PlayerId,
        amount: u32,
        #[serde(default)]
        source: Option<ObjectId>,
    },
    /// Every object the player owns in `zones` at the time is put into `to`.
    MoveAll {
        player: PlayerId,
        zones: Vec<Zone>,
        to: Zone,
    },
}

fn one() -> u32 {
    1
}

impl Event {
    /// Set the parts of a `put_counters` event, and with them its amount, `by` and
    /// `by_effect`. One part is an event of that player's; without any, it's nothing. If an
    /// effect puts some parts and not others, `by_effect` is false and the former say so.
    pub(crate) fn set_parts(&mut self, new: &[CounterPart]) {
        let Event::PutCounters {
            amount,
            by_effect,
            by,
            parts,
            ..
        } = self
        else {
            return;
        };
        let mut new = tidy_parts(new, *by_effect);
        let effects = |p: &CounterPart| p.by_effect == Some(true);
        if !new.is_empty() {
            *by_effect = new.iter().all(effects);
        }
        for p in &mut new {
            p.by_effect = p.by_effect.filter(|e| *e && !*by_effect);
        }
        *amount = total(&new);
        *by = match &new[..] {
            [one] => Some(one.by),
            _ => None,
        };
        *parts = if new.len() > 1 { new } else { vec![] };
    }

    /// An event of the input, with the totals and players its parts determine.
    pub(crate) fn tidy(&mut self) {
        match self {
            Event::PutCounters { parts, .. } if !parts.is_empty() => {
                let given = std::mem::take(parts);
                self.set_parts(&given);
            }
            Event::ZoneChange(z) => z.enter.tidy(),
            _ => {}
        }
    }

    /// The damage/life/count amount an "that much"/"that many" refers to.
    pub fn amount(&self) -> u32 {
        match self {
            Event::Damage { amount, .. }
            | Event::GainLife { amount, .. }
            | Event::LoseLife { amount, .. }
            | Event::PayLife { amount, .. }
            | Event::PutCounters { amount, .. }
            | Event::RemoveCounters { amount, .. }
            | Event::MarkDamage { amount, .. } => *amount,
            Event::Draw { count, .. } | Event::CreateTokens { count, .. } => *count,
            Event::Mill { count, .. } | Event::ExileTop { count, .. } => *count,
            Event::ZoneChange(z) => {
                let counters = z.enter.counters.values();
                counters.fold(0, |n, k| n.saturating_add(*k))
            }
            _ => 0,
        }
    }

    pub fn produced_by(&self) -> Option<ObjectId> {
        match self {
            Event::ZoneChange(z) => z.produced_by,
            Event::Damage { produced_by, .. } | Event::Draw { produced_by, .. } => *produced_by,
            _ => None,
        }
    }

    /// True for instruction variants that expand into other events.
    pub fn is_instruction(&self) -> bool {
        matches!(
            self,
            Event::Mill { .. }
                | Event::ExileTop { .. }
                | Event::LookAtTopPutOneInHand { .. }
                | Event::Sacrifice { .. }
                | Event::Discard { .. }
                | Event::MoveChosen { .. }
                | Event::SetLife { .. }
                | Event::MoveAll { .. }
        ) || matches!(self, Event::Draw { count, .. } if *count != 1)
            || matches!(self, Event::CreateTokens { .. })
    }

    pub fn entering(&self) -> Option<&ZoneChange> {
        match self {
            Event::ZoneChange(z) if z.to == Zone::Battlefield && z.from != Zone::Battlefield => {
                Some(z)
            }
            _ => None,
        }
    }
}

// ---- convenience constructors (used by tests and callers) ----

impl EnterStatus {
    /// Who puts how many counters of a kind: `by`, if it has no parts.
    pub(crate) fn parts(&self, kind: &str, by: PlayerId) -> Vec<CounterPart> {
        if let Some(parts) = self.counter_parts.get(kind) {
            return parts.clone();
        }
        let n = self.counters.get(kind).copied().unwrap_or(0);
        vec![CounterPart::new(by, n)]
    }

    /// `n` more counters of a kind, which `by` puts.
    pub(crate) fn add_counters(&mut self, kind: &str, by: PlayerId, n: u32) {
        if n == 0 {
            return;
        }
        if let Some(mut parts) = self.counter_parts.get(kind).cloned() {
            parts.push(CounterPart::new(by, n));
            self.set_parts(kind, &parts);
        } else {
            let c = self.counters.entry(kind.into()).or_default();
            *c = c.saturating_add(n);
        }
    }

    /// Set who puts how many counters of a kind, and with that their number.
    pub(crate) fn set_parts(&mut self, kind: &str, parts: &[CounterPart]) {
        let mut parts = tidy_parts(parts, true);
        for p in &mut parts {
            p.by_effect = None;
        }
        if parts.is_empty() {
            self.counters.remove(kind);
            self.counter_parts.remove(kind);
        } else {
            self.counters.insert(kind.into(), total(&parts));
            self.counter_parts.insert(kind.into(), parts);
        }
    }

    fn tidy(&mut self) {
        for (k, parts) in self.counter_parts.clone() {
            if parts.is_empty() {
                self.counter_parts.remove(&k);
            } else {
                self.set_parts(&k, &parts);
            }
        }
    }
}

impl ZoneChange {
    pub fn new(object: ObjectId, from: Zone, to: Zone, cause: Cause) -> Self {
        ZoneChange {
            object,
            from,
            to,
            cause,
            by: None,
            enter: EnterStatus::default(),
            cant_be_regenerated: false,
            with_counters: BTreeMap::new(),
            produced_by: None,
        }
    }
}

impl Event {
    pub fn zone_change(object: ObjectId, from: Zone, to: Zone, cause: Cause) -> Event {
        Event::ZoneChange(ZoneChange::new(object, from, to, cause))
    }
    pub fn destroy(object: ObjectId) -> Event {
        Self::zone_change(object, Zone::Battlefield, Zone::Graveyard, Cause::Destroy)
    }
    /// Destroyed by lethal damage or deathtouch (CR 704.5g–h).
    pub fn destroy_sba(object: ObjectId) -> Event {
        Self::zone_change(
            object,
            Zone::Battlefield,
            Zone::Graveyard,
            Cause::StateBasedDestroy,
        )
    }
    pub fn dies_sba(object: ObjectId) -> Event {
        Self::zone_change(
            object,
            Zone::Battlefield,
            Zone::Graveyard,
            Cause::StateBased,
        )
    }
    pub fn sacrifice(object: ObjectId) -> Event {
        Self::zone_change(object, Zone::Battlefield, Zone::Graveyard, Cause::Sacrifice)
    }
    pub fn discard(object: ObjectId) -> Event {
        Self::zone_change(object, Zone::Hand, Zone::Graveyard, Cause::Discard)
    }
    /// A permanent entering from `from`, put there by `by`.
    pub fn enter(object: ObjectId, from: Zone, by: PlayerId) -> Event {
        let mut z = ZoneChange::new(object, from, Zone::Battlefield, Cause::Effect);
        z.by = Some(by);
        Event::ZoneChange(z)
    }
    /// A permanent spell resolving.
    pub fn resolve_permanent(object: ObjectId, by: PlayerId) -> Event {
        let mut z = ZoneChange::new(object, Zone::Stack, Zone::Battlefield, Cause::Resolve);
        z.by = Some(by);
        z.enter.cast = true;
        Event::ZoneChange(z)
    }
    pub fn play_land(object: ObjectId, by: PlayerId) -> Event {
        let mut z = ZoneChange::new(object, Zone::Hand, Zone::Battlefield, Cause::PlayLand);
        z.by = Some(by);
        Event::ZoneChange(z)
    }
    pub fn damage(source: ObjectId, recipient: Target, amount: u32) -> Event {
        Event::Damage {
            source,
            recipient,
            amount,
            combat: false,
            preventable: true,
            produced_by: None,
        }
    }
    pub fn combat_damage(source: ObjectId, recipient: Target, amount: u32) -> Event {
        Event::Damage {
            source,
            recipient,
            amount,
            combat: true,
            preventable: true,
            produced_by: None,
        }
    }
    pub fn draw(player: PlayerId, count: u32) -> Event {
        Event::Draw {
            player,
            count,
            produced_by: None,
        }
    }
    pub fn put_counters(target: Target, counter: &str, amount: u32) -> Event {
        Event::PutCounters {
            target,
            counter: counter.into(),
            amount,
            by_effect: true,
            by: None,
            parts: vec![],
        }
    }
    /// Counters several players put at the same time: one event with a part for each.
    pub fn put_counters_by(target: Target, counter: &str, parts: &[(PlayerId, u32)]) -> Event {
        let parts: Vec<CounterPart> = parts
            .iter()
            .map(|&(by, amount)| CounterPart::new(by, amount))
            .collect();
        let mut ev = Event::put_counters(target, counter, 0);
        ev.set_parts(&parts);
        ev
    }
}
