//! Translating our engine's log ([`Record`]s) into the reference's [`Input`]: the game
//! snapshot, the events (a batch of simultaneous events is one step), the effects that
//! exist (per card, [`crate::corpus`]), and our players' choices as scripted answers.
//!
//! Ids: the reference keeps an object's id across zone changes, ours makes a new one (CR
//! 400.7). Within one comparison both sides talk about the objects as they were when the
//! event was proposed, so our ids are used as the reference's; the objects ours creates
//! afterwards (a token, the object a card became in its new zone) are compared without
//! ids.

use crate::corpus::{self, CardEffect, Kind, Where};
use mtg_engine::entering_counters::COPY_EXTRA_TEXT;
use mtg_engine::replace_log::*;
use mtg_replace_ref as r;
use mtg_replace_ref::{
    Action, AmountExpr, Cause, Chars, Effect, Event, Input, ObjFilter, Origin, Pattern, PlayerExpr,
    PlayerRel, PreventAmount, RecipientFilter, Target, Template, Zone,
};
use std::borrow::Cow;
use std::collections::BTreeMap;

/// The records of one comparison: the events offered as one simultaneous step and the
/// events that followed from them.
#[derive(Clone, Debug)]
pub struct Group<'a> {
    pub label: String,
    pub primary: Vec<&'a Record>,
    pub later: Vec<&'a Record>,
}

impl Group<'_> {
    pub fn all(&self) -> impl Iterator<Item = &Record> {
        self.primary.iter().chain(self.later.iter()).copied()
    }
    /// Steps of the pipeline in all the group's records (ours).
    pub fn steps(&self) -> impl Iterator<Item = &StepSnap> {
        self.all().flat_map(|r| r.steps.iter())
    }
    pub fn applied_count(&self) -> usize {
        self.steps().filter(|s| !s.declined).count()
    }
    /// Whether this record of what followed happened before the group's own events were
    /// performed.
    pub fn came_first(&self, r: &Record) -> bool {
        let own = |b| self.primary.iter().any(|p| p.batch == Some(b));
        r.pre || r.paid_for.is_some_and(own)
    }
    /// What followed, in the order it happened, with each one's place in `later`: what was
    /// done for a batch among it comes before that batch's events ([`Record::paid_for`]).
    pub fn later_in_order(&self) -> Vec<(usize, &Record)> {
        let mut out: Vec<(usize, &Record)> = Vec::new();
        for (i, rec) in self.later.iter().copied().enumerate() {
            let paid = rec.paid_for;
            let at = paid.and_then(|b| out.iter().position(|(_, r)| r.batch == Some(b)));
            out.insert(at.unwrap_or(out.len()), (i, rec));
        }
        out
    }
    /// The game's objects as the first event was proposed, with those the later events of the
    /// step name. Not what the instructions replacing an earlier event of the step made, as our
    /// pipeline carried them out: a permanent that has entered since, or the object a card they
    /// moved became, the same card (`renamed`, CR 400.7: what Lich's Mirror shuffled into a
    /// library instead of its player losing the game, as another player's loss is proposed).
    pub fn objects(&self, renamed: &[(u32, u32)]) -> Vec<&ObjSnap> {
        let mut out: Vec<&ObjSnap> = Vec::new();
        let mut moved: Vec<u32> = Vec::new();
        for (i, rec) in self.primary.iter().enumerate() {
            for o in &rec.state.objects {
                let made = i > 0 && o.zone == "battlefield"
                    || (renamed.iter()).any(|(from, to)| *to == o.id && moved.contains(from));
                if !made && !out.iter().any(|x| x.id == o.id) {
                    out.push(o);
                }
            }
            moved.extend(moved_within(rec));
        }
        out
    }
}

/// The objects the instructions of the effects applied to a record's event moved.
pub fn moved_within(rec: &Record) -> Vec<u32> {
    let results = rec.nested.iter().flat_map(|n| &n.results);
    results
        .filter_map(|e| match e {
            EvSnap::Move { obj, .. } => Some(*obj),
            _ => None,
        })
        .collect()
}

/// Groups records by batch: a batch's events are one group, with the records that follow
/// from it; a record outside any batch is a group of its own.
pub fn groups(records: &[Record]) -> Vec<Group<'_>> {
    let mut out: Vec<Group> = Vec::new();
    let mut index: BTreeMap<(String, u64), usize> = BTreeMap::new();
    for rec in records {
        if rec.entry == "after" {
            continue;
        }
        // (The creation of a token may not be logged, only the token's entering.)
        let follows = [rec.followup, rec.paid_for].into_iter().flatten();
        let of = follows
            .filter_map(|f| index.get(&(rec.label.clone(), f)))
            .next();
        if let Some(&i) = of {
            out[i].later.push(rec);
            continue;
        }
        if let Some(b) = rec.batch {
            if let Some(&i) = index.get(&(rec.label.clone(), b)) {
                out[i].primary.push(rec);
                continue;
            }
            index.insert((rec.label.clone(), b), out.len());
        }
        out.push(Group {
            label: rec.label.clone(),
            primary: vec![rec],
            later: vec![],
        });
    }
    // In the order the events were given: damage goes through our pipeline in rounds
    // (`damage_together.rs`), and what's done with first is written first.
    for g in &mut out {
        g.primary.sort_by_key(|r| r.seq);
    }
    out
}

/// `records` without the losses of life another record's effect replaced with its own event's
/// ([`Record::losses_replaced`]): their records, before it, have them as they were offered.
pub fn without_replaced_losses(records: &[Record]) -> Cow<'_, [Record]> {
    if records.iter().all(|r| r.losses_replaced.is_empty()) {
        return Cow::Borrowed(records);
    }
    let mut out = records.to_vec();
    let same_event = |a: &Record, b: &Record| {
        let of = |r: &Record| (r.label.clone(), r.batch, r.followup, r.instead_of);
        matches!(a.event, EvSnap::GainLife { .. } | EvSnap::LoseLife { .. }) && of(a) == of(b)
    };
    for (i, by) in records.iter().enumerate() {
        if by.losses_replaced.is_empty() {
            continue;
        }
        for r in out[..i].iter_mut().rev() {
            if !same_event(r, by) {
                break;
            }
            r.results.retain(|e| {
                !matches!(e, EvSnap::LoseLife { player, .. } if by.losses_replaced.contains(player))
            });
        }
    }
    Cow::Owned(out)
}

/// The permanents whose destruction the batch offered.
fn destroyed(g: &Group) -> Vec<u32> {
    g.primary
        .iter()
        .filter_map(|r| match r.event {
            EvSnap::Destroy { obj, .. } => Some(obj),
            _ => None,
        })
        .collect()
}

/// The batch of the zone changes that are one step with the group's own: destructions, or
/// the losses of the game of a check of state-based actions. Such a check is one event (CR
/// 704.3), its zone changes performed after the destructions and losses have been offered:
/// the destroyed permanents', and those of a creature with 0 toughness, the legend rule, a
/// sacrificed Saga, a commander.
pub fn step_moves(g: &Group) -> Option<u64> {
    let destroyed = destroyed(g);
    let losing = g
        .primary
        .iter()
        .any(|r| matches!(r.event, EvSnap::LoseGame { .. }));
    if destroyed.is_empty() && !losing {
        return None;
    }
    // (The batch of the destroyed permanents' zone changes, or, when none is left to move,
    // the first one of a check's.)
    let checks = |r: &&&Record| {
        matches!(&r.event, EvSnap::Move { cause, .. }
            if ["StateBased", "Destroy", "Sacrifice", "Commander"].contains(&cause.as_str()))
    };
    let later = || g.later.iter().filter(|r| !g.came_first(r));
    later()
        .find(|r| matches!(&r.event, EvSnap::Move { obj, .. } if destroyed.contains(obj)))
        .or_else(|| later().find(checks))
        .and_then(|r| r.batch)
}

/// The game after each batch and what followed from it, by (label, batch).
pub fn afters(records: &[Record]) -> BTreeMap<(String, u64), &Record> {
    records
        .iter()
        .filter(|r| r.entry == "after")
        .filter_map(|r| r.followup.map(|b| ((r.label.clone(), b), r)))
        .collect()
}

/// Where an effect of ours maps to in the reference.
#[derive(Clone, Debug)]
pub struct KeyMap {
    /// Our candidate key prefix ("static:<obj>:" or "instance:<id>").
    pub key: String,
    /// The card whose ability it is: our candidate's text starts with its name
    /// ("" for a resolved effect).
    pub name: String,
    pub hint: String,
    pub effect: r::EffectId,
}

pub struct Translated {
    pub input: Input,
    pub keymap: Vec<KeyMap>,
    /// Names of the corpus cards whose effects were given to the reference.
    pub cards: Vec<String>,
    /// The replacement and prevention effects that existed as the first event was proposed
    /// and that the reference isn't given, being outside the translation: each one's source
    /// and text. (Not what a permanent's own entering does: it has entered.)
    pub left_out: Vec<String>,
}

impl Translated {
    /// The reference effect our candidate is.
    pub fn effect_of(&self, c: &CandSnap) -> Option<r::EffectId> {
        let text = c.text.to_lowercase();
        self.keymap
            .iter()
            .find(|k| {
                (c.key == k.key || (k.key.ends_with(':') && c.key.starts_with(&k.key)))
                    && text.starts_with(&k.name.to_lowercase())
                    && text.contains(&k.hint)
            })
            .map(|k| k.effect)
    }
}

/// What the object `id` is attached to, and the controller of that, as `rec` was logged.
fn attached(rec: &Record, id: u32) -> Option<(u32, u32)> {
    let object = |id: u32| rec.state.objects.iter().find(|o| o.id == id);
    let host = object(object(id)?.attached_to?)?;
    Some((host.id, host.controller as u32))
}

/// Groups logged replacement abilities (`of`: a key made of the text and, where they're several
/// objects', the source; and the definition) into the abilities they're of: the parts one ability
/// was compiled into are one effect. A part with the definition of one already there is of another
/// instance of the ability (bloodthirst 3 twice), which applies separately (CR 702.54c).
fn by_ability<'a, T: 'a, K: PartialEq>(
    logged: impl Iterator<Item = &'a T>,
    of: impl Fn(&'a T) -> (K, &'a serde_json::Value),
) -> Vec<(K, Vec<&'a T>)> {
    let mut abilities: Vec<(K, Vec<&'a T>)> = Vec::new();
    for x in logged {
        let (key, def) = of(x);
        match abilities
            .iter_mut()
            .find(|(k, parts)| *k == key && parts.iter().all(|p| of(p).1 != def))
        {
            Some(a) => a.1.push(x),
            None => abilities.push((key, vec![x])),
        }
    }
    abilities
}

/// Tokens that enter together as copies of one object that isn't a permanent (encore's, of the card
/// exiled, CR 702.141a) each have its abilities logged as their own. The reference finds an
/// ability of that object by the copies (CR 614.12, 707.2), so it's one effect for all of them, as
/// an ability of a copied permanent is. (It reads "you" of an ability as each one's controller.)
fn one_effect_for_all_copies(g: &Group, effects: &mut Vec<Effect>, keymap: &mut [KeyMap]) {
    let mut first: BTreeMap<u32, u32> = BTreeMap::new();
    for rec in &g.primary {
        let EvSnap::Move {
            obj,
            copy_of: Some(of),
            ..
        } = &rec.event
        else {
            continue;
        };
        let firsts = *first.entry(*of).or_insert(*obj);
        if firsts == *obj {
            continue;
        }
        let given = |keymap: &[KeyMap], to: u32| -> Vec<r::EffectId> {
            let prefix = format!("static:{to}:");
            let its = keymap.iter().filter(|k| k.key.starts_with(&prefix));
            let mut ids: Vec<r::EffectId> = its.map(|k| k.effect).filter(|id| *id != 0).collect();
            ids.dedup();
            ids
        };
        let find = |effects: &[Effect], id| effects.iter().find(|e| e.id == id).cloned();
        let mut theirs = given(keymap, firsts);
        for id in given(keymap, *obj) {
            let Some(mine) = find(effects, id) else {
                continue;
            };
            let same = theirs.iter().position(|t| {
                find(effects, *t).is_some_and(|t| {
                    let as_mine = Effect {
                        id: mine.id,
                        controller: mine.controller,
                        timestamp: mine.timestamp,
                        ..t
                    };
                    as_mine == mine
                })
            });
            // (Each of theirs once: two instances of an ability are two effects.)
            let Some(same) = same.map(|i| theirs.remove(i)) else {
                continue;
            };
            for k in keymap.iter_mut().filter(|k| k.effect == id) {
                k.effect = same;
            }
            effects.retain(|e| e.id != id);
        }
    }
}

pub fn zone(s: &str) -> Zone {
    match s {
        "library" => Zone::Library,
        "hand" => Zone::Hand,
        "battlefield" => Zone::Battlefield,
        "graveyard" => Zone::Graveyard,
        "stack" => Zone::Stack,
        "exile" => Zone::Exile,
        "command" => Zone::Command,
        _ => Zone::Outside,
    }
}

fn step(s: &str) -> r::Step {
    use r::Step::*;
    match s {
        "Untap" => Untap,
        "Upkeep" => Upkeep,
        "Draw" => Draw,
        "PrecombatMain" => PrecombatMain,
        "BeginningOfCombat" => BeginningOfCombat,
        "DeclareAttackers" => DeclareAttackers,
        "DeclareBlockers" => DeclareBlockers,
        "FirstStrikeDamage" | "CombatDamage" => CombatDamage,
        "EndOfCombat" => EndOfCombat,
        "PostcombatMain" => PostcombatMain,
        "End" => End,
        _ => Cleanup,
    }
}

fn card_type(s: &str) -> Option<r::CardType> {
    use r::CardType::*;
    Some(match s {
        "artifact" => Artifact,
        "battle" => Battle,
        "creature" => Creature,
        "enchantment" => Enchantment,
        "instant" => Instant,
        "kindred" => Kindred,
        "land" => Land,
        "planeswalker" => Planeswalker,
        "sorcery" => Sorcery,
        _ => return None,
    })
}

fn color(s: &str) -> Option<r::Color> {
    use r::Color::*;
    Some(match s.to_lowercase().as_str() {
        "white" => White,
        "blue" => Blue,
        "black" => Black,
        "red" => Red,
        "green" => Green,
        _ => return None,
    })
}

pub fn chars(o: &ObjSnap) -> Chars {
    // Changeling (CR 702.73a), Maskwood Nexus.
    let every_type = o.every_creature_type
        || o.keywords.iter().any(|k| k == "changeling")
        || o.texts.iter().any(|t| t.starts_with("Changeling"));
    Chars {
        name: o.name.clone(),
        types: o.types.iter().filter_map(|t| card_type(t)).collect(),
        subtypes: if every_type {
            let mut v = o.subtypes.clone();
            for t in &mtg_engine::types::subtype_lists().creature {
                if !v.contains(t) {
                    v.push(t.clone());
                }
            }
            v
        } else {
            o.subtypes.clone()
        },
        colors: o.colors.iter().filter_map(|c| color(c)).collect(),
        keywords: o.keywords.clone(),
        toxic: o.toxic,
        power: o.power.map(i64::from),
        toughness: o.toughness.map(i64::from),
    }
}

/// A subtype given to a copy of a spell or card, for "if a card or token would ..." to leave it
/// out ([`card_or_token`]): it's neither (CR 108.2, 707.10; Wheel of Sun and Moon's ruling),
/// and the reference tells tokens from everything else only.
const COPY_NOT_TOKEN: &str = "(copy of a spell or card)";

/// "A card or token" (Rest in Peace).
pub fn card_or_token() -> ObjFilter {
    let mut f = ObjFilter::any();
    f.not_subtypes.push(COPY_NOT_TOKEN.to_string());
    f
}

fn object(o: &ObjSnap) -> r::Object {
    let z = zone(&o.zone);
    let mut chars = chars(o);
    if o.copy {
        chars.subtypes.push(COPY_NOT_TOKEN.to_string());
    }
    r::Object {
        id: o.id,
        owner: o.owner as u32,
        controller: matches!(z, Zone::Battlefield | Zone::Stack).then_some(o.controller as u32),
        control_effect: o.control_effect,
        // (The source of an effect that has left: as it last existed, but not there to be
        // chosen, copied or counted, nor for its static abilities to work.)
        zone: if o.gone { Zone::Outside } else { z },
        // (A copy of a spell or card isn't a card either: the reference's only "not a
        // card" is a token. `COPY_NOT_TOKEN` tells it from one.)
        token: o.token || o.copy,
        chars,
        tapped: o.tapped,
        damage: o.damage,
        counters: o.counters.clone(),
        in_combat: o.in_combat,
        ..Default::default()
    }
}

fn cause(c: &str) -> Cause {
    match c {
        "Destroy" => Cause::Destroy,
        "Sacrifice" => Cause::Sacrifice,
        "Discard" => Cause::Discard,
        "Mill" => Cause::Mill,
        "StateBased" => Cause::StateBased,
        "Resolve" => Cause::Resolve,
        "PlayLand" => Cause::PlayLand,
        "Cost" => Cause::Cost,
        _ => Cause::Effect,
    }
}

fn target(e: EntSnap) -> Target {
    match e {
        EntSnap::Player(p) => Target::Player(p as u32),
        EntSnap::Object(o) => Target::Object(o),
    }
}

/// Why a group can't be compared.
pub type Skip = String;

/// The reference event for one of our events.
pub fn event(ev: &EvSnap, rec: &Record) -> Result<Event, Skip> {
    Ok(match ev {
        EvSnap::Move {
            obj,
            from,
            to,
            cause: c,
            by,
            source,
            tapped,
            counters,
            controller,
            copy_of,
            transformed,
            cast,
            attacking,
            ..
        } => {
            let token_entry = from == "nowhere" || from == "outside";
            let mut z = r::ZoneChange::new(
                *obj,
                zone(from),
                zone(to),
                if token_entry {
                    Cause::TokenCreation
                } else if c == "Destroy" && source.is_none() {
                    // Lethal damage or deathtouch (CR 704.5g–h): no spell or ability.
                    Cause::StateBasedDestroy
                } else {
                    cause(c)
                },
            );
            z.by = by.map(u32::from);
            z.produced_by = *source;
            if z.to == Zone::Battlefield {
                z.enter.controller = controller.map(u32::from);
                z.enter.tapped = *tapped;
                z.enter.counters = counters.clone();
                z.enter.copy_of = *copy_of;
                z.enter.back_face_up = *transformed;
                z.enter.cast = *cast || c == "Resolve";
                z.enter.attacking = *attacking;
                if let Some(e) = &rec.entering {
                    let now = rec.state.objects.iter().find(|o| o.id == *obj);
                    let there = chars(e);
                    if now.map(chars) != Some(there.clone()) {
                        z.enter.chars = Some(there);
                    }
                }
            }
            Event::ZoneChange(z)
        }
        EvSnap::Damage {
            source,
            target: t,
            amount,
            combat,
            preventable,
        } => Event::Damage {
            source: *source,
            recipient: target(*t),
            amount: *amount,
            combat: *combat,
            preventable: *preventable,
            produced_by: None,
        },
        EvSnap::Draw { player } => Event::draw(*player as u32, 1),
        EvSnap::GainLife { player, amount } => Event::GainLife {
            player: *player as u32,
            amount: *amount,
            source: None,
        },
        EvSnap::LoseLife {
            player,
            amount,
            paid: true,
            ..
        } => Event::PayLife {
            player: *player as u32,
            amount: *amount,
        },
        EvSnap::LoseLife {
            player,
            amount,
            from_damage,
            ..
        } => Event::LoseLife {
            player: *player as u32,
            amount: *amount,
            from_damage: *from_damage,
        },
        EvSnap::AddCounters {
            target: t,
            kind,
            n,
            origin,
            by,
        } => Event::PutCounters {
            by: by.map(u32::from),
            target: target(*t),
            counter: kind.clone(),
            amount: *n,
            by_effect: origin == "Effect",
            parts: vec![],
        },
        // One event with a part for each player (`damage-counters-put-by-different-players-one-event`,
        // the reference's reading 6).
        EvSnap::AddCountersTogether {
            target: t,
            kind,
            parts,
        } => {
            // (Each says whether an effect puts it: all or none, but after an effect on one
            // player's only, CR 614.16.)
            let each = parts.iter().map(|(by, n, origin)| {
                Some(r::CounterPart {
                    by_effect: Some(origin == "Effect"),
                    ..r::CounterPart::new(u32::from((*by)?), *n)
                })
            });
            let Some(each) = each.collect::<Option<Vec<_>>>() else {
                return Err("counters no player puts, with some a player does".into());
            };
            Event::PutCounters {
                by: None,
                target: target(*t),
                counter: kind.clone(),
                amount: each.iter().map(|p| p.amount).sum(),
                by_effect: parts.iter().all(|p| p.2 == "Effect"),
                parts: each,
            }
        }
        EvSnap::CreateTokens {
            controller,
            count,
            name,
            types,
            tapped,
            copy_of,
            by_effect,
        } => Event::CreateTokens {
            controller: *controller as u32,
            count: *count,
            token: r::TokenSpec {
                chars: Chars {
                    name: name.clone(),
                    types: types.iter().filter_map(|t| card_type(t)).collect(),
                    ..Default::default()
                },
                copy_of: *copy_of,
                tapped: *tapped,
                attacking: false,
            },
            by_effect: *by_effect,
        },
        EvSnap::Destroy {
            obj,
            source,
            cant_regenerate,
            ..
        } => {
            let mut e = match source {
                Some(_) => Event::destroy(*obj),
                None => Event::destroy_sba(*obj),
            };
            if let Event::ZoneChange(z) = &mut e {
                z.cant_be_regenerated = *cant_regenerate;
                z.produced_by = *source;
            }
            e
        }
        EvSnap::LoseGame { player } => Event::LoseGame {
            player: *player as u32,
        },
        EvSnap::Action {
            kind,
            player,
            amount,
            ..
        } if kind == "Mill" => Event::Mill {
            player: *player as u32,
            count: *amount,
        },
        EvSnap::Action { kind, .. } => return Err(format!("keyword-action event ({kind})")),
        EvSnap::None => return Err("no event".into()),
    })
}

/// "This land enters tapped." / "~ enters tapped." (nothing more).
pub fn is_enters_tapped(text: &str) -> bool {
    let t = text.to_lowercase();
    let t = t
        .rsplit(": ")
        .next()
        .unwrap_or(&t)
        .trim()
        .trim_end_matches('.');
    t == "~ enters tapped"
        || (t.starts_with("this ") && t.ends_with(" enters tapped") && t.split(' ').count() == 4)
}

/// The reference effect for a resolved effect of ours (a shield, "this turn"), by the
/// card that created it.
fn instance_effect(i: &InstanceSnap, id: r::EffectId) -> Option<Effect> {
    let ctl = i.controller as u32;
    let src = i.source;
    let def = i.def.to_string();
    let e = match i.source_name.as_str() {
        "Fog" => Effect::resolved(
            id,
            src,
            ctl,
            Pattern::Damage {
                source: ObjFilter::any(),
                recipient: RecipientFilter::any(),
                combat: Some(true),
            },
            Action::Prevent {
                amount: PreventAmount::All,
                then: vec![],
            },
        ),
        "Circle of Protection: Red" => {
            // The chosen source, locked as the ability resolved.
            let chosen = locked_object(&i.def)?;
            Effect::resolved(
                id,
                src,
                ctl,
                Pattern::damage(
                    ObjFilter::is(chosen).color(r::Color::Red),
                    RecipientFilter::player(PlayerRel::Is(ctl)),
                ),
                Action::Prevent {
                    amount: PreventAmount::All,
                    then: vec![],
                },
            )
            .once()
        }
        "Mending Hands" => {
            // "Prevent the next 4 damage that would be dealt to any target this turn": the
            // target is locked in the effect's damage filter.
            let ev = i.def.get("event").and_then(|e| e.get("Damage"))?;
            let is = |k: &str| {
                ev.get(k)
                    .and_then(|f| f.get("Is"))
                    .and_then(|n| n.as_u64())
                    .map(|n| n as u32)
            };
            let to = match (is("to_players"), i.objects.as_ref().and_then(|v| v.first())) {
                (Some(p), _) => RecipientFilter::player(PlayerRel::Is(p)),
                (None, Some(o)) => RecipientFilter::object(ObjFilter::is(*o)),
                (None, None) => {
                    RecipientFilter::object(ObjFilter::is(locked_object(ev.get("to_objects")?)?))
                }
            };
            Effect::resolved(
                id,
                src,
                ctl,
                Pattern::damage(ObjFilter::any(), to),
                Action::Prevent {
                    amount: PreventAmount::Shield,
                    then: vec![],
                },
            )
            .with_shield(i.remaining.unwrap_or(4))
        }
        n if n.starts_with("Words of ") => {
            let events = match n {
                "Words of Wind" => vec![Template::ForEach {
                    players: r::PlayersExpr::Each,
                    template: Box::new(Template::MoveChosen {
                        player: PlayerExpr::Each,
                        zone: Zone::Battlefield,
                        filter: ObjFilter::any().controlled_by(PlayerRel::You),
                        count: 1,
                        to: Zone::Hand,
                    }),
                }],
                // Our engine has the target chosen as the ability is activated (register
                // `words-target-on-activation`): it's locked in the effect.
                "Words of War" => {
                    let sel = i.def.to_string();
                    let player = regex_num(&sel, "\"Players\":{\"Player\":");
                    let object = regex_num(&sel, "\"Objects\":[");
                    let to = match (player, object) {
                        (Some(p), _) => r::RecipientExpr::Player(PlayerExpr::Is(p)),
                        (None, Some(o)) => r::RecipientExpr::Object(r::ObjExpr::Is(o)),
                        (None, None) => return None,
                    };
                    vec![Template::Damage {
                        source: r::ObjExpr::Source,
                        to,
                        amount: AmountExpr::Fixed(2),
                    }]
                }
                "Words of Waste" => vec![Template::ForEach {
                    players: r::PlayersExpr::EachOpponent,
                    template: Box::new(Template::Discard {
                        player: PlayerExpr::Each,
                        filter: ObjFilter::any(),
                        count: 1,
                    }),
                }],
                "Words of Wilding" => vec![Template::CreateTokens {
                    controller: PlayerExpr::You,
                    count: AmountExpr::Fixed(1),
                    token: r::TokenSpec {
                        chars: Chars {
                            name: "Bear".into(),
                            types: vec![r::CardType::Creature],
                            colors: vec![r::Color::Green],
                            subtypes: vec!["Bear".into()],
                            power: Some(2),
                            toughness: Some(2),
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                }],
                "Words of Worship" => vec![Template::GainLife {
                    player: PlayerExpr::You,
                    amount: AmountExpr::Fixed(5),
                }],
                _ => return None,
            };
            Effect::resolved(
                id,
                src,
                ctl,
                Pattern::Draw {
                    player: PlayerRel::You,
                    except_first_in_own_draw_step: false,
                },
                Action::ReplaceWith { events },
            )
            .once()
        }
        _ => return None,
    };
    let _ = def;
    let mut e = e.named(&i.source_name).at(i.timestamp);
    if i.uses.is_some() {
        e.uses = i.uses;
    }
    Some(e)
}

/// The number right after `prefix` in `s`.
fn regex_num(s: &str, prefix: &str) -> Option<u32> {
    let i = s.find(prefix)? + prefix.len();
    let digits: String = s[i..].chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// The first object id a locked filter names (`{"Is": n}`, `{"Object": n}`).
fn locked_object(v: &serde_json::Value) -> Option<u32> {
    match v {
        serde_json::Value::Object(m) => {
            for k in ["Is", "Object", "Specific"] {
                if let Some(n) = m.get(k).and_then(|x| x.as_u64()) {
                    return Some(n as u32);
                }
            }
            m.values().find_map(locked_object)
        }
        serde_json::Value::Array(a) => a.iter().find_map(locked_object),
        _ => None,
    }
}

/// "Can't" effects (CR 614.17, and the rules' other prohibitions) about things none of the
/// reference's events are: attacking, blocking, casting, activating, targeting, untapping,
/// countering, playing lands ... (by the restriction's kind, not its words: "can't be
/// countered" isn't about counters).
const NOT_ABOUT_EVENTS: &[&str] = &[
    "AssignAsThoughUnblocked",
    "AssignsNoCombatDamage",
    "AttackAsThoughHaste",
    "AttackCost",
    "AttackDespiteDefender",
    "AttackOnlyAlone",
    "AttackOnlyNearestOpponent",
    "AttackPlayersDespiteDefender",
    "AttackTogether",
    "BlockAsThoughUntapped",
    "BlockCost",
    "BlockCostAgainst",
    "BlockerCountRequirement",
    "CanBlockOnly",
    "CantActivate",
    "CantAttack",
    "CantAttackAlone",
    "CantAttackOrBlock",
    "CantAttackPermanents",
    "CantAttackPlayer",
    "CantBe",
    "CantBeBlocked",
    "CantBeBlockedBy",
    "CantBeCopied",
    "CantBeCountered",
    "CantBeTargeted",
    "CantBlock",
    "CantBlockAlone",
    "CantCast",
    "CantPayToCastOrActivate",
    "CantPlayLandCards",
    "CantPlayLands",
    "CantSearch",
    "CantTransform",
    "CantTurnFaceUp",
    "DamageByToughness",
    "DoesntUntap",
    "DoesntUntapDuringUntapStepOf",
    "ExtraBlocks",
    "Goaded",
    "MaxAttackers",
    "MaxAttackersAgainst",
    "MaxBlockedBy",
    "MaxBlockers",
    "MaxSpellsOfKindPerTurn",
    "MaxSpellsPerTurn",
    "MaxUntaps",
    "MinBlockers",
    "MinBlockersCounted",
    "MustAttack",
    "MustAttackObject",
    "MustAttackOtherThan",
    "MustAttackPlayer",
    "MustBeBlocked",
    "MustBeBlockedBy",
    "MustBeBlockedByAll",
    "MustBlock",
    "MustBlockAttacker",
    "MustTarget",
    "PlayerCantBeTargeted",
    "PlayerMustAttack",
    "SorcerySpeedOnly",
    "TargetableAsThoughNo",
    "UntapDuringOthersUntapSteps",
];

/// Whether a "can't" effect the corpus doesn't translate has nothing to do with the
/// group's events, so that it's left out of the reference's input: one about something the
/// reference's events never are (`NOT_ABOUT_EVENTS`; a custom rule about untapping,
/// combat or activating); "spells and abilities your opponents control can't cause you to
/// sacrifice permanents" (Sigarda, Host of Herons), which our engine applies as the
/// instruction is carried out, before any event is proposed, when none of the group's
/// effects makes a player sacrifice; "[cards] can't enter the battlefield" (CR 614.17d,
/// Grafdigger's Cage), which ours checks before a zone change is proposed, when nothing in
/// the group enters the battlefield (from the zones it names).
fn restriction_elsewhere(r: &RestrictionSnap, g: &Group) -> bool {
    let (kind, body) = match &r.restriction {
        serde_json::Value::String(k) => (k.as_str(), serde_json::Value::Null),
        serde_json::Value::Object(m) if m.len() == 1 => {
            let (k, v) = m.iter().next().unwrap();
            (k.as_str(), v.clone())
        }
        _ => return false,
    };
    if NOT_ABOUT_EVENTS.contains(&kind) {
        return true;
    }
    let events = || {
        g.all().flat_map(|rec| {
            std::iter::once(&rec.event).chain(rec.results.iter()).chain(
                rec.nested
                    .iter()
                    .flat_map(|n| std::iter::once(&n.event).chain(n.results.iter())),
            )
        })
    };
    match kind {
        "Custom" => body.as_str().is_some_and(|c| {
            c.starts_with("untap:") || c.starts_with("combat:") || c.contains("activate")
        }),
        // (Ours checks it as the instruction to sacrifice is carried out, before any event
        // is proposed. Left out only when it can't matter: no effect of the group makes a
        // player sacrifice, and no event of the group is a sacrifice, which the reference
        // without the restriction would let happen whatever caused it.)
        "CantCauseSacrifice" => {
            !g.all().any(|rec| {
                rec.statics
                    .iter()
                    .any(|st| st.def.to_string().contains("\"Sacrifice\""))
                    || rec
                        .instances
                        .iter()
                        .any(|i| i.def.to_string().contains("\"Sacrifice\""))
            }) && !events().any(|e| matches!(e, EvSnap::Move { cause, .. } if cause == "Sacrifice"))
        }
        "CantEnterFrom" | "CantEnter" | "CantEnterBattlefield" => {
            let zones: Vec<String> = body
                .get("zones")
                .and_then(|z| z.as_array())
                .map(|v| {
                    v.iter()
                        .filter_map(|z| z.as_str().map(|s| s.to_lowercase()))
                        .collect()
                })
                .unwrap_or_default();
            !events().any(|e| match e {
                EvSnap::Move { from, to, .. } => {
                    to == "battlefield" && (zones.is_empty() || zones.contains(from))
                }
                EvSnap::CreateTokens { .. } => zones.is_empty(),
                _ => false,
            })
        }
        _ => false,
    }
}

/// Whether an entering permanent's own effect has a condition or an amount about "you" ("enters
/// with eight revival counters on it if you cast it", "a +1/+1 counter on it for each creature
/// you control") and another effect has it enter under another player's control (Gather
/// Specimens). Ours works it out for that player; the log has it as it was when the event was
/// proposed, for the player the permanent would have entered under.
fn enters_for_another_player_than_logged(rec: &Record) -> bool {
    let EvSnap::Move {
        obj, controller, ..
    } = &rec.event
    else {
        return false;
    };
    let Some(e) = &rec.entering else { return false };
    let about_you = e
        .repls
        .iter()
        .any(|x| (x.cond.is_some() || x.amount.is_some()) && x.def.to_string().contains("You\""));
    let default = controller.unwrap_or(e.owner);
    about_you
        && rec.results.iter().any(|n| {
            matches!(n, EvSnap::Move { obj: o, to, controller: c, .. }
                if o == obj && to == "battlefield" && c.unwrap_or(default) != default)
        })
}

/// Builds the reference's input for a group (without the policy, see `compare`), whose
/// objects are `known` ([`Group::objects`]).
pub fn translate(g: &Group, known: &[&ObjSnap]) -> Result<Translated, Skip> {
    let first = g.primary[0];
    if first.state.players.iter().any(|p| p.won) {
        return Err("the game is over (CR 104.1)".into());
    }
    // "All damage is dealt as though its source had wither" (Everlasting Torment): a rule
    // the sources' keywords as logged don't carry.
    if g.all().any(|r| {
        r.customs
            .iter()
            .any(|c| c.name == mtg_engine::kw::wither::ALL_DAMAGE_AS_THOUGH_WITHER)
    }) && g.all().any(|r| matches!(r.event, EvSnap::Damage { .. }))
    {
        return Err(
            "damage dealt as though its source had wither (a rule effect, not the sources' keywords; not in the reference's input)"
                .into(),
        );
    }
    // (The same for "all damage is dealt to you as though its source had infect", Phyrexian
    // Unlife, with 0 or less life.)
    if g.all().any(|r| {
        std::iter::once(&r.event).chain(&r.results).any(|e| {
            matches!(e, EvSnap::Damage { target: EntSnap::Player(p), .. }
                if r.state.players.iter().any(|x| x.id == *p && x.damage_as_infect))
        })
    }) {
        return Err(
            "damage dealt to a player as though its source had infect (a rule effect, not the source's keyword; not in the reference's input)"
                .into(),
        );
    }
    // It makes no difference to counters being put, nor to the damage causing them if no player
    // gains or loses life by it. (For "an opponent" in a team game, see below.)
    let keeps_life = |r: &Record| {
        std::iter::once(&r.event)
            .chain(&r.results)
            .all(|e| match e {
                EvSnap::AddCounters { .. } | EvSnap::AddCountersTogether { .. } => true,
                EvSnap::Damage { source, target, .. } => {
                    let source = r.state.objects.iter().find(|o| o.id == *source);
                    let has = |k: &str| source.is_some_and(|o| o.keywords.iter().any(|x| x == k));
                    !has("lifelink") && (has("infect") || !matches!(target, EntSnap::Player(_)))
                }
                _ => false,
            })
    };
    if first.state.shared_life && !g.all().all(keeps_life) {
        return Err("a shared team life total (CR 810.9; not in the reference)".into());
    }
    if first.state.limited_range {
        return Err("limited range of influence (CR 801; not in the reference)".into());
    }
    if g.all().any(|r| r.state.objects.iter().any(|o| o.merged)) {
        return Err("a merged permanent (CR 731; not in the reference)".into());
    }
    // Copies (CR 707): what the copy enters with comes from the copied object's abilities,
    // which are translated when it's a permanent (its "this permanent ..." effects apply to
    // whatever has its abilities, 614.12); a permanent entering as a copy of something
    // else has its own (copied) abilities logged. A token copy of something else isn't
    // compared: the reference makes its own tokens.
    let on_bf = |x: u32| {
        first
            .state
            .objects
            .iter()
            .any(|o| o.id == x && o.zone == "battlefield")
    };
    for rec in &g.primary {
        match &rec.event {
            EvSnap::CreateTokens {
                copy_of: Some(x), ..
            } if !on_bf(*x) => {
                return Err(
                    "token copies of an object that isn't a permanent (their copied abilities aren't translated)"
                        .into(),
                )
            }
            EvSnap::Move {
                copy_of: Some(x), ..
            } if !on_bf(*x) && rec.entering.as_ref().is_none_or(|e| e.repls.is_empty() && !e.texts.is_empty()) => {
                return Err(
                    "entering as a copy of an object that isn't a permanent (its copied abilities aren't logged)"
                        .into(),
                )
            }
            _ => {}
        }
    }
    // A "can't" effect the corpus doesn't translate that's about this kind of event.
    // (Of any event of the group, the later ones included: a prevention's life gain.)
    let words_of = |e: &EvSnap| -> &'static [&'static str] {
        match e {
            EvSnap::Draw { .. } => &["Draw"],
            EvSnap::AddCounters { .. } | EvSnap::AddCountersTogether { .. } => &["Counter"],
            EvSnap::Move { .. } | EvSnap::Destroy { .. } => &[
                "Enter",
                "Graveyard",
                "Exile",
                "Leave",
                "Destroy",
                "Sacrifice",
                "Zone",
            ],
            EvSnap::Damage { .. } => &["Damage", "Prevent"],
            EvSnap::GainLife { .. } | EvSnap::LoseLife { .. } => &["Life"],
            EvSnap::LoseGame { .. } => &["Lose", "Win"],
            _ => &[],
        }
    };
    let mut kind_words: Vec<&str> = Vec::new();
    for rec in g.all() {
        for e in std::iter::once(&rec.event).chain(rec.results.iter()) {
            for w in words_of(e) {
                if !kind_words.contains(w) {
                    kind_words.push(w);
                }
            }
        }
    }
    // Those outside the corpus are translated by their shape (`ast::restriction`) when the
    // log says where they come from.
    let mut shape_restrictions: Vec<(&RestrictionSnap, Pattern)> = Vec::new();
    let mut untranslated: Option<&RestrictionSnap> = None;
    for r in &first.restrictions {
        if corpus::is_corpus(&r.source_name) {
            continue;
        }
        if restriction_elsewhere(r, g) {
            continue;
        }
        let shaped = match r.kind.as_str() {
            "static" | "rule" => {
                serde_json::from_value::<mtg_engine::ability::Restriction>(r.restriction.clone())
                    .ok()
                    .and_then(|x| {
                        let src = r.source.unwrap_or(0);
                        let attached = attached(first, src);
                        crate::ast::restriction(
                            &x,
                            &crate::ast::Cx {
                                src,
                                attached,
                                can_transform: None,
                            },
                            r.objects.as_deref(),
                        )
                    })
            }
            _ => None,
        };
        match shaped {
            Some(crate::ast::Cant::Pattern(p)) => shape_restrictions.push((r, p)),
            Some(crate::ast::Cant::Elsewhere) => {}
            None => {
                let j = r.restriction.to_string();
                if untranslated.is_none() && kind_words.iter().any(|w| j.contains(w)) {
                    untranslated = Some(r);
                }
            }
        }
    }
    if let Some(r) = untranslated {
        return Err(format!("untranslated restriction: {}", r.source_name));
    }
    if g.all().any(enters_for_another_player_than_logged) {
        return Err(
            "an entering permanent's \"if you ...\" or \"for each ... you ...\" as an effect has it enter under another player's control (the log has it for the player it would have entered under)"
                .into(),
        );
    }
    let mut objects: Vec<r::Object> = known.iter().map(|o| object(o)).collect();
    // A snapshot has the top cards of a library as objects. Those further down that the step
    // gets to (Stunning Reversal's seven draws, each replaced by Underrealm Lich's "look at
    // the top three cards of your library") are as the later records have them there.
    let library = |id: u32| first.state.players.iter().any(|p| p.library.contains(&id));
    for o in g.later.iter().flat_map(|rec| &rec.state.objects) {
        if o.zone == "library" && library(o.id) && !objects.iter().any(|x| x.id == o.id) {
            objects.push(object(o));
        }
    }
    let players: Vec<r::Player> = first
        .state
        .players
        .iter()
        .map(|p| r::Player {
            id: p.id as u32,
            life: p.life as i64,
            counters: p.counters.clone(),
            library: p.library.clone(),
            lost: p.lost,
            won: p.won,
            cant_win: p.cant_win,
            cards_drawn_this_step: p.drawn_in_draw_step,
            // (A player who lost has left the game, CR 800.4a.)
            left_game: p.lost,
            ..Default::default()
        })
        .collect();
    let mut steps = Vec::new();
    for rec in &g.primary {
        let mut ev = event(&rec.event, rec)?;
        // A token's characteristics beyond its name and types (subtypes, colors, power and
        // toughness: "each Wolf you control enters with ..."): those of the token that
        // entered, as it would exist on the battlefield (CR 614.12).
        if let Event::CreateTokens { token, .. } = &mut ev {
            if token.copy_of.is_none() {
                let entered = g.later.iter().find_map(|r| match (&r.event, &r.entering) {
                    (EvSnap::Move { from, .. }, Some(e))
                        if (from == "nowhere" || from == "outside")
                            && e.name == token.chars.name =>
                    {
                        Some(e)
                    }
                    _ => None,
                });
                if let Some(e) = entered {
                    token.chars = chars(e);
                }
            }
        }
        steps.push(ev);
    }
    // The zone changes of a check of state-based actions that aren't a destruction's join
    // the step ([`step_moves`]).
    if let Some(batch) = step_moves(g) {
        let destroyed = destroyed(g);
        for r in g.later.iter().filter(|r| r.batch == Some(batch)) {
            if let EvSnap::Move { obj, .. } = &r.event {
                if !destroyed.contains(obj) {
                    for o in &r.state.objects {
                        if !objects.iter().any(|x| x.id == o.id) {
                            objects.push(object(o));
                        }
                    }
                    steps.push(event(&r.event, r)?);
                }
            }
        }
    }
    let mut next: r::EffectId = 0;
    let mut effects: Vec<Effect> = Vec::new();
    let mut restrictions: Vec<r::Restriction> = Vec::new();
    let mut keymap: Vec<KeyMap> = Vec::new();
    let mut cards: Vec<String> = Vec::new();
    let mut add = |list: Vec<CardEffect>,
                   key: String,
                   name: &str,
                   effects: &mut Vec<Effect>,
                   restrictions: &mut Vec<r::Restriction>| {
        if !list.is_empty() && !name.is_empty() && !cards.iter().any(|c| c == name) {
            cards.push(name.to_string());
        }
        for ce in list {
            match ce.kind {
                Kind::Effect(e) => {
                    keymap.push(KeyMap {
                        key: key.clone(),
                        name: name.to_string(),
                        hint: ce.hint.to_string(),
                        effect: e.id,
                    });
                    effects.push(e);
                }
                Kind::Alias(id) => keymap.push(KeyMap {
                    key: key.clone(),
                    name: name.to_string(),
                    hint: ce.hint.to_string(),
                    effect: id,
                }),
                Kind::Restriction(rs) => {
                    // Our engine may model a "can't" as a replacement effect that prevents
                    // the event: its candidates map to the restriction (effect 0).
                    keymap.push(KeyMap {
                        key: key.clone(),
                        name: name.to_string(),
                        hint: ce.hint.to_string(),
                        effect: 0,
                    });
                    restrictions.push(rs)
                }
            }
        }
    };
    // What each permanent entering as a copy enters as a copy of (that it's put onto the
    // battlefield by the copied ability's own instruction counts too: "If this artifact
    // would enter, ... If you do, put this artifact onto the battlefield"; so does what it
    // was a copy of between two effects, a Clone whose ability it then used, CR 707.9e).
    let copies: Vec<(u32, u32)> = g
        .all()
        .flat_map(|rec| {
            let nested = rec.nested.iter().flat_map(|n| &n.results);
            std::iter::once(&rec.event)
                .chain(&rec.results)
                .chain(nested)
                .chain(rec.steps.iter().map(|s| &s.event))
        })
        .filter_map(|e| match e {
            EvSnap::Move {
                obj,
                to,
                copy_of: Some(x),
                ..
            } if to == "battlefield" => Some((*obj, *x)),
            _ => None,
        })
        .collect();
    let proposed_as_copy = |x: u32| {
        g.primary
            .iter()
            .any(|r| matches!(&r.event, EvSnap::Move { obj, copy_of: Some(_), .. } if *obj == x))
    };
    // Static abilities of permanents (one translation per object, whatever number of
    // abilities ours compiled it into).
    let mut done: Vec<u32> = Vec::new();
    for o in &first.state.objects {
        if done.contains(&o.id) {
            continue;
        }
        let wher = match o.zone.as_str() {
            "battlefield" => Where::Battlefield,
            _ => Where::AnyZone,
        };
        let ts = first
            .statics
            .iter()
            .find(|s| s.source == o.id)
            .map_or(o.timestamp, |s| s.timestamp);
        let mut effects_as = |wher: Where| {
            corpus::effects(
                &o.name,
                o.id,
                o.controller as u32,
                ts,
                o.attached_to,
                wher,
                &mut next,
            )
        };
        if let Some(mut list) = effects_as(wher) {
            // (A permanent's effects on its own entering are over, but what a copy effect has
            // enter as its copy has them: the reference finds them by the permanent copied,
            // CR 614.12, 707.5. A token created as a copy is given them below.)
            if list.is_empty()
                && copies
                    .iter()
                    .any(|(obj, x)| *x == o.id && !proposed_as_copy(*obj))
            {
                list = effects_as(Where::Entering).unwrap_or_default();
            }
            done.push(o.id);
            add(
                list,
                format!("static:{}:", o.id),
                &o.name,
                &mut effects,
                &mut restrictions,
            );
        }
    }
    let mut shape_cards: Vec<String> = Vec::new();
    // Every other static replacement ability, translated by its definition's shape
    // (`ast`), and the effects of shield and finality counters (CR 122.1c, 122.1h).
    // (The parts one printed ability was compiled into are one effect: grouped by source
    // and text.)
    let abilities = by_ability(first.statics.iter(), |st| ((st.source, &st.text), &st.def));
    for ((source, _), parts) in &abilities {
        if done.contains(source) {
            continue;
        }
        // A static ability with a condition ("as long as ..."): logged while it holds (our
        // engine's statics are those whose condition holds), but it may stop holding during
        // the group (two Phials of Galadriel drawing three), which the reference's input
        // can't say. So it's translated (as an effect without a condition) when it was
        // logged as each of the group's events was proposed, and none of them was
        // replaced with instructions (events offered while it was being replaced, which
        // no snapshot shows: Blood Scrivener's "while you have no cards in hand, instead
        // you draw two cards", whose draws aren't made with an empty hand). A condition on
        // how the source itself was cast (flashback's "if it was cast with flashback,
        // exile it instead") can't change during the group.
        let fixed = |st: &&StaticSnap| {
            st.condition
                .as_ref()
                .is_some_and(|c| c.get("CostPaid").is_some())
        };
        let held_throughout = |st: &&StaticSnap| {
            g.all().all(|r| {
                r.nested.is_empty()
                    && r.statics
                        .iter()
                        .any(|x| x.source == st.source && x.uid == st.uid)
            })
        };
        if parts
            .iter()
            .any(|st| st.conditional && !fixed(st) && !held_throughout(st))
        {
            continue;
        }
        // "A permanent your team controls" (Pir): the reference knows no teammates.
        let of_a_team = |st: &&StaticSnap| st.def.to_string().contains("\"Teammate\"");
        if first.state.shared_life && parts.iter().any(of_a_team) {
            continue;
        }
        let Some(o) = first.state.objects.iter().find(|o| o.id == *source) else {
            continue;
        };
        let Some(defs) = parts
            .iter()
            .map(|st| crate::ast::def_with_amount(&st.def, st.amount))
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        let cx = crate::ast::Cx {
            src: o.id,
            attached: attached(first, o.id),
            can_transform: Some(o.can_transform),
        };
        next += 1;
        // A "can't" effect our ability language says as a prevention (CR 614.17).
        if let ([def], [st]) = (defs.as_slice(), parts.as_slice()) {
            if let Some((pattern, self_only)) = crate::ast::cant_of(def, &cx) {
                add(
                    vec![CardEffect {
                        hint: "",
                        kind: Kind::Restriction(r::Restriction {
                            id: next,
                            name: o.name.clone(),
                            source: Some(o.id),
                            controller: st.controller as u32,
                            origin: Origin::Static {
                                self_only,
                                zones: vec![zone(&o.zone)],
                            },
                            pattern,
                        }),
                    }],
                    format!("static:{}:{}", o.id, st.uid),
                    "",
                    &mut effects,
                    &mut restrictions,
                );
                if !shape_cards.contains(&o.name) {
                    shape_cards.push(o.name.clone());
                }
                continue;
            }
        }
        if let Some(mut e) = crate::ast::effect_of_parts(
            &defs,
            next,
            parts[0].controller as u32,
            parts[0].timestamp,
            &cx,
            crate::ast::From::Static,
        ) {
            if let Origin::Static { zones, .. } = &mut e.origin {
                *zones = vec![zone(&o.zone)];
            }
            let text = parts[0].text.to_lowercase();
            crate::ast::prevent_each(&mut e, &text);
            crate::ast::once_for(&mut e, &text);
            let e = e.named(&o.name);
            for (i, st) in parts.iter().enumerate() {
                // (One effect; each part's candidate maps to it.)
                add(
                    vec![CardEffect {
                        hint: "",
                        kind: if i == 0 {
                            Kind::Effect(e.clone())
                        } else {
                            Kind::Alias(e.id)
                        },
                    }],
                    format!("static:{}:{}", o.id, st.uid),
                    "",
                    &mut effects,
                    &mut restrictions,
                );
            }
            if !shape_cards.contains(&o.name) {
                shape_cards.push(o.name.clone());
            }
        }
    }
    for o in &first.state.objects {
        if o.zone != "battlefield" {
            continue;
        }
        for e in crate::ast::counter_effects(o, &mut next) {
            let (name, hint) = e.1;
            add(
                vec![CardEffect {
                    hint,
                    kind: Kind::Effect(e.0),
                }],
                format!("static:{}:", o.id),
                name,
                &mut effects,
                &mut restrictions,
            );
        }
    }
    // Cards in a graveyard or in exile a permanent may enter as a copy of (Body Double,
    // Echoing Deeps, the log gives them with their replacement abilities): their "this
    // permanent ..." effects, which a copy of one has as it enters (CR 707.2, 614.12). (Not
    // those of a card that's entering itself, which are given below: they're the same
    // abilities, and would apply to its entering twice.)
    let mut copy_keys: Vec<KeyMap> = Vec::new();
    let enters = |x: u32| {
        g.primary.iter().any(|r| {
            r.entering.is_some() && matches!(&r.event, EvSnap::Move { obj, .. } if *obj == x)
        })
    };
    for o in first
        .state
        .objects
        .iter()
        .filter(|o| o.zone != "battlefield" && !o.repls.is_empty() && !enters(o.id))
    {
        // (A corpus card has been given its effects above: The Mimeoplasm as a copy of a Clone
        // in a graveyard.)
        if done.contains(&o.id)
            && effects.iter().any(|e| {
                e.source == Some(o.id)
                    && matches!(
                        e.origin,
                        Origin::Static {
                            self_only: true,
                            ..
                        }
                    )
            })
        {
            continue;
        }
        let own = o.repls.iter().filter(|x| !x.conditional);
        for (_, parts) in &by_ability(own, |x| (&x.text, &x.def)) {
            let Some(defs) = parts
                .iter()
                .map(|x| crate::ast::def_with_logged(&x.def, x.amount, x.cond))
                .collect::<Option<Vec<_>>>()
            else {
                continue;
            };
            next += 1;
            let Some(mut eff) = crate::ast::effect_of_parts(
                &defs,
                next,
                o.owner as u32,
                o.timestamp,
                &crate::ast::Cx {
                    src: o.id,
                    attached: None,
                    can_transform: None,
                },
                crate::ast::From::Static,
            ) else {
                continue;
            };
            let Origin::Static {
                self_only: true,
                zones,
            } = &mut eff.origin
            else {
                continue;
            };
            *zones = vec![zone(&o.zone)];
            for x in parts {
                copy_keys.push(KeyMap {
                    key: format!("static:{}:{}", o.id, x.uid),
                    name: String::new(),
                    hint: String::new(),
                    effect: next,
                });
            }
            effects.push(eff.named(&o.name));
        }
    }
    // The entering objects' own abilities ("as this enters ...", "if this would enter").
    for rec in &g.primary {
        if let (
            EvSnap::Move {
                obj, by, copy_of, ..
            },
            Some(e),
        ) = (&rec.event, &rec.entering)
        {
            let ctl = by.map(u32::from).unwrap_or(e.owner as u32);
            // (A copy's abilities are the copied object's: the reference finds them by the
            // copy as it enters, CR 614.12, 707.2.)
            if let Some(mut list) = corpus::effects(
                &e.name,
                copy_of.unwrap_or(*obj),
                ctl,
                e.timestamp,
                None,
                Where::Entering,
                &mut next,
            ) {
                // Only the abilities it has as it would exist on the battlefield (CR
                // 614.12: none under Humility).
                let texts: Vec<String> = e.texts.iter().map(|t| t.to_lowercase()).collect();
                list.retain(|ce| texts.iter().any(|t| t.contains(ce.hint)));
                add(
                    list,
                    format!("static:{obj}:"),
                    &e.name,
                    &mut effects,
                    &mut restrictions,
                );
            }
        }
    }
    for n in shape_cards {
        if !cards.contains(&n) {
            cards.push(n);
        }
    }
    // An entering object's own "enters tapped" that isn't in the corpus (a tapped land):
    // translated from our candidate's text.
    for rec in &g.primary {
        let EvSnap::Move { obj, by, .. } = &rec.event else {
            continue;
        };
        let Some(e) = &rec.entering else { continue };
        if corpus::is_corpus(&e.name) {
            continue;
        }
        // Its own abilities by their definitions' shape (`ast`): those that affect only
        // itself apply as it enters (CR 614.12); a conditional one isn't translated. (A
        // copy of a permanent has that permanent's, given above.)
        let copy_of_permanent = matches!(&rec.event, EvSnap::Move { copy_of: Some(x), .. }
            if first.state.objects.iter().any(|o| o.id == *x && o.zone == "battlefield"));
        if copy_of_permanent {
            continue;
        }
        // (Nor is a copy of a card in a graveyard or in exile given that card's a second time:
        // The Mimeoplasm as a Clone, logged again once the two cards have been exiled.)
        let given_above = |x: u32| {
            let prefix = format!("static:{x}:");
            copy_keys.iter().any(|k| k.key.starts_with(&prefix))
        };
        if matches!(&rec.event, EvSnap::Move { copy_of: Some(x), .. } if given_above(*x)) {
            continue;
        }
        if !e.repls.is_empty() {
            let ctl = by.map(u32::from).unwrap_or(e.owner as u32);
            let own = e.repls.iter().filter(|x| !x.conditional);
            for (_, parts) in &by_ability(own, |x| (&x.text, &x.def)) {
                let Some(defs) = parts
                    .iter()
                    .map(|x| crate::ast::def_with_logged(&x.def, x.amount, x.cond))
                    .collect::<Option<Vec<_>>>()
                else {
                    continue;
                };
                // (Entering as a copy of an object that isn't a permanent: the abilities are
                // that object's, CR 707.2; the reference finds them by the copy, 614.12.)
                let holder = match &rec.event {
                    EvSnap::Move {
                        copy_of: Some(x), ..
                    } => *x,
                    _ => *obj,
                };
                let cx = crate::ast::Cx {
                    src: holder,
                    attached: None,
                    can_transform: None,
                };
                next += 1;
                if let [def] = defs.as_slice() {
                    if let Some((pattern, true)) = crate::ast::cant_of(def, &cx) {
                        restrictions.push(r::Restriction {
                            id: next,
                            name: e.name.clone(),
                            source: Some(holder),
                            controller: ctl,
                            origin: Origin::Static {
                                self_only: true,
                                zones: vec![Zone::Battlefield],
                            },
                            pattern,
                        });
                        keymap.extend(parts.iter().map(|x| KeyMap {
                            key: format!("static:{obj}:{}", x.uid),
                            name: String::new(),
                            hint: String::new(),
                            effect: 0,
                        }));
                        continue;
                    }
                }
                let Some(eff) = crate::ast::effect_of_parts(
                    &defs,
                    next,
                    ctl,
                    e.timestamp,
                    &cx,
                    crate::ast::From::Static,
                ) else {
                    continue;
                };
                if !matches!(
                    eff.origin,
                    Origin::Static {
                        self_only: true,
                        ..
                    }
                ) {
                    continue;
                }
                for x in parts {
                    keymap.push(KeyMap {
                        key: format!("static:{obj}:{}", x.uid),
                        name: String::new(),
                        hint: String::new(),
                        effect: next,
                    });
                }
                effects.push(eff.named(&e.name));
                if !cards.iter().any(|c| c == &e.name) {
                    cards.push(e.name.clone());
                }
            }
            continue;
        }
        let key = format!("static:{obj}:");
        let own_tapped = g
            .steps()
            .flat_map(|s| s.cands.iter())
            .any(|c| c.key.starts_with(&key) && is_enters_tapped(&c.text));
        if own_tapped {
            next += 1;
            let ctl = by.map(u32::from).unwrap_or(e.owner as u32);
            let eff = Effect::self_ability(
                next,
                *obj,
                ctl,
                Pattern::enters(ObjFilter::this()),
                Action::EnterTapped { tapped: true },
            )
            .at(e.timestamp)
            .named(&e.name);
            keymap.push(KeyMap {
                key,
                name: e.name.clone(),
                hint: "enters tapped".into(),
                effect: next,
            });
            effects.push(eff);
            cards.push(format!("{} (enters tapped)", e.name));
        }
    }
    one_effect_for_all_copies(g, &mut effects, &mut keymap);
    // The "enters with counters" effects the rules give an entering permanent (its loyalty,
    // defense or lore counters, CR 306.5b, 310.4b, 715.3a), which the log has with the
    // candidates they are: "this permanent ..." effects of the permanent, or of the one it
    // enters as a copy of (CR 614.12, 707.2).
    let copied_by = |x: u32| {
        g.all()
            .flat_map(|r| r.results.iter())
            .find_map(|e| match e {
                EvSnap::Move { obj, copy_of, .. } if *obj == x => *copy_of,
                _ => None,
            })
    };
    // (As it was picked first: how many lore counters read ahead puts is chosen then.)
    let picked = g.steps().filter_map(|s| s.cands.get(s.picked));
    let mut given: Vec<(u32, &serde_json::Value, r::EffectId)> = Vec::new();
    for c in picked.chain(g.steps().flat_map(|s| s.cands.iter())) {
        let (Some(def), Some(obj)) = (&c.def, c.source) else {
            continue;
        };
        // (The counters that go with a copy effect are the copy effect's, below.)
        if keymap.iter().any(|k| k.key == c.key) || c.text.ends_with(COPY_EXTRA_TEXT) {
            continue;
        }
        let holder = copied_by(obj).unwrap_or(obj);
        let same_holder = given.iter().find(|(h, d, _)| {
            *h == holder
                && d.pointer("/action/EnterWithCounters/0")
                    == def.pointer("/action/EnterWithCounters/0")
        });
        let id = match same_holder {
            // Two copies of one permanent entering together: one effect for both, unless
            // their players chose different numbers of lore counters.
            Some((_, d, id)) if *d == def => *id,
            Some(_) => continue,
            None => {
                let cx = crate::ast::Cx {
                    src: holder,
                    attached: None,
                    can_transform: None,
                };
                next += 1;
                let Some(eff) = crate::ast::def_of(def).and_then(|d| {
                    crate::ast::effect(
                        &d,
                        next,
                        c.controller as u32,
                        0,
                        &cx,
                        crate::ast::From::Static,
                    )
                }) else {
                    continue;
                };
                let name = c.text.split(':').next().unwrap_or_default().to_string();
                if !cards.contains(&name) {
                    cards.push(name.clone());
                }
                effects.push(eff.named(&name));
                given.push((holder, def, next));
                next
            }
        };
        keymap.push(KeyMap {
            key: c.key.clone(),
            name: String::new(),
            hint: String::new(),
            effect: id,
        });
    }
    // Resolved effects.
    for i in &first.instances {
        next += 1;
        let by_shape = || {
            let def = crate::ast::def_of(&i.def)?;
            let cx = crate::ast::Cx {
                src: i.source.unwrap_or(0),
                attached: None,
                can_transform: None,
            };
            let mut e = crate::ast::effect(
                &def,
                next,
                i.controller as u32,
                i.timestamp,
                &cx,
                crate::ast::From::Instance {
                    uses: i.uses,
                    remaining: i.remaining,
                    locked: i.objects.as_deref(),
                },
            )?;
            e.source = i.source;
            Some(e.named(&i.source_name))
        };
        if let Some(e) = instance_effect(i, next).or_else(by_shape) {
            if !cards.iter().any(|c| c == &i.source_name) {
                cards.push(i.source_name.clone());
            }
            keymap.push(KeyMap {
                key: format!("instance:{}", i.id),
                name: String::new(),
                hint: String::new(),
                effect: e.id,
            });
            effects.push(e);
        }
    }
    // Named custom replacement effects ours implements outside the ability language.
    for c in &first.customs {
        if c.name == mtg_engine::kw::pay_life_exile_instead::PAY_LIFE_EXILE_INSTEAD {
            // "If you would pay life while your library has at least that many cards in
            // it, exile that many cards from the top of your library instead." (Ashiok,
            // Wicked Manipulator.) Ours applies it outside the pipeline (no candidate).
            next += 1;
            let ts = first
                .state
                .objects
                .iter()
                .find(|o| o.id == c.source)
                .map_or(0, |o| o.timestamp);
            effects.push(
                Effect::static_ability(
                    next,
                    c.source,
                    c.controller as u32,
                    Pattern::PayLife {
                        player: PlayerRel::You,
                    },
                    Action::ReplaceWith {
                        events: vec![Template::ExileTop {
                            player: PlayerExpr::You,
                            count: AmountExpr::EventAmount,
                        }],
                    },
                )
                .when(r::Condition::YourLibraryAtLeastEventAmount)
                .at(ts)
                .named(&c.source_name),
            );
            cards.push(c.source_name.clone());
        }
    }
    for (r, pattern) in shape_restrictions {
        next += 1;
        restrictions.push(r::Restriction {
            id: next,
            name: r.source_name.clone(),
            source: r.source,
            controller: r.controller as u32,
            origin: if r.kind == "rule" {
                Origin::Resolved
            } else {
                Origin::Static {
                    self_only: false,
                    zones: vec![first
                        .state
                        .objects
                        .iter()
                        .find(|o| Some(o.id) == r.source)
                        .map_or(Zone::Battlefield, |o| zone(&o.zone))],
                }
            },
            pattern,
        });
        // (Our pipeline may offer a "can't" effect among the others: its candidates map
        // to the restriction, effect 0, after every exact key. Not another effect of the
        // same permanent, or of one that enters as a copy of it: Sakashima the Impostor's own.)
        if let Some(src) = r.source {
            keymap.push(KeyMap {
                key: format!("static:{src}:"),
                name: String::new(),
                hint: "can't".into(),
                effect: 0,
            });
        }
    }
    // What the reference's input can't express (harness limits):
    // - a prevention effect for damage from a chosen source that was a permanent spell,
    //   which follows it to the permanent it became (CR 400.7c): the reference's filter
    //   names the spell's object, not the permanent's;
    let known = |x: u32| objects.iter().any(|o| o.id == x);
    if effects.iter().any(|e| {
        matches!(&e.pattern, Pattern::Damage { source, .. } if source.is.is_some_and(|x| !known(x)))
    }) {
        return Err(
            "a prevention effect following a permanent spell to its permanent (CR 400.7c; not in the reference's input)"
                .into(),
        );
    }
    // - a permanent entering transformed: the abilities it has then are its back face's,
    //   which the input doesn't give (614.12), and whether it can is the card's (712.11a);
    if effects
        .iter()
        .any(|e| matches!(e.action, Action::EnterBackFaceUp))
        && g.primary.iter().any(|r| r.entering.is_some())
    {
        return Err(
            "a permanent entering transformed (CR 614.12, 712.11a: its back face isn't in the reference's input)"
                .into(),
        );
    }
    // - an object two simultaneous events would move, one of which happens as its controller
    //   chooses (CR 400.6): a loss replaced by moving everything its player owns, with the
    //   same check's destruction or zone change of something they own (Lich's Mirror's
    //   ruling); or an instruction that moves, as its effect applies, what another event of
    //   the step moves ("instead sacrifice an enchantment", one that's being destroyed).
    let moves_all = |p: u32| {
        effects.iter().any(|e| {
            e.controller == p
                && matches!(&e.action, Action::ReplaceWith { events }
                    if events.iter().any(|t| matches!(t, Template::MoveAll { .. })))
        })
    };
    let owner = |id: u32| objects.iter().find(|o| o.id == id).map(|o| o.owner);
    let moved = |p: u32| {
        steps
            .iter()
            .any(|e| matches!(e, Event::ZoneChange(z) if owner(z.object) == Some(p)))
    };
    let instructed = g.all().any(|r| {
        let of_event = match &r.event {
            EvSnap::Move { obj, .. } | EvSnap::Destroy { obj, .. } => Some(*obj),
            _ => None,
        };
        r.nested.iter().flat_map(|n| &n.results).any(|e| {
            matches!(e, EvSnap::Move { obj, .. } if of_event != Some(*obj)
                && steps.iter().any(|s| matches!(s, Event::ZoneChange(z) if z.object == *obj)))
        })
    });
    if instructed
        || steps.iter().any(
            |e| matches!(e, Event::LoseGame { player } if moves_all(*player) && moved(*player)),
        )
    {
        return Err(
            "an object two simultaneous events would move (CR 400.6: its controller chooses; not in the reference)"
                .into(),
        );
    }
    // - an "as enters" choice that changes the permanent's characteristics as it would
    //   exist ("choose a creature type"; the permanent is then of that type, 614.12),
    //   which other effects on its entering look at: layers aren't in the reference.
    if effects.iter().any(|e| {
        matches!(&e.action, Action::EnterChoose { label, .. } if label.contains("Type"))
            || matches!(&e.action, Action::All { actions } if actions.iter().any(
                |a| matches!(a, Action::EnterChoose { label, .. } if label.contains("Type"))))
    }) && effects.iter().any(|e| {
        matches!(&e.pattern, Pattern::ZoneChange { object, to, .. }
            if to.contains(&Zone::Battlefield)
                && !(object.subtypes.is_empty() && object.not_subtypes.is_empty()))
    }) {
        return Err(
            "an \"as enters\" choice of a type other effects on the entering look at (CR 614.12; layers aren't in the reference)"
                .into(),
        );
    }
    // - an Equipment with reconfigure that a permanent put onto the battlefield attached enters
    //   as a copy of: that permanent isn't a creature then (702.151b, 614.12), though the one it
    //   copies, whose types the reference goes by, is.
    let attached = |x: u32| {
        g.primary.iter().any(
            |r| matches!(&r.event, EvSnap::Move { obj, attached_to: Some(_), .. } if *obj == x),
        )
    };
    let reconfigure = |x: u32| {
        let of = objects.iter().find(|o| o.id == x);
        of.is_some_and(|o| o.chars.keywords.iter().any(|k| k == "reconfigure"))
    };
    if copies
        .iter()
        .any(|(obj, x)| attached(*obj) && reconfigure(*x))
    {
        return Err(
            "an Equipment entering attached as a copy of one with reconfigure (CR 702.151b, 614.12: no creature then; layers aren't in the reference)"
                .into(),
        );
    }
    // Objects the effects name that the snapshot doesn't have (gone, or a card a resolved
    // effect was locked to): placeholders outside the game, so that the reference doesn't
    // give a token it creates the same id.
    let mut named: Vec<u32> = Vec::new();
    let mut walk = |v: &serde_json::Value| {
        fn go(v: &serde_json::Value, out: &mut Vec<u32>) {
            match v {
                serde_json::Value::Object(m) => {
                    for (k, x) in m {
                        if k == "is" {
                            if let Some(n) = x.as_u64() {
                                out.push(n as u32);
                            }
                        }
                        go(x, out);
                    }
                }
                serde_json::Value::Array(a) => a.iter().for_each(|x| go(x, out)),
                _ => {}
            }
        }
        go(v, &mut named);
    };
    for e in &effects {
        walk(&serde_json::to_value(e).unwrap_or_default());
    }
    for r in &restrictions {
        walk(&serde_json::to_value(r).unwrap_or_default());
    }
    for id in named {
        if !objects.iter().any(|o| o.id == id) {
            objects.push(r::Object {
                id,
                owner: first.state.players.first().map_or(0, |p| p.id as u32),
                zone: Zone::Outside,
                chars: Chars {
                    name: "(not in the snapshot)".into(),
                    ..Default::default()
                },
                ..Default::default()
            });
        }
    }
    // A permanent entering as a copy of a permanent (a Clone that became one as it
    // entered, a token copy entering after the event creating it): its own "this
    // permanent ..." abilities are the copied permanent's, which the reference applies to
    // it as it enters (CR 614.12, 707.2); our candidates name the entering object: they map
    // to the copied permanent's effects.
    keymap.extend(copy_keys);
    let mut aliases: Vec<KeyMap> = Vec::new();
    let copies = copies.into_iter().filter(|(_, x)| {
        on_bf(*x)
            || first
                .state
                .objects
                .iter()
                .any(|o| o.id == *x && !o.repls.is_empty())
    });
    // (Our candidate's text is "[the copied card's name]: [the ability's text]". An effect
    // with an amount evaluated for the copied permanent — "a +1/+1 counter for each creature
    // card in your graveyard", "for each mana spent to cast it" — isn't the copy's: not
    // mapped, so the group stays untranslated.)
    let x_name = |x: u32| {
        first
            .state
            .objects
            .iter()
            .find(|o| o.id == x)
            .map(|o| o.name.clone())
            .unwrap_or_default()
    };
    for (obj, x) in copies {
        let prefix = format!("static:{x}:");
        for k in keymap.iter().filter(|k| k.key.starts_with(&prefix)) {
            let (name, hint) = match k.key[prefix.len()..].parse::<u64>() {
                Ok(uid) => {
                    // (A permanent's static, or a card's ability the log gives with it.)
                    let text = match first
                        .statics
                        .iter()
                        .find(|st| st.source == x && st.uid == uid)
                    {
                        Some(st) if st.amount.is_some() => continue,
                        Some(st) => st.text.clone(),
                        None => match first
                            .state
                            .objects
                            .iter()
                            .find(|o| o.id == x)
                            .and_then(|o| o.repls.iter().find(|r| r.uid == uid))
                        {
                            Some(r) => r.text.clone(),
                            None => continue,
                        },
                    };
                    (x_name(x), format!(": {}", text.to_lowercase()))
                }
                Err(_) => (k.name.clone(), k.hint.clone()),
            };
            aliases.push(KeyMap {
                key: format!("static:{obj}:"),
                name,
                hint,
                effect: k.effect,
            });
        }
    }
    keymap.extend(aliases);
    let _ = (Origin::Resolved,);
    let input = Input {
        state: r::GameState {
            players,
            active_player: first.state.active as u32,
            step: step(&first.state.step),
            objects,
        },
        effects,
        restrictions,
        steps: vec![steps],
        policy: r::Policy::FirstListed,
    };
    // To the reference, which knows no teams, a teammate is an opponent.
    let about_opponents = || {
        let effects = serde_json::to_string(&(&input.effects, &input.restrictions));
        let effects = effects.unwrap_or_default();
        ["\"opponent\"", "\"each_opponent\""]
            .iter()
            .any(|w| effects.contains(w))
    };
    if first.state.shared_life && about_opponents() {
        return Err("an effect about opponents in a team game (not in the reference)".into());
    }
    let mut t = Translated {
        input,
        keymap,
        cards,
        left_out: vec![],
    };
    // The counters that go with a copy effect ("..., except it enters with X additional +1/+1
    // counters on it") are a step of their own in our pipeline, taken once no other copy effect
    // is left to apply; for the rules, and the reference, they're part of the last copy effect
    // applied to the permanent (CR 707.9e).
    const COPY_CLASS: u8 = 3; // CR 616.1c (`CandSnap::class`)
    let mut last_copy: Vec<(Option<u32>, r::EffectId)> = Vec::new();
    for s in g.steps() {
        let entering = match &s.event {
            EvSnap::Move { obj, .. } => Some(*obj),
            _ => None,
        };
        for c in &s.cands {
            if c.text.ends_with(COPY_EXTRA_TEXT) && !t.keymap.iter().any(|k| k.key == c.key) {
                let of = last_copy.iter().rev().find(|(obj, _)| *obj == c.source);
                if let Some((_, effect)) = of {
                    t.keymap.insert(
                        0,
                        KeyMap {
                            key: c.key.clone(),
                            name: String::new(),
                            hint: String::new(),
                            effect: *effect,
                        },
                    );
                }
            }
        }
        if let Some(c) = s.cands.get(s.picked).filter(|c| c.class == COPY_CLASS) {
            if let Some(effect) = t.effect_of(c) {
                last_copy.push((entering, effect));
            }
        }
    }
    let own_entering = serde_json::json!({ "EntersBattlefield": "Source" });
    let statics = first
        .statics
        .iter()
        .filter(|st| st.def["event"] != own_entering)
        .map(|st| {
            let key = format!("static:{}:{}", st.source, st.uid);
            (key, format!("{}: {}", st.source_name, st.text))
        });
    let instances = first.instances.iter().map(|i| {
        let event = &i.def["event"];
        let event = event.as_object().and_then(|o| o.keys().next());
        let event = event.map_or("", |k| k.as_str());
        let text = format!("{}: (an effect on {event})", i.source_name);
        (format!("instance:{}", i.id), text)
    });
    for (key, text) in statics.chain(instances) {
        let c = CandSnap {
            key,
            source: None,
            controller: 0,
            text,
            class: 0,
            optional: false,
            def: None,
            on_other_damage: false,
        };
        if t.effect_of(&c).is_none() && !t.left_out.contains(&c.text) {
            t.left_out.push(c.text);
        }
    }
    Ok(t)
}
