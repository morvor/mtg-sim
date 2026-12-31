//! Helpers for the `vg6d_*` structure-coverage tests (item `verified-gap-6`): triggered
//! abilities that destroy, exile, deal damage or put +1/+1 counters, second half. Most cases
//! compare the whole game before and after an ability resolves ([`res`]): what it did is
//! listed exactly, so that anything it did to another object or player, or didn't do, shows.

#![allow(dead_code)]

pub use super::vg4a_common::{fork, last_modes, modes, modes_asked};
pub use super::vg4b_common::yn;
pub use super::vg4e_common::{names, revealed_by, stack_library, was_revealed};
pub use super::vg4f_common::{dealt, lore, one_at, p1, plus, quiet};
pub use super::vg6_common::*;
use mtg_engine::ability::{vars, Effect, LibraryPosition, Sel};
use mtg_engine::card::card;
use mtg_engine::eval::Ctx;
use mtg_engine::game::Game;
use mtg_engine::object::{FaceState, ObjKind, StackKind};
use mtg_engine::replacement::{EtbInfo, MoveEv, TokenCreate};
use std::collections::BTreeMap;

/// What an object looks like, for comparison.
#[derive(Clone, PartialEq)]
struct Look {
    label: String,
    zone: Zone,
    pt: Option<(i32, i32)>,
    marks: Vec<String>,
    kws: Vec<String>,
    counters: BTreeMap<String, u32>,
    damage: u32,
    controller: PlayerId,
    on: Option<Entity>,
}

/// The whole game at a moment: every card and permanent, and every player's life total,
/// counters and unspent mana.
pub struct Snap {
    objs: Vec<(ObjectId, Look)>,
    players: Vec<(i32, BTreeMap<String, u32>)>,
    shuffles: usize,
    questions: usize,
}

fn zone_name(z: Zone) -> String {
    match z {
        Zone::Library(p) => format!("L{}", p.0),
        Zone::Hand(p) => format!("H{}", p.0),
        Zone::Graveyard(p) => format!("G{}", p.0),
        Zone::Battlefield => "B".into(),
        Zone::Stack => "S".into(),
        Zone::Exile => "X".into(),
        Zone::Command => "C".into(),
        z => format!("{z:?}"),
    }
}

fn look(t: &TestGame, id: ObjectId) -> Look {
    let o = t.obj_now(id);
    let name = match o.chars.name.as_str() {
        "" => "?",
        n => n,
    };
    let bf = o.zone == Zone::Battlefield;
    let at = if bf {
        o.controller.0.to_string()
    } else {
        zone_name(o.zone)
    };
    let mut marks = vec![];
    for (b, m) in [
        (o.tapped, "tapped"),
        (o.face_down, "face down"),
        (bf && t.g.is_attacking(o.id), "attacking"),
        (bf && t.g.is_blocking(o.id), "blocking"),
        (bf && o.face == FaceState::Back, "back"),
    ] {
        if b {
            marks.push(m.to_string());
        }
    }
    let mut kws: Vec<String> = o
        .chars
        .keywords()
        .map(|k| k.kind.name().to_lowercase())
        .collect();
    kws.sort();
    Look {
        label: format!("{name}@{at}"),
        zone: o.zone,
        pt: (bf && o.is_creature()).then(|| t.pt(id)),
        marks,
        kws: if bf { kws } else { vec![] },
        counters: o
            .counters
            .iter()
            .filter(|(_, n)| **n > 0)
            .map(|(k, n)| (k.to_string(), *n))
            .collect(),
        damage: o.damage,
        controller: o.controller,
        on: o.attached_to,
    }
}

/// Every card and permanent there is, in any zone (abilities on the stack are none).
fn everything(t: &TestGame) -> Vec<ObjectId> {
    let mut v = t.g.battlefield.clone();
    v.extend(t.g.exile.iter().chain(&t.g.command));
    v.extend(t.g.stack.iter().filter(|s| t.g.obj(**s).card.is_some()));
    for p in &t.g.players {
        v.extend(p.library.iter().chain(&p.hand).chain(&p.graveyard));
    }
    v
}

/// Notes the whole game.
pub fn snap(t: &mut TestGame) -> Snap {
    t.g.recompute();
    let objs = everything(t).into_iter().map(|i| (i, look(t, i))).collect();
    let counters = |p: &mtg_engine::game::Player| {
        let counters = p.counters.iter().map(|(k, n)| (k.to_string(), *n));
        let mana = ManaType::ALL.map(|m| (format!("mana {m:?}"), p.mana_pool.count(m) as u32));
        counters.chain(mana).filter(|(_, n)| *n > 0).collect()
    };
    let shuffled = |e: &&Event| matches!(e, Event::Shuffled { .. });
    Snap {
        objs,
        players: t.g.players.iter().map(|p| (p.life, counters(p))).collect(),
        shuffles: t.g.turn_events.iter().filter(shuffled).count(),
        questions: yn(t),
    }
}

impl Snap {
    /// What changed since, one line each, sorted; the same change of several objects that
    /// look alike is one line ("3x ..."). An object is `name@controller` on the battlefield and
    /// `name@zone` elsewhere (`G0`: P0's graveyard; `H` hand, `L` library, `X` exile, `S`
    /// stack, `B` battlefield; `gone`: ceased to exist).
    pub fn changes(&self, t: &mut TestGame) -> Vec<String> {
        let now = snap(t);
        let mut v: Vec<String> = vec![];
        let mut known = vec![];
        // Where a card is in a library that was shuffled says nothing.
        let mixed: Vec<PlayerId> =
            t.g.turn_events
                .iter()
                .filter_map(|e| match e {
                    Event::Shuffled { player } if now.shuffles > self.shuffles => Some(*player),
                    _ => None,
                })
                .collect();
        let name = |t: &TestGame, e: Option<Entity>| match e {
            Some(Entity::Object(o)) => format!("on {}", look(t, o).label),
            Some(e) => format!("on {e:?}"),
            None => "off".into(),
        };
        for (id, was) in &self.objs {
            let cur = t.g.current(*id);
            known.push(cur);
            let is = look(t, *id);
            let l = &was.label;
            if cur != *id {
                let z = match is.zone {
                    Zone::Nowhere => "gone".to_string(),
                    Zone::Battlefield => format!("B{}", is.controller.0),
                    Zone::Library(p) => {
                        let lib = &t.g.player(p).library;
                        let at = if mixed.contains(&p) {
                            ""
                        } else if lib.last() == Some(&cur) {
                            " top"
                        } else if lib.first() == Some(&cur) {
                            " bottom"
                        } else {
                            ""
                        };
                        format!("{}{at}", zone_name(is.zone))
                    }
                    z => zone_name(z),
                };
                let mut line = format!("{l} -> {z}");
                for m in &is.marks {
                    line += &format!(" {m}");
                }
                for (k, n) in &is.counters {
                    line += &format!(" {k}={n}");
                }
                if is.on.is_some() {
                    line += &format!(" {}", name(t, is.on));
                }
                v.push(line);
                continue;
            }
            if is.zone != was.zone {
                v.push(format!("{l} gone"));
                continue;
            }
            if is.pt != was.pt {
                v.push(match is.pt {
                    Some((a, b)) => format!("{l} {a}/{b}"),
                    None => format!("{l} no creature"),
                });
            }
            for m in &is.marks {
                if !was.marks.contains(m) {
                    v.push(format!("{l} {m}"));
                }
            }
            for m in &was.marks {
                if !is.marks.contains(m) {
                    v.push(format!("{l} not {m}"));
                }
            }
            let count = |v: &[String], k: &String| v.iter().filter(|x| *x == k).count();
            let mut all: Vec<&String> = is.kws.iter().chain(&was.kws).collect();
            all.sort();
            all.dedup();
            for k in all {
                let (a, b) = (count(&was.kws, k), count(&is.kws, k));
                v.extend((a..b).map(|_| format!("{l} +{k}")));
                v.extend((b..a).map(|_| format!("{l} -{k}")));
            }
            let mut ks: Vec<&String> = is.counters.keys().chain(was.counters.keys()).collect();
            ks.sort();
            ks.dedup();
            for k in ks {
                let n = is.counters.get(k).copied().unwrap_or(0);
                if n != was.counters.get(k).copied().unwrap_or(0) {
                    v.push(format!("{l} {k}={n}"));
                }
            }
            if is.damage != was.damage {
                v.push(format!("{l} dmg {}", is.damage));
            }
            if is.controller != was.controller {
                v.push(format!("{l} to {}", is.controller.0));
            }
            if is.on != was.on {
                v.push(format!("{l} {}", name(t, is.on)));
            }
        }
        for (id, is) in &now.objs {
            if !known.contains(id) {
                let mut line = format!("new {}", is.label);
                if let Some((a, b)) = is.pt {
                    line += &format!(" {a}/{b}");
                }
                for m in &is.marks {
                    line += &format!(" {m}");
                }
                v.push(line);
            }
        }
        for (i, (a, b)) in self.players.iter().zip(&now.players).enumerate() {
            if a.0 != b.0 {
                v.push(format!("P{i} life {:+}", b.0 - a.0));
            }
            let mut ks: Vec<&String> = a.1.keys().chain(b.1.keys()).collect();
            ks.sort();
            ks.dedup();
            for k in ks {
                let n = b.1.get(k).copied().unwrap_or(0);
                if n != a.1.get(k).copied().unwrap_or(0) {
                    v.push(format!("P{i} {k}={n}"));
                }
            }
        }
        if now.shuffles > self.shuffles {
            for e in t.g.turn_events.iter() {
                if let Event::Shuffled { player } = e {
                    v.push(format!("P{} shuffles", player.0));
                }
            }
        }
        v.sort();
        let mut out: Vec<String> = vec![];
        while let Some(x) = v.first().cloned() {
            let n = v.iter().take_while(|y| **y == x).count();
            v.drain(..n);
            out.push(if n > 1 { format!("{n}x {x}") } else { x });
        }
        out
    }

    /// Exactly `want` changed since.
    #[track_caller]
    pub fn diff(&self, t: &mut TestGame, want: &[&str]) {
        let mut want: Vec<String> = want.iter().map(|x| x.to_string()).collect();
        want.sort();
        let mut have = self.changes(t);
        have.sort();
        assert_eq!(have, want, "what changed");
    }

    /// The changes since of permanents' power, toughness and keywords.
    fn looks(&self, t: &mut TestGame) -> Vec<String> {
        let mut v = self.changes(t);
        v.retain(|x| {
            let last = x.rsplit(' ').next().unwrap_or("");
            let pt = last.contains('/') && !last.contains('=') && !x.starts_with("new");
            pt || x.contains(" +") && !x.contains("life")
                || x.contains(" -") && !x.contains("->") && !x.contains("life")
        });
        v
    }

    /// The changes of power, toughness and keywords since last until the turn's end step,
    /// and in the next turn (which it becomes) exactly `after` of them are left.
    #[track_caller]
    pub fn fades(&self, t: &mut TestGame, after: &[&str]) {
        let during = self.looks(t);
        let ap = t.g.turn.active;
        assert_eq!(
            ap, P0,
            "\"until your next turn\" would be the same in P1's turn"
        );
        t.advance_to(ap, Step::End);
        t.resolve_all();
        assert_eq!(self.looks(t), during, "in the end step");
        let next = PlayerId((ap.0 + 1) % t.g.players.len() as u8);
        t.advance_to(next, Step::Upkeep);
        assert_eq!(self.looks(t), after, "the next turn");
    }
}

/// A copy of the game before an ability resolves, in which "you" (the player who controls the
/// ability, CR 109.5) is neither the player whose turn it is (outside combat) nor the owner or
/// controller of the permanent or spell the ability is from: it has changed hands since it
/// triggered.
struct Another {
    t: TestGame,
    /// What the permanents and spells the abilities are from are called.
    from: Vec<String>,
}

/// A copy of the game with the answers queued for it.
pub fn fork_answered(t: &TestGame) -> TestGame {
    let f = fork(t);
    f.script.lock().unwrap().queues = t.script.lock().unwrap().queues.clone();
    f
}

impl Another {
    fn of(t: &TestGame) -> Another {
        let mut f = fork_answered(t);
        let mut from = vec![];
        for a in f.g.stack.clone() {
            let kind = f.g.obj(a).stack.as_ref().map(|s| s.kind.clone());
            if let Some(StackKind::Triggered { source, .. }) = kind {
                if f.g.battlefield.contains(&source) || f.g.stack.contains(&source) {
                    from.push(format!("{}@", f.obj_now(source).chars.name));
                    let p = next_player(&f, f.g.obj(a).controller);
                    let o = f.g.obj_mut(source);
                    (o.owner, o.controller, o.base_controller) = (p, p, p);
                }
            }
        }
        if out_of_combat(&f) {
            f.g.turn.active = next_player(&f, P0);
        }
        f.g.dirty = true;
        f.g.recompute();
        Another { t: f, from }
    }

    /// What `run` does changes the same there as the changes `want` (but for the permanents the
    /// abilities are from themselves), and each player is asked as many yes/no `questions`.
    #[track_caller]
    fn same(mut self, want: &[&str], questions: &[usize], run: impl Fn(&mut TestGame)) {
        let s = snap(&mut self.t);
        run(&mut self.t);
        let mut have = s.changes(&mut self.t);
        let mut want: Vec<String> = want.iter().map(|x| x.to_string()).collect();
        for v in [&mut have, &mut want] {
            v.retain(|l| !self.from.iter().any(|f| l.contains(f.as_str())));
            v.sort();
        }
        assert_eq!(
            have, want,
            "in another player's turn, from what another owns"
        );
        assert_eq!(questions_each(&self.t), questions, "who is asked there");
    }
}

/// How many yes/no questions each player has been asked.
fn questions_each(t: &TestGame) -> Vec<usize> {
    let players = 0..t.g.players.len() as u8;
    players.map(|p| asked_yes(t, PlayerId(p))).collect()
}

/// Everything on the stack resolves, nobody is asked a yes/no question, and exactly `want`
/// changes (see [`Snap::changes`]).
#[track_caller]
pub fn res(t: &mut TestGame, want: &[&str]) -> Snap {
    res_who(t, &[], want)
}

/// As [`res`], but the players are asked as many yes/no questions as there are `answers`, and
/// give those.
#[track_caller]
pub fn res_who(t: &mut TestGame, answers: &[(PlayerId, bool)], want: &[&str]) -> Snap {
    res_as(t, answers, want, |t| t.resolve_all())
}

/// As [`res`], but only in this game: for an ability that has to do with whose turn it is, or
/// with who controls the permanent it's from.
#[track_caller]
pub fn res_here(t: &mut TestGame, want: &[&str]) -> Snap {
    here(t, &[], want)
}

/// As [`res_may`], but only in this game (see [`res_here`]).
#[track_caller]
pub fn res_may_here(t: &mut TestGame, yes: bool, want: &[&str]) -> Snap {
    here(t, &[yes], want)
}

#[track_caller]
fn here(t: &mut TestGame, yes: &[bool], want: &[&str]) -> Snap {
    let s = snap(t);
    let asked = asks(t, &mine(yes));
    t.resolve_all();
    assert_eq!(questions_each(t), asked, "who is asked");
    s.diff(t, want);
    s
}

/// P0's `answers`.
fn mine(answers: &[bool]) -> Vec<(PlayerId, bool)> {
    answers.iter().map(|y| (P0, *y)).collect()
}

/// Queues the `answers`. Returns how many yes/no questions each player will have been asked if
/// they're asked just these.
fn asks(t: &mut TestGame, answers: &[(PlayerId, bool)]) -> Vec<usize> {
    let mut asked = questions_each(t);
    for (p, y) in answers {
        t.answer_yes(*p, *y);
        asked[p.idx()] += 1;
    }
    asked
}

/// As [`res`] for an ability with "you may": P0 answers `yes`; that's the only yes/no
/// question, and P0's.
#[track_caller]
pub fn res_may(t: &mut TestGame, yes: bool, want: &[&str]) -> Snap {
    res_who(t, &[(P0, yes)], want)
}

/// The top object of the stack resolves; as [`res`] otherwise.
#[track_caller]
pub fn res1(t: &mut TestGame, want: &[&str]) -> Snap {
    res_as(t, &[], want, |t| {
        t.resolve();
    })
}

/// `run` resolves abilities: the players are asked as many yes/no questions as there are
/// `answers`, and give those, and exactly `want` changes, there and in [`Another`]'s game.
#[track_caller]
fn res_as(
    t: &mut TestGame,
    answers: &[(PlayerId, bool)],
    want: &[&str],
    run: impl Fn(&mut TestGame),
) -> Snap {
    t.settle();
    let mut other = Another::of(t);
    let there = asks(&mut other.t, answers);
    let s = snap(t);
    let asked = asks(t, answers);
    run(t);
    assert_eq!(questions_each(t), asked, "who is asked");
    s.diff(t, want);
    other.same(want, &there, run);
    s
}

/// Asserts that P0's last target choice was of `n.0` to `n.1` targets and offered exactly
/// `want`, tokens or not and whoever owns them.
#[track_caller]
pub fn offered_n(t: &TestGame, n: (u32, u32), want: &[Entity]) {
    offered_as_they_are(t, n, want);
    tokens_too(t);
}

/// What's on the stack would have the same legal targets if the permanents were tokens.
#[track_caller]
fn tokens_too(t: &TestGame) {
    let f = as_tokens(t);
    let (as_tokens, now) = (targets(&f.g), targets(&t.g));
    assert_eq!(
        as_tokens, now,
        "tokens another player owns, in another turn"
    );
}

/// As [`offered_n`] for a text with "nontoken": as tokens none of them would be a legal target.
#[track_caller]
pub fn offered_nontoken_n(t: &TestGame, n: (u32, u32), want: &[Entity]) {
    offered_as_they_are(t, n, want);
    let none = targets(&as_tokens(t).g).iter().all(|v| v.is_empty());
    assert!(none, "tokens");
}

/// As [`offered_n`] for a text with "token" (or for other reasons to compare nothing else).
#[track_caller]
pub fn offered_as_they_are(t: &TestGame, n: (u32, u32), want: &[Entity]) {
    let c = target_choices(t, P0).pop().expect("no target was chosen");
    assert_eq!(bounds(t), n, "how many targets");
    same(t, &c, want);
}

/// The legal targets of the spells and abilities on the stack, a list for each time they say
/// "target".
fn targets(g: &Game) -> Vec<Vec<Entity>> {
    let mut v = vec![];
    for id in &g.stack {
        let (body, ctx) = (g.stack_body(*id), g.stack_ctx(*id));
        for m in g.obj(*id).stack.iter().flat_map(|s| &s.chosen) {
            let specs = match (m.mode, &body.modal) {
                (Some(m), Some(modal)) => &modal.modes[m].targets,
                _ => &body.targets,
            };
            let of = |s| g.legal_target_candidates(s, &ctx, *id);
            v.extend(specs.iter().map(of));
        }
    }
    v
}

/// As the abilities on the stack resolve, the permanents that leave the battlefield are those
/// in the lines `want` too if all are tokens that another player than their controllers owns
/// (they cease to exist, CR 111.7), and the other lines of `want` hold.
#[track_caller]
pub fn tokens_alike(t: &TestGame, want: &[&str]) {
    let mut f = as_tokens(t);
    let s = snap(&mut f);
    f.resolve_all();
    let mut have = s.changes(&mut f);
    let gone = |l: &&str| match l.split_once(" -> ") {
        Some((a, _)) if a.ends_with(|c: char| c.is_ascii_digit()) && !in_a_zone(a) => {
            format!("{a} -> gone")
        }
        _ => l.to_string(),
    };
    let mut want: Vec<String> = want.iter().map(gone).collect();
    have.sort();
    want.sort();
    assert_eq!(have, want, "tokens another player owns");
}

/// The label is that of a card outside the battlefield ("Forest@L0").
fn in_a_zone(label: &str) -> bool {
    let at = label.rsplit('@').next().unwrap_or_default();
    at.starts_with(|c: char| c.is_ascii_uppercase())
}

/// The game with every permanent a token owned by another player than its controller ("A token
/// is subject to anything that affects permanents in general or that affects the token's card
/// type or subtype", CR 111.6), in another player's turn (outside combat).
fn as_tokens(t: &TestGame) -> TestGame {
    let mut f = as_others(t, &t.g.battlefield);
    if out_of_combat(&f) {
        f.g.turn.active = next_player(&f, f.g.turn.active);
    }
    f
}

/// The game with the permanents `ids` tokens that another player than their controllers owns.
fn as_others(t: &TestGame, ids: &[ObjectId]) -> TestGame {
    let mut f = fork_answered(t);
    for i in ids {
        let p = next_player(&f, f.obj_now(*i).controller);
        let cur = f.g.current(*i);
        let o = f.g.obj_mut(cur);
        (o.kind, o.owner) = (ObjKind::Token, p);
    }
    f.g.dirty = true;
    f.g.recompute();
    f
}

fn next_player(t: &TestGame, p: PlayerId) -> PlayerId {
    PlayerId((p.0 + 1) % t.g.players.len() as u8)
}

/// It's a step in which no creature attacks yet, or any longer.
fn out_of_combat(t: &TestGame) -> bool {
    let step = t.g.turn.step;
    let quiet = [Step::Upkeep, Step::Draw, Step::BeginningOfCombat, Step::End];
    step.is_main() || quiet.contains(&step)
}

/// [`offered_n`] for exactly one target.
#[track_caller]
pub fn offered(t: &TestGame, want: &[Entity]) {
    offered_n(t, (1, 1), want);
}

#[track_caller]
fn same(t: &TestGame, c: &[Entity], want: &[Entity]) {
    let names = |v: &[Entity]| -> Vec<String> {
        let mut v: Vec<String> = v
            .iter()
            .map(|e| match e {
                Entity::Object(o) => look(t, *o).label,
                e => format!("{e:?}"),
            })
            .collect();
        v.sort();
        v
    };
    assert_eq!(names(c), names(want), "what was offered");
    assert!(exactly(c, want), "offered {c:?}, not {want:?}");
}

/// P0's `i`th target choice from the end offered exactly `ids`, one of which was the target.
#[track_caller]
pub fn nth_offer(t: &TestGame, i: usize, n: (u32, u32), want: &[Entity]) {
    let v: Vec<(Vec<Entity>, (u32, u32))> = t
        .offered()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            } if p == P0 => Some((candidates, (min, max))),
            _ => None,
        })
        .collect();
    let (c, b) = &v[v.len() - 1 - i];
    assert_eq!(*b, n, "how many targets");
    same(t, c, want);
    if want.iter().any(|e| matches!(e, Entity::Object(_))) {
        tokens_too(t);
    }
}

/// The last choice among objects (not targets) was `p`'s, of `n.0` to `n.1` of exactly `want`.
#[track_caller]
pub fn chose(t: &TestGame, p: PlayerId, n: (u32, u32), want: &[Entity]) {
    let (q, c, b) = t
        .offered()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } => Some((q, candidates, (min, max))),
            _ => None,
        })
        .expect("a choice");
    assert_eq!((q, b), (p, n), "who chooses how many");
    same(t, &c, want);
}

/// It's P0's postcombat main phase now (a jump): `came` stays in P0's turn.
pub fn my_main2(t: &mut TestGame) {
    t.set_step(P0, Step::PostcombatMain);
}

/// `n` enters for P0 (not cast), in P1's turn, and the next time in P0's, and so on (from a
/// precombat main phase): exactly one ability triggers. Other creatures that enter don't
/// trigger it (and leave again), nor does one that looks like it ([`twin`]).
#[track_caller]
pub fn came(t: &mut TestGame, n: &str) -> ObjectId {
    if t.stack_len() == 0 && t.g.turn.step == Step::PrecombatMain {
        let other = if t.g.turn.active == P0 { P1 } else { P0 };
        jump(t, other);
    }
    let before = t.stack_len();
    let id = t.enter(P0, n);
    stacked(t, before + 1, "it entered");
    for other in ["Memnite", "Runeclaw Bear", "Watchwolf"] {
        let m = t.enter(P0, other);
        stacked(t, before + 1, "another creature entered");
        t.g.move_object(m, Zone::Outside(P0), MoveCause::Effect, None);
    }
    let m = twin(t, id);
    stacked(t, before + 1, "one that looks like it entered");
    t.g.move_object(m, Zone::Outside(P0), MoveCause::Effect, None);
    t.settle();
    id
}

/// A token under P0's control (not summoning sick) that looks like `id` in everything but its
/// name (for the legend rule) and has none of its abilities: "this creature" isn't that one.
pub fn twin(t: &mut TestGame, id: ObjectId) -> ObjectId {
    let o = t.obj_now(id);
    let def = o.card.clone().expect("a card");
    let side = def.faces.iter().find(|f| f.chars.name == o.chars.name);
    let mut chars = side.unwrap_or(&def.faces[0]).chars.clone();
    chars.name = "Twin".into();
    chars.abilities.clear();
    if o.is_creature() {
        let (power, toughness) = t.pt(id);
        (chars.power, chars.toughness) = (Some(power), Some(toughness));
    }
    let spec = TokenCreate {
        chars,
        card: None,
        tapped: false,
        attacking: None,
        copy_of: None,
        copy_exceptions: vec![],
    };
    let id = t.g.create_tokens(P0, spec, 1, None)[0];
    t.g.obj_mut(id).summoning_sick = false;
    id
}

/// As [`came`], with `at` as the ability's targets (a slot each).
#[track_caller]
pub fn came_at(t: &mut TestGame, n: &str, at: &[Entity]) -> ObjectId {
    for e in at {
        t.answer_targets(P0, &[*e]);
    }
    came(t, n)
}

/// As [`came_at`] for a "choose one" ability: mode `m` (from 0) of exactly `available`.
#[track_caller]
pub fn came_mode(
    t: &mut TestGame,
    n: &str,
    m: usize,
    at: &[Entity],
    available: &[usize],
) -> ObjectId {
    modes_are(t, m);
    let id = came_at(t, n, at);
    assert_eq!(last_modes(t), (available.to_vec(), 1, 1), "choose one");
    p0_picks_modes(t);
    id
}

/// Every choice of modes so far was P0's.
#[track_caller]
pub fn p0_picks_modes(t: &TestGame) {
    let whose = |(p, d): &(PlayerId, Decision)| match d {
        Decision::ChooseModes { .. } => *p == P0,
        _ => true,
    };
    assert!(t.asked().iter().all(whose), "P0 chooses the modes");
}

/// In a copy of the game: with a regeneration shield, the permanent `id` survives what's on
/// the stack (it's destroyed, and may be regenerated).
#[track_caller]
pub fn may_regenerate(t: &TestGame, id: ObjectId) {
    let mut f = fork_answered(t);
    let mut ctx = Ctx::new(None, P1);
    ctx.vars.insert(vars::IT, vec![obj(id)]);
    let what = Sel::Var(vars::IT);
    f.g.exec(&Effect::Regenerate { what }, &mut ctx);
    f.resolve_all();
    assert!(f.on_battlefield(id) && tapped(&f, id), "it regenerated");
}

/// As [`may_regenerate`] for an ability with "you may destroy": P0 does.
#[track_caller]
pub fn if_so_may_regenerate(t: &TestGame, id: ObjectId) {
    let mut f = fork_answered(t);
    f.answer_yes(P0, true);
    may_regenerate(&f, id);
}

fn modes_are(t: &mut TestGame, m: usize) {
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![m]));
}

/// A card or permanent of each kind.
pub struct Zoo {
    pub bear: ObjectId,
    pub ring: ObjectId,
    pub seal: ObjectId,
    pub land: ObjectId,
    pub jace: ObjectId,
}

/// `p` controls a Grizzly Bears, a Sol Ring (tapped, unless it's P0's), a Seal of Cleansing (an
/// enchantment that does nothing by itself), a Forest and a Jace Beleren, all of them since an
/// earlier turn.
pub fn zoo(t: &mut TestGame, p: PlayerId) -> Zoo {
    let z = Zoo {
        bear: t.battlefield(p, "Grizzly Bears"),
        ring: t.battlefield(p, "Sol Ring"),
        seal: t.battlefield(p, "Seal of Cleansing"),
        land: t.battlefield(p, "Forest"),
        jace: t.battlefield(p, "Jace Beleren"),
    };
    for id in [z.bear, z.ring, z.seal, z.land, z.jace] {
        t.g.obj_mut(id).entered_turn = 0;
    }
    if p != P0 {
        tap(t, z.ring);
    }
    z
}

/// `ids` as entities.
pub fn objs(ids: &[ObjectId]) -> Vec<Entity> {
    ids.iter().map(|i| obj(*i)).collect()
}

/// Gives `id` a regeneration shield ("The next time this creature would be destroyed this
/// turn, it isn't"), casting Regenerate.
pub fn shield(t: &mut TestGame, id: ObjectId) {
    cast_resolve(t, P1, "Regenerate", &[obj(id)]);
}

/// Puts `k` more counters of the kind `kind` on `id` (setup), in response to what's on the stack.
pub fn add(t: &mut TestGame, id: ObjectId, kind: &str, k: u32) {
    t.g.add_counters(obj(id), kind, k, None);
    t.settle();
}

/// A 1/1 white Soldier creature token of `p`'s (one of the two of a Raise the Alarm; the other
/// ceases to exist).
pub fn token(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let v = soldiers(t, p);
    t.g.move_object(v[1], Zone::Exile, MoveCause::Effect, None);
    t.settle();
    v[0]
}

/// The player `p` gets `n` life more or less without an event (setup).
pub fn life_is(t: &mut TestGame, p: PlayerId, n: i32) {
    set_life(t, p, n);
}

/// Queues `p`'s vote for the option `i` (from 0).
pub fn vote(t: &mut TestGame, p: PlayerId, i: usize) {
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// Who voted this turn, in order.
pub fn voters(t: &TestGame) -> Vec<PlayerId> {
    t.g.turn_events
        .iter()
        .filter_map(|e| match e {
            Event::Custom { name, player, .. } if *name == mtg_engine::kwa::vote::VOTED => *player,
            _ => None,
        })
        .collect()
}

/// Destroys `id` with what triggers left on the stack: exactly `n` abilities (more than there
/// were), as many if it's a token another player owns.
#[track_caller]
pub fn die_n(t: &mut TestGame, id: ObjectId, n: usize) {
    let die = |t: &mut TestGame| {
        let before = t.stack_len();
        let cur = t.g.current(id);
        t.g.destroy(cur, None);
        assert!(!t.on_battlefield(id), "it was destroyed");
        stacked(t, before + n, "it died");
    };
    if n > 0 {
        die(&mut as_others(t, &[id]));
    }
    die(t);
}

/// As `vg4g_common::attack_n`; as many abilities trigger if the attackers are tokens another
/// player owns, and in a second combat phase of the turn ("whenever").
#[track_caller]
pub fn attack_n(t: &mut TestGame, attackers: &[ObjectId], n: usize) {
    if n > 0 {
        let mut f = as_others(t, attackers);
        super::vg4g_common::attack_n(&mut f, attackers, n);
        once_more(&mut f, attackers);
        super::vg4g_common::attack_n(&mut f, attackers, n);
    }
    super::vg4g_common::attack_n(t, attackers, n);
}

/// What triggered is countered, the combat ends and the turn has another main phase now, with
/// `ids` untapped.
pub fn once_more(t: &mut TestGame, ids: &[ObjectId]) {
    while t.stack_len() > 0 {
        counter_top(t);
    }
    let ap = t.g.turn.active;
    jump(t, ap);
    for i in ids {
        untap(t, *i);
    }
}

/// As `vg4h_common::attack_as` (see [`attack_n`]).
#[track_caller]
pub fn attack_as(t: &mut TestGame, attackers: &[(ObjectId, Entity)], n: usize) {
    if n > 0 {
        let ids: Vec<ObjectId> = attackers.iter().map(|a| a.0).collect();
        let mut f = as_others(t, &ids);
        super::vg4h_common::attack_as(&mut f, attackers, n);
        once_more(&mut f, &ids);
        super::vg4h_common::attack_as(&mut f, attackers, n);
    }
    super::vg4h_common::attack_as(t, attackers, n);
}

/// As `vg4h_common::block_n`; as many abilities trigger if the creatures blocking and blocked
/// are tokens another player owns.
#[track_caller]
pub fn block_n(t: &mut TestGame, blocks: &[(ObjectId, ObjectId)], n: usize) {
    if n > 0 {
        let ids: Vec<ObjectId> = blocks.iter().flat_map(|b| [b.0, b.1]).collect();
        super::vg4h_common::block_n(&mut as_others(t, &ids), blocks, n);
    }
    super::vg4h_common::block_n(t, blocks, n);
}

/// As `vg4g_common::strikes` (see [`attack_n`]).
#[track_caller]
pub fn strikes(t: &mut TestGame, dp: PlayerId, attackers: &[ObjectId], n: usize) {
    if n > 0 {
        let mut f = as_others(t, attackers);
        super::vg4g_common::strikes(&mut f, dp, attackers, n);
        once_more(&mut f, attackers);
        super::vg4g_common::strikes(&mut f, dp, attackers, n);
    }
    super::vg4g_common::strikes(t, dp, attackers, n);
}

/// As `vg4g_common::pings_n` (see [`attack_n`]).
#[track_caller]
pub fn pings_n(t: &mut TestGame, id: ObjectId, to: Entity, n: usize) {
    if n > 0 {
        let mut f = as_others(t, &[id]);
        if let Entity::Object(o) = to {
            f = as_others(&f, &[o]);
        }
        super::vg4g_common::pings_n(&mut f, id, to, n);
        super::vg4g_common::pings_n(&mut f, id, to, n);
    }
    super::vg4g_common::pings_n(t, id, to, n);
}

/// As `vg4g_common::cast_n`; as many abilities trigger for a card another player owns (cast as
/// if from `p`'s hand), and for one cast in another player's turn if it's `p`'s, or in `p`'s
/// (as though it had flash: Vedalken Orrery).
#[track_caller]
pub fn cast_n(t: &mut TestGame, p: PlayerId, name: &str, at: &[Entity], n: usize) -> ObjectId {
    let mut f = fork_answered(t);
    let c = pay(&mut f, p, name);
    f.g.obj_mut(c).owner = next_player(t, p);
    cast_card_as(&mut f, p, c, CastMethod::Normal, at, n);
    if n > 0 {
        let mut f = fork_answered(t);
        let own = f.g.turn.active == p;
        jump(&mut f, if own { next_player(t, p) } else { p });
        f.battlefield(p, "Vedalken Orrery");
        super::vg4g_common::cast_n(&mut f, p, name, at, n);
    }
    super::vg4g_common::cast_n(t, p, name, at, n)
}

/// As `vg4g_common::casts` (see [`cast_n`]).
#[track_caller]
pub fn casts(t: &mut TestGame, p: PlayerId, name: &str, at: &[Entity], n: usize) -> ObjectId {
    let s = cast_n(t, p, name, at, n);
    t.resolve_all();
    t.g.current(s)
}

/// A new turn begins for P0 (its first main phase): what happened "this turn" before is over.
pub fn fresh(t: &mut TestGame) {
    next_main(t, P0);
}

/// P0's `name` (a creature with monstrosity) becomes monstrous, its ability paid with new
/// Wastes and Forests; exactly `n` abilities trigger. It leaves again.
#[track_caller]
pub fn becomes_monstrous(t: &mut TestGame, name: &str, at: &[Entity], n: usize) {
    let c = t.battlefield(P0, name);
    let mut ls = t.lands(P0, "Wastes", 6);
    ls.extend(t.lands(P0, "Forest", 2));
    for e in at {
        t.answer_targets(P0, &[*e]);
    }
    act(t, P0, c, "monstrosity", &[]).expect("monstrosity");
    t.resolve();
    assert!(p1(t, c) > 0, "it became monstrous");
    stacked(t, n, "another creature became monstrous");
    ls.push(c);
    for x in ls {
        t.g.move_object(x, Zone::Outside(P0), MoveCause::Effect, None);
    }
    t.settle();
}

/// `name` enters for P0 (not cast) and exactly `n` abilities trigger. They stay on the stack.
/// As many do as a card of P1's or a token enters under P0's control.
#[track_caller]
pub fn enters_n(t: &mut TestGame, name: &str, n: usize) -> ObjectId {
    let before = t.stack_len();
    if n > 0 {
        let mut f = fork_answered(t);
        enters_from(&mut f, P1, name);
        stacked(
            &mut f,
            before + n,
            "a card of P1's entered under P0's control",
        );
        let mut f = fork_answered(t);
        copy_token(&mut f, P0, name);
        stacked(&mut f, before + n, "a token entered");
    }
    let id = t.enter(P0, name);
    stacked(t, before + n, "it entered");
    id
}

/// The card `name`, owned by `p`, enters under P0's control (not cast).
pub fn enters_from(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    enters_under(t, p, P0, name)
}

/// The card `name`, owned by `owner`, enters under `p`'s control (not cast).
pub fn enters_under(t: &mut TestGame, owner: PlayerId, p: PlayerId, name: &str) -> ObjectId {
    let id = t.g.create_card_object(card(name), owner, Zone::Nowhere);
    let ev = MoveEv {
        obj: id,
        to: Zone::Battlefield,
        pos: LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(p),
        etb: EtbInfo {
            controller: Some(p),
            ..Default::default()
        },
        source: None,
    };
    t.g.move_object_ev(ev).expect("it entered")
}

/// `name` is put onto the battlefield for P0, attacking `at`.
pub fn enters_attacking(t: &mut TestGame, name: &str, at: Entity) -> ObjectId {
    let id = t.g.create_card_object(card(name), P0, Zone::Nowhere);
    let ev = MoveEv {
        obj: id,
        to: Zone::Battlefield,
        pos: LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(P0),
        etb: EtbInfo {
            controller: Some(P0),
            attacking: Some(at),
            ..Default::default()
        },
        source: None,
    };
    let id = t.g.move_object_ev(ev).expect("it entered");
    assert!(t.g.is_attacking(id));
    id
}

/// "Whenever ~ attacks and isn't blocked" (CR 509.3g): in P0's turn `o` alone is declared as an
/// attacker, on `p`; an `n` put onto the battlefield attacking then isn't blocked, and exactly
/// one ability triggers.
#[track_caller]
pub fn unblocked_though_not_declared(t: &TestGame, n: &str, o: ObjectId, p: PlayerId) {
    let mut f = fork(t);
    attack_as(&mut f, &[(o, pl(p))], 0);
    enters_attacking(&mut f, n, pl(p));
    stacked(&mut f, 0, "it entered attacking");
    f.advance_to(P0, Step::DeclareBlockers);
    stacked(&mut f, 1, "it wasn't blocked");
}

/// P0 controls a token that's a copy of the card `name` and that P1 owns (not summoning sick).
pub fn stolen_token(t: &mut TestGame, name: &str) -> ObjectId {
    let id = copy_token(t, P1, name);
    give(t, id, P0);
    id
}

/// `p` creates a token that's a copy of the card `name` (not summoning sick).
pub fn copy_token(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let def = card(name);
    let spec = TokenCreate {
        chars: def.faces[0].chars.clone(),
        card: Some(def),
        tapped: false,
        attacking: None,
        copy_of: None,
        copy_exceptions: vec![],
    };
    let id = t.g.create_tokens(p, spec, 1, None)[0];
    t.g.obj_mut(id).summoning_sick = false;
    id
}

/// "If you cast it [from your hand]": `name` enters without being cast, put onto the
/// battlefield from P0's hand, and nothing triggers; then P0 casts it from exile, and exactly
/// `n` abilities trigger as it enters. It's gone afterwards.
#[track_caller]
pub fn not_from_hand(t: &mut TestGame, name: &str, n: usize) {
    let id = enters(t, P0, name, 0);
    vanish(t, id);
    let c = t.hand(P0, name);
    t.g.move_object(c, Zone::Battlefield, MoveCause::Effect, None);
    stacked(t, 0, "it was put onto the battlefield from the hand");
    vanish(t, c);
    let c = impulse(t, name);
    cast_card_as(t, P0, c, CastMethod::Normal, &[], 0);
    t.resolve();
    assert!(t.on_battlefield(c));
    stacked(t, n, "it was cast from exile");
    t.resolve_all();
    vanish(t, c);
}

/// `name`, on the battlefield, triggers "if you cast it from your hand". A Clone cast from the
/// hand that enters as a copy of it triggers too, one that wasn't cast doesn't, nor does
/// another creature.
#[track_caller]
pub fn cloned_from_hand(t: &mut TestGame, name: &str) {
    let id = t.named_on_battlefield(name)[0];
    enters(t, P0, "Watchwolf", 0);
    for cast in [false, true] {
        let f = &mut fork(t);
        f.answer_yes(P0, true);
        f.answer_choose(P0, &[obj(id)]);
        if cast {
            cast_n(f, P0, "Clone", &[], 0);
            f.resolve();
        } else {
            f.enter(P0, "Clone");
        }
        stacked(f, usize::from(cast), "a copy entered");
        assert_eq!(f.named_on_battlefield(name).len(), 2);
    }
}

/// Asserts that only P0 has made choices.
#[track_caller]
pub fn only_asked_p0(t: &TestGame) {
    super::vg4a_common::only_asked(t, P0);
}

/// As [`res_may`] for the top object of the stack.
#[track_caller]
pub fn res1_may(t: &mut TestGame, yes: bool, want: &[&str]) -> Snap {
    res_as(t, &[(P0, yes)], want, |t| {
        t.resolve();
    })
}

/// P0 casts `name` (no targets), which resolves, and exactly `n` abilities trigger. They stay
/// on the stack.
#[track_caller]
pub fn cast_resolve_n(t: &mut TestGame, name: &str, n: usize) {
    cast_n(t, P0, name, &[], 0);
    t.resolve();
    stacked(t, n, "it resolved");
}

/// In response to what's on the stack: a regeneration shield for `id` (see [`shield`]).
pub fn shield_now(t: &mut TestGame, id: ObjectId) {
    cast_resolve_top(t, P1, "Regenerate", obj(id));
}

/// P0 casts `name` for its mutate cost (paid with `k` new `land`s) onto `to`, on top or under
/// it; exactly `n` abilities trigger as they merge. They stay on the stack.
#[track_caller]
pub fn mutates_n(
    t: &mut TestGame,
    name: &str,
    land: &str,
    k: usize,
    to: ObjectId,
    top: bool,
    n: usize,
) {
    t.lands(P0, land, k);
    let c = t.hand(P0, name);
    let parts = mtg_engine::merge::physical_components(&t.g, to)
        .len()
        .max(1);
    t.answer(P0, DecisionKind::Option, Answer::Index(usize::from(!top)));
    // The targets queued are the triggered ability's.
    t.script.lock().unwrap().queues[0]
        .push_front((DecisionKind::Targets, Answer::Entities(vec![obj(to)])));
    t.cast(P0, c).method(CastMethod::Keyword(K::Mutate)).go();
    t.resolve();
    let now = mtg_engine::merge::physical_components(&t.g, to).len();
    assert_eq!(now, parts + 1, "it mutated");
    stacked(t, n, "it mutated");
}

/// "When this creature is turned face up, destroy ..." (with legal targets there) triggers
/// neither when `n` enters face up, nor when another permanent is turned face up, nor when it
/// dies face down (revealed, CR 708.9), but once when an opponent's effect turns it face up.
#[track_caller]
pub fn only_when_turned_up(n: &str) {
    let mut t = TestGame::new(2);
    zoo(&mut t, P1);
    enters(&mut t, P0, n, 0);
    let other = face_down(&mut t, "Scornful Egotist", K::Morph, 0);
    turn_up(&mut t, P0, other, &["Island"], 0);
    let f = face_down(&mut t, n, K::Morph, 0);
    dying(&mut t, f, 0);
    // "Turn target face-down creature an opponent controls face up."
    let f = face_down(&mut t, n, K::Morph, 0);
    cast_n(&mut t, P1, "Break Open", &[obj(f)], 0);
    t.resolve();
    assert!(!t.obj(f).face_down && t.on_battlefield(f));
    stacked(&mut t, 1, "an effect turned it face up");
}

/// As [`res`], P0 answering `yes` to as many yes/no questions, the only ones asked.
#[track_caller]
pub fn res_yes(t: &mut TestGame, yes: &[bool], want: &[&str]) -> Snap {
    res_who(t, &mine(yes), want)
}

/// `id` has haste, and nothing triggers until the end step of `p`'s turn (which it becomes),
/// where one ability does, and exactly `want` changes as it resolves.
#[track_caller]
pub fn until_end_of(t: &mut TestGame, p: PlayerId, want: &[&str]) {
    trigger_at(t, p, Step::End, 1);
    res(t, want);
}

/// "It gains haste. Exile it at the beginning of [the next/your next] end step" (which is in
/// P0's turn): if the exiling is countered, `id` still has haste two turns later (`src`, the
/// ability's source, is gone by then); and if `id` has died before that, nothing happens (CR
/// 603.7c).
#[track_caller]
pub fn hasty_and_exiled_only_there(t: &TestGame, src: ObjectId, id: ObjectId) {
    let f = &mut fork(t);
    trigger_at(f, P0, Step::End, 1);
    counter_top(f);
    if f.on_battlefield(src) {
        vanish(f, src);
    }
    fresh(f);
    fresh(f);
    assert!(
        kw(f, id, K::Haste),
        "it has haste for as long as it's there"
    );
    let f = &mut fork(t);
    let cur = f.g.current(id);
    f.g.destroy(cur, None);
    until_end_of(f, P0, &[]);
}

/// A +1/+1 counter, P0's Leonin Scimitar and P0's Holy Strength are on the creature `id`
/// (setup). Returns what happens to the last two as it leaves the battlefield.
pub fn dressed(t: &mut TestGame, id: ObjectId) -> [&'static str; 2] {
    t.g.add_counters(obj(id), "+1/+1", 1, None);
    for name in ["Leonin Scimitar", "Holy Strength"] {
        let e = t.battlefield(P0, name);
        attach(t, e, id);
    }
    ["Leonin Scimitar@0 off", "Holy Strength@0 -> G0"]
}

/// "You may play those cards [for a while]", `s` being a sorcery, `i` a Shock and `l` a land
/// among them, in P0's main phase: P0 may, following the normal timing rules (only the Shock can
/// be cast in the end step), and P1 may not. The Shock goes to its owner's graveyard as it
/// resolves, and the land, which enters untapped, is the one P0 can play this turn.
#[track_caller]
pub fn plays_normally(t: &TestGame, s: ObjectId, i: ObjectId, l: ObjectId) {
    for c in [s, i, l] {
        assert!(playable(t, P0, c) && !playable(t, P1, c));
    }
    let f = &mut fork(t);
    f.advance_to(P0, Step::End);
    assert_eq!([s, i, l].map(|c| playable(f, P0, c)), [false, true, false]);
    let f = &mut fork(t);
    let card = f.g.current(i);
    f.g.player_mut(P0).mana_pool.add_type(ManaType::R, 1);
    f.answer_targets(P0, &[pl(P1)]);
    f.cast(P0, card).go();
    f.resolve();
    assert_eq!(f.zone(i), Zone::Graveyard(P0), "the spell resolved");
    let f = &mut fork(t);
    let (card, other) = (f.g.current(l), f.hand(P0, "Forest"));
    f.play_land(P0, card).expect("the land is played");
    assert!(f.on_battlefield(l) && !tapped(f, l));
    assert!(!playable(f, P0, other), "it was the turn's land");
}

/// Whether `p` could play the card `card` now, with three mana of each type at hand.
pub fn playable(t: &TestGame, p: PlayerId, card: ObjectId) -> bool {
    let mut f = fork(t);
    for m in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
        ManaType::C,
    ] {
        f.g.player_mut(p).mana_pool.add_type(m, 3);
    }
    playable_as_is(&mut f, p, card)
}

/// Whether `p` could play the card `card` now, with the mana there is.
pub fn playable_as_is(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    t.g.turn.priority = Some(p);
    let now = t.g.current(card);
    t.g.legal_actions(p).iter().any(|a| match a {
        Action::Cast { card, .. } | Action::PlayLand { card } => *card == now,
        _ => false,
    })
}

/// The permanents for which `f` is true.
pub fn all(t: &TestGame, f: fn(&mtg_engine::object::GameObject) -> bool) -> Vec<Entity> {
    let mut v = vec![];
    for i in &t.g.battlefield {
        if f(t.obj_now(*i)) {
            v.push(obj(*i));
        }
    }
    v
}

/// "Until ~ leaves the battlefield": `src` leaves, and exactly `want` changes besides, at once
/// (nothing triggers).
#[track_caller]
pub fn leaves(t: &mut TestGame, src: ObjectId, want: &[&str]) {
    let was = snap(t);
    let label = format!("{}@{} -> X", t.obj(src).chars.name, whose(t, src).0);
    vanish(t, src);
    stacked(t, 0, "nothing triggers");
    was.diff(t, &[want, &[&label]].concat());
}

/// P0's `card` enters from where it is; exactly `n` abilities trigger.
#[track_caller]
pub fn put_in(t: &mut TestGame, card: ObjectId, n: usize) -> ObjectId {
    let before = t.stack_len();
    let cur = t.g.current(card);
    t.g.move_object(cur, Zone::Battlefield, MoveCause::Effect, None);
    let id = t.g.current(cur);
    stacked(t, before + n, "it entered");
    id
}

/// `id` moves to `z` in response to what's on the stack: nothing resolves.
pub fn moves_only(t: &mut TestGame, id: ObjectId, z: Zone) {
    let cur = t.g.current(id);
    t.g.move_object(cur, z, MoveCause::Effect, None);
    t.settle();
}

/// The cards in `p`'s hand are gone (setup).
pub fn empty_hand(t: &mut TestGame, p: PlayerId) {
    for c in t.g.player(p).hand.clone() {
        t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
    }
}

/// P0 casts the Aura `name` on `on`; it enters, and exactly one ability triggers, with
/// `at` as its targets.
#[track_caller]
pub fn enters_with(t: &mut TestGame, name: &str, on: ObjectId, at: &[Entity]) -> ObjectId {
    let c = pay(t, P0, name);
    t.answer_targets(P0, &[obj(on)]);
    t.answer_targets(P0, at);
    t.cast(P0, c).go();
    stacked(t, 1, "the spell");
    t.resolve();
    stacked(t, 1, "it entered");
    t.g.current(c)
}

/// Combat damage `src` deals to P0 (redirected, say): "a player" is you too. Exactly `n`
/// abilities trigger; they stay on the stack.
#[track_caller]
pub fn strikes_me(t: &mut TestGame, src: ObjectId, n: usize) {
    t.g.deal_damage(src, pl(P0), 1, true);
    stacked(t, n, "it dealt combat damage to P0");
}

/// `p` can play the card `card` now for exactly the mana `pay` (there are no other sources): not
/// with one mana of it less, and not with a colored mana of it replaced by a colorless one.
#[track_caller]
pub fn costs(t: &TestGame, p: PlayerId, card: ObjectId, pay: &[ManaType]) {
    let with = |mana: &[ManaType]| {
        let mut f = fork(t);
        for m in mana {
            f.g.player_mut(p).mana_pool.add_type(*m, 1);
        }
        playable_as_is(&mut f, p, card)
    };
    assert!(with(pay), "for its mana cost");
    assert!(!with(&pay[1..]), "for less");
    let i = pay.iter().position(|m| *m != ManaType::C).expect("a color");
    let mut other = pay.to_vec();
    other[i] = ManaType::C;
    assert!(!with(&other), "with other mana");
}

/// "`s` assigns no combat damage this turn", its combat damage step being over: it deals none
/// in another combat of P0's turn either (it isn't blocked, and P0 declines what triggers), but
/// it does as a blocker in P1's turn and as an attacker in P0's next one.
#[track_caller]
pub fn idle_this_turn(t: &TestGame, s: ObjectId) {
    let mut f = fork(t);
    f.advance_to(P0, Step::PostcombatMain);
    untap(&mut f, s);
    jump(&mut f, P0);
    let hits = |f: &mut TestGame| {
        let was = f.life(P1);
        attack_as(f, &[(s, pl(P1))], 0);
        f.advance_to(P0, Step::DeclareBlockers);
        f.answer_yes(P0, false);
        f.resolve_all();
        end_combat(f);
        was > f.life(P1)
    };
    assert!(!hits(&mut f), "none this turn");
    let mut g = fork(&f);
    fresh(&mut f);
    assert!(hits(&mut f), "the next turn");
    next_main(&mut g, P1);
    untap(&mut g, s);
    let m = g.battlefield(P1, "Craw Wurm");
    attack_as(&mut g, &[(m, pl(P0))], 0);
    block_n(&mut g, &[(s, m)], 0);
    g.advance_to(P1, Step::CombatDamage);
    assert!(g.obj_now(m).damage > 0, "in P1's turn");
}
