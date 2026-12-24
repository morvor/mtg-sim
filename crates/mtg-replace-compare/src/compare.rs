//! Running the reference on a translated group and comparing what happened: the events
//! (destinations, amounts, how permanents enter), their grouping into what our engine
//! performs as the batch and what follows from it, the decisions offered (options and
//! chooser), and the game afterwards.

use crate::translate::{self, Group, Translated};
use mtg_engine::replace_log::*;
use mtg_replace_ref as r;
use mtg_replace_ref::{Answer, DecisionKind, Event, OptionValue, Target, Zone};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

/// A normalized event, the same for both sides.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub enum N {
    Move {
        obj: u32,
        to: String,
        tapped: bool,
        counters: Vec<(String, u32)>,
        controller: Option<u32>,
        copy_of: Option<u32>,
        back: bool,
    },
    TokenEnters {
        controller: u32,
        tapped: bool,
        counters: Vec<(String, u32)>,
        /// Ours: the token's object (for its counters), 0 once merged; the reference's
        /// tokens are its own objects.
        obj: u32,
    },
    Damage {
        source: u32,
        to: String,
        amount: u32,
        combat: bool,
    },
    Draw {
        player: u32,
    },
    GainLife {
        player: u32,
        amount: u32,
    },
    LoseLife {
        player: u32,
        amount: u32,
    },
    Counters {
        on: String,
        kind: String,
        n: u32,
        /// Who puts them, and how many each, in the order of the players' ids; empty if
        /// it isn't said.
        by: Vec<(u32, u32)>,
    },
    LoseGame {
        player: u32,
    },
    WinGame {
        player: u32,
    },
    Other(String),
}

fn tgt(t: Target) -> String {
    match t {
        Target::Player(p) => format!("P{p}"),
        Target::Object(o) => format!("#{o}"),
    }
}

fn ent(e: EntSnap) -> String {
    match e {
        EntSnap::Player(p) => format!("P{p}"),
        EntSnap::Object(o) => format!("#{o}"),
    }
}

fn zname(z: Zone) -> String {
    serde_json::to_value(z)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

/// The objects a destruction offered inside a record's replacement (a nested event: umbra
/// armor's "destroy this Aura") became a zone change of, offered there too: the zone change
/// stands for the destruction (as `superseded` for a group's own destructions).
fn nested_superseded(rec: &Record) -> Vec<u32> {
    rec.nested
        .iter()
        .filter_map(|n| match &n.event {
            EvSnap::Move { obj, from, .. } if from == "battlefield" => Some(*obj),
            _ => None,
        })
        .collect()
}

fn destroyed_in(e: &EvSnap, gone: &[u32]) -> bool {
    matches!(e, EvSnap::Destroy { obj, .. } if gone.contains(obj))
}

/// Counters our engine puts on a card as it moves it to a zone other than the battlefield
/// ("exile it with a void counter on it": the move, then the counters) are part of the
/// move, as the reference's `with_counters` has them.
fn fold_counters_put_with_a_move(v: Vec<N>) -> Vec<N> {
    let moved = |o: &str| -> Option<usize> {
        let id: u32 = o.strip_prefix('#')?.parse().ok()?;
        v.iter()
            .position(|n| matches!(n, N::Move { obj, to, .. } if *obj == id && to != "battlefield"))
    };
    let folds: Vec<(usize, usize)> = v
        .iter()
        .enumerate()
        .filter_map(|(i, n)| match n {
            N::Counters { on, .. } => moved(on).map(|m| (i, m)),
            _ => None,
        })
        .collect();
    let mut out = v.clone();
    for (i, m) in &folds {
        if let (N::Counters { kind, n, .. }, N::Move { counters, .. }) =
            (v[*i].clone(), &mut out[*m])
        {
            match counters.iter_mut().find(|(k, _)| *k == kind) {
                Some(c) => c.1 += n,
                None => counters.push((kind, n)),
            }
            counters.sort();
        }
    }
    out.into_iter()
        .enumerate()
        .filter(|(i, _)| !folds.iter().any(|(c, _)| c == i))
        .map(|(_, n)| n)
        .collect()
}

/// The object of a move of a token that goes elsewhere as it's created (a token copy of Mox
/// Diamond with no land card discarded for it): each side numbers the tokens it makes itself.
/// (No object's: 0 is the game's first card.)
const NO_ID: u32 = u32::MAX;

/// The object the reference's zone change is of, as the comparison names it (`NO_ID` for a
/// token it's creating).
fn object_id(z: &r::ZoneChange, state: &r::GameState) -> u32 {
    let created = z.from == Zone::Outside && state.obj(z.object).is_none_or(|o| o.token);
    if created {
        NO_ID
    } else {
        z.object
    }
}

/// Ours: what one of our pipeline's output events is. `None`: not an event the
/// comparison looks at (a creation, which is compared as the tokens entering).
fn ours(e: &EvSnap, rec: &Record) -> Option<N> {
    Some(match e {
        EvSnap::Move {
            obj,
            from,
            to,
            by,
            tapped,
            counters,
            controller,
            copy_of,
            transformed,
            ..
        } => {
            let bf = to == "battlefield";
            let owner = rec
                .state
                .objects
                .iter()
                .find(|o| o.id == *obj)
                .map(|o| o.owner as u32);
            let ctl = controller.map(u32::from).or(by.map(u32::from)).or(owner);
            let created =
                from == "nowhere" && (rec.state.objects.iter()).any(|o| o.id == *obj && o.token);
            if bf && (from == "nowhere" || from == "outside") {
                return Some(N::TokenEnters {
                    controller: ctl.unwrap_or(0),
                    tapped: *tapped,
                    counters: counters.clone().into_iter().collect(),
                    obj: *obj,
                });
            }
            N::Move {
                obj: if created { NO_ID } else { *obj },
                to: translate::zone(to).pipe(zname),
                tapped: bf && *tapped,
                counters: if bf {
                    counters
                        .clone()
                        .into_iter()
                        .filter(|(_, n)| *n > 0)
                        .collect()
                } else {
                    vec![]
                },
                controller: if bf { ctl } else { None },
                copy_of: if bf { *copy_of } else { None },
                back: bf && *transformed,
            }
        }
        EvSnap::Damage {
            source,
            target,
            amount,
            combat,
            ..
        } => N::Damage {
            source: *source,
            to: ent(*target),
            amount: *amount,
            combat: *combat,
        },
        EvSnap::Draw { player } => N::Draw {
            player: *player as u32,
        },
        EvSnap::GainLife { player, amount } => N::GainLife {
            player: *player as u32,
            amount: *amount,
        },
        EvSnap::LoseLife { player, amount, .. } => N::LoseLife {
            player: *player as u32,
            amount: *amount,
        },
        EvSnap::AddCounters {
            target,
            kind,
            n,
            by,
            ..
        } => N::Counters {
            on: ent(*target),
            kind: kind.clone(),
            n: *n,
            by: by.iter().map(|p| (u32::from(*p), *n)).collect(),
        },
        EvSnap::AddCountersTogether {
            target,
            kind,
            parts,
        } => {
            let each = parts.iter().filter_map(|p| Some((u32::from(p.0?), p.1)));
            let mut by: Vec<(u32, u32)> = each.collect();
            by.sort_unstable();
            N::Counters {
                on: ent(*target),
                kind: kind.clone(),
                n: parts.iter().map(|p| p.1).sum(),
                by,
            }
        }
        EvSnap::CreateTokens { .. } => return None,
        EvSnap::Destroy { obj, .. } => N::Move {
            obj: *obj,
            to: "graveyard".into(),
            tapped: false,
            counters: vec![],
            controller: None,
            copy_of: None,
            back: false,
        },
        EvSnap::LoseGame { player } => N::LoseGame {
            player: *player as u32,
        },
        EvSnap::Action { kind, .. } => N::Other(kind.clone()),
        EvSnap::None => return None,
    })
}

/// `n` with the objects our engine made of the event's objects (CR 400.7) named as the
/// objects they came from (the reference keeps one id).
fn back_to_original(n: N, back: &BTreeMap<u32, u32>) -> N {
    let id = |o: u32| back.get(&o).copied().unwrap_or(o);
    let ent = |s: String| match s.strip_prefix('#').and_then(|x| x.parse::<u32>().ok()) {
        Some(o) => format!("#{}", id(o)),
        None => s,
    };
    match n {
        N::Move {
            obj,
            to,
            tapped,
            counters,
            controller,
            copy_of,
            back: b,
        } => N::Move {
            obj: id(obj),
            to,
            tapped,
            counters,
            controller,
            copy_of: copy_of.map(id),
            back: b,
        },
        N::Damage {
            source,
            to,
            amount,
            combat,
        } => N::Damage {
            source: id(source),
            to: ent(to),
            amount,
            combat,
        },
        N::Counters { on, kind, n, by } => N::Counters {
            on: ent(on),
            kind,
            n,
            by,
        },
        other => other,
    }
}

/// Ours: a permanent enters with the counters its entry was worked out with (register
/// `entering-counters-one-event`), as in the reference. Counters put on it by events of their
/// own in the same action (an "as this enters" instruction) are counted among them.
fn merge_entering_counters(v: Vec<N>) -> Vec<N> {
    let entered: Vec<u32> = v
        .iter()
        .filter_map(|n| match n {
            N::Move { obj, to, .. } if to == "battlefield" => Some(*obj),
            N::TokenEnters { obj, .. } => Some(*obj),
            _ => None,
        })
        .collect();
    let mut put: BTreeMap<u32, BTreeMap<String, u32>> = BTreeMap::new();
    let mut out = Vec::new();
    for n in v {
        match &n {
            N::Counters { on, kind, n: k, .. } => {
                let id = on.strip_prefix('#').and_then(|x| x.parse::<u32>().ok());
                match id.filter(|i| entered.contains(i)) {
                    Some(i) => *put.entry(i).or_default().entry(kind.clone()).or_default() += k,
                    None => out.push(n),
                }
            }
            _ => out.push(n),
        }
    }
    let mut with = |obj: u32, own: &mut Vec<(String, u32)>| {
        let mut all = put.remove(&obj).unwrap_or_default();
        for (k, n) in own.drain(..).filter(|(_, n)| *n > 0) {
            *all.entry(k).or_default() += n;
        }
        own.extend(all);
    };
    for n in &mut out {
        match n {
            N::Move {
                obj, to, counters, ..
            } if to == "battlefield" => with(*obj, counters),
            N::TokenEnters { obj, counters, .. } => {
                with(*obj, counters);
                *obj = 0;
            }
            _ => {}
        }
    }
    out
}

trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl<T> Pipe for T {}

/// The reference's events, normalized. `None`: not compared (damage marked on a creature
/// and loyalty removed aren't events our pipeline sees, CR 120.3c, 120.3e; a life payment
/// isn't either).
fn theirs(e: &Event, state: &r::GameState) -> Option<N> {
    Some(match e {
        Event::ZoneChange(z) => {
            let bf = z.to == Zone::Battlefield;
            let owner = state.obj(z.object).map(|o| o.owner);
            let ctl = z.enter.controller.or(z.by).or(owner);
            if bf && z.from == Zone::Outside {
                return Some(N::TokenEnters {
                    controller: ctl.unwrap_or(0),
                    tapped: z.enter.tapped,
                    counters: z
                        .enter
                        .counters
                        .clone()
                        .into_iter()
                        .filter(|(_, n)| *n > 0)
                        .collect(),
                    obj: 0,
                });
            }
            N::Move {
                obj: object_id(z, state),
                to: zname(z.to),
                tapped: bf && z.enter.tapped,
                // (Elsewhere, the counters it's put there with: "exile it with a void
                // counter on it", `with_counters`.)
                counters: if bf {
                    &z.enter.counters
                } else {
                    &z.with_counters
                }
                .clone()
                .into_iter()
                .filter(|(_, n)| *n > 0)
                .collect(),
                controller: if bf { ctl } else { None },
                copy_of: if bf { z.enter.copy_of } else { None },
                back: bf && z.enter.back_face_up,
            }
        }
        Event::Damage {
            source,
            recipient,
            amount,
            combat,
            ..
        } => N::Damage {
            source: *source,
            to: tgt(*recipient),
            amount: *amount,
            combat: *combat,
        },
        Event::Draw { player, .. } => N::Draw { player: *player },
        Event::GainLife { player, amount, .. } => N::GainLife {
            player: *player,
            amount: *amount,
        },
        Event::LoseLife { player, amount, .. } => N::LoseLife {
            player: *player,
            amount: *amount,
        },
        Event::PutCounters {
            target,
            counter,
            amount,
            by,
            parts,
            ..
        } => N::Counters {
            on: tgt(*target),
            kind: counter.clone(),
            n: *amount,
            by: match by {
                Some(p) => vec![(*p, *amount)],
                None => parts.iter().map(|p| (p.by, p.amount)).collect(),
            },
        },
        Event::WinGame { player } => N::WinGame { player: *player },
        Event::LoseGame { player } => N::LoseGame { player: *player },
        // (A creation is compared as the tokens entering; damage marked, counters removed,
        // life paid, tapping and regeneration's removal of damage and from combat as the
        // game afterwards, `end_state_*`.)
        Event::MarkDamage { .. }
        | Event::RemoveCounters { .. }
        | Event::PayLife { .. }
        | Event::Tap { .. }
        | Event::Untap { .. }
        | Event::RemoveAllDamage { .. }
        | Event::RemoveFromCombat { .. }
        | Event::CreateTokens { .. } => return None,
        other => N::Other(format!("{other:?}")),
    })
}

/// A difference between the two sides.
#[derive(Clone, Debug, Serialize)]
pub struct Finding {
    /// "events", "decision", "end state".
    pub kind: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize)]
pub enum Status {
    /// No effect applied on either side.
    Trivial,
    Agree,
    Disagree(Vec<Finding>),
    Skipped(String),
}

#[derive(Clone, Debug, Serialize)]
pub struct Comparison {
    pub label: String,
    pub status: Status,
    /// Corpus cards involved.
    pub cards: Vec<String>,
    /// Effects our pipeline applied (texts), and the reference's applications.
    pub our_applied: Vec<String>,
    pub ref_applied: Vec<String>,
    pub ours: Vec<N>,
    pub theirs: Vec<N>,
    /// The reference input (with the policy replaying our choices), for reproducing.
    pub input: Option<r::Input>,
    /// For a disagreement: the interpretation register entry that explains it (a reading
    /// where the two sides knowingly differ), if it is one of those.
    pub reading: Option<&'static str>,
    /// For a group skipped for an effect outside the translation: that effect's
    /// definition as logged (for `logs --shapes`).
    pub untranslated: Option<serde_json::Value>,
    /// Effects that existed and that the reference wasn't given (`Translated::left_out`).
    /// Our pipeline didn't offer them, or the group would be skipped: if one should have
    /// applied, neither side shows it.
    pub left_out: Vec<String>,
}

/// Disagreements that come from a corpus card at a reading registered in
/// `docs/interpretations/replacement-prevention.md`, where the reference reads the rules
/// the other way: the order of the simultaneous groups differs, nothing else, and in the
/// way that reading has it (the card, the register entry, the shape of the difference).
const GROUPING_READINGS: &[(&str, &str, GroupingShape)] = &[
    // What replaces one of several simultaneous events happens with the others in both. But
    // ours performs what replaces a loss of the game (Lich's Mirror's shuffle) before the
    // check's zone changes and records it as a group of its own; the reference has the whole
    // step as one group (its reading 3).
    (
        "] replaced",
        "replacing-instructions-run-as-the-effect-applies",
        GroupingShape::OneStep,
    ),
];

/// Events of ours that happen at the same time (ours are listed in the order they happen).
#[derive(Clone, Debug, PartialEq)]
struct Simultaneous {
    /// For what an instruction of a replacing effect did as the effect applied (pipeline
    /// calls nested in a record), before the events the one it replaced was offered with
    /// happened: the number of the replaced event's record. Our other groups are the
    /// payments made before those events, those events, and what followed them.
    instead_of: Option<usize>,
    /// Whether ours means to do that before them ([`replaced_first`]).
    first: bool,
    events: Vec<N>,
}

/// Whether what replaces the event is carried out before the events that happen at the same
/// time: a loss of the game (a creature that both Lich's Mirror's shuffle and its death would
/// move does one or the other, by the Mirror's ruling of 2008-10-01, asked as the shuffle
/// moves it). What replaces another event happens with the others
/// (`Game::do_waiting_instead`), or for a permanent's entering as they enter
/// (`entry_actions.rs`), so a group of its own is a difference to look at.
fn replaced_first(e: &EvSnap) -> bool {
    matches!(e, EvSnap::LoseGame { .. })
}

/// How the simultaneous groups of a registered grouping reading differ.
#[derive(Clone, Copy)]
enum GroupingShape {
    /// Where the reference has one group, ours has two or more in a row that make it up,
    /// each before the last from an instruction of an effect that replaced a loss of the
    /// game ([`replaced_first`]): zone changes to one zone
    /// (`replacing-instructions-run-as-the-effect-applies`). Events that weren't replaced
    /// are one group in both, and so are what one instruction does and what replaces any
    /// other event (Kalitas's exile and Zombie; what's sacrificed for Heart of Yavimaya and
    /// for what enters with it), so ours splitting any of those, or following the events
    /// with some the reference has with them, isn't that reading. Nor is a card entering
    /// before the step's other events, which could see it there.
    OneStep,
}

impl GroupingShape {
    fn matches(self, ours: &[Simultaneous], theirs: &[Vec<N>]) -> bool {
        match self {
            GroupingShape::OneStep => {
                // The instruction a group is from: the event replaced, and the zone it moves
                // objects to.
                let instruction = |g: &Simultaneous| -> Option<(usize, String)> {
                    let to = |n: &N| match n {
                        N::Move { to, .. } if to != "battlefield" => Some(to.clone()),
                        _ => None,
                    };
                    let zone = to(g.events.first()?)?;
                    let same = g.events.iter().all(|n| to(n).as_ref() == Some(&zone));
                    g.instead_of.filter(|_| g.first && same).map(|e| (e, zone))
                };
                let (mut i, mut splits) = (0, 0);
                for t in theirs {
                    // The first run of our groups, from the next one on, that makes it up.
                    let mut all: Vec<N> = Vec::new();
                    let mut k = i;
                    let mut last = None;
                    loop {
                        let Some(g) = ours.get(k) else {
                            return false;
                        };
                        let this = instruction(g);
                        if this.is_some() && this == last {
                            return false;
                        }
                        all.extend(g.events.iter().cloned());
                        k += 1;
                        if all.len() >= t.len() {
                            break;
                        }
                        if this.is_none() {
                            return false;
                        }
                        last = this;
                    }
                    all.sort();
                    if all != *t {
                        return false;
                    }
                    splits += usize::from(k > i + 1);
                    i = k;
                }
                splits > 0 && i == ours.len()
            }
        }
    }
}

/// The simultaneous groups of each side, for the grouping readings.
struct Grouping {
    ours: Vec<Simultaneous>,
    theirs: Vec<Vec<N>>,
}

/// Whether the reference applied an effect that counts what the player controls (Land
/// Equilibrium's) to a permanent after that permanent's own ability had replaced its entering
/// with a cost ("sacrifice a Forest instead. If you do, ..."), ours didn't, that permanent is
/// all the step moves, and what ours sacrificed for it is what the count falls short by: ours
/// has done the sacrifice by then, the reference hasn't.
fn counted_before_the_cost(
    applications: &[r::Application],
    input: &r::Input,
    ours: &[r::EffectId],
    our_events: &[N],
) -> bool {
    let effect = |a: &r::Application| input.effects.iter().find(|e| e.id == a.effect);
    let is_land = |o: &r::Object| o.chars.has_type(r::CardType::Land);
    let sacrificed = |o: &r::Object| {
        our_events
            .iter()
            .any(|n| matches!(n, N::Move { obj, to, .. } if *obj == o.id && to == "graveyard"))
    };
    let falls_short = |a: &r::Application| {
        let (Some(e), Event::ZoneChange(z)) = (effect(a), &a.event) else {
            return false;
        };
        let lands = r::Condition::MoverControlsAtLeastAsManyAsYou {
            filter: r::ObjFilter::typed(r::CardType::Land),
        };
        let source = e.source.and_then(|s| input.state.obj(s));
        let you = source.map_or(e.controller, |o| o.controller_or_owner());
        e.condition == Some(lands)
            && z.by.is_some_and(|mover| {
                let left = |o: &r::Object| is_land(o) && !sacrificed(o);
                let count = |p, f: &dyn Fn(&r::Object) -> bool| input.state.count_controlled(p, f);
                count(mover, &left) < count(you, &is_land)
            })
    };
    let own_cost = |a: &r::Application| {
        a.result == "replaced"
            && effect(a).is_some_and(|e| {
                matches!(&e.action, r::Action::IfYouDo { .. })
                    && matches!(
                        &e.origin,
                        r::Origin::Static {
                            self_only: true,
                            ..
                        }
                    )
            })
    };
    let object = |a: &r::Application| match &a.event {
        Event::ZoneChange(z) if z.to == Zone::Battlefield => Some(z.object),
        _ => None,
    };
    input.steps.iter().map(Vec::len).sum::<usize>() == 1
        && applications.iter().enumerate().any(|(i, a)| {
            falls_short(a)
                && !ours.contains(&a.effect)
                && object(a).is_some()
                && applications[..i]
                    .iter()
                    .any(|b| own_cost(b) && object(b) == object(a))
        })
}

/// The differences found, and what a registered reading that explains them goes by.
#[derive(Default)]
struct Differences<'a> {
    findings: &'a [Finding],
    ours: &'a [N],
    theirs: &'a [N],
    ref_applied: &'a [String],
    /// (If they were compared.)
    groups: Option<&'a Grouping>,
    counted_before_the_cost: bool,
    /// The permanents whose own effects replaced their entering (Lotus Vale), per the
    /// reference.
    replaced_entries: &'a [u32],
    /// The spells another player has gained control of (CR 110.2b), and that player.
    taken_spells: &'a [(u32, u32)],
    /// The choices among effects differ only in those that would put a card back into its
    /// library, which ours didn't offer since they'd have repeated a process forever
    /// (`StepSnap::no_return`), and in which process.
    return_to_library_not_offered: Option<NoReturn>,
}

/// Which registered reading explains a disagreement, if one does (`GROUPING_READINGS`, and
/// those checked here).
fn registered_reading(d: &Differences) -> Option<&'static str> {
    let Differences {
        findings,
        ours,
        theirs,
        ref_applied,
        groups,
        counted_before_the_cost,
        replaced_entries,
        taken_spells,
        return_to_library_not_offered,
    } = *d;
    // Land Equilibrium applied after Heart of Yavimaya's own effect, the Heart entering alone:
    // ours has sacrificed the Forest by then and doesn't count it, the reference counts it
    // (its reading 12; `entries-worked-out-before-anything-moves`, "a consequence no source
    // speaks of"). Only Land Equilibrium's sacrifice, and its choice, may differ.
    if counted_before_the_cost {
        let (oa, ob) = multiset_diff(ours, theirs);
        let sacrifice = matches!(&ob[..], [N::Move { to, .. }] if to == "graveyard");
        if oa.is_empty()
            && sacrifice
            && findings
                .iter()
                .all(|f| f.kind == "events" || f.kind == "decision")
        {
            return Some("entries-worked-out-before-anything-moves");
        }
    }
    // (A life floor and the life the same damage event gains, Worship with a lifelink
    // blocker, were labelled `life-floor-counts-life-gained-in-the-same-damage-event` until
    // replace-ref-update: CR 120.4d's Worship example decides it and the reference reads it
    // the same now, its reading 23, so a difference there is a finding.)
    // (The life gained for the damage a one-use effect prevents to several recipients at the
    // same time, Awe Strike on a trampler, was labelled `prevented-this-way-once-per-instance`
    // until replace-ref-update: the reference has it gained once too now, its reading 26, so a
    // difference there is a finding.)
    // (What another effect had settled about a permanent before its own effect replaced its
    // entering, a permission's "each land played this way enters tapped" or an opponent's
    // Kismet, was labelled `land-played-this-way-enters-tapped-is-ordered` until
    // research-settled-1: ours keeps it too now, `settled-entry-survives-its-own-instead`, so
    // a difference there is a finding.)
    // (Counters damage dealt at the same time causes, put by different players, are one event
    // with a part for each player on both sides since user-decisions-dec23-d, the reference's
    // reading 6, `damage-counters-put-by-different-players-one-event`: a difference there is
    // a finding.)
    // (Kalitas's Zombie with the counter of a Grumgully dying in the same event, and
    // permanents entering together with one that paid a cost, were labelled
    // `replacing-instructions-run-as-the-effect-applies` until replace-ref-update: the
    // reference's reading 3 is one simultaneous step now, so a difference there is a
    // finding.)
    let kinds_in = |ks: &[&str]| findings.iter().all(|f| ks.contains(&f.kind.as_str()));
    let (oa, ob) = multiset_diff(ours, theirs);
    // A card milled again and again, as its owner chooses the effect that puts it back into
    // the library, not the one that exiles it (Leyline of the Void and Darksteel Colossus,
    // with Helm of Obedience or Grindstone): in the end ours has them make the other choice
    // (CR 733.3), the reference, which has only this event, offers both.
    if kinds_in(&["decision"]) && findings.len() == 1 {
        match return_to_library_not_offered {
            Some(NoReturn::MillUntil) => {
                return Some("mill-until-exiles-what-could-return-forever")
            }
            Some(NoReturn::RepeatedProcess) => {
                return Some("repeated-process-exiles-what-could-return-forever")
            }
            None => {}
        }
    }
    // A permanent spell another player gained control of, which an effect would have enter
    // under someone else's control (Gather Specimens, Captive Audience's own): ours leaves it
    // with the player who took it, and that player's effects and choices with it, the
    // reference has it enter under the other's (`taken-spell-stays-with-its-taker`).
    let taker = |obj: &u32| (taken_spells.iter().find(|(o, _)| o == obj)).map(|(_, p)| *p);
    let entered = |v: &[N]| -> Option<BTreeMap<u32, Option<u32>>> {
        v.iter()
            .map(|n| match n {
                N::Move {
                    obj,
                    to,
                    controller,
                    ..
                } if to == "battlefield" => Some((*obj, *controller)),
                _ => None,
            })
            .collect()
    };
    if kinds_in(&["events", "decision"])
        && ref_applied.iter().any(|a| a.ends_with("[616.1b] modified"))
        && entered(&oa).zip(entered(&ob)).is_some_and(|(o, t)| {
            !o.is_empty()
                && o.keys().eq(t.keys())
                && o.iter()
                    .all(|(obj, p)| p.is_some() && *p == taker(obj) && *p != t[obj])
        })
    {
        return Some("taken-spell-stays-with-its-taker");
    }
    // "Sacrifice two untapped lands instead" with only one: ours sacrifices nothing, since a
    // cost isn't paid in part (`enter-sacrifice-instead-partial`); the reference's reading 4
    // sacrifices what there is. Either way the land goes to the graveyard (or, as what's
    // sacrificed, where another effect puts it instead: Leyline of the Void exiles both).
    let gone = |n: &N, an_entry: bool| {
        matches!(n, N::Move { obj, to, .. }
            if to != "battlefield" && replaced_entries.contains(obj) == an_entry)
    };
    if kinds_in(&["events"])
        && oa.is_empty()
        && !ob.is_empty()
        && ob.iter().all(|n| gone(n, false))
        && ours.iter().any(|n| gone(n, true))
        && theirs.iter().any(|n| gone(n, true))
    {
        return Some("enter-sacrifice-instead-partial");
    }
    if findings.len() == 1 && findings[0].kind == "grouping" {
        let g = groups?;
        return GROUPING_READINGS
            .iter()
            .find(|(card, _, shape)| {
                ref_applied
                    .iter()
                    .any(|a| a.starts_with(card) || (card.starts_with(']') && a.contains(card)))
                    && shape.matches(&g.ours, &g.theirs)
            })
            .map(|(_, id, _)| *id);
    }
    None
}

/// A choice of ours, to replay into the reference.
#[derive(Clone, Debug)]
enum Pick {
    Effect(r::EffectId),
    /// (Answer, the player asked.)
    Optional(bool, u32),
    YesNo(bool, u32),
    Objects {
        chosen: Vec<u32>,
        offered: Vec<u32>,
    },
    Players(Vec<u32>),
    /// Whose part of the counters of `kind` several players put a fixed change is made to
    /// (`counters_together.rs`), as `chooser` chose.
    Part {
        kind: String,
        player: u32,
        chooser: u32,
    },
    Label(String),
    Targets(Vec<Target>),
    /// Ours applied a prevention shield, or a "the next N damage that would be dealt to ~ is
    /// dealt to [another] instead" effect, to the damage `source` would deal to `to`: it
    /// takes as much of that damage as it can, in the order its player put the simultaneous
    /// damage in (CR 615.7, 614.9).
    Shield {
        source: u32,
        to: Target,
    },
    /// No more than the other damage leaves (after every `Shield`).
    NoShield,
    /// How much of the damage to each recipient a "the next N damage ... is dealt to ...
    /// instead" effect redirects (Harm's Way: ours asks it as a division of N among the
    /// recipients).
    Divide(Vec<(Target, i64)>),
}

/// Whether a decision of ours is one a replacement or prevention effect offered: made in
/// the pipeline's own steps, or with no source, or with a source whose effects the
/// reference has, or about an object the group's events move.
fn relevant(g: &Group, t: &Translated, body: &serde_json::Value) -> bool {
    let Some(src) = body.get("source").and_then(|s| s.as_u64()) else {
        return true;
    };
    let src = src as u32;
    t.input.effects.iter().any(|e| e.source == Some(src))
        || g.primary.iter().any(|r| match &r.event {
            EvSnap::Move { obj, .. } | EvSnap::Destroy { obj, .. } => *obj == src,
            _ => false,
        })
        // (A permanent entering as a copy of a permanent: its abilities are the copied
        // permanent's, `translate`.)
        || g.all().any(|r| {
            std::iter::once(&r.event).chain(r.results.iter()).any(|e| {
                matches!(e, EvSnap::Move { obj, copy_of: Some(x), .. }
                    if *obj == src && t.input.effects.iter().any(|e| e.source == Some(*x)))
            })
        })
}

/// The prevention shields (and redirections of "the next N damage") our pipeline applied to
/// `rec`'s damage, one for each time.
fn shields_used(rec: &Record, t: &Translated) -> Vec<Pick> {
    let EvSnap::Damage { source, target, .. } = &rec.event else {
        return vec![];
    };
    let to = match target {
        EntSnap::Object(o) => Target::Object(*o),
        EntSnap::Player(p) => Target::Player(*p as u32),
    };
    let shield = |s: &&StepSnap| {
        let id = s.cands.get(s.picked).and_then(|c| t.effect_of(c));
        s.depth == 0
            && !s.declined
            && t.input
                .effects
                .iter()
                .any(|e| Some(e.id) == id && e.shield.is_some())
    };
    rec.steps
        .iter()
        .filter(shield)
        .map(|_| Pick::Shield {
            source: *source,
            to,
        })
        .collect()
}

/// The kind of the counters of which our question asks which player's a change is made to
/// ("Choose the player whose counters (doom) on ...").
fn part_asked(body: &serde_json::Value) -> Option<String> {
    let prompt = body.get("prompt")?.as_str()?;
    let kind = prompt.strip_prefix(mtg_engine::counters_together::CHOOSE_PART)?;
    Some(kind.strip_prefix(" (")?.split_once(')')?.0.to_string())
}

fn picks(g: &Group, t: &Translated) -> (Vec<Pick>, Vec<Choice>) {
    let asked: Vec<&StepSnap> = g.steps().filter(|s| s.asked).collect();
    let mut k = 0;
    let mut out = Vec::new();
    // Our player put the damage prevention shields apply to in an order.
    let mut ordered = false;
    for rec in g.all() {
        for d in &rec.decisions {
            let kind = d
                .decision
                .as_object()
                .and_then(|m| m.keys().next().cloned());
            let body = d
                .decision
                .as_object()
                .and_then(|m| m.values().next().cloned())
                .unwrap_or_default();
            let ans = &d.answer;
            if !relevant(g, t, &body) {
                continue;
            }
            // (What a permanent put onto the battlefield attacking attacks, CR 508.4, or what
            // an Aura put there enchants, CR 303.4f: not a replacement effect's choice.)
            if body
                .get("prompt")
                .and_then(|p| p.as_str())
                .is_some_and(|p| {
                    p.contains("is attacking") || p == "Choose what the Aura will enchant"
                })
            {
                continue;
            }
            match kind.as_deref() {
                Some("ChooseReplacement") => {
                    if let Some(s) = asked.get(k) {
                        if let Some(e) = s.cands.get(s.picked).and_then(|c| t.effect_of(c)) {
                            if e != 0 {
                                out.push(Pick::Effect(e));
                            }
                        }
                    }
                    k += 1;
                }
                Some("YesNo") => {
                    let b = d
                        .resolved
                        .as_ref()
                        .unwrap_or(ans)
                        .get("Bool")
                        .and_then(|b| b.as_bool())
                        .unwrap_or(true);
                    let prompt = body.get("prompt").and_then(|p| p.as_str()).unwrap_or("");
                    if prompt.starts_with("Apply:") {
                        out.push(Pick::Optional(b, d.player as u32));
                    } else {
                        out.push(Pick::YesNo(b, d.player as u32));
                    }
                }
                Some("ChooseEntities")
                    if body
                        .get("candidates")
                        .and_then(|c| c.as_array())
                        .is_some_and(|c| {
                            let min = body.get("min").and_then(|m| m.as_u64()).unwrap_or(0);
                            let max = body.get("max").and_then(|m| m.as_u64()).unwrap_or(0);
                            // One legal answer: all of them, or none (not a decision).
                            c.len() as u64 <= min || max == 0
                        }) => {}
                Some("ChooseEntities") | Some("ChooseTargets") => {
                    // A default (or invalid) answer chooses the first `min` candidates.
                    let cands = body.get("candidates").and_then(|c| c.as_array());
                    let min = body.get("min").and_then(|m| m.as_u64()).unwrap_or(0);
                    let max = body.get("max").and_then(|m| m.as_u64()).unwrap_or(u64::MAX);
                    let valid = |v: &Vec<serde_json::Value>| {
                        (min..=max).contains(&(v.len() as u64))
                            && cands.is_none_or(|c| v.iter().all(|e| c.contains(e)))
                    };
                    let es = match ans
                        .get("Entities")
                        .and_then(|v| v.as_array())
                        .filter(|v| valid(v))
                    {
                        Some(v) => v.clone(),
                        None => {
                            let min = body.get("min").and_then(|m| m.as_u64()).unwrap_or(0);
                            body.get("candidates")
                                .and_then(|c| c.as_array())
                                .map(|c| c.iter().take(min as usize).cloned().collect())
                                .unwrap_or_default()
                        }
                    };
                    let objects = |v: &[serde_json::Value]| -> Vec<u32> {
                        v.iter()
                            .filter_map(|e| e.get("Object").and_then(|n| n.as_u64()))
                            .map(|n| n as u32)
                            .collect()
                    };
                    let objs = objects(&es);
                    let players: Vec<u32> = es
                        .iter()
                        .filter_map(|e| e.get("Player").and_then(|n| n.as_u64()))
                        .map(|n| n as u32)
                        .collect();
                    if kind.as_deref() == Some("ChooseTargets") {
                        out.push(Pick::Targets(
                            objs.iter()
                                .map(|o| Target::Object(*o))
                                .chain(players.iter().map(|p| Target::Player(*p)))
                                .collect(),
                        ));
                    } else if let (Some(kind), [player]) = (part_asked(&body), &players[..]) {
                        out.push(Pick::Part {
                            kind,
                            player: *player,
                            chooser: d.player as u32,
                        });
                    } else if objs.is_empty() && !players.is_empty() {
                        out.push(Pick::Players(players));
                    } else {
                        out.push(Pick::Objects {
                            chosen: objs,
                            offered: cands.map(|c| objects(c)).unwrap_or_default(),
                        });
                    }
                }
                Some("Order")
                    if body
                        .get("prompt")
                        .and_then(|p| p.as_str())
                        .is_some_and(|p| p.contains("prevention shield")) =>
                {
                    ordered = true;
                }
                // The division of a redirection's N among the recipients of simultaneous
                // damage (Harm's Way's ruling: "You choose which 2 damage is redirected").
                Some("Divide")
                    if t.input
                        .effects
                        .iter()
                        .any(|e| matches!(e.action, r::Action::RedirectNext { .. })) =>
                {
                    let recipients = body
                        .get("recipients")
                        .and_then(|v| v.as_array())
                        .cloned()
                        .unwrap_or_default();
                    let numbers = ans
                        .get("Numbers")
                        .and_then(|v| v.as_array())
                        .cloned()
                        .unwrap_or_default();
                    let target = |r: &serde_json::Value| {
                        if let Some(o) = r.get("Object").and_then(|o| o.as_u64()) {
                            Some(Target::Object(o as u32))
                        } else {
                            r.get("Player")
                                .and_then(|p| p.as_u64())
                                .map(|p| Target::Player(p as u32))
                        }
                    };
                    let split: Vec<(Target, i64)> = if numbers.len() == recipients.len() {
                        recipients
                            .iter()
                            .zip(numbers.iter())
                            .filter_map(|(r, n)| Some((target(r)?, n.as_i64()?)))
                            .collect()
                    } else {
                        // A default answer: no division, so the effect takes the damage
                        // in the order our pipeline offers it, as much as it can.
                        let ts: Vec<Target> = recipients.iter().filter_map(target).collect();
                        let mut left = body.get("total").and_then(|t| t.as_i64()).unwrap_or(0);
                        let mut v: Vec<(Target, i64)> = ts.iter().map(|t| (*t, 0)).collect();
                        for rec in &g.primary {
                            if let EvSnap::Damage {
                                target: tg, amount, ..
                            } = &rec.event
                            {
                                let tg = match tg {
                                    EntSnap::Object(o) => Target::Object(*o),
                                    EntSnap::Player(p) => Target::Player(*p as u32),
                                };
                                if let Some(x) = v.iter_mut().find(|x| x.0 == tg) {
                                    let n = left.min(i64::from(*amount));
                                    x.1 += n;
                                    left -= n;
                                }
                            }
                        }
                        v
                    };
                    out.push(Pick::Divide(split));
                }
                Some("ChooseOption") => {
                    let opts = body
                        .get("options")
                        .and_then(|v| v.as_array())
                        .cloned()
                        .unwrap_or_default();
                    // (A default or invalid answer is the first option, `Game::ask_option`.)
                    let i = ans
                        .get("Index")
                        .and_then(|i| i.as_u64())
                        .filter(|i| (*i as usize) < opts.len())
                        .unwrap_or(0);
                    if let Some(o) = opts.get(i as usize).and_then(|o| o.as_str()) {
                        out.push(Pick::Label(o.to_string()));
                    }
                }
                _ => {}
            }
        }
    }
    if ordered {
        out.extend(g.all().flat_map(|rec| shields_used(rec, t)));
        out.push(Pick::NoShield);
    }
    // What's left when a card can't be put back into its library any more: applied without
    // asking, where the reference asks.
    out.extend(
        g.steps()
            .filter(|s| s.no_return.is_some() && !s.asked)
            .filter_map(|s| s.cands.get(s.picked).and_then(|c| t.effect_of(c)))
            .filter(|e| *e != 0)
            .map(Pick::Effect),
    );
    let offered = asked.iter().map(|s| choice_at(s, t)).collect();
    (out, offered)
}

/// A choice among effects (CR 616.1): the chooser and the options, in order.
type Choice = (u32, Vec<r::EffectId>);

/// What `s` chose among, asked or not: the reference's effects that its candidates are.
fn choice_at(s: &StepSnap, t: &Translated) -> Choice {
    let mut v: Vec<r::EffectId> = s
        .cands
        .iter()
        .filter_map(|c| t.effect_of(c))
        .filter(|e| *e != 0)
        .collect();
    v.sort();
    v.dedup();
    (s.chooser as u32, v)
}

/// Whether the choices among effects that only one side offered are the same ones but for the
/// effects that would put a card back into its library (`returns`): those of the steps where
/// ours leaves such effects out (`StepSnap::no_return`), which had `left` to choose among,
/// asking (`true`) or, with one effect left, not.
fn only_returns_missing(
    left: &[(Choice, bool)],
    only_ours: &[Choice],
    only_ref: &[Choice],
    returns: impl Fn(r::EffectId) -> bool,
) -> bool {
    let sorted = |mut v: Vec<Choice>| {
        v.sort();
        v
    };
    let asked = left.iter().filter(|(_, asked)| *asked);
    let without = (only_ref.iter()).map(|(p, options)| {
        (
            *p,
            (options.iter().copied().filter(|e| !returns(*e))).collect(),
        )
    });
    !left.is_empty()
        && (only_ref.iter()).all(|(_, options)| options.iter().any(|e| returns(*e)))
        && sorted(asked.map(|(c, _)| c.clone()).collect()) == sorted(only_ours.to_vec())
        && sorted(left.iter().map(|(c, _)| c.clone()).collect()) == sorted(without.collect())
}

fn color_of(label: &str) -> Option<r::Color> {
    match label.to_lowercase().as_str() {
        "white" => Some(r::Color::White),
        "blue" => Some(r::Color::Blue),
        "black" => Some(r::Color::Black),
        "red" => Some(r::Color::Red),
        "green" => Some(r::Color::Green),
        _ => None,
    }
}

/// Several instances of one static ability of one object (modular 1 twice), by the first of
/// them: as many effects of the reference, but one option of ours, as nothing tells them apart
/// (register `questions-only-for-a-choice`).
struct Instances(BTreeMap<r::EffectId, r::EffectId>);

impl Instances {
    fn of(effects: &[r::Effect]) -> Self {
        let mut first = BTreeMap::new();
        for (i, e) in effects.iter().enumerate() {
            let same = |x: &&r::Effect| {
                r::Effect {
                    id: e.id,
                    ..(*x).clone()
                } == *e
            };
            if matches!(e.origin, r::Origin::Static { .. }) {
                if let Some(x) = effects[..i].iter().find(same) {
                    first.insert(e.id, x.id);
                }
            }
        }
        Instances(first)
    }

    fn first(&self, e: r::EffectId) -> r::EffectId {
        self.0.get(&e).copied().unwrap_or(e)
    }

    /// Whether a choice among these effects is one among instances of one ability only.
    fn only(&self, options: &[r::EffectId]) -> bool {
        let first = options.first().map(|e| self.first(*e));
        options.len() > 1 && options.iter().all(|e| Some(self.first(*e)) == first)
    }

    /// The choice, with each ability once.
    fn each_once(&self, (p, options): &Choice) -> Choice {
        let mut options: Vec<_> = options.iter().map(|e| self.first(*e)).collect();
        options.sort();
        options.dedup();
        (*p, options)
    }

    /// The choices offered, with each ability once, in a fixed order.
    fn options(&self, offered: &[Choice]) -> Vec<Choice> {
        let mut v: Vec<Choice> = offered
            .iter()
            .filter(|(_, options)| !self.only(options))
            .map(|c| self.each_once(c))
            .collect();
        v.sort();
        v
    }
}

/// The effects a decision of the reference among them offers (CR 616.1).
fn effects_offered(d: &r::Decision) -> Vec<r::EffectId> {
    d.options
        .iter()
        .filter_map(|o| match o {
            OptionValue::Effect(e) => Some(*e),
            _ => None,
        })
        .collect()
}

/// The answer to `d` from the first unused compatible pick.
fn answer_for(
    d: &r::Decision,
    pool: &[Pick],
    used: &mut [bool],
    instances: &Instances,
) -> Option<Answer> {
    if d.kind == DecisionKind::ApplyEffect && instances.only(&effects_offered(d)) {
        // (No question of ours.)
        return Some(Answer::Index(0));
    }
    for (i, p) in pool.iter().enumerate() {
        if used[i] {
            continue;
        }
        let a = match (&d.kind, p) {
            (DecisionKind::ApplyEffect, Pick::Effect(e)) => effects_offered(d)
                .into_iter()
                .find(|x| instances.first(*x) == instances.first(*e))
                .map(|x| Answer::Value(OptionValue::Effect(x))),
            (DecisionKind::Optional, Pick::Optional(b, who) | Pick::YesNo(b, who))
                if *who == d.chooser =>
            {
                Some(Answer::Value(if *b {
                    OptionValue::Yes
                } else {
                    OptionValue::No
                }))
            }
            (DecisionKind::CopyChoice, Pick::Objects { chosen, .. }) if chosen.len() == 1 => {
                let v = OptionValue::Object(chosen[0]);
                d.options.contains(&v).then_some(Answer::Value(v))
            }
            (DecisionKind::CopyChoice, Pick::Optional(false, _)) => {
                Some(Answer::Value(OptionValue::No))
            }
            (DecisionKind::CopyChoice, Pick::Objects { chosen, .. }) if chosen.is_empty() => {
                Some(Answer::Value(OptionValue::No))
            }
            (DecisionKind::ShieldAmount, Pick::Divide(split)) if d.rule == "614.9" => {
                // The amount ours redirected from the damage to that recipient. (Not used
                // up: it answers each event's amount.)
                let about = serde_json::from_str::<serde_json::Value>(&d.about).ok();
                let recipient = about.as_ref().and_then(|v| v.get("recipient"));
                let who = recipient.and_then(|r| {
                    r.get("object")
                        .and_then(|o| o.as_u64())
                        .map(|o| Target::Object(o as u32))
                        .or_else(|| {
                            r.get("player")
                                .and_then(|p| p.as_u64())
                                .map(|p| Target::Player(p as u32))
                        })
                });
                let n = split
                    .iter()
                    .find(|(t, _)| Some(*t) == who)
                    .map_or(0, |(_, n)| *n);
                let v = OptionValue::Amount(n);
                if d.options.contains(&v) {
                    return Some(Answer::Value(v));
                }
                continue;
            }
            // (The most is the first option.)
            (DecisionKind::ShieldAmount, Pick::Shield { source, to }) => {
                let about = serde_json::from_str::<Event>(&d.about).ok();
                about
                    .is_some_and(|e| {
                        matches!(e, Event::Damage { source: s, recipient, .. }
                            if (s, recipient) == (*source, *to))
                    })
                    .then_some(Answer::Index(0))
            }
            // (The least is the last option. Not used up: it answers each event's amount.)
            (DecisionKind::ShieldAmount, Pick::NoShield) => {
                return Some(Answer::Index(d.options.len() - 1));
            }
            (DecisionKind::ChooseObjects, Pick::Objects { chosen, .. })
                if (d.min..=d.max).contains(&chosen.len()) =>
            {
                let vs: Vec<OptionValue> = chosen.iter().map(|o| OptionValue::Object(*o)).collect();
                vs.iter()
                    .all(|v| d.options.contains(v))
                    .then_some(Answer::Values(vs))
            }
            (DecisionKind::EnterChoice, Pick::Label(l)) => color_of(l)
                .map(OptionValue::Color)
                .into_iter()
                .chain(std::iter::once(OptionValue::Label(l.clone())))
                .find(|v| d.options.contains(v))
                .map(Answer::Value),
            (DecisionKind::EnterChoice, Pick::Players(ps)) if ps.len() == 1 => {
                let v = OptionValue::Player(ps[0]);
                d.options.contains(&v).then_some(Answer::Value(v))
            }
            (
                DecisionKind::CounterPart,
                Pick::Part {
                    kind,
                    player,
                    chooser,
                },
            ) if *chooser == d.chooser => {
                let about = serde_json::from_str::<Event>(&d.about).ok();
                let v = OptionValue::Player(*player);
                let theirs = matches!(about, Some(Event::PutCounters { counter, .. })
                    if counter == *kind);
                (theirs && d.options.contains(&v)).then_some(Answer::Value(v))
            }
            (DecisionKind::ChooseTarget, Pick::Targets(ts)) if ts.len() == 1 => {
                let v = OptionValue::Target(ts[0]);
                d.options.contains(&v).then_some(Answer::Value(v))
            }
            _ => None,
        };
        if let Some(a) = a {
            used[i] = true;
            return Some(a);
        }
    }
    None
}

/// Runs the reference with our choices, matching each of its decisions to one of ours.
fn replay(input: &mut r::Input, pool: &[Pick], instances: &Instances) -> r::Outcome {
    let mut answers: Vec<Answer> = Vec::new();
    // Each run fixes at least one more of the reference's decisions in order (the answers
    // are positional; a run on the defaults may ask in another order), so a group with
    // many decisions (a Clone entering with 35 Essence of the Wild copy effects to order)
    // needs as many runs.
    let mut runs = 0;
    let mut limit = 12;
    while runs < limit {
        runs += 1;
        input.policy = r::Policy::Scripted(answers.clone());
        let out = r::run(input);
        limit = limit.max((out.decisions.len() + 4).min(512));
        let mut used = vec![false; pool.len()];
        let mut next: Vec<Answer> = Vec::new();
        for d in &out.decisions {
            match answer_for(d, pool, &mut used, instances) {
                Some(a) => next.push(a),
                None => next.push(Answer::Index(d.chosen.first().copied().unwrap_or(0))),
            }
        }
        if next == answers {
            return out;
        }
        answers = next;
    }
    input.policy = r::Policy::Scripted(answers);
    r::run(input)
}

fn multiset_diff<T: Clone + PartialEq>(a: &[T], b: &[T]) -> (Vec<T>, Vec<T>) {
    let mut only_a = Vec::new();
    let mut rest: Vec<Option<&T>> = b.iter().map(Some).collect();
    for x in a {
        match rest.iter().position(|y| *y == Some(x)) {
            Some(i) => rest[i] = None,
            None => only_a.push(x.clone()),
        }
    }
    (only_a, rest.into_iter().flatten().cloned().collect())
}

/// Our end state: life and counters per player, and the permanents (name, controller,
/// tapped, counters).
fn end_state_ours(after: &Record) -> (Vec<(u32, i64)>, Vec<String>) {
    let life = after
        .state
        .players
        .iter()
        .map(|p| (p.id as u32, p.life as i64))
        .collect();
    let mut perms: Vec<String> = after
        .state
        .objects
        .iter()
        .filter(|o| o.zone == "battlefield")
        .map(|o| {
            format!(
                "{} P{} {}{:?}",
                o.name,
                o.controller,
                if o.tapped { "tapped " } else { "" },
                o.counters
            )
        })
        .collect();
    perms.sort();
    (life, perms)
}

fn end_state_theirs(s: &r::GameState) -> (Vec<(u32, i64)>, Vec<String>) {
    let life = s.players.iter().map(|p| (p.id, p.life)).collect();
    let mut perms: Vec<String> = s
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield)
        .map(|o| {
            format!(
                "{} P{} {}{:?}",
                o.chars.name,
                o.controller_or_owner(),
                if o.tapped { "tapped " } else { "" },
                o.counters
            )
        })
        .collect();
    perms.sort();
    (life, perms)
}

/// The logged definition of one of our candidates (a static ability, an entering
/// object's own, a resolved effect).
fn definition_of(g: &Group, cand: &CandSnap) -> Option<serde_json::Value> {
    if cand.def.is_some() {
        return cand.def.clone();
    }
    let mut it = cand.key.split(':');
    match (it.next(), it.next(), it.next()) {
        (Some("static"), Some(o), Some(u)) => {
            let (o, u): (u32, u64) = (o.parse().ok()?, u.parse().ok()?);
            g.all()
                .flat_map(|r| r.statics.iter())
                .find(|s| s.source == o && s.uid == u)
                .map(|s| s.def.clone())
                .or_else(|| {
                    g.all()
                        .filter_map(|r| r.entering.as_ref())
                        .flat_map(|e| e.repls.iter())
                        .find(|x| x.uid == u)
                        .map(|x| x.def.clone())
                })
                .or_else(|| Some(serde_json::json!({ "text": cand.text })))
        }
        (Some("instance"), Some(i), _) => {
            let i: u32 = i.parse().ok()?;
            g.all()
                .flat_map(|r| r.instances.iter())
                .find(|x| x.id == i)
                .map(|x| x.def.clone())
        }
        _ => Some(serde_json::json!({ "key": cand.key, "text": cand.text })),
    }
}

/// The objects whose destruction (the result of an event of the group, or of what was done
/// instead of one: umbra armor's "destroy this Aura") became a zone change that follows from
/// it in the group: the zone change stands for it.
fn superseded(g: &Group) -> Vec<u32> {
    g.all()
        .flat_map(|r| r.results.iter())
        .filter_map(|e| match e {
            EvSnap::Destroy { obj, .. } => Some(*obj),
            _ => None,
        })
        .filter(|o| {
            g.later.iter().any(|r| {
                matches!(&r.event, EvSnap::Move { obj, from, .. } if obj == o && from == "battlefield")
            })
        })
        .collect()
}

/// Compares one group. `after`: our game after the batch and what followed from it.
pub fn compare(g: &Group, after: Option<&Record>) -> Comparison {
    // Objects our engine made of the events' objects (CR 400.7), named back as those; not
    // an object the reference already knows under its own id (one that moved before the
    // group's events, such as a card that died and returns).
    let renamed = after.map(|a| a.renamed.as_slice()).unwrap_or_default();
    let objects = g.objects(renamed);
    let known: Vec<u32> = objects.iter().map(|o| o.id).collect();
    // (An object two of the events' objects became — a creature that died and the card
    // returned from the graveyard — is named as the latest of them, the one it came from.)
    let mut back: BTreeMap<u32, u32> = BTreeMap::new();
    for (o, n) in renamed {
        if !known.contains(n) {
            let e = back.entry(*n).or_insert(*o);
            *e = (*e).max(*o);
        }
    }
    let mut c = Comparison {
        label: g.label.clone(),
        status: Status::Trivial,
        cards: vec![],
        our_applied: g
            .steps()
            .filter(|s| !s.declined)
            .filter_map(|s| s.cands.get(s.picked).map(|c| c.text.clone()))
            .collect(),
        ref_applied: vec![],
        ours: vec![],
        theirs: vec![],
        input: None,
        reading: None,
        untranslated: None,
        left_out: vec![],
    };
    let mut t = match translate::translate(g, &objects) {
        Ok(t) => t,
        Err(e) => {
            c.status = Status::Skipped(e);
            return c;
        }
    };
    c.cards = t.cards.clone();
    c.left_out = t.left_out.clone();
    // Every effect our pipeline offered must be one the reference has.
    for s in g.steps() {
        for cand in &s.cands {
            if t.effect_of(cand).is_none() {
                let src = cand
                    .source
                    .and_then(|id| {
                        g.all()
                            .flat_map(|r| r.state.objects.iter())
                            .find(|o| o.id == id)
                            .map(|o| o.name.clone())
                    })
                    .unwrap_or_else(|| "(no source)".into());
                // A corpus card's effect whose source wasn't that permanent when the
                // group's first event was proposed: it entered (or became a copy) during
                // the event, which the reference's input can't express.
                let was = cand.source.and_then(|id| {
                    g.primary[0]
                        .state
                        .objects
                        .iter()
                        .find(|o| o.id == id)
                        .map(|o| (o.name.clone(), o.zone.clone()))
                });
                // (The log's states have the source of every effect there was: one in none
                // of them entered since.)
                let in_no_state = cand
                    .source
                    .is_some_and(|id| !g.all().any(|r| r.state.objects.iter().any(|o| o.id == id)));
                if in_no_state
                    || crate::corpus::is_corpus(&src)
                        && was
                            .as_ref()
                            .is_none_or(|(n, z)| *n != src || z != "battlefield")
                {
                    c.status = Status::Skipped(
                        "an effect of a permanent that entered or became a copy during the event"
                            .into(),
                    );
                    return c;
                }
                if std::env::var_os("MTG_REPLACE_COMPARE_DEBUG").is_some() {
                    eprintln!(
                        "untranslated {} {:?} / keymap {:?}",
                        g.label, cand, t.keymap
                    );
                }
                c.status = Status::Skipped(format!("untranslated effect: {src}"));
                c.untranslated = definition_of(g, cand);
                return c;
            }
        }
    }
    // A destruction: our pipeline replaces the destruction (regeneration, shield counters,
    // CR 701.19, 122.1c) apart from the zone change it becomes, which follows from it (the
    // destruction is a batch of its own, its moves what follows): the reference has both
    // as one zone change. In a log without that (no game afterwards), only the former is
    // compared.
    if matches!(g.primary[0].event, EvSnap::Destroy { .. }) && after.is_none() {
        t.input
            .effects
            .retain(|e| matches!(e.action, r::Action::Regenerate));
        if t.input.effects.is_empty() && g.steps().next().is_none() {
            c.status = Status::Skipped("destruction (compared as its zone change)".into());
            return c;
        }
    }
    let (mut pool, offered) = picks(g, &t);
    for p in pool.iter_mut() {
        if let Pick::Objects { chosen, offered } = p {
            for o in chosen.iter_mut().chain(offered) {
                *o = back.get(o).copied().unwrap_or(*o);
            }
        }
    }
    let instances = Instances::of(&t.input.effects);
    let out = replay(&mut t.input, &pool, &instances);
    // A life payment the reference makes: our engine replaces paying life outside the
    // pipeline (Ashiok, Wicked Manipulator), so an effect on it must be one the corpus has.
    let pays = out
        .groups
        .iter()
        .flatten()
        .any(|e| matches!(e, Event::PayLife { .. }));
    if pays {
        let on_paying = g
            .all()
            .flat_map(|r| r.statics.iter())
            .find(|st| {
                !crate::corpus::is_corpus(&st.source_name) && st.def.to_string().contains("PayLife")
            })
            .map(|st| st.source_name.clone())
            .or_else(|| {
                g.all()
                    .flat_map(|r| r.customs.iter())
                    .find(|c| {
                        c.name.contains("pay life")
                            && c.name
                                != mtg_engine::kw::pay_life_exile_instead::PAY_LIFE_EXILE_INSTEAD
                    })
                    .map(|c| c.source_name.clone())
            });
        if let Some(name) = on_paying {
            c.status = Status::Skipped(format!("untranslated effect: {name} (on paying life)"));
            return c;
        }
    }
    c.ref_applied = out
        .applications
        .iter()
        .map(|a| {
            let name = t
                .input
                .effects
                .iter()
                .find(|e| e.id == a.effect)
                .map_or("?", |e| e.name.as_str());
            format!("{name} [{}] {}", a.rule, a.result)
        })
        .collect();
    // Events. (A destruction that became a zone change is that zone change.)
    let gone = superseded(g);
    let kept = |e: &EvSnap| !matches!(e, EvSnap::Destroy { obj, .. } if gone.contains(obj));
    let mut ours_v: Vec<N> = Vec::new();
    for rec in g.all() {
        for e in rec.results.iter().filter(|e| kept(e)) {
            ours_v.extend(ours(e, rec));
        }
        let gone = nested_superseded(rec);
        for n in &rec.nested {
            for e in n.results.iter().filter(|e| !destroyed_in(e, &gone)) {
                ours_v.extend(ours(e, rec));
            }
        }
        ours_v.extend(rec.won.iter().map(|p| N::WinGame { player: *p as u32 }));
        // (A player's win ends the game for the others: not a loss of their own.)
        if rec.won.is_empty() {
            ours_v.extend(rec.lost.iter().map(|p| N::LoseGame { player: *p as u32 }));
        }
    }
    let theirs_v: Vec<N> = out
        .groups
        .iter()
        .flatten()
        .filter_map(|e| theirs(e, &t.input.state))
        .collect();
    let ours_v: Vec<N> = fold_counters_put_with_a_move(merge_entering_counters(
        ours_v
            .into_iter()
            .map(|n| back_to_original(n, &back))
            .collect(),
    ));
    // Life a "can't gain/lose life" effect stops: our pipeline passes the event on and
    // the life total doesn't change as it's performed (CR 119.7, 119.8); the reference
    // stops the event. Not an event of ours either (the life totals afterwards are
    // compared all the same).
    let life_cant = |gain: bool, p: u32| {
        t.input.restrictions.iter().any(|r| {
            let rel = match (&r.pattern, gain) {
                (r::Pattern::GainLife { player }, true) => player,
                (r::Pattern::LoseLife { player, .. }, false) => player,
                _ => return false,
            };
            match rel {
                r::PlayerRel::Any => true,
                r::PlayerRel::You => p == r.controller,
                r::PlayerRel::Opponent => p != r.controller,
                r::PlayerRel::Is(q) => p == *q,
            }
        })
    };
    // A permanent entering that a "can't enter" effect stops (CR 614.17d): our pipeline's
    // output is the entering as replaced, which our engine then checks against those
    // effects and doesn't perform (the permanent spell goes to its owner's graveyard, CR
    // 608.3e, which the reference doesn't model); the reference stops it as a restriction.
    // Where the reference stopped it and it isn't on the battlefield in our game afterwards,
    // our entering didn't happen either.
    let on_bf_after = |o: u32| -> bool {
        let Some(a) = after else { return true };
        a.renamed
            .iter()
            .filter(|(from, _)| *from == o)
            .map(|(_, n)| *n)
            .chain(std::iter::once(o))
            .any(|id| {
                a.state
                    .objects
                    .iter()
                    .any(|x| x.id == id && x.zone == "battlefield")
            })
    };
    let refused: Vec<u32> = out
        .ignored
        .iter()
        .filter(|i| i.reason.contains("restriction"))
        .filter_map(|i| match &i.event {
            Event::ZoneChange(z) if z.to == Zone::Battlefield && !on_bf_after(z.object) => {
                Some(z.object)
            }
            _ => None,
        })
        .collect();
    let entering_refused = |n: &N| matches!(n, N::Move { obj, to, .. } if to == "battlefield" && refused.contains(obj));
    let ours_v: Vec<N> = ours_v
        .into_iter()
        .filter(|n| match n {
            N::GainLife { player, .. } => !life_cant(true, *player),
            N::LoseLife { player, .. } => !life_cant(false, *player),
            _ => !entering_refused(n),
        })
        .collect();
    c.ours = ours_v.clone();
    c.theirs = theirs_v.clone();
    // (A zone change of an object that isn't where it moves from, or another rule of the
    // game changing the event — an Aura that can't be attached stays where it is — is no
    // replacement effect's doing.)
    if g.steps().next().is_none()
        && out.applications.is_empty()
        && !out.ignored.iter().any(|i| i.reason.contains("restriction"))
    {
        c.status = Status::Trivial;
        return c;
    }
    let mut findings = Vec::new();
    // The simultaneous groups of each side, when they were compared.
    let mut grouping: Option<Grouping> = None;
    let (only_ours, only_theirs) = multiset_diff(&ours_v, &theirs_v);
    if !only_ours.is_empty() || !only_theirs.is_empty() {
        findings.push(Finding {
            kind: "events".into(),
            detail: format!("only ours: {only_ours:?}; only reference: {only_theirs:?}"),
        });
    }
    // Simultaneity: what our engine performs as the batch (the primary records' results)
    // against the reference's first group, for the events that aren't results of others
    // (damage results, which ours performs after the damage, CR 120.4c).
    if findings.is_empty() {
        let main = |n: &N| {
            matches!(
                n,
                N::Move { .. } | N::TokenEnters { .. } | N::Damage { .. } | N::Draw { .. }
            )
        };
        // Ours, in the order they happen: what the replacements did as they applied (nested
        // pipeline calls), the payments and sacrifices made before the batch's events, the
        // batch's events, then what followed.
        let mut replacing: Vec<Simultaneous> = Vec::new();
        for (i, rec) in g.primary.iter().enumerate() {
            let mut last: Option<u64> = None;
            let gone = nested_superseded(rec);
            for n in &rec.nested {
                let ns: Vec<N> = n
                    .results
                    .iter()
                    .filter(|e| !destroyed_in(e, &gone))
                    .filter_map(|e| ours(e, rec))
                    .collect();
                match replacing.last_mut() {
                    Some(x) if n.batch.is_some() && n.batch == last => x.events.extend(ns),
                    _ => replacing.push(Simultaneous {
                        instead_of: Some(i),
                        first: replaced_first(&rec.event),
                        events: ns,
                    }),
                }
                last = n.batch;
            }
        }
        // The step each record belongs to: the primary batch's (which the zone changes
        // destructions become, and the others of a check of state-based actions, join) or its
        // own batch's. What was done instead of one of a batch's events once the others had
        // happened (`Record::instead_of`: Kalitas's Zombie) is part of that batch's.
        #[derive(Clone, Copy, PartialEq)]
        enum Step {
            Primary,
            Batch(u64),
            Alone(u64),
        }
        let step_moves = translate::step_moves(g);
        let mut steps: BTreeMap<u64, Step> =
            g.primary.iter().map(|r| (r.seq, Step::Primary)).collect();
        for r in &g.later {
            let instead_of = r.instead_of.and_then(|seq| steps.get(&seq).copied());
            let step = instead_of.unwrap_or(match r.batch {
                Some(_) if r.batch == step_moves => Step::Primary,
                Some(b) => Step::Batch(b),
                None => Step::Alone(r.seq),
            });
            steps.insert(r.seq, step);
        }
        // The steps after the primary one (`first`: its own events), each as that one: what
        // its replacements did as they applied (nested pipeline calls, by the batch each
        // belongs to), then its own events. Another step's event in between splits a step in
        // two, unless it's one not compared here (life gained as a result of the damage,
        // CR 120.3f, which ours performs before what's done instead of other damage).
        struct Batch {
            step: Step,
            nested: Vec<Simultaneous>,
            own: Vec<N>,
        }
        let later_groups = |pre: bool, first: Option<Vec<N>>| {
            let mut batches: Vec<Batch> = Vec::from_iter(first.map(|own| Batch {
                step: Step::Primary,
                nested: vec![],
                own,
            }));
            for (i, rec) in g.later.iter().enumerate().filter(|(_, r)| r.pre == pre) {
                let mut nested: Vec<Simultaneous> = Vec::new();
                let mut last: Option<u64> = None;
                for n in &rec.nested {
                    let ns: Vec<N> = n.results.iter().filter_map(|e| ours(e, rec)).collect();
                    match nested.last_mut() {
                        Some(x) if n.batch.is_some() && n.batch == last => x.events.extend(ns),
                        _ => nested.push(Simultaneous {
                            instead_of: Some(g.primary.len() + i),
                            first: replaced_first(&rec.event),
                            events: ns,
                        }),
                    }
                    last = n.batch;
                }
                let results = rec.results.iter().filter(|e| kept(e));
                let own: Vec<N> = results.filter_map(|e| ours(e, rec)).collect();
                if !nested.iter().flat_map(|x| &x.events).chain(&own).any(main) {
                    continue;
                }
                let step = steps[&rec.seq];
                match batches.last_mut() {
                    Some(b) if b.step == step => {
                        b.nested.extend(nested);
                        b.own.extend(own);
                    }
                    _ => batches.push(Batch { step, nested, own }),
                }
            }
            let mut out: Vec<Simultaneous> = Vec::new();
            for b in batches {
                out.extend(b.nested);
                out.push(Simultaneous {
                    instead_of: None,
                    first: false,
                    events: b.own,
                });
            }
            out
        };
        let paid = later_groups(true, None);
        let primary: Vec<N> = g
            .primary
            .iter()
            .flat_map(|rec| {
                rec.results
                    .iter()
                    .filter(|e| kept(e))
                    .filter_map(move |e| ours(e, rec))
            })
            .collect();
        let own = later_groups(false, Some(primary));
        // A group's events as they're compared, in an order of their own. (Counters are
        // compared with the events: ours puts a permanent's own as it enters, after the
        // zone change.)
        let comparable = |v: Vec<N>| -> Vec<N> {
            let mut v: Vec<N> = v
                .into_iter()
                .filter(|n| main(n))
                .map(|n| match n {
                    N::Move {
                        obj,
                        to,
                        tapped,
                        controller,
                        copy_of,
                        back,
                        ..
                    } => N::Move {
                        obj,
                        to,
                        tapped,
                        counters: vec![],
                        controller,
                        copy_of,
                        back,
                    },
                    N::TokenEnters {
                        controller, tapped, ..
                    } => N::TokenEnters {
                        controller,
                        tapped,
                        counters: vec![],
                        obj: 0,
                    },
                    other => other,
                })
                .collect();
            v.sort();
            v
        };
        let sequence = |parts: [&[Simultaneous]; 3]| -> Vec<Simultaneous> {
            parts
                .into_iter()
                .flatten()
                .map(|g| Simultaneous {
                    instead_of: g.instead_of,
                    first: g.first,
                    events: comparable(
                        g.events
                            .iter()
                            .cloned()
                            .map(|n| back_to_original(n, &back))
                            .filter(|n| !entering_refused(n))
                            .collect(),
                    ),
                })
                .filter(|g| !g.events.is_empty())
                .collect()
        };
        let theirs_seq: Vec<Vec<N>> = out
            .groups
            .iter()
            .map(|grp| {
                comparable(
                    grp.iter()
                        .filter_map(|e| theirs(e, &t.input.state))
                        .collect(),
                )
            })
            .filter(|v| !v.is_empty())
            .collect();
        let ours_seq = sequence([&replacing, &paid, &own]);
        let ours_events: Vec<&Vec<N>> = ours_seq.iter().map(|g| &g.events).collect();
        if !ours_events.iter().copied().eq(&theirs_seq) {
            findings.push(Finding {
                kind: "grouping".into(),
                detail: format!(
                    "simultaneous groups in order: ours {ours_events:?}, reference {theirs_seq:?}"
                ),
            });
        }
        grouping = Some(Grouping {
            ours: ours_seq,
            theirs: theirs_seq,
        });
    }
    // Decisions among effects (CR 616.1): chooser and options.
    let ref_offered: Vec<Choice> = out
        .decisions
        .iter()
        .filter(|d| d.kind == DecisionKind::ApplyEffect)
        .map(|d| (d.chooser, effects_offered(d)))
        .collect();
    let ref_offered = instances.options(&ref_offered);
    let our_offered = instances.options(&offered);
    if our_offered != ref_offered {
        findings.push(Finding {
            kind: "decision".into(),
            detail: format!(
                "choices among effects (chooser, options): ours {our_offered:?}, reference {ref_offered:?}"
            ),
        });
    }
    // Other decisions the reference offered that we have no answer for, and choices of
    // objects that offered others than ours did.
    let mut used = vec![false; pool.len()];
    for d in &out.decisions {
        let before = used.clone();
        let answer = answer_for(d, &pool, &mut used, &instances);
        let answered = (0..pool.len()).find(|i| used[*i] && !before[*i]);
        if let Some(Pick::Objects { offered, .. }) = answered.map(|i| &pool[i]) {
            let ours: BTreeSet<u32> = offered.iter().copied().collect();
            let theirs: BTreeSet<u32> = d
                .options
                .iter()
                .filter_map(|o| match o {
                    OptionValue::Object(o) => Some(*o),
                    _ => None,
                })
                .collect();
            if ours != theirs {
                findings.push(Finding {
                    kind: "decision".into(),
                    detail: format!(
                        "objects offered to P{} ({:?}, {}): only ours {:?}, only reference {:?}",
                        d.chooser,
                        d.kind,
                        d.rule,
                        ours.difference(&theirs).collect::<Vec<_>>(),
                        theirs.difference(&ours).collect::<Vec<_>>()
                    ),
                });
            }
        }
        if answer.is_none() && d.kind != DecisionKind::ApplyEffect {
            findings.push(Finding {
                kind: "decision".into(),
                detail: format!(
                    "reference only: P{} {:?} ({}) options {:?}",
                    d.chooser, d.kind, d.rule, d.options
                ),
            });
        }
    }
    for (i, p) in pool.iter().enumerate() {
        if !used[i]
            && !matches!(
                p,
                Pick::Effect(..)
                    | Pick::Targets(_)
                    | Pick::Shield { .. }
                    | Pick::NoShield
                    | Pick::Divide(_)
            )
        {
            findings.push(Finding {
                kind: "decision".into(),
                detail: format!("ours only: {p:?}"),
            });
        }
    }
    // The game afterwards.
    if let Some(a) = after {
        let (ol, op) = end_state_ours(a);
        let (tl, tp) = end_state_theirs(&out.state);
        let ol: BTreeMap<u32, i64> = ol.into_iter().collect();
        let tl: BTreeMap<u32, i64> = tl.into_iter().collect();
        if ol != tl {
            findings.push(Finding {
                kind: "end state".into(),
                detail: format!("life: ours {ol:?}, reference {tl:?}"),
            });
        }
        let _ = (op, tp);
        // The permanents that were there before and still are, where either side changed
        // them: tapped, damage marked (CR 120.3e), counters (put, and removed by a shield
        // counter's effect, CR 122.1c).
        for o in &t.input.state.objects {
            if o.zone != Zone::Battlefield {
                continue;
            }
            let Some(th) = out.state.obj(o.id).filter(|x| x.zone == Zone::Battlefield) else {
                continue;
            };
            let Some(ou) = a
                .state
                .objects
                .iter()
                .find(|x| x.id == o.id && x.zone == "battlefield")
            else {
                continue;
            };
            let counters = |m: &BTreeMap<String, u32>| -> BTreeMap<String, u32> {
                m.iter()
                    .filter(|(_, n)| **n > 0)
                    .map(|(k, n)| (k.clone(), *n))
                    .collect()
            };
            let before = (o.tapped, o.damage, counters(&o.counters));
            let ours_now = (ou.tapped, ou.damage, counters(&ou.counters));
            let theirs_now = (th.tapped, th.damage, counters(&th.counters));
            if (ours_now != before || theirs_now != before) && ours_now != theirs_now {
                findings.push(Finding {
                    kind: "end state".into(),
                    detail: format!(
                        "#{} {} (tapped, damage, counters): before {before:?}, ours {ours_now:?}, reference {theirs_now:?}",
                        o.id, o.chars.name
                    ),
                });
            }
        }
    }
    c.input = Some(t.input.clone());
    if !findings.is_empty() {
        let taken_spells: Vec<(u32, u32)> = g
            .all()
            .flat_map(|r| r.state.objects.iter())
            .filter(|o| o.taken)
            .map(|o| (o.id, o.controller as u32))
            .collect();
        let replaced_entries: Vec<u32> = (out.applications.iter())
            .filter(|a| a.result == "replaced")
            .filter(|a| {
                (t.input.effects.iter().filter(|e| e.id == a.effect)).any(|e| {
                    matches!(
                        e.origin,
                        r::Origin::Static {
                            self_only: true,
                            ..
                        }
                    )
                })
            })
            .filter_map(|a| match &a.event {
                Event::ZoneChange(z) if z.to == Zone::Battlefield => {
                    Some(object_id(z, &t.input.state))
                }
                _ => None,
            })
            .collect();
        c.reading = registered_reading(&Differences {
            replaced_entries: &replaced_entries,
            taken_spells: &taken_spells,
            return_to_library_not_offered: {
                let steps: Vec<&StepSnap> = g.steps().filter(|s| s.no_return.is_some()).collect();
                let left: Vec<(Choice, bool)> = (steps.iter())
                    .map(|s| (instances.each_once(&choice_at(s, &t)), s.asked))
                    .collect();
                let (only_ours, only_ref) = multiset_diff(&our_offered, &ref_offered);
                let returns = |e: r::EffectId| {
                    (t.input.effects.iter().filter(|x| x.id == e)).any(|x| {
                        matches!(
                            x.action,
                            r::Action::ChangeDestination {
                                to: Zone::Library,
                                ..
                            }
                        )
                    })
                };
                steps
                    .first()
                    .filter(|_| only_returns_missing(&left, &only_ours, &only_ref, returns))
                    .and_then(|s| s.no_return)
            },
            findings: &findings,
            ours: &ours_v,
            theirs: &theirs_v,
            ref_applied: &c.ref_applied,
            groups: grouping.as_ref(),
            counted_before_the_cost: counted_before_the_cost(
                &out.applications,
                &t.input,
                &(g.steps().filter(|s| !s.declined))
                    .filter_map(|s| t.effect_of(s.cands.get(s.picked)?))
                    .collect::<Vec<_>>(),
                &ours_v,
            ),
        });
    }
    c.status = if findings.is_empty() {
        Status::Agree
    } else {
        Status::Disagree(findings)
    };
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mv(obj: u32, to: &str) -> N {
        N::Move {
            obj,
            to: to.into(),
            tapped: false,
            counters: vec![],
            controller: None,
            copy_of: None,
            back: false,
        }
    }

    fn token() -> N {
        N::TokenEnters {
            controller: 0,
            tapped: false,
            counters: vec![],
            obj: 0,
        }
    }

    fn sorted(mut v: Vec<N>) -> Vec<N> {
        v.sort();
        v
    }

    /// A group of the events of an instruction of the effect that replaced event `e`.
    fn instead(e: usize, events: Vec<N>) -> Simultaneous {
        Simultaneous {
            instead_of: Some(e),
            first: false,
            events: sorted(events),
        }
    }

    /// The same for a loss of the game.
    fn first(e: usize, events: Vec<N>) -> Simultaneous {
        Simultaneous {
            first: true,
            ..instead(e, events)
        }
    }

    /// A group of the step's own events, or of what followed it.
    fn own(events: Vec<N>) -> Simultaneous {
        Simultaneous {
            instead_of: None,
            first: false,
            events: sorted(events),
        }
    }

    /// The reference's one group with all of `ours`.
    fn one(ours: &[Simultaneous]) -> Vec<N> {
        sorted(ours.iter().flat_map(|g| g.events.clone()).collect())
    }

    #[test]
    fn a_grouping_reading_labels_only_its_own_shape() {
        use GroupingShape::*;
        // Two Lich's Mirrors: each shuffle as it applies, before the deaths of the check, and
        // one step in the reference.
        let mirrors = [
            first(0, vec![mv(61, "library"), mv(62, "library")]),
            first(1, vec![mv(64, "library")]),
            own(vec![mv(60, "graveyard"), mv(63, "graveyard")]),
        ];
        let mirrors_ref = [one(&mirrors)];
        assert!(OneStep.matches(&mirrors, &mirrors_ref));
        // (With every event of the step replaced, too.)
        assert!(OneStep.matches(&mirrors[..2], &[one(&mirrors[..2])]));
        // A cost paid before the step on both sides, and a draw after it, stay apart.
        let cost = own(vec![mv(7, "graveyard")]);
        let draw = own(vec![mv(8, "hand")]);
        let around = [&[cost.clone()], &mirrors[..], &[draw.clone()]].concat();
        let around_ref = [
            cost.events.clone(),
            mirrors_ref[0].clone(),
            draw.events.clone(),
        ];
        assert!(OneStep.matches(&around, &around_ref));
        // Kalitas's exile and token, "destroy this Aura instead", or what replaces damage
        // happen with the events they were offered with: not that reading.
        let kalitas = [
            instead(0, vec![mv(61, "exile")]),
            instead(0, vec![token()]),
            own(vec![mv(60, "graveyard"), mv(63, "graveyard")]),
        ];
        assert!(!OneStep.matches(&kalitas, &[one(&kalitas)]));
        assert!(!OneStep.matches(&kalitas[1..], &[one(&kalitas[1..])]));
        let umbra = [instead(0, vec![mv(61, "graveyard")]), kalitas[2].clone()];
        assert!(!OneStep.matches(&umbra, &[one(&umbra)]));
        // Nor are tokens, or a card, entering before the step's other events, which could see
        // them then.
        let tokens = [first(0, vec![token()]), kalitas[2].clone()];
        assert!(!OneStep.matches(&tokens, &[one(&tokens)]));
        let returned = [first(0, vec![mv(2, "battlefield")]), kalitas[2].clone()];
        assert!(!OneStep.matches(&returned, &[one(&returned)]));
        // What's sacrificed for Heart of Yavimaya apart from what's devoured for a creature
        // entering with it: not that reading either.
        let forest = instead(0, vec![mv(1, "graveyard")]);
        let devoured = own(vec![mv(4, "graveyard")]);
        let costs = [
            forest,
            devoured,
            own(vec![mv(2, "battlefield"), mv(3, "battlefield")]),
        ];
        assert!(!OneStep.matches(&costs, &[one(&costs[..2]), one(&costs[2..])]));
        // What one instruction does split apart ("shuffle your hand, your graveyard, and all
        // permanents you own into your library"): not that reading.
        let shuffled = [
            first(0, vec![mv(2, "library")]),
            first(0, vec![mv(3, "library")]),
        ];
        assert!(!OneStep.matches(&shuffled, &[one(&shuffled)]));
        let then = [&shuffled[..], &[kalitas[2].clone()]].concat();
        assert!(!OneStep.matches(&then, &[one(&then)]));
        // Nor "put one into your hand and the rest into your graveyard" done as two moves
        // (Underrealm Lich; register `dig-chosen-then-rest-separate-moves`).
        let lich = [
            instead(0, vec![mv(1, "hand")]),
            instead(0, vec![mv(2, "graveyard"), mv(3, "graveyard")]),
        ];
        assert!(!OneStep.matches(&lich, &[one(&lich)]));
        // Nor the step's own events split apart, with or without something replaced in it,
        // and whatever zones they go to.
        let deaths = [
            own(vec![mv(60, "graveyard")]),
            own(vec![mv(63, "graveyard")]),
        ];
        assert!(!OneStep.matches(&deaths, &[one(&deaths)]));
        let split = [&mirrors[..2], &deaths[..]].concat();
        assert!(!OneStep.matches(&split, &[one(&split)]));
        let mixed = |a: u32, b: u32| own(vec![mv(a, "graveyard"), mv(b, "exile")]);
        let two_steps = [mirrors[1].clone(), mixed(1, 2), mixed(3, 4)];
        assert!(!OneStep.matches(&two_steps, &[one(&two_steps)]));
        // An instruction carried out after the step's own events, or a cost paid before
        // them, that the reference has with them: not that reading either.
        let after = [mirrors[2].clone(), mirrors[0].clone()];
        assert!(!OneStep.matches(&after, &[one(&after)]));
        let paid = [cost, mirrors[2].clone()];
        assert!(!OneStep.matches(&paid, &[one(&paid)]));
        // Nor the reference splitting what ours has together, other events, a group more, or
        // no difference at all.
        let together = [own(mirrors_ref[0].clone())];
        let apart: Vec<Vec<N>> = mirrors.iter().map(|g| g.events.clone()).collect();
        assert!(!OneStep.matches(&together, &apart));
        assert!(!OneStep.matches(&mirrors, &[one(&mirrors[..2])]));
        let more = [&mirrors[..], &[own(vec![mv(9, "exile")])]].concat();
        assert!(!OneStep.matches(&more, &mirrors_ref));
        assert!(!OneStep.matches(&together, &mirrors_ref));
    }

    #[test]
    fn the_milled_forever_label_needs_a_choice_ours_didnt_offer() {
        let finding = |kind: &str| Finding {
            kind: kind.into(),
            detail: String::new(),
        };
        let exiled = [mv(60, "exile")];
        let label = |findings: &[Finding], not_offered: Option<NoReturn>| {
            registered_reading(&Differences {
                findings: findings,
                ours: &exiled,
                theirs: &exiled,
                ref_applied: &[],
                return_to_library_not_offered: not_offered,
                ..Default::default()
            })
        };
        for (process, id) in [
            (
                NoReturn::MillUntil,
                "mill-until-exiles-what-could-return-forever",
            ),
            (
                NoReturn::RepeatedProcess,
                "repeated-process-exiles-what-could-return-forever",
            ),
        ] {
            let process = Some(process);
            assert_eq!(label(&[finding("decision")], process), Some(id));
            let both = [finding("decision"), finding("events")];
            assert_eq!(label(&both, process), None);
        }
        assert_eq!(label(&[finding("decision")], None), None);
    }

    #[test]
    fn the_taken_spell_label_needs_a_taken_spell_that_an_effect_gives_to_someone_else() {
        // Grizzly Bears P0 took, which P1's Gather Specimens would have enter under P1's
        // control: P0's in ours, with P0's Grumgully's counter.
        let enters = |obj, controller, counters: &[(&str, u32)]| N::Move {
            obj,
            to: "battlefield".into(),
            tapped: false,
            counters: counters.iter().map(|(k, n)| (k.to_string(), *n)).collect(),
            controller: Some(controller),
            copy_of: None,
            back: false,
        };
        let ours = [enters(64, 0, &[("+1/+1", 1)])];
        let theirs = [enters(64, 1, &[])];
        let findings = vec![Finding {
            kind: "events".into(),
            detail: String::new(),
        }];
        let specimens = vec!["Gather Specimens [616.1b] modified".to_string()];
        let label = |theirs: &[N], applied: &[String], taken: &[(u32, u32)]| {
            registered_reading(&Differences {
                findings: &findings,
                ours: &ours,
                theirs: theirs,
                ref_applied: applied,
                taken_spells: taken,
                ..Default::default()
            })
        };
        assert_eq!(
            label(&theirs, &specimens, &[(64, 0)]),
            Some("taken-spell-stays-with-its-taker")
        );
        // Not of another spell, nor of one a third player took, nor a difference in how it
        // enters under the same control, nor without an effect on whose control it enters
        // under.
        assert_eq!(label(&theirs, &specimens, &[(63, 0)]), None);
        assert_eq!(label(&theirs, &specimens, &[(64, 2)]), None);
        assert_eq!(label(&[enters(64, 0, &[])], &specimens, &[(64, 0)]), None);
        assert_eq!(label(&theirs, &[], &[(64, 0)]), None);
    }

    #[test]
    fn only_the_return_to_the_library_may_be_missing_from_ours() {
        // Effects 1 and 3 exile the card, 2 and 4 put it back into its library.
        let missing = |left: &[(Choice, bool)], ours: &[Choice], theirs: &[Choice]| {
            only_returns_missing(left, ours, theirs, |e| e == 2 || e == 4)
        };
        let choice = |options: &[r::EffectId]| (1, options.to_vec());
        // One effect left (not asked), and two (asked); two cards at the same time.
        let one = [(choice(&[1]), false)];
        assert!(missing(&one, &[], &[choice(&[1, 2])]));
        let two = [(choice(&[1, 3]), true)];
        assert!(missing(&two, &[choice(&[1, 3])], &[choice(&[1, 2, 3])]));
        let cards = [one[0].clone(), two[0].clone()];
        let both = [choice(&[1, 2, 3]), choice(&[1, 4])];
        assert!(missing(&cards, &[choice(&[1, 3])], &both));
        // Not another effect ours doesn't offer, or the reference doesn't, nor another
        // player's choice, nor one at which ours leaves nothing out.
        assert!(!missing(&one, &[], &[choice(&[1, 2, 3])]));
        assert!(!missing(&two, &[choice(&[1, 3])], &[choice(&[1, 2])]));
        assert!(!missing(&one, &[], &[(0, vec![1, 2])]));
        assert!(!missing(&one, &[], &[choice(&[1])]));
        assert!(!missing(&cards, &[choice(&[1, 3])], &both[..1]));
        assert!(!missing(&one, &[], &both));
        assert!(!missing(&one, &[choice(&[1, 3])], &[choice(&[1, 2])]));
        assert!(!missing(&[], &[], &[]));
    }

    #[test]
    fn the_partial_sacrifice_label_needs_an_entry_that_fails_on_both_sides() {
        let label = |ours: &[N], theirs: &[N], replaced: &[u32]| {
            registered_reading(&Differences {
                findings: &[Finding {
                    kind: "events".into(),
                    detail: String::new(),
                }],
                ours,
                theirs,
                replaced_entries: replaced,
                ..Default::default()
            })
        };
        // Lotus Vale (60) with one untapped land (66), which only the reference sacrifices.
        let ours = [mv(60, "graveyard")];
        let theirs = [mv(66, "graveyard"), mv(60, "graveyard")];
        let id = Some("enter-sacrifice-instead-partial");
        assert_eq!(label(&ours, &theirs, &[60]), id);
        // With an opponent's Leyline of the Void, both are exiled instead.
        let exiled = [mv(66, "exile"), mv(60, "exile")];
        assert_eq!(label(&[mv(60, "exile")], &exiled, &[60]), id);
        // Ours sacrifices more, Lotus Vale enters, or its entering wasn't replaced: a finding.
        assert_eq!(label(&theirs, &ours, &[60]), None);
        let entered = [mv(60, "battlefield")];
        let paid = [mv(66, "graveyard"), mv(60, "battlefield")];
        assert_eq!(label(&entered, &paid, &[60]), None);
        assert_eq!(label(&ours, &theirs, &[]), None);
    }

    #[test]
    fn what_land_equilibrium_counts_is_labelled_only_if_its_sacrifice_is_all_the_difference() {
        let label = |kinds: &[&str], ours: &[N], theirs: &[N], counted: bool| {
            let findings: Vec<Finding> = (kinds.iter())
                .map(|k| Finding {
                    kind: k.to_string(),
                    detail: String::new(),
                })
                .collect();
            registered_reading(&Differences {
                findings: &findings,
                ours,
                theirs,
                ref_applied: &[],
                groups: None,
                counted_before_the_cost: counted,
                ..Default::default()
            })
        };
        let (forest, heart) = (mv(1, "graveyard"), mv(2, "battlefield"));
        let ours = [forest.clone(), heart.clone()];
        let theirs = [forest, heart.clone(), mv(3, "graveyard")];
        let reading = Some("entries-worked-out-before-anything-moves");
        assert_eq!(
            label(&["events", "decision"], &ours, &theirs, true),
            reading
        );
        assert_eq!(label(&["events"], &ours, &theirs, true), reading);
        assert_eq!(label(&["events", "decision"], &ours, &theirs, false), None);
        assert_eq!(label(&["events", "life"], &ours, &theirs, true), None);
        // Ours has the sacrifice, or something else differs too.
        assert_eq!(label(&["events"], &theirs, &ours, true), None);
        assert_eq!(label(&["events"], &ours, &[heart], true), None);
    }
}
