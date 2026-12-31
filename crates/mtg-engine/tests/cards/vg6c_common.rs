//! Helpers for the `vg6c_*` structure-coverage tests (item `verified-gap-6`): triggered
//! abilities that gain or lose life, and that search a library.

#![allow(dead_code)]

pub use super::vg4a_common::{is_tok, last_modes, made1, made_by, modes};
pub use super::vg4b_common::die_rolls;
pub use super::vg6_common::*;
use mtg_engine::ability::LibraryPosition;
use mtg_engine::card::card;
use mtg_engine::replacement::{EtbInfo, MoveEv};

/// The main phase of P0's turn in a three-player game.
pub fn three() -> TestGame {
    TestGame::new(3)
}

/// Puts a Treasure token onto the battlefield under `p`'s control.
pub fn new_treasure(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let spec = mtg_engine::tokens::predefined("Treasure").expect("a predefined token");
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

/// Combat damage of `src`, P0's, is dealt to P0 in P1's turn (a blocker's, redirected, say):
/// exactly one ability triggers.
#[track_caller]
pub fn hits_home(t: &mut TestGame, src: ObjectId) {
    jump(t, P1);
    t.g.deal_damage(src, pl(P0), 1, true);
    stacked(t, 1, "its combat damage was dealt to P0");
}

/// Every player's life total, in turn order, is what `want` says.
#[track_caller]
pub fn life_is(t: &TestGame, want: &[i32]) {
    assert_eq!(lives(t), want, "life totals");
}

/// Nobody was asked a yes/no question: what happened isn't optional.
#[track_caller]
pub fn unasked(t: &TestGame) {
    let q: Vec<_> = t
        .asked()
        .into_iter()
        .filter(|(_, d)| matches!(d, Decision::YesNo { .. }))
        .collect();
    assert!(q.is_empty(), "there's no \"may\": {q:?}");
}

/// Exactly `n` yes/no questions were asked, all of `p`.
#[track_caller]
pub fn only_may(t: &TestGame, p: PlayerId, n: usize) {
    let all = t.g.players.len() as u8;
    let asked: Vec<usize> = (0..all).map(|q| asked_yes(t, PlayerId(q))).collect();
    let want: Vec<usize> = (0..all).map(|q| if q == p.0 { n } else { 0 }).collect();
    assert_eq!(asked, want, "who was asked \"you may ...\"");
}

/// P0's last target choice was of exactly one target and offered exactly these players.
#[track_caller]
pub fn only_players(t: &TestGame, ps: &[PlayerId]) {
    assert_eq!(bounds(t), (1, 1), "how many targets");
    let c = target_choices(t, P0).pop().expect("no target was chosen");
    let want: Vec<Entity> = ps.iter().map(|p| pl(*p)).collect();
    assert!(exactly(&c, &want), "offered {c:?}, not {want:?}");
}

/// Queues P0's choice of the player `p` as the target.
pub fn aim_at(t: &mut TestGame, p: PlayerId) {
    t.answer_targets(P0, &[pl(p)]);
}

/// `p`'s hand becomes exactly `n` Islands (setup).
pub fn hand_of(t: &mut TestGame, p: PlayerId, n: usize) {
    for c in hand_ids(t, p) {
        t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
    }
    for _ in 0..n {
        t.hand(p, "Island");
    }
    assert_eq!(t.hand_size(p), n);
}

/// In `step` of `p`'s turn exactly `n` abilities trigger; they resolve.
#[track_caller]
pub fn step_n(t: &mut TestGame, p: PlayerId, step: Step, n: usize) {
    trigger_at(t, p, step, n);
    t.resolve_all();
}

/// The last mode choice was "choose one" of the two modes, both of them possible.
#[track_caller]
pub fn one_of_two(t: &TestGame) {
    assert_eq!(last_modes(t), (vec![0, 1], 1, 1), "choose one");
}

/// How many of `p`'s lands named `name` are tapped.
pub fn tapped_named(t: &TestGame, p: PlayerId, name: &str) -> usize {
    count_named(t, p, name) - untapped(t, p, name)
}

/// P0 casts `card` from their hand (the mana must be there), aiming what triggers as queued;
/// exactly `n` abilities trigger. The spell and the abilities stay on the stack.
pub fn cast_it(t: &mut TestGame, card: ObjectId, n: usize) {
    cast_card_as(t, P0, card, CastMethod::Normal, &[], n);
}

/// P0 plays a new `name` as their land for the turn; exactly `n` abilities trigger and
/// resolve.
#[track_caller]
pub fn plays_n(t: &mut TestGame, name: &str, n: usize) -> ObjectId {
    let c = t.hand(P0, name);
    t.play_land(P0, c).expect("a land for the turn");
    stacked(t, n, &format!("P0 played {name}"));
    t.resolve_all();
    t.g.current(c)
}

/// How many of these lands of anyone's are tapped.
pub fn tapped_of(t: &TestGame, ids: &[ObjectId]) -> usize {
    ids.iter().filter(|i| tapped(t, **i)).count()
}

/// `p` casts a new `name` at `targets` in their own main phase (a jump); exactly `n` abilities
/// trigger. Nothing resolves.
#[track_caller]
pub fn casts_on_turn(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    targets: &[Entity],
    n: usize,
) -> ObjectId {
    jump(t, p);
    cast_n(t, p, name, targets, n)
}

/// "You may pay ... If you do, ..." of an ability of P0's that has just triggered (it's on top
/// of the stack): it resolves with P0 answering `yes`, tapping `cost` of the untapped `lands`
/// and nothing else.
#[track_caller]
pub fn may_pay(t: &mut TestGame, yes: bool, lands: &[ObjectId], cost: usize) {
    t.answer_yes(P0, yes);
    let all = |t: &TestGame| t.g.permanents().filter(|o| o.tapped).count();
    let before = (tapped_of(t, lands), all(t));
    t.resolve();
    let paid = if yes { cost } else { 0 };
    let after = (tapped_of(t, lands), all(t));
    assert_eq!(after, (before.0 + paid, before.1 + paid), "what was paid");
}

/// A new `name` enters under P0's control and exactly `n` abilities trigger and resolve; then,
/// with it there, other creatures enter and nothing triggers: "when this enters".
#[track_caller]
pub fn self_enters(t: &mut TestGame, name: &str, n: usize) -> ObjectId {
    let c = enters(t, P0, name, n);
    only_itself(t);
    c
}

/// Other creatures enter under P0's control, a colorless artifact, a white one and a red and
/// white one, and nothing triggers; they're exiled again.
#[track_caller]
pub fn only_itself(t: &mut TestGame) {
    for other in ["Memnite", "Savannah Lions", "Boros Swiftblade"] {
        let m = enters(t, P0, other, 0);
        vanish(t, m);
    }
}

/// A new `name` that P1 owns, on the battlefield under P0's control.
pub fn lent(t: &mut TestGame, name: &str) -> ObjectId {
    let c = t.battlefield(P1, name);
    give(t, c, P0);
    c
}

/// A new `name` that P1 owns enters under P0's control.
pub fn enters_lent(t: &mut TestGame, name: &str) -> ObjectId {
    let obj = t.g.create_card_object(card(name), P1, Zone::Nowhere);
    let etb = EtbInfo {
        controller: Some(P0),
        ..Default::default()
    };
    let m = MoveEv {
        obj,
        to: Zone::Battlefield,
        pos: LibraryPosition::Top,
        cause: MoveCause::Effect,
        by: Some(P0),
        etb,
        source: None,
    };
    t.g.move_object_ev(m).expect("it enters")
}

/// In P1's turn (a jump to it) a new `name` that P1 owns enters under P0's control, exactly `n`
/// abilities trigger, and P1 gains control of it before any of them resolves. An ability of
/// its own is still P0's, who controlled it as the ability triggered, and "you" in it is P0:
/// not the permanent's owner or controller, nor the player whose turn it is.
#[track_caller]
pub fn borrowed(t: &mut TestGame, name: &str, n: usize) -> ObjectId {
    cr!("109.5", "113.8");
    jump(t, P1);
    let c = enters_lent(t, name);
    stacked(t, n, &format!("P1's {name} entered under P0's control"));
    give(t, c, P1);
    c
}

/// `n`'s enters ability (its answers are queued) once more, in P1's turn and with P1, whose
/// card it is, controlling it again as the ability resolves ([`borrowed`]). It's exiled then
/// and P0's turn again.
#[track_caller]
pub fn once_borrowed(t: &mut TestGame, n: &str) {
    let c = borrowed(t, n, 1);
    t.resolve_all();
    vanish(t, c);
    jump(t, P0);
}

/// In P1's turn (a jump) P0, who may cast spells as though they had flash (Vedalken Orrery),
/// takes a new `name` out of P1's library (Praetor's Grasp): P1's card, which P0 may cast.
#[track_caller]
pub fn grasped(t: &mut TestGame, name: &str) -> ObjectId {
    if t.named_on_battlefield("Vedalken Orrery").is_empty() {
        t.battlefield(P0, "Vedalken Orrery");
    }
    jump(t, P1);
    let c = t.library_top(P1, name);
    t.answer_choose(P0, &[obj(c)]);
    cast_resolve(t, P0, "Praetor's Grasp", &[pl(P1)]);
    let c = t.g.current(c);
    assert_eq!((t.zone(c), t.obj(c).owner), (Zone::Exile, P1));
    c
}

/// The permanent spell `s` of P0's, P1's card, resolves; exactly one ability triggers, and P1
/// has the permanent as the ability resolves.
#[track_caller]
pub fn lands_with_p1(t: &mut TestGame, s: ObjectId) {
    cr!("109.5", "113.8");
    t.resolve();
    stacked(t, 1, "it entered");
    let c = t.g.current(s);
    give(t, c, P1);
    t.resolve_all();
}

/// What has triggered resolves with `c`, its source, under the control of P1, who owns it;
/// then P0 controls it once more. The ability is P0's all the same, and so is "you" in it.
#[track_caller]
pub fn resolves_lost(t: &mut TestGame, c: ObjectId) {
    cr!("109.5", "113.8");
    assert_eq!((t.obj_now(c).owner, whose(t, c)), (P1, P0));
    give(t, c, P1);
    t.resolve_all();
    give(t, c, P0);
}

/// [`step_n`], with P1 controlling `c`, the source, as what triggered resolves
/// ([`resolves_lost`]).
#[track_caller]
pub fn step_lost(t: &mut TestGame, c: ObjectId, p: PlayerId, step: Step, n: usize) {
    trigger_at(t, p, step, n);
    resolves_lost(t, c);
}

/// `p` makes a token that's a copy of a creature of theirs named `name` (Cackling
/// Counterpart), which is gone then: exactly `n` abilities trigger as the token enters, and
/// resolve.
#[track_caller]
pub fn token_enters(t: &mut TestGame, p: PlayerId, name: &str, n: usize) -> ObjectId {
    let c = t.battlefield(p, name);
    let before = all_tokens(t, p);
    cast_n(t, p, "Cackling Counterpart", &[obj(c)], 0);
    t.resolve();
    stacked(t, n, &format!("a token copy of {name} entered for {p:?}"));
    t.resolve_all();
    vanish(t, c);
    let all = all_tokens(t, p).into_iter();
    let new: Vec<_> = all.filter(|x| !before.contains(x)).collect();
    assert_eq!(new.len(), 1, "a token");
    new[0]
}

/// P0 attacks with `attackers` once more in the same turn (Relentless Assault): exactly `n`
/// abilities trigger. They stay on the stack.
#[track_caller]
pub fn attacks_again(t: &mut TestGame, attackers: &[(ObjectId, Entity)], n: usize) {
    let turn = t.g.turn.number;
    t.advance_to(P0, Step::PostcombatMain);
    cast_resolve(t, P0, "Relentless Assault", &[]);
    attack_as(t, attackers, n);
    assert_eq!(t.g.turn.number, turn, "the same turn");
}

/// `c`, P0's, attacks `p` alone, for the first time this turn or `again` ([`attacks_again`]);
/// exactly one ability triggers, and stays on the stack.
#[track_caller]
pub fn charge_or_again(t: &mut TestGame, again: bool, c: ObjectId, p: PlayerId) {
    if again {
        attacks_again(t, &[(c, pl(p))], 1);
    } else {
        attack_as(t, &[(c, pl(p))], 1);
    }
}

/// Moves `id` to `z`; what's on the stack stays there.
pub fn moves_only(t: &mut TestGame, id: ObjectId, z: Zone) {
    let cur = t.g.current(id);
    t.g.move_object(cur, z, MoveCause::Effect, None);
    t.settle();
    assert_eq!(t.zone(id), z);
}

/// The objects whose events made the abilities on the stack trigger (for damage dealt to a
/// player, its sources), sorted.
pub fn triggered_by(t: &TestGame) -> Vec<ObjectId> {
    let of = |i: &ObjectId| {
        let e = t.g.obj(*i).stack.as_ref()?.event.as_ref()?;
        e.object.or(e.other)
    };
    let mut v: Vec<_> = t.g.stack.iter().filter_map(of).collect();
    v.sort();
    v
}

/// The life each player gained and lost this turn.
pub fn life_moved(t: &TestGame) -> Vec<(u32, u32)> {
    let h = &t.g.history;
    let of = |m: &std::collections::BTreeMap<PlayerId, u32>, p| m.get(&p).copied().unwrap_or(0);
    (0..t.g.players.len() as u8)
        .map(PlayerId)
        .map(|p| (of(&h.life_gained, p), of(&h.life_lost, p)))
        .collect()
}

/// Where the cards a search finds go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Put {
    Field,
    Tapped,
    Hand,
    Yard,
    Exile,
    /// On top of the library, once it's shuffled.
    Top,
}

/// What a search finds: which of the cards in the library can be found and which can't, at
/// least and at most how many, where they go, and whether they're revealed.
#[derive(Clone, Copy)]
pub struct Hunt<'a> {
    pub yes: &'a [&'a str],
    pub no: &'a [&'a str],
    pub n: (u32, u32),
    pub put: Put,
    pub reveal: bool,
}

/// Puts each of `names` on top of `p`'s library.
pub fn seed(t: &mut TestGame, p: PlayerId, names: &[&str]) -> Vec<ObjectId> {
    names.iter().map(|c| t.library_top(p, c)).collect()
}

/// Those of `ids` still in `p`'s library.
pub fn left(t: &TestGame, p: PlayerId, ids: &[ObjectId]) -> Vec<ObjectId> {
    ids.iter()
        .map(|i| t.g.current(*i))
        .filter(|i| t.zone(*i) == Zone::Library(p))
        .collect()
}

/// The searches and shuffles since the turn's `from`th event: who searched and whose library
/// it was, and whose library was shuffled (by its owner).
pub fn searches(t: &TestGame, from: usize) -> (Vec<(PlayerId, PlayerId)>, Vec<PlayerId>) {
    let mut out = (vec![], vec![]);
    for e in t.g.turn_events.iter().skip(from) {
        match e {
            Event::Searched { player, library } => out.0.push((*player, *library)),
            Event::Shuffled { player } => out.1.push(*player),
            Event::ShuffledByAnother { .. } => panic!("another player shuffled it"),
            _ => {}
        }
    }
    out
}

/// The cards revealed since the turn's `from`th event, where they are now.
pub fn shown(t: &TestGame, from: usize) -> Vec<ObjectId> {
    let events = t.g.turn_events.iter().skip(from);
    let mut v: Vec<_> = events
        .filter_map(|e| match e {
            Event::Custom {
                name, obj: Some(o), ..
            } if name == mtg_engine::reveal::REVEALED => Some(t.g.current(*o)),
            _ => None,
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

/// The choices of cards or permanents `p` made since the `from`th decision: what they chose
/// among, at least and at most how many.
pub fn choices(t: &TestGame, p: PlayerId, from: usize) -> Vec<(Vec<Entity>, (u32, u32))> {
    let all = t.offered().into_iter().skip(from);
    all.filter_map(|(q, d)| match d {
        Decision::ChooseEntities {
            candidates,
            min,
            max,
            ..
        } if q == p => Some((candidates, (min, max))),
        _ => None,
    })
    .collect()
}

/// `c` offered exactly the cards `yes`.
#[track_caller]
pub fn offers(t: &TestGame, c: &[Entity], yes: &[ObjectId]) {
    let name = |e: &Entity| match e {
        Entity::Object(o) => t.obj_now(*o).chars.name.to_string(),
        e => format!("{e:?}"),
    };
    let want: Vec<Entity> = yes.iter().map(|i| obj(*i)).collect();
    assert!(
        exactly(c, &want),
        "offered {:?}, not {:?}",
        c.iter().map(name).collect::<Vec<_>>(),
        want.iter().map(name).collect::<Vec<_>>()
    );
}

/// The ability on top of the stack resolves (its other questions answered in advance), and as
/// it does `who` searches their library, takes the cards `take` of `yes` and does with them
/// what `h` says. Checks that exactly the cards `yes` could be found and how many of them, that
/// `who` alone searched and shuffled, once and their own library, where each card found went
/// and that the others stayed, and that exactly the cards found were revealed, or none.
#[track_caller]
pub fn seek(t: &mut TestGame, who: PlayerId, yes: &[ObjectId], take: &[usize], h: &Hunt) {
    seek_in(t, who, Some(who), yes, take, h, None);
}

/// [`seek`] for a search of `whose` library (its owner shuffles), and of other zones or only of
/// those (`None`: nobody searches or shuffles a library). `then` is what `who` chooses once
/// they've found the card (what an Aura enchants).
#[track_caller]
pub fn seek_in(
    t: &mut TestGame,
    who: PlayerId,
    whose: Option<PlayerId>,
    yes: &[ObjectId],
    take: &[usize],
    h: &Hunt,
    then: Option<Entity>,
) {
    let taken: Vec<ObjectId> = take.iter().map(|i| yes[*i]).collect();
    if !yes.is_empty() {
        let v: Vec<Entity> = taken.iter().map(|i| obj(*i)).collect();
        t.answer_choose(who, &v);
    }
    if let Some(e) = then {
        t.answer_choose(who, &[e]);
    }
    let (asked, events) = (t.offered().len(), t.g.turn_events.len());
    let was: Vec<Zone> = yes.iter().map(|i| t.zone(*i)).collect();
    let sizes: Vec<usize> = (0..t.g.players.len() as u8)
        .map(|p| t.library_size(PlayerId(p)))
        .collect();
    t.resolve();
    if !yes.is_empty() {
        let all = choices(t, who, asked);
        let of =
            |c: &&(Vec<Entity>, (u32, u32))| c.0.iter().any(|e| yes.iter().any(|y| *e == obj(*y)));
        let (offered, bounds) = all.iter().find(of).expect("a choice of the cards found");
        offers(t, offered, yes);
        assert_eq!(*bounds, (h.n.0, h.n.1.min(yes.len() as u32)), "how many");
    }
    let want = match whose {
        Some(p) => (vec![(who, p)], vec![p]),
        None => (vec![], vec![]),
    };
    assert_eq!(searches(t, events), want, "who searched and shuffled");
    for id in &taken {
        put_is(t, who, *id, h.put);
    }
    for (id, z) in yes.iter().zip(&was) {
        assert!(taken.contains(id) || t.zone(*id) == *z, "a card not found");
    }
    for (p, size) in sizes.iter().enumerate() {
        let p = PlayerId(p as u8);
        let from =
            |i: &&ObjectId| t.g.obj(**i).owner == p && was_in(yes, &was, **i, Zone::Library(p));
        let gone = taken.iter().filter(from).count();
        let gone = if h.put == Put::Top { 0 } else { gone };
        assert_eq!(t.library_size(p), size - gone, "{p:?}'s library");
    }
    let mut now: Vec<_> = taken.iter().map(|i| t.g.current(*i)).collect();
    now.sort();
    assert_eq!(
        shown(t, events),
        if h.reveal { now } else { vec![] },
        "revealed"
    );
}

/// Whether `id`, one of `ids`, was in `z` (`was`: where each of `ids` was).
fn was_in(ids: &[ObjectId], was: &[Zone], id: ObjectId, z: Zone) -> bool {
    ids.iter().zip(was).any(|(i, w)| *i == id && *w == z)
}

/// `id`, a card of `who`'s a search found, is where it was to be put.
#[track_caller]
pub fn put_is(t: &TestGame, who: PlayerId, id: ObjectId, put: Put) {
    let name = t.obj_now(id).chars.name.clone();
    match put {
        Put::Field | Put::Tapped => {
            assert!(t.on_battlefield(id), "{name} is on the battlefield");
            let o = t.obj_now(id);
            assert_eq!(
                (o.controller, o.tapped),
                (who, put == Put::Tapped),
                "{name}"
            );
            assert!(!o.face_down && !t.g.is_attacking(t.g.current(id)), "{name}");
        }
        Put::Hand => assert_eq!(t.zone(id), Zone::Hand(who), "{name}"),
        Put::Yard => assert_eq!(t.zone(id), Zone::Graveyard(who), "{name}"),
        Put::Exile => {
            assert_eq!(t.zone(id), Zone::Exile, "{name}");
            assert!(!t.obj_now(id).face_down, "{name} is face up");
        }
        Put::Top => assert_eq!(top(t, who), t.g.current(id), "{name} is on top"),
    }
}

/// The ability on top of the stack resolves, and nobody searches or shuffles a library or
/// reveals a card.
#[track_caller]
pub fn no_search(t: &mut TestGame) {
    let n = t.g.turn_events.len();
    t.resolve();
    assert_eq!(searches(t, n), (vec![], vec![]), "no search");
    assert_eq!(shown(t, n), vec![]);
}

/// P0 is asked whether they may, says no, and nothing is searched.
#[track_caller]
pub fn declines(t: &mut TestGame) {
    let asked = asked_yes(t, P0);
    t.answer_yes(P0, false);
    no_search(t);
    assert_eq!(asked_yes(t, P0), asked + 1, "asked whether they do it");
}

/// Puts `h`'s cards into P0's library and the ones that match into P1's too, and one of those
/// into P0's hand and graveyard: they're not in the library. Returns P0's, those that match.
pub fn stock(t: &mut TestGame, h: &Hunt) -> Vec<ObjectId> {
    seed(t, P0, h.no);
    let yes = seed(t, P0, h.yes);
    seed(t, P1, h.yes);
    t.hand(P0, h.yes[0]);
    t.graveyard(P0, h.yes[0]);
    yes
}

/// "When ~ enters, [you may] search your library for ..., then shuffle", in a three-player
/// game: P0 finds as many cards as they may, one of several, and none at all (if they may fail
/// to), and declines to search (if they may). Other creatures entering trigger nothing.
#[track_caller]
pub fn enter_seek(n: &str, may: bool, h: Hunt) -> TestGame {
    enter_seek_in(three(), n, may, h)
}

/// [`enter_seek`] in `t`, where nobody has been asked anything yet.
#[track_caller]
pub fn enter_seek_in(mut t: TestGame, n: &str, may: bool, h: Hunt) -> TestGame {
    let yes = stock(&mut t, &h);
    let asked = rounds(&mut t, &yes, may, &h, |t| Some(arrives(t, n)));
    borrowed_seek(&mut t, n, &yes, &h, |t| {
        if may {
            t.answer_yes(P0, true);
        }
    });
    arrives(&mut t, n);
    if may {
        declines(&mut t);
    } else {
        t.resolve();
    }
    only_itself(&mut t);
    only_may(&t, P0, asked + 2 * may as usize);
    t
}

/// One more time in P1's turn with a permanent P1 owns and has back before its ability
/// resolves ([`borrowed`]): P0, once they've answered `first`, searches their own library
/// and finds a new `h.yes[0]` among what's left there of `yes`. It's P0's turn again then.
#[track_caller]
pub fn borrowed_seek(
    t: &mut TestGame,
    n: &str,
    yes: &[ObjectId],
    h: &Hunt,
    first: impl FnOnce(&mut TestGame),
) {
    let mut yes = left(t, P0, yes);
    yes.push(t.library_top(P0, h.yes[0]));
    let c = borrowed(t, n, 1);
    first(t);
    seek(t, P0, &yes, &[yes.len() - 1], h);
    vanish(t, c);
    jump(t, P0);
}

/// "When ~ enters, [you may] search your library for ...": put into the library before the
/// ability resolves, `n` is a new object there and found like any other card that matches.
#[track_caller]
pub fn finds_itself(n: &str, may: bool, put: Put, reveal: bool) {
    cr!("400.7", "701.23a");
    let mut t = three();
    let c = arrives(&mut t, n);
    moves_only(&mut t, c, Zone::Library(P0));
    let c = t.g.current(c);
    if may {
        t.answer_yes(P0, true);
    }
    let h = Hunt {
        yes: &[],
        no: &[],
        n: (0, 1),
        put,
        reveal,
    };
    seek(&mut t, P0, &[c], &[0], &h);
}

/// What `n`'s ability searches for (`yes`, the cards in P0's library that match `h`), each time
/// `fire` makes it trigger (alone on the stack): P0 declines (if they `may`), finds as many
/// cards as they can, one of several, and none (if they may fail to). What `fire` returns is
/// exiled before the next time. Returns how often P0 was asked whether they do it.
#[track_caller]
pub fn rounds(
    t: &mut TestGame,
    yes: &[ObjectId],
    may: bool,
    h: &Hunt,
    mut fire: impl FnMut(&mut TestGame) -> Option<ObjectId>,
) -> usize {
    let mut asked = 0;
    let done = |t: &mut TestGame, c: Option<ObjectId>| {
        assert_eq!(t.stack_len(), 0);
        if let Some(c) = c {
            vanish(t, c);
        }
    };
    if may {
        let c = fire(t);
        let there = left(t, P0, yes);
        declines(t);
        assert_eq!(left(t, P0, yes), there);
        done(t, c);
        asked += 1;
    }
    let mut takes = vec![h.n.1 as usize];
    if h.n.1 > 1 {
        takes.push(1);
    }
    if h.n.0 == 0 {
        takes.push(0);
    }
    for k in takes {
        let c = fire(t);
        if may {
            t.answer_yes(P0, true);
            asked += 1;
        }
        let yes = left(t, P0, yes);
        let k = k.min(yes.len());
        let take: Vec<usize> = (yes.len() - k..yes.len()).collect();
        seek(t, P0, &yes, &take, h);
        done(t, c);
    }
    asked
}

/// P0 skips their draw steps (Yawgmoth's Bargain), so that no turn draws what's to be found.
pub fn never_draws(t: &mut TestGame) {
    t.battlefield(P0, "Yawgmoth's Bargain");
}

/// The active player's `ids` attack `dp` and aren't blocked; nothing triggers for the attack,
/// and exactly `n` abilities for the combat damage. They stay on the stack.
#[track_caller]
pub fn hits(t: &mut TestGame, dp: PlayerId, ids: &[ObjectId], n: usize) {
    let ap = t.g.turn.active;
    let v: Vec<_> = ids.iter().map(|a| (*a, pl(dp))).collect();
    attack_as(t, &v, 0);
    let life = t.life(dp);
    t.advance_to(ap, Step::CombatDamage);
    assert!(t.life(dp) < life, "combat damage was dealt");
    stacked(t, n, "combat damage was dealt");
}

/// `id` is destroyed and exactly one ability triggers; it stays on the stack.
#[track_caller]
pub fn destroyed(t: &mut TestGame, id: ObjectId) {
    t.g.destroy(id, None);
    assert!(!t.on_battlefield(id), "destroyed");
    stacked(t, 1, "it was destroyed");
}

/// `n` enters under P0's control and one ability triggers; it stays on the stack.
#[track_caller]
pub fn arrives(t: &mut TestGame, n: &str) -> ObjectId {
    let c = t.enter(P0, n);
    stacked(t, 1, "it entered");
    c
}

/// The cards in `p`'s library.
pub fn all_of(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.player(p).library.clone()
}
