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
            if bf && (from == "nowhere" || from == "outside") {
                return Some(N::TokenEnters {
                    controller: ctl.unwrap_or(0),
                    tapped: *tapped,
                    counters: counters.clone().into_iter().collect(),
                    obj: *obj,
                });
            }
            N::Move {
                obj: *obj,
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
            target, kind, n, ..
        } => N::Counters {
            on: ent(*target),
            kind: kind.clone(),
            n: *n,
        },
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
        N::Counters { on, kind, n } => N::Counters {
            on: ent(on),
            kind,
            n,
        },
        other => other,
    }
}

/// Ours: the counters a permanent enters with are put by their own events as it enters
/// (`entering-counters-one-event`); the reference has them in the zone change. The
/// counter events on a permanent that entered become its zone change's counters.
fn merge_entering_counters(
    v: Vec<N>,
    actual: impl Fn(u32) -> Option<Vec<(String, u32)>>,
) -> Vec<N> {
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
            N::Counters { on, kind, n: k } => {
                let id = on.strip_prefix('#').and_then(|x| x.parse::<u32>().ok());
                match id.filter(|i| entered.contains(i)) {
                    Some(i) => *put.entry(i).or_default().entry(kind.clone()).or_default() += k,
                    None => out.push(n),
                }
            }
            _ => out.push(n),
        }
    }
    out.into_iter()
        .map(|n| match n {
            N::Move {
                obj,
                to,
                tapped,
                controller,
                copy_of,
                back,
                ..
            } if to == "battlefield" => N::Move {
                obj,
                to,
                tapped,
                counters: put
                    .remove(&obj)
                    .map(|m| m.into_iter().collect())
                    .or_else(|| actual(obj))
                    .unwrap_or_default(),
                controller,
                copy_of,
                back,
            },
            N::TokenEnters {
                controller,
                tapped,
                obj,
                counters,
            } => N::TokenEnters {
                controller,
                tapped,
                // (Without counter events of its own: the counters it has afterwards, if
                // the game afterwards is logged; the event's own may be ones that couldn't
                // be put, CR 614.17c.)
                counters: match put.remove(&obj) {
                    Some(m) => m.into_iter().collect(),
                    None => actual(obj)
                        .unwrap_or_else(|| counters.into_iter().filter(|(_, n)| *n > 0).collect()),
                },
                obj: 0,
            },
            other => other,
        })
        .collect()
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
                obj: z.object,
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
            ..
        } => N::Counters {
            on: tgt(*target),
            kind: counter.clone(),
            n: *amount,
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
    // The chosen card is put into the hand, then the rest are put into the graveyard.
    (
        "Underrealm Lich",
        "dig-chosen-then-rest-separate-moves",
        GroupingShape::ChosenThenRest,
    ),
    // What replaces one of several simultaneous events happens with the others in both. But
    // ours performs what replaces a loss of the game (Lich's Mirror's shuffle) before the
    // check's zone changes, and what a permanent's own effect needs for it to enter ("sacrifice
    // a Forest instead") as the effect applies, before what is paid for another one (devour),
    // and records each as a group of its own; the reference has the whole step, and all
    // that is paid before it, as one group each (its reading 3).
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
/// moves it), and a permanent's entering, for what it needs to enter. What replaces another
/// event happens with the others (`Game::do_waiting_instead`), so a group of its own is a
/// difference to look at.
fn replaced_first(e: &EvSnap) -> bool {
    match e {
        EvSnap::LoseGame { .. } => true,
        EvSnap::Move { to, .. } => to == "battlefield",
        _ => false,
    }
}

/// How the simultaneous groups of a registered grouping reading differ.
#[derive(Clone, Copy)]
enum GroupingShape {
    /// Where the reference has one group, ours has two in a row that make it up, both from
    /// one replacing effect's instructions: a card put into a hand alone, then the rest
    /// (`dig-chosen-then-rest-separate-moves`).
    ChosenThenRest,
    /// Where the reference has one group, ours has two or more in a row that make it up,
    /// each before the last from an instruction of an effect that replaced a loss of the
    /// game or a permanent's entering ([`replaced_first`]): zone changes to one zone
    /// (`replacing-instructions-run-as-the-effect-applies`). Events that weren't replaced
    /// are one group in both, and so are what one instruction does and what replaces any
    /// other event (Kalitas's exile and Zombie), so ours splitting any of those, or
    /// following the events with some the reference has with them, isn't that reading. Nor
    /// is a card entering before the step's other events: one whose own effect puts it onto
    /// the battlefield (Heart of Yavimaya) enters with those entering with it, which could
    /// see it there otherwise.
    OneStep,
}

impl GroupingShape {
    fn matches(self, ours: &[Simultaneous], theirs: &[Vec<N>]) -> bool {
        match self {
            GroupingShape::ChosenThenRest => {
                let (mut i, mut j, mut splits) = (0, 0, 0);
                while i < ours.len() && j < theirs.len() {
                    if ours[i].events == theirs[j] {
                        i += 1;
                        j += 1;
                        continue;
                    }
                    let alone_to_hand = matches!(ours[i].events.as_slice(),
                        [N::Move { to, .. }] if to == "hand");
                    let Some(rest) = ours.get(i + 1) else {
                        return false;
                    };
                    let mut both: Vec<N> =
                        ours[i].events.iter().chain(&rest.events).cloned().collect();
                    both.sort();
                    let one_effect =
                        ours[i].instead_of.is_some() && ours[i].instead_of == rest.instead_of;
                    if !one_effect || !alone_to_hand || both != theirs[j] {
                        return false;
                    }
                    splits += 1;
                    i += 2;
                    j += 1;
                }
                splits > 0 && i == ours.len() && j == theirs.len()
            }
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

/// The life a player loses from damage, by player: (total, number of events).
fn life_lost(v: &[N]) -> BTreeMap<u32, (u32, usize)> {
    let mut m: BTreeMap<u32, (u32, usize)> = BTreeMap::new();
    for n in v {
        if let N::LoseLife { player, amount } = n {
            let e = m.entry(*player).or_default();
            e.0 += amount;
            e.1 += 1;
        }
    }
    m
}

/// How the finding begins that a choice of objects offered others than ours.
const OFFERED: &str = "objects offered";

/// The simultaneous groups of each side, for the grouping readings.
struct Grouping {
    ours: Vec<Simultaneous>,
    theirs: Vec<Vec<N>>,
}

/// A permanent an instruction was to put onto the battlefield tapped or with counters.
struct PutWith {
    obj: u32,
    name: String,
    tapped: bool,
    counters: Vec<(String, u32)>,
}

/// The differences found, and what a registered reading that explains them goes by.
struct Differences<'a> {
    findings: &'a [Finding],
    ours: &'a [N],
    theirs: &'a [N],
    /// The choices among effects (chooser, options).
    our_offered: &'a [(u32, Vec<r::EffectId>)],
    ref_offered: &'a [(u32, Vec<r::EffectId>)],
    ref_applied: &'a [String],
    /// (If they were compared.)
    groups: Option<&'a Grouping>,
    kinds: &'a EffectKinds,
    /// The objects that only one side's choices offered had all been moved by the
    /// instructions of effects applied before.
    moved_only: bool,
    put_with: &'a [PutWith],
}

/// Which registered reading explains a disagreement, if one does (`GROUPING_READINGS`,
/// and `damage-life-loss-per-source`: ours has a life loss event for each source's
/// damage, the reference one for each player, with the same totals; and so it offers an
/// order among the same effects once for each).
fn registered_reading(d: &Differences) -> Option<&'static str> {
    let Differences {
        findings,
        ours,
        theirs,
        our_offered,
        ref_offered,
        ref_applied,
        groups,
        kinds,
        moved_only,
        ..
    } = *d;
    // A choice a permanent entering with others makes, its player having applied another's
    // effect first: ours offers what's there after that effect's instructions (Vesuva
    // can't copy the Forest sacrificed for Heart of Yavimaya), the reference what was there
    // before every such cost, its readings 3 and 15. Only for what they had moved.
    if moved_only
        && findings
            .iter()
            .all(|f| f.kind == "decision" && f.detail.starts_with(OFFERED))
    {
        return Some("simultaneous-entries-ordered-by-controller");
    }
    // The effects that modify how many counters are put applied to a permanent's entry
    // after all its "enters with" effects, without a choice between the two kinds (decided
    // deviation): the reference offered both kinds together.
    if findings
        .iter()
        .all(|f| f.kind == "decision" && f.detail.starts_with("choices among effects"))
    {
        let mut expect: Vec<(u32, Vec<r::EffectId>)> = ref_offered
            .iter()
            .map(|(c, opts)| {
                let both = opts.iter().any(|e| kinds.enters_with.contains(e))
                    && opts.iter().any(|e| kinds.count.contains(e));
                let kept: Vec<r::EffectId> = opts
                    .iter()
                    .copied()
                    .filter(|e| !both || !kinds.count.contains(e))
                    .collect();
                (*c, kept)
            })
            .filter(|(_, v)| v.len() >= 2)
            .collect();
        expect.sort();
        if expect.as_slice() == our_offered && expect.as_slice() != ref_offered {
            return Some("entering-counter-modifiers-after-enters-with");
        }
    }
    // A one-use prevention's "gain life equal to the damage prevented this way" over
    // simultaneous damage: ours one life gain of the total, the reference one per damage
    // event (`prevented-this-way-once-per-instance`).
    {
        let (oa, ob) = multiset_diff(ours, theirs);
        let gains = |v: &[N]| -> Option<(u32, u32, usize)> {
            let mut p0 = None;
            let mut total = 0;
            for n in v {
                let N::GainLife { player, amount } = n else {
                    return None;
                };
                if p0.is_some_and(|q| q != *player) {
                    return None;
                }
                p0 = Some(*player);
                total += amount;
            }
            Some((p0?, total, v.len()))
        };
        if let (Some((p, t, 1)), Some((q, u, k))) = (gains(&oa), gains(&ob)) {
            if p == q
                && t == u
                && k > 1
                && ref_applied.iter().any(|a| a.ends_with("] prevented"))
                && findings
                    .iter()
                    .all(|f| f.kind == "events" || f.kind == "grouping")
            {
                return Some("prevented-this-way-once-per-instance");
            }
        }
    }
    // A permanent put onto the battlefield tapped or with counters, whose own effect
    // replaced that and put it there itself: ours without them, the reference's modified
    // event carried on (`own-instead-puts-it-onto-the-battlefield-without-the-rest`).
    if findings.iter().all(|f| f.kind == "events") && own_instead_without_the_rest(d) {
        return Some("own-instead-puts-it-onto-the-battlefield-without-the-rest");
    }
    // A land played with a permission whose terms say it enters tapped, whose own effect
    // replaced the play after the tapped term was applied: ours untapped, the reference's
    // modified event carried on (`land-played-this-way-enters-tapped-is-ordered`).
    {
        let (oa, ob) = multiset_diff(ours, theirs);
        let tapped_only = matches!((oa.as_slice(), ob.as_slice()),
            ([N::Move { obj: a, to: ta, tapped: false, counters: ca, controller: la, copy_of: pa, back: ba }],
             [N::Move { obj: b, to: tb, tapped: true, counters: cb, controller: lb, copy_of: pb, back: bb }])
            if a == b && ta == "battlefield" && ta == tb && ca == cb && la == lb && pa == pb && ba == bb);
        let permission = ref_applied
            .iter()
            .any(|a| a.starts_with("Lightstall Inquisitor") || a.starts_with("Kaldring"));
        let own_replaced = ref_applied.iter().any(|a| a.ends_with("] replaced"));
        if tapped_only && permission && own_replaced && findings.iter().all(|f| f.kind == "events")
        {
            return Some("land-played-this-way-enters-tapped-is-ordered");
        }
    }
    let others = |n: &&N| !matches!(n, N::LoseLife { .. });
    let (a, b) = multiset_diff(
        &ours.iter().filter(others).cloned().collect::<Vec<_>>(),
        &theirs.iter().filter(others).cloned().collect::<Vec<_>>(),
    );
    let (lo, lt) = (life_lost(ours), life_lost(theirs));
    let same_totals = a.is_empty()
        && b.is_empty()
        && lo.len() == lt.len()
        && lo
            .iter()
            .all(|(p, (n, _))| lt.get(p).is_some_and(|(m, _)| m == n));
    let per_source = same_totals && lo.iter().any(|(p, (_, k))| lt[p].1 < *k);
    let dedup = |v: &[(u32, Vec<r::EffectId>)]| {
        let mut v = v.to_vec();
        v.dedup();
        v
    };
    let offered_per_event =
        dedup(our_offered) == dedup(ref_offered) && our_offered.len() > ref_offered.len();
    let per_source_ok = findings.iter().all(|f| match f.kind.as_str() {
        "events" => per_source,
        "decision" => f.detail.starts_with("choices among effects") && offered_per_event,
        _ => false,
    });
    if per_source_ok && (per_source || offered_per_event) {
        return Some("damage-life-loss-per-source");
    }
    // (A life floor and the life the same damage event gains, Worship with a lifelink
    // blocker, were labelled `life-floor-counts-life-gained-in-the-same-damage-event` until
    // replace-ref-update: CR 120.4d's Worship example decides it and the reference reads it
    // the same now, its reading 23, so a difference there is a finding.)
    // (Counters damage dealt at the same time causes, put by different players, were
    // labelled `damage-counters-put-by-different-players-are-separate-events` until
    // nversion-replacement-4: the reference now has them separate events too, its reading
    // 6, so a difference there is a finding.)
    // (Kalitas's Zombie with the counter of a Grumgully dying in the same event, and
    // permanents entering together with one that paid a cost, were labelled
    // `replacing-instructions-run-as-the-effect-applies` until replace-ref-update: the
    // reference's reading 3 is one simultaneous step now, so a difference there is a
    // finding.)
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

/// Whether the events differ only in what the instructions that put permanents onto the
/// battlefield had them enter with (tapped, counters), each permanent's own effect having
/// replaced that: the reference's have it, ours don't.
fn own_instead_without_the_rest(d: &Differences) -> bool {
    let (only_ours, only_theirs) = multiset_diff(d.ours, d.theirs);
    !only_ours.is_empty()
        && only_ours.len() == only_theirs.len()
        && only_ours.iter().all(|n| {
            let N::Move {
                obj,
                to,
                tapped,
                counters,
                controller,
                copy_of,
                back,
            } = n
            else {
                return false;
            };
            let Some(put) = d.put_with.iter().find(|p| p.obj == *obj) else {
                return false;
            };
            let own_replaced = d
                .ref_applied
                .iter()
                .any(|a| a.starts_with(&format!("{} [", put.name)) && a.ends_with("] replaced"));
            let mut with = [counters.as_slice(), put.counters.as_slice()].concat();
            with.sort();
            to == "battlefield"
                && own_replaced
                && only_theirs.contains(&N::Move {
                    obj: *obj,
                    to: to.clone(),
                    tapped: *tapped || put.tapped,
                    counters: with,
                    controller: *controller,
                    copy_of: *copy_of,
                    back: *back,
                })
        })
}

/// The reference effects a permanent's entry can involve: "enters with N counters"
/// effects, and those modifying how many counters are put
/// (`entering-counter-modifiers-after-enters-with`).
#[derive(Default)]
struct EffectKinds {
    enters_with: Vec<r::EffectId>,
    count: Vec<r::EffectId>,
}

impl EffectKinds {
    fn of(input: &r::Input) -> Self {
        let mut d = EffectKinds::default();
        for e in &input.effects {
            let with_counters = |a: &r::Action| matches!(a, r::Action::EnterWithCounters { .. });
            if with_counters(&e.action)
                || matches!(&e.action, r::Action::All { actions } if actions.iter().any(with_counters))
            {
                d.enters_with.push(e.id);
            }
            if matches!(e.pattern, r::Pattern::PutCounters { .. })
                && matches!(e.action, r::Action::ModifyCount { .. })
            {
                d.count.push(e.id);
            }
        }
        d
    }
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
        /// What the instructions of the effects applied before had moved by then.
        moved: Vec<u32>,
    },
    Players(Vec<u32>),
    Label(String),
    Targets(Vec<Target>),
    /// The order of simultaneous damage a prevention shield applies to (sources).
    ShieldOrder(Vec<u32>),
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

fn picks(g: &Group, t: &Translated) -> (Vec<Pick>, Vec<(u32, Vec<r::EffectId>)>) {
    let asked: Vec<&StepSnap> = g.steps().filter(|s| s.asked).collect();
    let mut k = 0;
    let mut out = Vec::new();
    let mut moved: Vec<u32> = Vec::new();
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
            // (What a permanent put onto the battlefield attacking attacks, CR 508.4: not a
            // replacement effect's choice.)
            if body
                .get("prompt")
                .and_then(|p| p.as_str())
                .is_some_and(|p| p.contains("is attacking"))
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
                    } else if objs.is_empty() && !players.is_empty() {
                        out.push(Pick::Players(players));
                    } else {
                        out.push(Pick::Objects {
                            chosen: objs,
                            offered: cands.map(|c| objects(c)).unwrap_or_default(),
                            moved: moved.clone(),
                        });
                    }
                }
                Some("Order")
                    if body
                        .get("prompt")
                        .and_then(|p| p.as_str())
                        .is_some_and(|p| p.contains("prevention shield")) =>
                {
                    let items: Vec<String> = body
                        .get("items")
                        .and_then(|v| v.as_array())
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str().map(String::from))
                                .collect()
                        })
                        .unwrap_or_default();
                    let order: Vec<usize> = match ans.get("Indices").and_then(|v| v.as_array()) {
                        Some(v) => v
                            .iter()
                            .filter_map(|i| i.as_u64())
                            .map(|i| i as usize)
                            .collect(),
                        None => (0..items.len()).collect(),
                    };
                    let src = |s: &str| {
                        s.rsplit('#')
                            .next()
                            .and_then(|n| n.trim().parse::<u32>().ok())
                    };
                    out.push(Pick::ShieldOrder(
                        order
                            .iter()
                            .filter_map(|i| items.get(*i).and_then(|x| src(x)))
                            .collect(),
                    ));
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
        moved.extend(moved_within(rec));
    }
    let offered = asked
        .iter()
        .map(|s| {
            let mut v: Vec<r::EffectId> = s
                .cands
                .iter()
                .filter_map(|c| t.effect_of(c))
                .filter(|e| *e != 0)
                .collect();
            v.sort();
            v.dedup();
            (s.chooser as u32, v)
        })
        .collect();
    (out, offered)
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

/// The answer to `d` from the first unused compatible pick.
fn answer_for(d: &r::Decision, pool: &[Pick], used: &mut [bool]) -> Option<Answer> {
    for (i, p) in pool.iter().enumerate() {
        if used[i] {
            continue;
        }
        let a = match (&d.kind, p) {
            (DecisionKind::ApplyEffect, Pick::Effect(e))
                if d.options.contains(&OptionValue::Effect(*e)) =>
            {
                Some(Answer::Value(OptionValue::Effect(*e)))
            }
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
            (DecisionKind::ShieldAmount, Pick::ShieldOrder(order)) => {
                // Spend as much as possible on the damage ours put first, as little as
                // possible on the others. (Not used up: it answers each event's amount.)
                let source = serde_json::from_str::<serde_json::Value>(&d.about)
                    .ok()
                    .and_then(|v| v.get("source").and_then(|s| s.as_u64()))
                    .map(|s| s as u32);
                let first = order.first().copied() == source;
                return Some(Answer::Index(if first { 0 } else { d.options.len() - 1 }));
            }
            (DecisionKind::ChooseObjects, Pick::Objects { chosen, .. }) => {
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
fn replay(input: &mut r::Input, pool: &[Pick]) -> r::Outcome {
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
            match answer_for(d, pool, &mut used) {
                Some(a) => next.push(a),
                // A choice among effects ours didn't offer: the order our pipeline applies
                // them in (registered: "enters with" effects before those modifying the
                // number of counters, `entering-counter-modifiers-after-enters-with`).
                None if d.kind == DecisionKind::ApplyEffect => {
                    let kinds = EffectKinds::of(input);
                    let first = |set: &[r::EffectId]| {
                        d.options
                            .iter()
                            .position(|o| matches!(o, OptionValue::Effect(e) if set.contains(e)))
                    };
                    let i = first(&kinds.enters_with)
                        .or_else(|| d.chosen.first().copied())
                        .unwrap_or(0);
                    next.push(Answer::Index(i))
                }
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

fn multiset_diff(a: &[N], b: &[N]) -> (Vec<N>, Vec<N>) {
    let mut only_a = Vec::new();
    let mut rest: Vec<Option<&N>> = b.iter().map(Some).collect();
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

/// The objects the instructions of the effects applied to a record's event moved.
fn moved_within(rec: &Record) -> Vec<u32> {
    let results = rec.nested.iter().flat_map(|n| &n.results);
    results
        .filter_map(|e| match e {
            EvSnap::Move { obj, .. } => Some(*obj),
            _ => None,
        })
        .collect()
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
    // group's events, such as a card that died and returns). What an instruction of the step
    // moved is another object in the records after it, but the same card: the land card just
    // discarded for a Mox Diamond, as a permanent entering with it sees it in the graveyard.
    let renamed = after.map(|a| a.renamed.as_slice()).unwrap_or_default();
    let mut moved: Vec<u32> = Vec::new();
    let mut known: Vec<u32> = Vec::new();
    for r in &g.primary {
        let made = |id: &u32| renamed.iter().any(|(o, n)| n == id && moved.contains(o));
        let ids: Vec<u32> = r.state.objects.iter().map(|o| o.id).collect();
        let ids = ids.into_iter().filter(|id| !made(id));
        known.extend(ids.collect::<Vec<_>>());
        moved.extend(moved_within(r));
    }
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
    let mut t = match translate::translate(g, &back) {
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
                if crate::corpus::is_corpus(&src)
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
        if let Pick::Objects {
            chosen,
            offered,
            moved,
        } = p
        {
            for o in chosen.iter_mut().chain(offered).chain(moved) {
                *o = back.get(o).copied().unwrap_or(*o);
            }
        }
    }
    let out = replay(&mut t.input, &pool);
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
    // Cards drawn instead of part of the event are drawn after all of it (CR 121.7). A player
    // who lost the game in it has left by then, with their effects (CR 800.4a: Notion Thief,
    // as cards are drawn instead of the life The Darkness Crystal has its controller gain);
    // the reference still has them.
    let lost: Vec<u32> = g
        .all()
        .flat_map(|r| &r.results)
        .filter_map(|e| match e {
            EvSnap::LoseGame { player } => Some(u32::from(*player)),
            _ => None,
        })
        .collect();
    let left = |a: &r::Application| {
        matches!(a.event, Event::Draw { .. })
            && (t.input.effects.iter()).any(|e| e.id == a.effect && lost.contains(&e.controller))
            && !g
                .steps()
                .filter_map(|s| s.cands.get(s.picked))
                .any(|c| t.effect_of(c) == Some(a.effect))
    };
    if out.applications.iter().any(left) {
        c.status = Status::Skipped(
            "an effect of a player who lost in the event, on cards drawn after it".into(),
        );
        return c;
    }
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
    // The counters a permanent that entered has in the game afterwards (by the object it
    // became, CR 400.7).
    let actual = |o: u32| -> Option<Vec<(String, u32)>> {
        let a = after?;
        let now = a
            .renamed
            .iter()
            .filter(|(from, _)| *from == o)
            .map(|(_, n)| *n)
            .chain(std::iter::once(o))
            .find_map(|id| {
                a.state
                    .objects
                    .iter()
                    .find(|x| x.id == id && x.zone == "battlefield")
            })?;
        Some(
            now.counters
                .iter()
                .filter(|(_, n)| **n > 0)
                .map(|(k, n)| (k.clone(), *n))
                .collect(),
        )
    };
    let ours_v: Vec<N> = fold_counters_put_with_a_move(merge_entering_counters(
        ours_v
            .into_iter()
            .map(|n| back_to_original(n, &back))
            .collect(),
        actual,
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
    let mut ref_offered: Vec<(u32, Vec<r::EffectId>)> = out
        .decisions
        .iter()
        .filter(|d| d.kind == DecisionKind::ApplyEffect)
        .map(|d| {
            let mut v: Vec<r::EffectId> = d
                .options
                .iter()
                .filter_map(|o| match o {
                    OptionValue::Effect(e) => Some(*e),
                    _ => None,
                })
                .collect();
            v.sort();
            (d.chooser, v)
        })
        .collect();
    let mut our_offered = offered.clone();
    our_offered.sort();
    ref_offered.sort();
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
    let mut moved_only = true;
    for d in &out.decisions {
        let before = used.clone();
        let answer = answer_for(d, &pool, &mut used);
        let answered = (0..pool.len()).find(|i| used[*i] && !before[*i]);
        if let Some(Pick::Objects { offered, moved, .. }) = answered.map(|i| &pool[i]) {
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
                moved_only &= ours
                    .symmetric_difference(&theirs)
                    .all(|o| moved.contains(o));
                findings.push(Finding {
                    kind: "decision".into(),
                    detail: format!(
                        "{OFFERED} to P{} ({:?}, {}): only ours {:?}, only reference {:?}",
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
                Pick::Effect(..) | Pick::Targets(_) | Pick::ShieldOrder(_) | Pick::Divide(_)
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
        let put_with: Vec<PutWith> = g
            .primary
            .iter()
            .filter_map(|rec| match &rec.event {
                EvSnap::Move {
                    obj,
                    to,
                    tapped,
                    counters,
                    ..
                } if to == "battlefield" && (*tapped || !counters.is_empty()) => Some(PutWith {
                    obj: *obj,
                    name: rec
                        .state
                        .objects
                        .iter()
                        .find(|o| o.id == *obj)?
                        .name
                        .clone(),
                    tapped: *tapped,
                    counters: counters.iter().map(|(k, n)| (k.clone(), *n)).collect(),
                }),
                _ => None,
            })
            .collect();
        c.reading = registered_reading(&Differences {
            findings: &findings,
            ours: &ours_v,
            theirs: &theirs_v,
            our_offered: &our_offered,
            ref_offered: &ref_offered,
            ref_applied: &c.ref_applied,
            groups: grouping.as_ref(),
            kinds: &EffectKinds::of(&t.input),
            moved_only,
            put_with: &put_with,
        });
        // A card put onto the battlefield face down, which a "can't enter" effect looking at
        // the card where it is (Grafdigger's Cage) stops in the reference, and ours checks
        // as the face-down card the effect makes it (Yedora, Grave Gardener's face-down
        // Forest): only our entering differs.
        if c.reading.is_none() && findings.iter().all(|f| f.kind == "events") {
            let (oa, ob) = multiset_diff(&ours_v, &theirs_v);
            let face_down = |o: u32| {
                g.all().any(|r| {
                    std::iter::once(&r.event).chain(r.results.iter()).any(|e| {
                        matches!(e, EvSnap::Move { obj, face_down: true, to, .. }
                            if *obj == o && to == "battlefield")
                    })
                })
            };
            // Stopped by a restriction that looks at the card where it is (the reference's
            // reading 19, Grafdigger's Cage's ruling) and is about cards of a type other than
            // land ("Creature cards", "Nonland permanent cards"): one the face-down land card
            // would meet too (Soulless Jailer's "Permanent cards") is the entry's own case,
            // where ours stops it as well.
            let face_up_only = |rid: r::EffectId| {
                t.input.restrictions.iter().any(|x| {
                    x.id == rid
                        && matches!(&x.pattern, r::Pattern::ZoneChange {
                            object,
                            object_in_from_zone: true,
                            ..
                        } if (!object.types.is_empty() && !object.types.contains(&r::CardType::Land))
                            || object.not_types.contains(&r::CardType::Land))
                })
            };
            let stopped = |o: u32| {
                out.ignored.iter().any(|i| {
                    matches!(&i.event, Event::ZoneChange(z) if z.object == o)
                        && i.reason
                            .split("restriction ")
                            .nth(1)
                            .and_then(|r| r.split(|c: char| !c.is_ascii_digit()).next())
                            .and_then(|n| n.parse::<r::EffectId>().ok())
                            .is_some_and(face_up_only)
                })
            };
            if ob.is_empty()
                && !oa.is_empty()
                && oa.iter().all(|n| {
                    matches!(n, N::Move { obj, to, .. }
                        if to == "battlefield" && face_down(*obj) && stopped(*obj))
                })
            {
                c.reading = Some("face-down-entry-checked-as-the-face-down-card");
            }
        }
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

    /// The same for a loss of the game or a permanent's entering.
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
    fn only_what_the_replaced_entering_was_to_have_is_labelled() {
        // Lotus Vale put onto the battlefield tapped, Mox Diamond with a counter.
        let enters = |obj: u32, tapped: bool, counters: &[(&str, u32)]| N::Move {
            obj,
            to: "battlefield".into(),
            tapped,
            counters: counters.iter().map(|(k, n)| (k.to_string(), *n)).collect(),
            controller: Some(0),
            copy_of: None,
            back: false,
        };
        let put_with = [
            PutWith {
                obj: 1,
                name: "Lotus Vale".into(),
                tapped: true,
                counters: vec![],
            },
            PutWith {
                obj: 2,
                name: "Mox Diamond".into(),
                tapped: false,
                counters: vec![("hexproof".into(), 1)],
            },
        ];
        let label = |ours: &[N], theirs: &[N], applied: &[&str]| {
            let applied: Vec<String> = applied.iter().map(|a| a.to_string()).collect();
            registered_reading(&Differences {
                findings: &[Finding {
                    kind: "events".into(),
                    detail: String::new(),
                }],
                ours,
                theirs,
                our_offered: &[],
                ref_offered: &[],
                ref_applied: &applied,
                groups: None,
                kinds: &EffectKinds::default(),
                moved_only: false,
                put_with: &put_with,
            })
        };
        let entry = Some("own-instead-puts-it-onto-the-battlefield-without-the-rest");
        let own = [
            "Lotus Vale [616.1e] replaced",
            "Mox Diamond [616.1e] replaced",
        ];
        let ours = [enters(1, false, &[]), enters(2, false, &[])];
        let theirs = [enters(1, true, &[]), enters(2, false, &[("hexproof", 1)])];
        assert_eq!(label(&ours, &theirs, &own), entry);
        assert_eq!(label(&ours[..1], &theirs[..1], &own[..1]), entry);
        // (An effect that applied to the entering that followed has them both tapped.)
        let ours_tapped = [enters(2, true, &[])];
        let theirs_tapped = [enters(2, true, &[("hexproof", 1)])];
        assert_eq!(label(&ours_tapped, &theirs_tapped, &own), entry);
        assert_eq!(label(&ours_tapped, &theirs[1..], &own), None);
        // Not when the permanent's own effect wasn't applied, the reference has something
        // the instruction didn't say, or ours has it and the reference doesn't; nor with
        // another difference.
        assert_eq!(label(&ours, &theirs, &own[..1]), None);
        assert_eq!(
            label(&ours[..1], &theirs[..1], &["Lotus Vale [616.1e] modified"]),
            None
        );
        let more = [enters(1, true, &[("stun", 1)])];
        assert_eq!(label(&ours[..1], &more, &own), None);
        assert_eq!(label(&theirs, &ours, &own), None);
        let another = [enters(3, false, &[]), enters(3, true, &[])];
        assert_eq!(label(&another[..1], &another[1..], &own), None);
        let dies = [ours[0].clone(), mv(4, "graveyard")];
        assert_eq!(label(&dies, &theirs[..1], &own), None);
    }

    #[test]
    fn a_grouping_reading_labels_only_its_own_shape() {
        use GroupingShape::*;
        // Underrealm Lich: the chosen card alone into the hand, then the rest.
        let lich = [
            instead(0, vec![mv(1, "hand")]),
            instead(0, vec![mv(2, "graveyard"), mv(3, "graveyard")]),
        ];
        assert!(ChosenThenRest.matches(&lich, &[one(&lich)]));
        // Not a card put into a hand first, or not both by one replacing effect: another
        // grouping difference.
        let lands = [
            instead(0, vec![mv(2, "graveyard")]),
            instead(0, vec![mv(3, "graveyard")]),
        ];
        assert!(!ChosenThenRest.matches(&lands, &[one(&lands)]));
        for rest in [
            own(lich[1].events.clone()),
            instead(1, lich[1].events.clone()),
        ] {
            let apart = [lich[0].clone(), rest];
            assert!(!ChosenThenRest.matches(&apart, &[one(&apart)]));
        }
        // The same split, but another group differs too.
        let more = [&lich[..], &[own(vec![mv(4, "exile")])]].concat();
        assert!(!ChosenThenRest.matches(&more, &[one(&lich), vec![mv(4, "graveyard")]]));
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
        // Nor tokens, or a land its own effect puts onto the battlefield (Heart of
        // Yavimaya), before what enters with them, which could copy it then (Vesuva).
        let tokens = [first(0, vec![token()]), kalitas[2].clone()];
        assert!(!OneStep.matches(&tokens, &[one(&tokens)]));
        let forest = first(0, vec![mv(1, "graveyard")]);
        let heart = first(0, vec![mv(2, "battlefield")]);
        let vesuva = own(vec![mv(3, "battlefield")]);
        let before = [forest.clone(), heart, vesuva];
        let together = [one(&before[..1]), one(&before[1..])];
        assert!(!OneStep.matches(&before, &together));
        // (Two costs of the one step, both sides having the lands enter together, are.)
        let devoured = own(vec![mv(4, "graveyard")]);
        let costs = [forest, devoured, own(together[1].clone())];
        assert!(OneStep.matches(&costs, &[one(&costs[..2]), together[1].clone()]));
        // What one instruction does split apart (Lotus Vale's "sacrifice two untapped
        // lands instead"): not that reading.
        let lands = [
            first(0, vec![mv(2, "graveyard")]),
            first(0, vec![mv(3, "graveyard")]),
        ];
        assert!(!OneStep.matches(&lands, &[one(&lands)]));
        let vale = [&lands[..], &[own(vec![mv(4, "battlefield")])]].concat();
        assert!(!OneStep.matches(&vale, &[one(&vale)]));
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
}
