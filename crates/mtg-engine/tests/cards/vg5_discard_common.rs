//! Helpers for the `vg5_draw_statics`, `vg5_discard*` and `vg5_exile_b` structure-coverage
//! tests (item `verified-gap-5`): who was asked to choose, among exactly which cards and how
//! many, which cards were revealed (and that no others were), what was discarded and by
//! whose effect, and whether an ability could be activated.

#![allow(dead_code)]

pub use super::vg5_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Action, Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

pub fn ents(ids: &[ObjectId]) -> Vec<Entity> {
    ids.iter().map(|i| obj(*i)).collect()
}

/// Asserts that two lists of entities hold the same entities.
pub fn same(got: &[Entity], want: &[Entity], what: &str) {
    let key = |e: &Entity| format!("{e:?}");
    let (mut g, mut w) = (got.to_vec(), want.to_vec());
    g.sort_by_key(key);
    w.sort_by_key(key);
    assert_eq!(g, w, "{what}");
}

/// Forgets the decisions asked so far.
pub fn forget(t: &mut TestGame) {
    t.script.lock().unwrap().asked.clear();
}

/// Puts each of `names` into `p`'s hand; returns them.
pub fn in_hand(t: &mut TestGame, p: PlayerId, names: &[&str]) -> Vec<ObjectId> {
    names.iter().map(|n| t.hand(p, n)).collect()
}

/// Every choice of cards or permanents `p` has made so far: the candidates, and the least
/// and most to choose. Forced decisions (as many must be chosen as there are, such as
/// discarding "that card") aren't choices and are left out.
pub fn choices(t: &TestGame, p: PlayerId) -> Vec<(Vec<Entity>, u32, u32)> {
    t.asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } if q == p && candidates.len() > min as usize => Some((candidates, min, max)),
            _ => None,
        })
        .collect()
}

/// Asserts that `p`'s last choice of cards or permanents offered exactly `want`, of
/// which `min` to `max` could be chosen.
pub fn chose_from(t: &TestGame, p: PlayerId, want: &[ObjectId], bounds: (u32, u32)) {
    let (c, lo, hi) = choices(t, p).pop().expect("no choice was asked");
    same(&c, &ents(want), "the cards or permanents offered");
    assert_eq!((lo, hi), bounds, "how many to choose");
}

/// Asserts that `p` has been asked to choose no cards or permanents, not even in a forced
/// decision (with nothing to choose, nothing is asked).
pub fn not_asked(t: &TestGame, p: PlayerId) {
    let mut asked = t.asked().into_iter();
    let q = asked.find(|(q, d)| *q == p && matches!(d, Decision::ChooseEntities { .. }));
    assert!(q.is_none(), "{p:?} isn't asked to choose: {q:?}");
}

/// Asserts that `p` has had no choice of cards or permanents to make: nothing but forced
/// decisions, if any.
pub fn no_choice(t: &TestGame, p: PlayerId) {
    assert_eq!(choices(t, p), vec![], "{p:?} has nothing to choose");
}

/// Asserts that P0's last target choice offered exactly `want`, of which `min` to `max`
/// could be chosen.
pub fn legal_n(t: &TestGame, want: &[Entity], bounds: (u32, u32)) {
    let (c, lo, hi) = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            } if p == P0 => Some((candidates, min, max)),
            _ => None,
        })
        .expect("no target choice");
    same(&c, want, "the legal targets");
    assert_eq!((lo, hi), bounds, "how many targets");
}

/// Asserts that P0's last target choice offered exactly `want`, one to be chosen.
pub fn legal(t: &TestGame, want: &[Entity]) {
    legal_n(t, want, (1, 1));
}

/// The cards `p` has revealed this turn, each once.
pub fn revealed_by(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    let mut out: Vec<ObjectId> = vec![];
    for e in &t.g.turn_events {
        if let Event::Custom {
            name,
            player,
            obj: Some(o),
            ..
        } = e
        {
            if name == mtg_engine::reveal::REVEALED && *player == Some(p) && !out.contains(o) {
                out.push(*o);
            }
        }
    }
    out
}

/// Asserts that `p` revealed exactly `want` this turn.
pub fn showed(t: &TestGame, p: PlayerId, want: &[ObjectId]) {
    same(
        &ents(&revealed_by(t, p)),
        &ents(want),
        &format!("the cards {p:?} revealed"),
    );
}

/// The cards `p` has discarded this turn, each with the player whose
/// effect made them (`None`: to pay a cost).
pub fn discards(t: &TestGame, p: PlayerId) -> Vec<(ObjectId, Option<PlayerId>)> {
    t.g.turn_events
        .iter()
        .filter_map(|e| match e {
            Event::Discarded {
                player, card, by, ..
            } if *player == p => Some((*card, *by)),
            _ => None,
        })
        .collect()
}

/// Asserts that the cards `p` has discarded this turn are exactly `ids`, all by the effect
/// of `by` (`None`: to pay a cost).
pub fn discarded(t: &TestGame, p: PlayerId, ids: &[ObjectId], by: Option<PlayerId>) {
    let d = discards(t, p);
    let now = |id: ObjectId| obj(t.g.current(id));
    let got: Vec<Entity> = d.iter().map(|(c, _)| now(*c)).collect();
    let want: Vec<Entity> = ids.iter().map(|c| now(*c)).collect();
    same(&got, &want, &format!("the cards {p:?} discarded"));
    assert!(d.iter().all(|(_, b)| *b == by), "discarded by {by:?}");
}

/// Asserts that `p` has discarded exactly `n` cards this turn.
pub fn discarded_n(t: &TestGame, p: PlayerId, n: usize) {
    assert_eq!(discards(t, p).len(), n, "cards {p:?} discarded");
}

/// Asserts that every one of `ids` (cards that were in `p`'s hand) is in `p`'s graveyard.
pub fn binned(t: &TestGame, p: PlayerId, ids: &[ObjectId]) {
    for id in ids {
        let n = &t.obj_now(*id).chars.name;
        assert_eq!(t.zone(*id), Zone::Graveyard(p), "{n} was discarded");
    }
}

/// Asserts that every one of `ids` is still in `p`'s hand.
pub fn kept(t: &TestGame, p: PlayerId, ids: &[ObjectId]) {
    for id in ids {
        let n = &t.obj_now(*id).chars.name;
        assert_eq!(t.zone(*id), Zone::Hand(p), "{n} is still in hand");
        assert!(t.g.is_live(*id), "{n} hasn't moved");
    }
}

/// Whether `id` has an activated ability whose text contains `text`.
pub fn has_ability(t: &mut TestGame, id: ObjectId, text: &str) -> bool {
    ability(t, id, text).is_some()
}

fn ability(t: &mut TestGame, id: ObjectId, text: &str) -> Option<u64> {
    t.g.recompute();
    let text = text.to_lowercase();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .find(|a| a.text.to_lowercase().contains(&text))
        .map(|a| a.uid)
}

/// Whether `p`, given priority, is offered `src`'s ability containing `text` as a legal
/// action (`false` too if it has no such ability).
pub fn can(t: &mut TestGame, p: PlayerId, src: ObjectId, text: &str) -> bool {
    let Some(uid) = ability(t, src, text) else {
        return false;
    };
    let src = t.g.current(src);
    actions(t, p).iter().any(
        |a| matches!(a, Action::Activate { source, ability } if *source == src && *ability == uid),
    )
}

/// The actions `p` could take with priority now.
pub fn actions(t: &mut TestGame, p: PlayerId) -> Vec<Action> {
    let saved = t.g.turn.priority;
    t.g.turn.priority = Some(p);
    let a = t.g.legal_actions(p);
    t.g.turn.priority = saved;
    a
}

/// Whether `p`, given priority, is offered casting `card` (by any method).
pub fn castable(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    actions(t, p)
        .iter()
        .any(|a| matches!(a, Action::Cast { card: c, .. } if *c == card))
}

/// Asserts that `p` can't activate `src`'s ability containing `text`: it isn't offered, and
/// an attempt is refused and changes nothing.
pub fn refused(t: &mut TestGame, p: PlayerId, src: ObjectId, text: &str, targets: &[Entity]) {
    let src = t.g.current(src);
    assert!(!can(t, p, src, text), "{text:?} isn't offered to {p:?}");
    let was = (t.obj_now(src).tapped, t.hand_size(p), t.life(p));
    let r = super::structure_activated_2::act(t, p, src, text, targets);
    assert!(r.is_err(), "{text:?} is refused");
    t.clear_answers();
    let now = (t.obj_now(src).tapped, t.hand_size(p), t.life(p));
    assert_eq!(was, now, "nothing was paid");
}

/// `p` activates `src`'s ability containing `text`, which must be offered.
pub fn uses(t: &mut TestGame, p: PlayerId, src: ObjectId, text: &str, targets: &[Entity]) {
    let src = t.g.current(src);
    assert!(can(t, p, src, text), "{text:?} is offered to {p:?}");
    super::structure_activated_2::act(t, p, src, text, targets).expect("the activation");
}

/// P0 attacks P1 with `attackers` and P1 blocks as `blocks` (blocker, attacker); stops in
/// the declare blockers step, before its triggers go on the stack, having checked that every
/// block was made.
pub fn to_blocks(t: &mut TestGame, attackers: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P1))).collect();
    declare(t, &a);
    block(t, P1, blocks);
    t.advance_to(P0, Step::DeclareAttackers);
    for c in attackers {
        assert!(t.g.is_attacking(*c), "it attacks");
    }
    t.advance_to(P0, Step::DeclareBlockers);
    for (b, _) in blocks {
        assert!(t.g.is_blocking(*b), "it blocks");
    }
}

/// Moves to P0's next turn, its precombat main phase, with everything of the turn's start
/// resolved.
pub fn next_own_turn(t: &mut TestGame) {
    t.advance_to(P1, Step::PrecombatMain);
    t.resolve_all();
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
}

/// Makes `id` its owner's commander.
pub fn commander(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].is_commander = true;
    t.g.recompute();
}

/// Puts `name`, owned by `owner`, onto the battlefield under `p`'s control.
pub fn lent(t: &mut TestGame, owner: PlayerId, name: &str, p: PlayerId) -> ObjectId {
    let id = t.battlefield(owner, name);
    gives(t, id, p);
    id
}

/// Has `p` gain control of `id`.
pub fn gives(t: &mut TestGame, id: ObjectId, p: PlayerId) {
    let o = &mut t.g.objects[id.0 as usize];
    o.base_controller = p;
    o.controller = p;
    t.g.recompute();
}

/// Exiles `id` (and settles the game): its static abilities stop applying.
pub fn gone(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    t.g.move_object(id, Zone::Exile, mtg_engine::events::MoveCause::Effect, None);
    t.resolve_all();
    t.g.recompute();
}

/// Puts a Treasure token onto the battlefield under `p`'s control.
pub fn treasure(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let spec = mtg_engine::tokens::predefined("Treasure").expect("Treasure token");
    let token = mtg_engine::replacement::TokenCreate {
        chars: mtg_engine::tokens::token_characteristics(&spec),
        card: None,
        tapped: false,
        attacking: None,
        copy_of: None,
        copy_exceptions: vec![],
    };
    t.g.create_tokens(p, token, 1, None)[0]
}

/// The alternative-cost ways of casting `card` offered to `p` now.
pub fn alternatives(t: &mut TestGame, p: PlayerId, card: ObjectId) -> Vec<CastMethod> {
    actions(t, p)
        .into_iter()
        .filter_map(|a| match a {
            Action::Cast { card: c, method } if c == card => Some(method),
            _ => None,
        })
        .filter(|m| matches!(m, CastMethod::Alternative(_)))
        .collect()
}

/// `p` answers its next "choose an option" decision with option `i`.
pub fn option(t: &mut TestGame, p: PlayerId, i: usize) {
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// `p` answers its next "choose a name" decision with `name`.
pub fn names(t: &mut TestGame, p: PlayerId, name: &str) {
    t.answer(p, DecisionKind::Name, Answer::Text(name.into()));
}

/// The prompts of the yes/no questions asked of `p`.
pub fn yes_nos(t: &TestGame, p: PlayerId) -> Vec<String> {
    t.asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::YesNo { prompt, .. } if q == p => Some(prompt),
            _ => None,
        })
        .collect()
}

/// The most recent mode choice: the modes that could be chosen, and the least and most.
pub fn modes_offered(t: &TestGame) -> (Vec<usize>, u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseModes {
                available,
                min,
                max,
                ..
            } => Some((available, min, max)),
            _ => None,
        })
        .expect("no mode choice")
}

/// P0 casts `name` (its mana cost paid with the lands `pay` adds), choosing `modes` if it's
/// modal, with one target per slot, and it resolves and is put into P0's graveyard.
pub fn plays(t: &mut TestGame, name: &str, modes: &[usize], targets: &[Entity]) {
    let c = pay(t, P0, name);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    if modes.is_empty() {
        t.cast(P0, c).go();
    } else {
        t.cast(P0, c).modes(modes).go();
    }
    t.resolve_all();
    assert_eq!(t.zone(c), Zone::Graveyard(P0), "{name} resolved");
}

/// Each game starts with this done (a choice queued, a permanent the spell counts).
pub type Setup = fn(&mut TestGame);

pub fn nothing(_: &mut TestGame) {}

/// "Target [`whom`] reveals their hand. You choose a [...] card from it. That player
/// discards that card.": P0 chooses among exactly the cards `yes` (not the ones `no`), in
/// P1's hand, all of it revealed; only the chosen card is discarded, by P0's effect; and with
/// no such card, or no card at all, nothing is. If P0 may be targeted, P0 discards from a
/// hand that P0 reveals.
pub fn picks(
    t: &mut TestGame,
    name: &str,
    modes: &[usize],
    whom: &[Entity],
    yes: &[&str],
    no: &[&str],
    setup: Setup,
) {
    setup(t);
    let not = in_hand(t, P1, no);
    let ok = in_hand(t, P1, yes);
    let mine = in_hand(t, P0, yes);
    let (pick, rest) = ok.split_last().expect("a card to pick");
    assert!(!rest.is_empty(), "a choice needs two cards");
    t.answer_choose(P0, &[obj(*pick)]);
    plays(t, name, modes, &[pl(P1)]);
    legal(t, whom);
    showed(t, P1, &[&not[..], &ok[..]].concat());
    showed(t, P0, &[]);
    chose_from(t, P0, &ok, (1, 1));
    assert_eq!(choices(t, P0).len(), 1);
    not_asked(t, P1);
    discarded(t, P1, &[*pick], Some(P0));
    binned(t, P1, &[*pick]);
    kept(t, P1, rest);
    kept(t, P1, &not);
    kept(t, P0, &mine);

    // Only cards that can't be chosen: they're revealed all the same.
    let mut t2 = TestGame::new(2);
    setup(&mut t2);
    let not = in_hand(&mut t2, P1, no);
    plays(&mut t2, name, modes, &[pl(P1)]);
    showed(&t2, P1, &not);
    not_asked(&t2, P0);
    not_asked(&t2, P1);
    kept(&t2, P1, &not);

    // An empty hand.
    let mut t3 = TestGame::new(2);
    setup(&mut t3);
    plays(&mut t3, name, modes, &[pl(P1)]);
    not_asked(&t3, P0);
    discarded_n(&t3, P1, 0);

    if whom.contains(&pl(P0)) {
        let mut t4 = TestGame::new(2);
        setup(&mut t4);
        let not = in_hand(&mut t4, P0, no);
        let ok = in_hand(&mut t4, P0, yes);
        let theirs = in_hand(&mut t4, P1, yes);
        let pick = *ok.last().unwrap();
        t4.answer_choose(P0, &[obj(pick)]);
        plays(&mut t4, name, modes, &[pl(P0)]);
        showed(&t4, P0, &[&not[..], &ok[..]].concat());
        showed(&t4, P1, &[]);
        chose_from(&t4, P0, &ok, (1, 1));
        discarded(&t4, P0, &[pick], Some(P0));
        kept(&t4, P1, &theirs);
    }
}

const HAND: [&str; 6] = [
    "Forest",
    "Grizzly Bears",
    "Shock",
    "Mind Stone",
    "Opt",
    "Pacifism",
];

/// "Target [`whom`] discards `n` cards.": P1 chooses them among their whole hand, unrevealed;
/// a hand of fewer cards is discarded whole; an empty one does nothing. If P0 may be
/// targeted, P0 discards.
pub fn drops(
    t: &mut TestGame,
    name: &str,
    modes: &[usize],
    whom: &[Entity],
    n: usize,
    setup: Setup,
) {
    setup(t);
    let theirs = in_hand(t, P1, &HAND[..n + 2]);
    let mine = in_hand(t, P0, &["Shock", "Forest"]);
    let (stay, go) = theirs.split_at(2);
    t.answer_choose(P1, &ents(go));
    plays(t, name, modes, &[pl(P1)]);
    legal(t, whom);
    chose_from(t, P1, &theirs, (n as u32, n as u32));
    assert_eq!(choices(t, P1).len(), 1, "one choice");
    not_asked(t, P0);
    showed(t, P1, &[]);
    discarded(t, P1, go, Some(P0));
    binned(t, P1, go);
    kept(t, P1, stay);
    kept(t, P0, &mine);

    // A hand of fewer cards (none if n is 1).
    let mut t2 = TestGame::new(2);
    setup(&mut t2);
    let theirs = in_hand(&mut t2, P1, &HAND[..n - 1]);
    let mine = in_hand(&mut t2, P0, &["Shock", "Forest"]);
    plays(&mut t2, name, modes, &[pl(P1)]);
    binned(&t2, P1, &theirs);
    discarded_n(&t2, P1, n - 1);
    kept(&t2, P0, &mine);

    if whom.contains(&pl(P0)) {
        let mut t3 = TestGame::new(2);
        setup(&mut t3);
        let theirs = in_hand(&mut t3, P1, &["Shock", "Forest"]);
        let mine = in_hand(&mut t3, P0, &HAND[..n + 1]);
        t3.answer_choose(P0, &ents(&mine[1..]));
        plays(&mut t3, name, modes, &[pl(P0)]);
        chose_from(&t3, P0, &mine, (n as u32, n as u32));
        binned(&t3, P0, &mine[1..]);
        kept(&t3, P0, &mine[..1]);
        kept(&t3, P1, &theirs);
    }
}
