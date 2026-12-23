//! Running the reference on a translated group and comparing what happened: the events
//! (destinations, amounts, how permanents enter), their grouping into what our engine
//! performs as the batch and what follows from it, the decisions offered (options and
//! chooser), and the game afterwards.

use crate::translate::{self, Group, Translated};
use mtg_engine::replace_log::*;
use mtg_replace_ref as r;
use mtg_replace_ref::{Answer, DecisionKind, Event, OptionValue, Target, Zone};
use serde::Serialize;
use std::collections::BTreeMap;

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
    // The exile and the token happen as the effect applies, before the other events
    // (Kalitas; and any effect replacing an event with instructions, translated by shape:
    // the reference's application "replaced").
    (
        "] replaced",
        "replacing-instructions-run-as-the-effect-applies",
        GroupingShape::SequencesMoved,
    ),
    // Permanents entering together, some with a cost paid as they enter ("As ~ enters,
    // you may pay 2 life", Breeding Pool, Watery Grave; a modified event, CR 614.1c,
    // 614.6, 614.12b): they enter at the same time as the others; the reference's reading
    // 3 has each one that paid enter after them.
    (
        "] replaced",
        "replacing-instructions-run-as-the-effect-applies",
        GroupingShape::EntriesSplit,
    ),
    // A destruction among several replaced by a zone change ("If this creature would be
    // destroyed, exile it instead.", a test's custom card: no real card has one) is
    // performed as the effect applies, before the other permanents are destroyed.
    (
        "Exile Instead",
        "replacing-instructions-run-as-the-effect-applies",
        GroupingShape::LoneFirst,
    ),
];

/// How the simultaneous groups of a registered grouping reading differ.
#[derive(Clone, Copy)]
enum GroupingShape {
    /// Where the reference has one group, ours has two in a row that make it up: a card
    /// put into a hand alone, then the rest (`dig-chosen-then-rest-separate-moves`).
    ChosenThenRest,
    /// The same groups in another order, and in the same order once the groups of one
    /// exile or one token entering (a replacing sequence's steps) are left out
    /// (`replacing-instructions-run-as-the-effect-applies`).
    SequencesMoved,
    /// Where the reference has one group, ours has one or more lone zone changes and then
    /// the rest, which make it up (`replacing-instructions-run-as-the-effect-applies`: a
    /// modified event performed as its effect applies).
    LoneFirst,
    /// Where ours has one group of permanents entering the battlefield, the reference has
    /// two or more in a row that make it up (`replacing-instructions-run-as-the-effect-applies`:
    /// a permanent whose entering is modified by an effect with a cost enters with the
    /// others).
    EntriesSplit,
}

impl GroupingShape {
    fn matches(self, ours: &[Vec<N>], theirs: &[Vec<N>]) -> bool {
        match self {
            GroupingShape::ChosenThenRest => {
                let (mut i, mut j, mut splits) = (0, 0, 0);
                while i < ours.len() && j < theirs.len() {
                    if ours[i] == theirs[j] {
                        i += 1;
                        j += 1;
                        continue;
                    }
                    let alone_to_hand = matches!(ours[i].as_slice(),
                        [N::Move { to, .. }] if to == "hand");
                    let Some(rest) = ours.get(i + 1) else {
                        return false;
                    };
                    let mut both: Vec<N> = ours[i].iter().chain(rest).cloned().collect();
                    both.sort();
                    if !alone_to_hand || both != theirs[j] {
                        return false;
                    }
                    splits += 1;
                    i += 2;
                    j += 1;
                }
                splits > 0 && i == ours.len() && j == theirs.len()
            }
            GroupingShape::LoneFirst => {
                let (mut i, mut j, mut splits) = (0, 0, 0);
                while i < ours.len() && j < theirs.len() {
                    if ours[i] == theirs[j] {
                        i += 1;
                        j += 1;
                        continue;
                    }
                    // Lone zone changes, then a group, making up theirs[j].
                    let mut k = i;
                    let mut found = None;
                    while k < ours.len() {
                        let mut all: Vec<N> = ours[i..=k].iter().flatten().cloned().collect();
                        all.sort();
                        if k > i && all == theirs[j] {
                            found = Some(k);
                            break;
                        }
                        if !matches!(ours[k].as_slice(), [N::Move { .. }]) {
                            break;
                        }
                        k += 1;
                    }
                    let Some(k) = found else {
                        return false;
                    };
                    splits += 1;
                    i = k + 1;
                    j += 1;
                }
                splits > 0 && i == ours.len() && j == theirs.len()
            }
            GroupingShape::EntriesSplit => {
                let entering = |g: &[N]| {
                    g.iter()
                        .all(|n| matches!(n, N::Move { to, .. } if to == "battlefield"))
                };
                let (mut i, mut j, mut splits) = (0, 0, 0);
                while i < ours.len() && j < theirs.len() {
                    if ours[i] == theirs[j] {
                        i += 1;
                        j += 1;
                        continue;
                    }
                    if !entering(&ours[i]) {
                        return false;
                    }
                    // theirs[j..=k] make up ours[i].
                    let mut k = j;
                    let mut found = None;
                    while k < theirs.len() && entering(&theirs[k]) {
                        let mut all: Vec<N> = theirs[j..=k].iter().flatten().cloned().collect();
                        all.sort();
                        if k > j && all == ours[i] {
                            found = Some(k);
                            break;
                        }
                        k += 1;
                    }
                    let Some(k) = found else {
                        return false;
                    };
                    splits += 1;
                    i += 1;
                    j = k + 1;
                }
                splits > 0 && i == ours.len() && j == theirs.len()
            }
            GroupingShape::SequencesMoved => {
                let mut a = ours.to_vec();
                let mut b = theirs.to_vec();
                a.sort();
                b.sort();
                if a != b {
                    return false;
                }
                // (A replacing sequence's step: zone changes to one zone, "exile that many
                // cards from the top of their library", or a token entering.)
                let step = |g: &&Vec<N>| {
                    let one_zone = match g.first() {
                        Some(N::Move { to, .. }) => g
                            .iter()
                            .all(|n| matches!(n, N::Move { to: t, .. } if t == to)),
                        _ => false,
                    };
                    !one_zone && !matches!(g.as_slice(), [N::TokenEnters { .. }])
                };
                let a: Vec<&Vec<N>> = ours.iter().filter(step).collect();
                let b: Vec<&Vec<N>> = theirs.iter().filter(step).collect();
                a == b
            }
        }
    }
}

/// Whether the groups differ only in when the permanents `own`, whose own ability replaces
/// their entering ("If this land would enter, sacrifice a Forest instead. If you do, put this
/// land onto the battlefield. If you don't, put it into its owner's graveyard."), are moved:
/// ours does what the abilities say first, then moves those permanents with the event's other
/// objects; the reference moves the others, then for each of them does what its ability says
/// and moves it alone (its reading 3; `replacing-instructions-run-as-the-effect-applies`).
fn own_entries_last(ours: &[Vec<N>], theirs: &[Vec<N>], own: &[u32]) -> bool {
    let own_alone = |g: &Vec<N>| matches!(g.as_slice(), [N::Move { obj, .. }] if own.contains(obj));
    let Some(first_alone) = theirs.iter().position(own_alone) else {
        return false;
    };
    let alone: Vec<N> = theirs
        .iter()
        .filter(|g| own_alone(g))
        .flatten()
        .cloned()
        .collect();
    let mut ours = ours.to_vec();
    let Some(event) = ours
        .iter()
        .position(|g| alone.iter().all(|n| g.contains(n)))
    else {
        return false;
    };
    let others: Vec<N> = ours
        .remove(event)
        .into_iter()
        .filter(|n| !alone.contains(n))
        .collect();
    let mut rest: Vec<Vec<N>> = theirs.iter().filter(|g| !own_alone(g)).cloned().collect();
    if !others.is_empty() {
        // The others go before any of them.
        let Some(i) = theirs[..first_alone].iter().position(|g| *g == others) else {
            return false;
        };
        rest.remove(i);
    }
    ours.sort();
    rest.sort();
    ours == rest
}

/// The corpus's life floors ("damage that would reduce your life total to less than 1").
const LIFE_FLOORS: &[&str] = &["Worship", "Fortune Thief"];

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

/// Which registered reading explains a disagreement, if one does (`GROUPING_READINGS`,
/// and `damage-life-loss-per-source`: ours has a life loss event for each source's
/// damage, the reference one for each player, with the same totals; and so it offers an
/// order among the same effects once for each).
fn registered_reading(
    findings: &[Finding],
    ours: &[N],
    theirs: &[N],
    our_offered: &[(u32, Vec<r::EffectId>)],
    ref_offered: &[(u32, Vec<r::EffectId>)],
    ref_applied: &[String],
    groups: Option<&(Vec<Vec<N>>, Vec<Vec<N>>)>,
    kinds: &EffectKinds,
    facts: &LabelFacts,
) -> Option<&'static str> {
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
    // A permanent whose own effect replaced its entering after another had said whether it
    // enters tapped: in ours what that one said is lost with the event it modified, the
    // reference's modified event carries it on. That's a land played with a permission whose
    // terms say it enters tapped (ours untapped: `land-played-this-way-enters-tapped-is-ordered`),
    // or one put onto the battlefield tapped that an "enter untapped" effect (Spelunking) was
    // applied to (ours tapped, as the instruction says:
    // `own-instead-keeps-how-the-instruction-has-it-enter`).
    if findings.iter().all(|f| f.kind == "events") {
        let (oa, ob) = multiset_diff(ours, theirs);
        // The object, if whether it's tapped is the only difference, and whether it is in ours.
        let differs_in_tapped = match (oa.as_slice(), ob.as_slice()) {
            (
                [N::Move {
                    obj: a,
                    to: ta,
                    tapped: a_tapped,
                    counters: ca,
                    controller: la,
                    copy_of: pa,
                    back: ba,
                }],
                [N::Move {
                    obj: b,
                    to: tb,
                    tapped: b_tapped,
                    counters: cb,
                    controller: lb,
                    copy_of: pb,
                    back: bb,
                }],
            ) if a == b
                && ta == "battlefield"
                && ta == tb
                && a_tapped != b_tapped
                && (ca, la, pa, ba) == (cb, lb, pb, bb) =>
            {
                Some((*a, *a_tapped))
            }
            _ => None,
        };
        let permission = ref_applied
            .iter()
            .any(|a| a.starts_with("Lightstall Inquisitor") || a.starts_with("Kaldring"));
        let own_replaced = ref_applied.iter().any(|a| a.ends_with("] replaced"));
        match differs_in_tapped {
            Some((_, false)) if permission && own_replaced => {
                return Some("land-played-this-way-enters-tapped-is-ordered");
            }
            Some((o, true)) if facts.untapped_before_its_own.contains(&o) => {
                return Some("own-instead-keeps-how-the-instruction-has-it-enter");
            }
            _ => {}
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
    // A life floor that looked at the life the same damage event gains: only the life
    // lost (and so the life total afterwards) differs, for a player who gains life in it.
    // (The reference's floor may have reduced the loss to nothing: no event, 119.10.)
    let kinds_in = |ks: &[&str]| findings.iter().all(|f| ks.contains(&f.kind.as_str()));
    let (oa, ob) = multiset_diff(ours, theirs);
    let only = |v: &[N], f: fn(&N) -> bool| !v.is_empty() && v.iter().all(f);
    let gains = |p: u32| {
        ours.iter()
            .any(|n| matches!(n, N::GainLife { player, .. } if *player == p))
    };
    if kinds_in(&["events", "end state"])
        && only(&oa, |n| matches!(n, N::LoseLife { .. }))
        && ob.iter().all(|n| matches!(n, N::LoseLife { .. }))
        && oa
            .iter()
            .all(|n| matches!(n, N::LoseLife { player, .. } if gains(*player)))
        && {
            // (Ours lost more: the reference's floor applied to the loss alone.)
            let (lo, lt) = (life_lost(ours), life_lost(theirs));
            lo.iter()
                .all(|(p, (n, _))| *n >= lt.get(p).map_or(0, |(m, _)| *m))
        }
        && LIFE_FLOORS
            .iter()
            .any(|c| ref_applied.iter().any(|a| a.starts_with(c)))
    {
        return Some("life-floor-counts-life-gained-in-the-same-damage-event");
    }
    // (Counters damage dealt at the same time causes, put by different players, were
    // labelled `damage-counters-put-by-different-players-are-separate-events` until
    // nversion-replacement-4: the reference now has them separate events too, its reading
    // 6, so a difference there is a finding.)
    // A token a replacing sequence creates (Kalitas's Zombie) gets the counters of an
    // "enters with" effect whose source left the battlefield in the same event (Grumgully,
    // the Generous dying with the creature Kalitas exiles): ours applies the effects that
    // existed as the event was proposed (614.4, Rhythm of the Wild's ruling); the
    // reference's reading 3 performs the sequence after the event, when the source is gone
    // (`replacing-instructions-run-as-the-effect-applies`, its alternative A).
    {
        let (oa, ob) = multiset_diff(ours, theirs);
        let tokens = |v: &[N]| -> Option<Vec<(u32, bool)>> {
            v.iter()
                .map(|n| match n {
                    N::TokenEnters {
                        controller, tapped, ..
                    } => Some((*controller, *tapped)),
                    _ => None,
                })
                .collect()
        };
        let count = |v: &[N]| -> u32 {
            v.iter()
                .map(|n| match n {
                    N::TokenEnters { counters, .. } => counters.iter().map(|(_, k)| *k).sum(),
                    _ => 0,
                })
                .sum()
        };
        if kinds_in(&["events"])
            && !oa.is_empty()
            && tokens(&oa).is_some()
            && tokens(&oa) == tokens(&ob)
            && count(&oa) > count(&ob)
            && ref_applied.iter().any(|a| a.ends_with("] replaced"))
            && facts.entry_counters_of_a_source_that_left
        {
            return Some("replacing-instructions-run-as-the-effect-applies");
        }
    }
    // Permanents whose own ability replaces their entering (Lotus Vale, Mox Diamond). In ours
    // what the ability has their controller do comes first, then they move with the event's
    // other objects; it can't take one of those (614.13a), nor what another of them took
    // (614.12b). The reference does it once the others have moved, having judged it possible
    // before anything moved: so it takes one that has just entered, or falls short though the
    // permanent then enters (`replacing-instructions-run-as-the-effect-applies`, its
    // alternative A).
    let asked = |f: &Finding| f.kind == "decision" && facts.asked_over_the_event_only;
    if !facts.own_replaced.is_empty() && findings.iter().all(|f| f.kind == "events" || asked(f)) {
        let (oa, ob) = multiset_diff(ours, theirs);
        let enters = |v: &[N], o: u32| {
            v.iter()
                .any(|n| matches!(n, N::Move { obj, to, .. } if *obj == o && to == "battlefield"))
        };
        // An object of the event that a sequence took after it entered.
        let taken = |n: &&N| {
            matches!(n, N::Move { obj, to, .. }
                if to != "battlefield" && enters(ours, *obj) && enters(theirs, *obj))
        };
        // The permanents themselves: kept out in ours, put onto the battlefield in theirs.
        let own = |v: &[&N], entering: bool| -> Option<Vec<u32>> {
            let mut objs = v
                .iter()
                .map(|n| match n {
                    N::Move { obj, to, .. }
                        if facts.own_replaced.contains(obj)
                            && (to == "battlefield") == entering =>
                    {
                        Some(*obj)
                    }
                    _ => None,
                })
                .collect::<Option<Vec<u32>>>()?;
            objs.sort();
            Some(objs)
        };
        let (took, put_there): (Vec<&N>, Vec<&N>) = ob.iter().partition(taken);
        let kept_out = own(&oa.iter().collect::<Vec<_>>(), false);
        if kept_out.is_some()
            && kept_out == own(&put_there, true)
            && (!took.is_empty() || !put_there.is_empty() && facts.sequence_fell_short)
        {
            return Some("replacing-instructions-run-as-the-effect-applies");
        }
    }
    if findings.iter().any(|f| f.kind == "grouping")
        && findings.iter().all(|f| f.kind == "grouping" || asked(f))
        && groups.is_some_and(|(o, t)| own_entries_last(o, t, &facts.own_replaced))
    {
        return Some("replacing-instructions-run-as-the-effect-applies");
    }
    if findings.len() == 1 && findings[0].kind == "grouping" {
        let (o, t) = groups?;
        return GROUPING_READINGS
            .iter()
            .find(|(card, _, shape)| {
                ref_applied
                    .iter()
                    .any(|a| a.starts_with(card) || (card.starts_with(']') && a.contains(card)))
                    && shape.matches(o, t)
                    // (Permanents entering apart in the reference: only because one of them
                    // paid a cost as it entered, its reading 3.)
                    && (!matches!(shape, GroupingShape::EntriesSplit) || facts.entry_cost)
            })
            .map(|(_, id, _)| *id);
    }
    None
}

/// What a label needs beyond the events and the effects' names: the kinds of effects the
/// two sides applied (so that a label requires its reading's shape, not just a card).
#[derive(Default)]
struct LabelFacts {
    /// The reference applied an entering cost ("As ~ enters, you may pay 2 life. If you
    /// don't, it enters tapped": `enter_optional_cost`), whose permanent its reading 3 has
    /// enter after the step's others.
    entry_cost: bool,
    /// Ours applied an "enters with ... counters" effect that the reference didn't, whose
    /// source left the battlefield in the group's events (Grumgully, the Generous dying
    /// in the event whose replacement creates Kalitas's Zombie).
    entry_counters_of_a_source_that_left: bool,
    /// The permanents whose own ability the reference applied to replace their entering
    /// (Lotus Vale, Mox Diamond; Breeding Pool, if the cost was paid).
    own_replaced: Vec<u32>,
    /// Those of them to whose entering the reference had applied an "enters untapped" effect
    /// before (Spelunking).
    untapped_before_its_own: Vec<u32>,
    /// The reference couldn't do all of what a replacing sequence says ("only 0 of 2
    /// possible"): what it was to take had moved.
    sequence_fell_short: bool,
    /// Choices only one side offered are all the reference's: whether to do what an effect
    /// says ("you may discard a land card instead"), or which objects to take for it, one
    /// that entered in the event among them.
    asked_over_the_event_only: bool,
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
    Objects(Vec<u32>),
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
                    let objs: Vec<u32> = es
                        .iter()
                        .filter_map(|e| e.get("Object").and_then(|n| n.as_u64()))
                        .map(|n| n as u32)
                        .collect();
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
                        out.push(Pick::Objects(objs));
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
            (DecisionKind::CopyChoice, Pick::Objects(os)) if os.len() == 1 => {
                let v = OptionValue::Object(os[0]);
                d.options.contains(&v).then_some(Answer::Value(v))
            }
            (DecisionKind::CopyChoice, Pick::Optional(false, _)) => {
                Some(Answer::Value(OptionValue::No))
            }
            (DecisionKind::CopyChoice, Pick::Objects(os)) if os.is_empty() => {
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
            (DecisionKind::ChooseObjects, Pick::Objects(os)) => {
                let vs: Vec<OptionValue> = os.iter().map(|o| OptionValue::Object(*o)).collect();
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

/// The objects whose destruction (a primary event's result) became a zone change that
/// follows from it in the group: the zone change stands for it.
fn superseded(g: &Group) -> Vec<u32> {
    g.primary
        .iter()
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
    let known: Vec<u32> = g
        .primary
        .iter()
        .flat_map(|r| r.state.objects.iter().map(|o| o.id))
        .collect();
    // (An object two of the events' objects became — a creature that died and the card
    // returned from the graveyard — is named as the latest of them, the one it came from.)
    let mut back: BTreeMap<u32, u32> = BTreeMap::new();
    for (o, n) in after.map(|a| a.renamed.as_slice()).unwrap_or_default() {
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
    };
    let mut t = match translate::translate(g, &back) {
        Ok(t) => t,
        Err(e) => {
            c.status = Status::Skipped(e);
            return c;
        }
    };
    c.cards = t.cards.clone();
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
        if let Pick::Objects(os) = p {
            for o in os.iter_mut() {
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
    // The simultaneous groups of each side, when they were compared (ours, reference).
    let mut grouping: Option<(Vec<Vec<N>>, Vec<Vec<N>>)> = None;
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
        let mut ours_groups: Vec<Vec<N>> = Vec::new();
        for rec in &g.primary {
            let mut last: Option<u64> = None;
            let gone = nested_superseded(rec);
            for n in &rec.nested {
                let ns: Vec<N> = n
                    .results
                    .iter()
                    .filter(|e| !destroyed_in(e, &gone))
                    .filter_map(|e| ours(e, rec))
                    .collect();
                match ours_groups.last_mut() {
                    Some(x) if n.batch.is_some() && n.batch == last => x.extend(ns),
                    _ => ours_groups.push(ns),
                }
                last = n.batch;
            }
        }
        // A later batch as the primary ones: what its replacements did as they applied
        // (nested pipeline calls, by the batch each belongs to), then its own events.
        let later_groups = |pre: bool| {
            let mut out: Vec<Vec<N>> = Vec::new();
            // (The batch, its nested groups, its own events.)
            let mut cur: Option<(Option<u64>, Vec<Vec<N>>, Vec<N>)> = None;
            let flush = |cur: &mut Option<(Option<u64>, Vec<Vec<N>>, Vec<N>)>,
                         out: &mut Vec<Vec<N>>| {
                if let Some((_, nested, own)) = cur.take() {
                    out.extend(nested);
                    out.push(own);
                }
            };
            for rec in g.later.iter().filter(|r| r.pre == pre) {
                let same =
                    matches!(&cur, Some((b, _, _)) if rec.batch.is_some() && *b == rec.batch);
                if !same {
                    flush(&mut cur, &mut out);
                    cur = Some((rec.batch, vec![], vec![]));
                }
                let Some((_, nested, own)) = cur.as_mut() else {
                    continue;
                };
                let mut last: Option<u64> = None;
                for n in &rec.nested {
                    let ns: Vec<N> = n.results.iter().filter_map(|e| ours(e, rec)).collect();
                    match nested.last_mut() {
                        Some(x) if n.batch.is_some() && n.batch == last => x.extend(ns),
                        _ => nested.push(ns),
                    }
                    last = n.batch;
                }
                own.extend(rec.results.iter().filter_map(|e| ours(e, rec)));
            }
            flush(&mut cur, &mut out);
            out
        };
        ours_groups.extend(later_groups(true));
        ours_groups.push(
            g.primary
                .iter()
                .flat_map(|rec| {
                    rec.results
                        .iter()
                        .filter(|e| kept(e))
                        .filter_map(move |e| ours(e, rec))
                })
                .collect(),
        );
        ours_groups.extend(later_groups(false));
        let seq = |groups: Vec<Vec<N>>| -> Vec<Vec<N>> {
            groups
                .into_iter()
                .map(|v| {
                    // (Counters are compared with the events: ours puts a permanent's own
                    // as it enters, after the zone change.)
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
                })
                .filter(|v| !v.is_empty())
                .collect()
        };
        let ours_seq = seq(ours_groups
            .into_iter()
            .map(|v| {
                v.into_iter()
                    .map(|n| back_to_original(n, &back))
                    .filter(|n| !entering_refused(n))
                    .collect()
            })
            .collect());
        let theirs_seq = seq(out
            .groups
            .iter()
            .map(|grp| {
                grp.iter()
                    .filter_map(|e| theirs(e, &t.input.state))
                    .collect()
            })
            .collect());
        if ours_seq != theirs_seq {
            findings.push(Finding {
                kind: "grouping".into(),
                detail: format!(
                    "simultaneous groups in order: ours {ours_seq:?}, reference {theirs_seq:?}"
                ),
            });
        }
        grouping = Some((ours_seq, theirs_seq));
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
    // Other decisions the reference offered that we have no answer for.
    let mut used = vec![false; pool.len()];
    let mut asked_over_the_event_only = true;
    for d in &out.decisions {
        if answer_for(d, &pool, &mut used).is_none() && d.kind != DecisionKind::ApplyEffect {
            asked_over_the_event_only &= match d.kind {
                DecisionKind::Optional => true,
                DecisionKind::ChooseObjects => d.options.iter().any(|o| {
                    matches!(o, OptionValue::Object(o) if theirs_v.iter().any(|n| {
                        matches!(n, N::Move { obj, to, .. } if obj == o && to == "battlefield")
                    }))
                }),
                _ => false,
            };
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
            asked_over_the_event_only = false;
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
        let ref_effect = |id: r::EffectId| t.input.effects.iter().find(|e| e.id == id);
        let entry_cost = out.applications.iter().any(|a| {
            a.result == "replaced"
                && ref_effect(a.effect)
                    .is_some_and(|e| matches!(e.action, r::Action::EnterOptionalCost { .. }))
        });
        // Objects that left the battlefield in the group's events.
        let left: Vec<u32> = g
            .all()
            .flat_map(|r| {
                std::iter::once(&r.event).chain(r.results.iter()).chain(
                    r.nested
                        .iter()
                        .flat_map(|n| std::iter::once(&n.event).chain(n.results.iter())),
                )
            })
            .filter_map(|e| match e {
                EvSnap::Move { obj, from, to, .. }
                    if from == "battlefield" && to != "battlefield" =>
                {
                    Some(*obj)
                }
                _ => None,
            })
            .collect();
        let enters_with = |a: &r::Action| match a {
            r::Action::EnterWithCounters { .. } => true,
            r::Action::All { actions } => actions
                .iter()
                .any(|x| matches!(x, r::Action::EnterWithCounters { .. })),
            _ => false,
        };
        let entry_counters_of_a_source_that_left = g
            .steps()
            .filter(|s| !s.declined)
            .filter_map(|s| s.cands.get(s.picked))
            .any(|cand| {
                cand.source.is_some_and(|src| left.contains(&src))
                    && t.effect_of(cand).is_some_and(|id| {
                        !out.applications.iter().any(|a| a.effect == id)
                            && ref_effect(id).is_some_and(|e| enters_with(&e.action))
                    })
            });
        let entering = |a: &r::Application| match &a.event {
            Event::ZoneChange(z) if z.to == Zone::Battlefield => Some(z.object),
            _ => None,
        };
        let own_at: Vec<(usize, u32)> = out
            .applications
            .iter()
            .enumerate()
            .filter(|(_, a)| a.result == "replaced")
            .filter_map(|(i, a)| {
                let o = entering(a)?;
                (ref_effect(a.effect)?.source == Some(o)).then_some((i, o))
            })
            .collect();
        let untapped_before_its_own = own_at
            .iter()
            .filter(|(i, o)| {
                out.applications[..*i].iter().any(|a| {
                    entering(a) == Some(*o)
                        && ref_effect(a.effect).is_some_and(|e| {
                            matches!(e.action, r::Action::EnterTapped { tapped: false })
                        })
                })
            })
            .map(|(_, o)| *o)
            .collect();
        let own_replaced = own_at.into_iter().map(|(_, o)| o).collect();
        let facts = LabelFacts {
            entry_cost,
            entry_counters_of_a_source_that_left,
            own_replaced,
            untapped_before_its_own,
            sequence_fell_short: out
                .ignored
                .iter()
                .any(|i| i.reason.starts_with("only ") && i.reason.contains("possible")),
            asked_over_the_event_only,
        };
        c.reading = registered_reading(
            &findings,
            &ours_v,
            &theirs_v,
            &our_offered,
            &ref_offered,
            &c.ref_applied,
            grouping.as_ref(),
            &EffectKinds::of(&t.input),
            &facts,
        );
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
    use super::{
        own_entries_last, registered_reading, EffectKinds, Finding, GroupingShape, LabelFacts, N,
    };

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

    #[test]
    fn a_grouping_reading_labels_only_its_own_shape() {
        use GroupingShape::*;
        // Underrealm Lich: the chosen card alone into the hand, then the rest.
        let lich_ours = vec![
            vec![mv(1, "hand")],
            vec![mv(2, "graveyard"), mv(3, "graveyard")],
        ];
        let lich_ref = vec![sorted(vec![
            mv(1, "hand"),
            mv(2, "graveyard"),
            mv(3, "graveyard"),
        ])];
        assert!(ChosenThenRest.matches(&lich_ours, &lich_ref));
        // Not a card put into a hand first: another grouping difference.
        let split = vec![vec![mv(2, "graveyard")], vec![mv(3, "graveyard")]];
        let together = vec![sorted(vec![mv(2, "graveyard"), mv(3, "graveyard")])];
        assert!(!ChosenThenRest.matches(&split, &together));
        // The same split, but another group differs too.
        let mut more = lich_ours.clone();
        more.push(vec![mv(4, "exile")]);
        let mut other = lich_ref.clone();
        other.push(vec![mv(4, "graveyard")]);
        assert!(!ChosenThenRest.matches(&more, &other));
        // Kalitas: its exile and token as it applies, before the other deaths.
        let kalitas_ours = vec![
            vec![mv(61, "exile")],
            vec![token()],
            sorted(vec![mv(60, "graveyard"), mv(63, "graveyard")]),
        ];
        let kalitas_ref = vec![
            sorted(vec![mv(60, "graveyard"), mv(63, "graveyard")]),
            vec![mv(61, "exile")],
            vec![token()],
        ];
        assert!(SequencesMoved.matches(&kalitas_ours, &kalitas_ref));
        // Deaths split apart on one side: not that reading.
        let deaths_split = vec![
            vec![mv(61, "exile")],
            vec![token()],
            vec![mv(60, "graveyard")],
            vec![mv(63, "graveyard")],
        ];
        assert!(!SequencesMoved.matches(&deaths_split, &kalitas_ref));
        assert!(!SequencesMoved.matches(&split, &together));
        // Breeding Pool and Watery Grave entering together: the reference has the one that
        // paid enter after the other.
        let lands = |o: u32, tapped: bool| N::Move {
            obj: o,
            to: "battlefield".into(),
            tapped,
            counters: vec![],
            controller: Some(0),
            copy_of: None,
            back: false,
        };
        let pools_ours = vec![sorted(vec![lands(60, true), lands(61, false)])];
        let pools_ref = vec![vec![lands(60, true)], vec![lands(61, false)]];
        assert!(EntriesSplit.matches(&pools_ours, &pools_ref));
        // Not when one side enters something else, or splits what isn't entering.
        let other_ref = vec![vec![lands(60, true)], vec![lands(61, true)]];
        assert!(!EntriesSplit.matches(&pools_ours, &other_ref));
        assert!(!EntriesSplit.matches(&together, &split));
        assert!(!EntriesSplit.matches(&pools_ref, &pools_ours));
    }

    #[test]
    fn the_token_counter_label_needs_an_effect_whose_source_left() {
        // Kalitas's Zombie with Grumgully's counter in ours, without in the reference.
        let ours = vec![N::TokenEnters {
            controller: 0,
            tapped: false,
            counters: vec![("+1/+1".into(), 1)],
            obj: 0,
        }];
        let theirs = vec![token()];
        let findings = vec![Finding {
            kind: "events".into(),
            detail: String::new(),
        }];
        let applied = vec!["Kalitas, Traitor of Ghet [616.1e] replaced".to_string()];
        let label = |facts: &LabelFacts| {
            registered_reading(
                &findings,
                &ours,
                &theirs,
                &[],
                &[],
                &applied,
                None,
                &EffectKinds::default(),
                facts,
            )
        };
        let left = LabelFacts {
            entry_counters_of_a_source_that_left: true,
            ..Default::default()
        };
        assert_eq!(
            label(&left),
            Some("replacing-instructions-run-as-the-effect-applies")
        );
        // A counter ours gives for any other reason is a finding.
        assert_eq!(label(&LabelFacts::default()), None);
    }

    #[test]
    fn the_entries_split_label_needs_an_entering_cost() {
        let lands = |o: u32, tapped: bool| N::Move {
            obj: o,
            to: "battlefield".into(),
            tapped,
            counters: vec![],
            controller: Some(0),
            copy_of: None,
            back: false,
        };
        let groups = (
            vec![sorted(vec![lands(60, true), lands(61, false)])],
            vec![vec![lands(60, true)], vec![lands(61, false)]],
        );
        let findings = vec![Finding {
            kind: "grouping".into(),
            detail: String::new(),
        }];
        let applied = vec!["Breeding Pool [616.1e] replaced".to_string()];
        let label = |facts: &LabelFacts| {
            registered_reading(
                &findings,
                &[],
                &[],
                &[],
                &[],
                &applied,
                Some(&groups),
                &EffectKinds::default(),
                facts,
            )
        };
        let cost = LabelFacts {
            entry_cost: true,
            ..Default::default()
        };
        assert_eq!(
            label(&cost),
            Some("replacing-instructions-run-as-the-effect-applies")
        );
        assert_eq!(label(&LabelFacts::default()), None);
    }

    #[test]
    fn a_permanent_its_own_ability_puts_there_may_enter_apart_only_in_the_reference() {
        // Lotus Vale (60) entering with another land (61) for the lands 50 and 51.
        let sacrificed = sorted(vec![mv(50, "graveyard"), mv(51, "graveyard")]);
        let ours = vec![
            sacrificed.clone(),
            sorted(vec![mv(60, "battlefield"), mv(61, "battlefield")]),
        ];
        let theirs = vec![
            vec![mv(61, "battlefield")],
            sacrificed.clone(),
            vec![mv(60, "battlefield")],
        ];
        assert!(own_entries_last(&ours, &theirs, &[60]));
        // Not for a permanent without such an ability, nor the other way around, nor if
        // something else differs.
        assert!(!own_entries_last(&ours, &theirs, &[]));
        assert!(!own_entries_last(&ours, &theirs, &[61]));
        assert!(!own_entries_last(&theirs, &ours, &[60]));
        let mut split = theirs.clone();
        split[1] = vec![mv(50, "graveyard")];
        split.insert(2, vec![mv(51, "graveyard")]);
        assert!(!own_entries_last(&ours, &split, &[60]));
        // Not paid for: it goes to the graveyard as the other enters.
        let ours = vec![sorted(vec![mv(60, "graveyard"), mv(61, "battlefield")])];
        let theirs = vec![vec![mv(61, "battlefield")], vec![mv(60, "graveyard")]];
        assert!(own_entries_last(&ours, &theirs, &[60]));
    }

    #[test]
    fn what_a_sequence_takes_of_the_event_is_the_registered_reading() {
        // Heart of Yavimaya (60) entering with a Forest (61), the only one.
        let ours = vec![mv(60, "graveyard"), mv(61, "battlefield")];
        let label = |theirs: &[N], kinds: &[(&str, &str)], facts: &LabelFacts| {
            let findings: Vec<Finding> = kinds
                .iter()
                .map(|(kind, detail)| Finding {
                    kind: kind.to_string(),
                    detail: detail.to_string(),
                })
                .collect();
            registered_reading(
                &findings,
                &ours,
                theirs,
                &[],
                &[],
                &["Heart of Yavimaya [616.1e] replaced".to_string()],
                None,
                &EffectKinds::default(),
                facts,
            )
        };
        let reading = Some("replacing-instructions-run-as-the-effect-applies");
        let own = || LabelFacts {
            own_replaced: vec![60],
            ..Default::default()
        };
        let events = [("events", "")];
        // The reference sacrifices the Forest that has just entered, whether or not Heart of
        // Yavimaya then enters.
        let entered = vec![mv(60, "battlefield"), mv(61, "battlefield")];
        let took_it = [&entered[..], &[mv(61, "graveyard")]].concat();
        let kept_out = [&ours[..], &[mv(61, "graveyard")]].concat();
        for theirs in [&took_it, &kept_out] {
            assert_eq!(label(theirs, &events, &own()), reading);
            assert_eq!(label(theirs, &events, &LabelFacts::default()), None);
        }
        // Nothing of the event taken: a finding, unless the sequence fell short.
        assert_eq!(label(&entered, &events, &own()), None);
        let short = || LabelFacts {
            sequence_fell_short: true,
            ..own()
        };
        assert_eq!(label(&entered, &events, &short()), reading);
        // Another permanent going somewhere else, a choice about something else, or another
        // end state is a finding too.
        let more = [&entered[..], &[mv(62, "exile")]].concat();
        assert_eq!(label(&more, &events, &short()), None);
        let asked = [("events", ""), ("decision", "reference only: ...")];
        assert_eq!(label(&entered, &asked, &short()), None);
        let over_the_event = LabelFacts {
            asked_over_the_event_only: true,
            ..short()
        };
        assert_eq!(label(&entered, &asked, &over_the_event), reading);
        let state = [("events", ""), ("end state", "life: ...")];
        assert_eq!(label(&entered, &state, &over_the_event), None);
    }

    #[test]
    fn a_tapped_entry_is_the_registered_reading_only_after_an_untapping_effect() {
        // Splendid Reclamation returns Lotus Vale (60) tapped; Spelunking, applied before the
        // land's own effect, untaps it only in the reference.
        let label = |ours: bool, theirs: bool, facts: &LabelFacts| {
            let enter = |tapped| {
                let N::Move {
                    obj,
                    to,
                    counters,
                    controller,
                    copy_of,
                    back,
                    ..
                } = mv(60, "battlefield")
                else {
                    unreachable!()
                };
                vec![N::Move {
                    obj,
                    to,
                    tapped,
                    counters,
                    controller,
                    copy_of,
                    back,
                }]
            };
            registered_reading(
                &[Finding {
                    kind: "events".into(),
                    detail: String::new(),
                }],
                &enter(ours),
                &enter(theirs),
                &[],
                &[],
                &[
                    "Spelunking [616.1e] modified".to_string(),
                    "Lotus Vale [616.1e] replaced".to_string(),
                ],
                None,
                &EffectKinds::default(),
                facts,
            )
        };
        let facts = LabelFacts {
            own_replaced: vec![60],
            untapped_before_its_own: vec![60],
            ..Default::default()
        };
        assert_eq!(
            label(true, false, &facts),
            Some("own-instead-keeps-how-the-instruction-has-it-enter")
        );
        assert_eq!(label(false, true, &facts), None);
        let other = LabelFacts {
            own_replaced: vec![60],
            ..Default::default()
        };
        assert_eq!(label(true, false, &other), None);
    }
}
