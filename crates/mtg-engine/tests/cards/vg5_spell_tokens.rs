//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that create
//! creature tokens — with a counterspell, a "sacrifice/exile it at the beginning of the next
//! end step" rider, a condition on the zone the spell was cast from, counters, populate —
//! each alone keeping a round-trip card from being verified. Each case casts its card and
//! checks the tokens exactly (number, name, types, colors, power and toughness, keywords,
//! the use of their abilities) and every rider, with a decoy for every filter and the false
//! case of every condition. The helpers here are shared by the other `vg5_*tokens*` files.

#![allow(dead_code)]

use super::vg5_common::*;
use mtg_engine::ability::Duration;
use mtg_engine::casting::grant_play_permission;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

use Color::{Black, Blue, Green, Red, White};
use KeywordKind as K;

pub const FLASHBACK: CastMethod = CastMethod::Keyword(K::Flashback);
pub const AFTERMATH: CastMethod = CastMethod::Keyword(K::Aftermath);

/// What a creature token is: its subtypes in order, power and toughness, colors and
/// keywords (all of those listed in [`KEYWORDS`] that it has).
pub struct Tok<'a> {
    pub subs: &'a [&'a str],
    pub pt: (i32, i32),
    pub colors: &'a [Color],
    pub kws: &'a [K],
    pub artifact: bool,
    pub name: Option<&'a str>,
}

pub fn tok<'a>(subs: &'a [&'a str], pt: (i32, i32), colors: &'a [Color], kws: &'a [K]) -> Tok<'a> {
    Tok {
        subs,
        pt,
        colors,
        kws,
        artifact: false,
        name: None,
    }
}

impl<'a> Tok<'a> {
    pub fn artifact(mut self) -> Self {
        self.artifact = true;
        self
    }
    pub fn named(mut self, n: &'a str) -> Self {
        self.name = Some(n);
        self
    }
}

/// The keywords a token is checked for: it has those its `Tok` lists and no other of these.
const KEYWORDS: [K; 16] = [
    K::Flying,
    K::Menace,
    K::Trample,
    K::Lifelink,
    K::Haste,
    K::Defender,
    K::Vigilance,
    K::Reach,
    K::Prowess,
    K::FirstStrike,
    K::Deathtouch,
    K::Indestructible,
    K::Hexproof,
    K::Decayed,
    K::Toxic,
    K::Firebending,
];

/// Asserts that the token `id` is exactly what `k` says (CR 111.3, 111.4).
pub fn check_tok(t: &TestGame, id: ObjectId, k: &Tok) {
    let o = t.obj_now(id);
    assert!(o.is_token(), "a token");
    let name = match k.name {
        Some(n) => n.to_string(),
        None => format!("{} Token", k.subs.join(" ")),
    };
    assert_eq!(o.chars.name, name.as_str(), "the token's name");
    let subs: Vec<&str> = o.chars.subtypes.iter().map(|s| s.as_str()).collect();
    assert_eq!(subs, k.subs, "the token's subtypes");
    assert_eq!(t.pt(id), k.pt, "the token's power and toughness");
    let cs: Vec<Color> = o.chars.colors.iter().collect();
    assert_eq!(cs, k.colors, "the token's colors");
    assert!(o.chars.is(CardType::Creature), "a creature token");
    assert_eq!(o.chars.is(CardType::Artifact), k.artifact, "artifact");
    for kw in KEYWORDS {
        assert_eq!(o.has_keyword(kw), k.kws.contains(&kw), "the token: {kw:?}");
    }
}

/// Shows that the keywords `ks` of the token `id` work, each on a copy of the game (prowess,
/// toxic, decayed and firebending are shown by the cases that create such tokens).
fn keywords_work(t: &mut TestGame, id: ObjectId, ks: &[K]) {
    // On its controller's turn, nothing keeping it from attacking but its own abilities.
    fn ready_to_attack(t: &mut TestGame, id: ObjectId) -> PlayerId {
        let p = t.obj_now(id).controller;
        t.g.combat = None;
        t.set_step(p, Step::PrecombatMain);
        let o = &mut t.g.objects[id.0 as usize];
        (o.tapped, o.summoning_sick) = (false, false);
        t.g.dirty = true;
        p
    }
    for k in ks {
        match k {
            K::Prowess | K::Toxic | K::Decayed | K::Firebending => {}
            K::Defender => trial(t, |t| {
                let p = ready_to_attack(t, id);
                let other = t.battlefield(p, "Grizzly Bears");
                t.g.recompute();
                assert!(t.g.can_attack(other) && !t.g.can_attack(id), "defender");
            }),
            // It can't attack, but it blocks a creature with flying.
            K::Flying if ks.contains(&K::Defender) => trial(t, |t| {
                let p = ready_to_attack(t, id);
                let foe = if p == P0 { P1 } else { P0 };
                let ground = t.battlefield(p, "Grizzly Bears");
                let air = t.battlefield(foe, "Air Elemental");
                t.set_step(foe, Step::PrecombatMain);
                declare(t, &[(air, pl(p))]);
                t.advance_to(foe, Step::DeclareAttackers);
                assert!(
                    t.g.can_block(id, air) && !t.g.can_block(ground, air),
                    "flying"
                );
            }),
            _ => works(t, id, &[*k]),
        }
    }
}

/// `p`'s tokens whose first subtype is `k`'s: asserts there are `n`, each exactly `k`, with
/// keywords that work.
pub fn toks(t: &mut TestGame, p: PlayerId, n: usize, k: Tok) -> Vec<ObjectId> {
    t.g.recompute();
    let ts: Vec<ObjectId> = all_tokens(t, p)
        .into_iter()
        .filter(|id| t.obj_now(*id).chars.has_subtype(k.subs[0]))
        .collect();
    assert_eq!(ts.len(), n, "{p:?}'s {} tokens", k.subs[0]);
    for id in &ts {
        check_tok(t, *id, &k);
    }
    if let Some(id) = ts.first() {
        keywords_work(t, *id, k.kws);
    }
    ts
}

/// The number of tokens `p` controls.
pub fn ntok(t: &TestGame, p: PlayerId) -> usize {
    all_tokens(t, p).len()
}

/// `p`'s predefined artifact tokens of the kind `sub` (CR 111.10): asserts there are `n`,
/// each a colorless noncreature artifact named "`sub` Token".
pub fn predefined(t: &TestGame, p: PlayerId, n: usize, sub: &str) -> Vec<ObjectId> {
    let ts = tokens(t, p, sub);
    assert_eq!(ts.len(), n, "{p:?}'s {sub} tokens");
    for id in &ts {
        let c = &t.obj_now(*id).chars;
        assert_eq!(c.name, format!("{sub} Token").as_str());
        assert_eq!(c.subtypes.len(), 1, "only {sub}");
        assert!(c.is(CardType::Artifact) && !c.is(CardType::Creature));
        assert_eq!(c.colors.iter().count(), 0, "colorless");
    }
    ts
}

/// Adds lands to `p`'s battlefield that pay a cost: a letter is a basic land making that
/// color, a digit that many Wastes ("4GG").
pub fn mana(t: &mut TestGame, p: PlayerId, cost: &str) -> Vec<ObjectId> {
    let mut out = vec![];
    for c in cost.chars() {
        match c {
            'W' => out.push(t.battlefield(p, "Plains")),
            'U' => out.push(t.battlefield(p, "Island")),
            'B' => out.push(t.battlefield(p, "Swamp")),
            'R' => out.push(t.battlefield(p, "Mountain")),
            'G' => out.push(t.battlefield(p, "Forest")),
            d => out.extend(t.lands(p, "Wastes", d.to_digit(10).unwrap() as usize)),
        }
    }
    out
}

/// The untapped lands `p` controls.
pub fn untapped_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|id| {
            let o = t.obj_now(**id);
            o.controller == p && o.chars.is_land() && !o.tapped
        })
        .count()
}

/// Casts `c` for P0 with `m`, paid with new lands `cost`, one target per slot, and resolves
/// the stack. Without the last of those lands the spell can't be cast; with them all are
/// tapped: the cost is exactly `cost`. P0 must have no other untapped mana.
pub fn cast_for(t: &mut TestGame, c: ObjectId, m: CastMethod, cost: &str, targets: &[Entity]) {
    let ls = mana(t, P0, cost);
    let last = *ls.last().unwrap();
    t.g.tap(last);
    let c = t.g.current(c);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    assert!(
        t.cast(P0, c).method(m.clone()).try_go().is_err(),
        "it costs more than {cost} without a land"
    );
    t.clear_answers_of(DecisionKind::Targets);
    t.g.untap(last);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).method(m).go();
    assert_eq!(untapped_lands(t, P0), 0, "it costs {cost}");
    t.resolve_all();
}

/// Removes the queued answers of one kind.
pub trait ClearKind {
    fn clear_answers_of(&mut self, k: DecisionKind);
}
impl ClearKind for TestGame {
    fn clear_answers_of(&mut self, k: DecisionKind) {
        for q in self.script.lock().unwrap().queues.iter_mut() {
            q.retain(|(kind, _)| *kind != k);
        }
    }
}

/// Puts `name` in P0's graveyard and casts it with flashback for `cost`; it's exiled
/// afterward (CR 702.34a).
pub fn flash_back(t: &mut TestGame, name: &str, cost: &str, targets: &[Entity]) {
    let c = t.graveyard(P0, name);
    cast_for(t, c, FLASHBACK, cost, targets);
    assert_eq!(t.zone(c), Zone::Exile, "exiled after flashback");
}

/// Puts `name` in exile, lets P0 cast it from there without paying its mana cost, and
/// casts and resolves it.
pub fn cast_free_from_exile(t: &mut TestGame, name: &str) {
    let c = t.exile(P0, name);
    grant_play_permission(&mut t.g, P0, vec![c], Duration::EndOfTurn, true, None);
    t.cast(P0, c).method(CastMethod::Free).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, name), "{name} resolved");
}

/// Whether `id` was sacrificed by `p` this turn.
pub fn was_sacrificed(t: &TestGame, p: PlayerId, id: ObjectId) -> bool {
    t.g.turn_events
        .iter()
        .any(|e| matches!(e, Event::Sacrificed { obj, player } if *obj == id && *player == p))
}

/// Casts `n`, whose tokens P0 is to sacrifice at the beginning of the next end step, in a new
/// game: the token another player controls by then stays, since P0 can't sacrifice it.
fn anothers_isnt_sacrificed(t: &mut TestGame, n: &str) {
    *t = TestGame::new(2);
    cast_resolve(t, P0, n, &[]);
    let ts = all_tokens(t, P0);
    let o = &mut t.g.objects[ts[0].0 as usize];
    (o.controller, o.base_controller) = (P1, P1);
    t.g.dirty = true;
    t.g.recompute();
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.on_battlefield(ts[0]), "P1 controls it");
    assert!(ts[1..].iter().all(|x| was_sacrificed(t, P0, *x)));
}

/// Whether `id` was exiled from the battlefield this turn.
pub fn was_exiled(t: &TestGame, id: ObjectId) -> bool {
    t.g.turn_events.iter().any(|e| {
        matches!(e, Event::ZoneChange { old, from: Zone::Battlefield, to: Zone::Exile, .. }
            if *old == id)
    })
}

/// Moves to P0's next precombat main phase, past what triggers before it.
pub fn my_next_main(t: &mut TestGame) {
    next_turn(t);
    t.resolve_all();
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
}

/// Attacks with P0's creatures `attackers` (each attacking the entity given), with the
/// blocks given; asserts every attack was declared; resolves the triggers of combat.
pub fn swing(t: &mut TestGame, attackers: &[(ObjectId, Entity)], blocks: &[(ObjectId, ObjectId)]) {
    declare(t, attackers);
    if !blocks.is_empty() {
        let dp = t.obj_now(blocks[0].0).controller;
        block(t, dp, blocks);
    }
    t.advance_to(P0, Step::DeclareAttackers);
    let c = t.g.combat.as_ref().expect("combat");
    assert_eq!(c.attackers.len(), attackers.len(), "the attacks are legal");
    t.resolve_all();
    t.advance_to(P0, Step::EndOfCombat);
    t.resolve_all();
}

/// Uses a Food token of P0's: "{2}, {T}, Sacrifice this token: You gain 3 life."
pub fn eat(t: &mut TestGame, food: ObjectId) {
    let l = t.life(P0);
    mana(t, P0, "1");
    assert!(t.activate(P0, food, 0, &[]).is_err(), "it costs {{2}}");
    mana(t, P0, "1");
    t.activate(P0, food, 0, &[]).expect("the Food's ability");
    assert!(!t.on_battlefield(food), "the Food is sacrificed");
    t.resolve_all();
    assert_eq!(t.life(P0), l + 3, "the Food gains 3 life");
}

/// Uses a Treasure token of P0's: "{T}, Sacrifice this token: Add one mana of any color."
/// (blue).
pub fn spend_treasure(t: &mut TestGame, tr: ObjectId) {
    let n = t.g.player(P0).mana_pool.count(ManaType::U);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    t.activate(P0, tr, 0, &[]).expect("the Treasure's ability");
    assert!(!t.on_battlefield(tr), "the Treasure is sacrificed");
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::U), n + 1, "{{U}}");
}

/// Uses a Lander token of P0's: "{2}, {T}, Sacrifice this token: Search your library for a
/// basic land card, put it onto the battlefield tapped, then shuffle."
pub fn land_lander(t: &mut TestGame, l: ObjectId) {
    let basic = t.library_top(P0, "Snow-Covered Swamp");
    let dual = t.library_top(P0, "Temple Garden");
    let creature = t.library_top(P0, "Hill Giant");
    mana(t, P0, "1");
    assert!(t.activate(P0, l, 0, &[]).is_err(), "it costs {{2}}");
    mana(t, P0, "1");
    t.answer_choose(P0, &[obj(basic)]);
    t.activate(P0, l, 0, &[]).expect("the Lander's ability");
    assert!(!t.on_battlefield(l), "the Lander is sacrificed");
    t.resolve_all();
    let o = last_offered(t);
    assert!(o.contains(&obj(basic)));
    assert!(!o.contains(&obj(dual)), "a basic land card");
    assert!(!o.contains(&obj(creature)), "a land card");
    assert!(t.on_battlefield(basic) && tapped(t, basic), "tapped");
    assert!(shuffled(t, P0));
}

/// Uses a Mutagen token of P0's in a main phase: "{1}, {T}, Sacrifice this token: Put a
/// +1/+1 counter on target creature. Activate only as a sorcery."
pub fn use_mutagen(t: &mut TestGame, m: ObjectId) {
    let c = t.battlefield(P1, "Hill Giant");
    assert!(t.activate(P0, m, 0, &[obj(c)]).is_err(), "it costs {{1}}");
    t.clear_answers();
    mana(t, P0, "1");
    let was = (t.g.turn.active, t.g.turn.step);
    t.set_step(P0, Step::End);
    assert!(
        t.activate(P0, m, 0, &[obj(c)]).is_err(),
        "only as a sorcery"
    );
    t.clear_answers();
    t.set_step(was.0, was.1);
    t.activate(P0, m, 0, &[obj(c)])
        .expect("the Mutagen's ability");
    assert!(!t.on_battlefield(m), "the Mutagen is sacrificed");
    t.resolve_all();
    assert_eq!(t.counters(c, "+1/+1"), 1);
}

/// Uses a Powerstone token of P0's: "{T}: Add {C}. This mana can't be spent to cast a
/// nonartifact spell." P0 must have no other untapped mana.
pub fn use_powerstone(t: &mut TestGame, ps: ObjectId) {
    t.g.untap(ps);
    mana(t, P0, "1");
    let c = t.battlefield(P1, "Craw Wurm");
    // {1}{C} instant.
    let s = t.hand(P0, "Spatial Contortion");
    assert!(
        t.cast(P0, s).target(c).try_go().is_err(),
        "not for a nonartifact spell"
    );
    t.clear_answers();
    let a = t.hand(P0, "Mind Stone");
    t.cast(P0, a).go();
    assert!(tapped(t, ps) && t.on_battlefield(ps), "{{T}}: Add {{C}}");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Mind Stone").len(), 1);
}

#[test]
fn counterspells_that_create_tokens() {
    cr!("701.6a", "111.3", "111.4", "202.3", "202.3e");
    cases(&[
        // "Counter target creature or planeswalker spell. Create a 1/1 colorless Thopter
        // artifact creature token with flying."
        ("Launch Mishap", |t, n| {
            t.set_step(P1, Step::PrecombatMain);
            let j = pay(t, P1, "Jace Beleren");
            let j = t.cast(P1, j).go();
            let v = pay(t, P1, "Ambush Viper");
            let v = t.cast(P1, v).go();
            let o = pay(t, P1, "Opt");
            let o = t.cast(P1, o).go();
            let bear = t.battlefield(P1, "Grizzly Bears");
            for (i, s) in [j, v].into_iter().enumerate() {
                let c = pay(t, P0, n);
                t.cast(P0, c).target(s).go();
                offers(t, &[obj(v)], &[obj(o), obj(bear)]);
                assert_eq!(offered(t).contains(&obj(j)), i == 0, "a planeswalker spell");
                t.resolve();
                assert!(t.g.stack.contains(&o), "only its target is countered");
                assert!(!t.g.stack.contains(&s), "countered");
                toks(
                    t,
                    P0,
                    i + 1,
                    tok(&["Thopter"], (1, 1), &[], &[K::Flying]).artifact(),
                );
                assert_eq!(t.g.stack.contains(&v), i == 0);
            }
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Jace Beleren") && t.in_graveyard(P1, "Ambush Viper"));
            assert_eq!(ntok(t, P1), 0);
        }),
        // "Counter target spell. Create X 1/1 colorless Thopter artifact creature tokens
        // with flying, where X is that spell's mana value."
        ("Access Denied", |t, n| {
            let thopter = || tok(&["Thopter"], (1, 1), &[], &[K::Flying]).artifact();
            t.set_step(P1, Step::PrecombatMain);
            // Blaze ({X}{R}) with X = 2: mana value 3 on the stack.
            mana(t, P1, "R2");
            let b = t.hand(P1, "Blaze");
            let b = t.cast(P1, b).x(2).target(P0).go();
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(t.in_graveyard(P1, "Blaze"));
            assert_eq!(t.life(P0), 20, "countered");
            toks(t, P0, 3, thopter());
            assert_eq!(ntok(t, P1), 0);
            // Any spell, your own included; Memnite's mana value is 0.
            let mut t = TestGame::new(2);
            let m = t.hand(P0, "Memnite");
            let m = t.cast(P0, m).go();
            cast_resolve(&mut t, P0, n, &[obj(m)]);
            assert!(t.in_graveyard(P0, "Memnite"));
            assert_eq!(ntok(&t, P0), 0, "X is 0");
        }),
        // "Counter target spell unless its controller pays {2}. If they do, you create a
        // Lander token."
        ("Divert Disaster", |t, n| {
            let g = pay(t, P1, "Hill Giant");
            t.set_step(P1, Step::PrecombatMain);
            let g = t.cast(P1, g).go();
            mana(t, P1, "2");
            // They pay.
            t.answer_yes(P1, true);
            cast_resolve(t, P0, n, &[obj(g)]);
            assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1, "they paid");
            assert_eq!(untapped_lands(t, P1), 0, "{{2}}");
            assert_eq!(ntok(t, P1), 0, "you create it");
            assert_eq!(ntok(t, P0), 1);
            let l = predefined(t, P0, 1, "Lander")[0];
            land_lander(t, l);
            // They could pay but don't; and they can't pay.
            for extra in ["2", "1"] {
                let mut t = TestGame::new(2);
                t.set_step(P1, Step::PrecombatMain);
                let g = pay(&mut t, P1, "Hill Giant");
                let g = t.cast(P1, g).go();
                mana(&mut t, P1, extra);
                t.answer_yes(P1, false);
                cast_resolve(&mut t, P0, n, &[obj(g)]);
                assert!(t.in_graveyard(P1, "Hill Giant"), "countered");
                assert_eq!(untapped_lands(&t, P1), extra.parse::<usize>().unwrap());
                assert_eq!(ntok(&t, P0), 0, "they didn't pay");
                let asked = t
                    .asked()
                    .iter()
                    .any(|(p, d)| *p == P1 && matches!(d, Decision::YesNo { .. }));
                assert_eq!(asked, extra == "2", "asked only if they can pay");
            }
        }),
    ]);
}

#[test]
fn a_token_with_an_ability_or_a_group_pump() {
    cr!("111.3", "111.4", "608.2c", "611.2c", "510.2", "702.111b");
    cases(&[
        // "Create a 6/6 black and red Dragon creature token with flying, menace, and
        // 'Whenever this token deals combat damage to a player, gain control of target
        // artifact that player controls.'"
        ("Wake the Dragon", |t, n| {
            *t = TestGame::new(3);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 1);
            let d = toks(
                t,
                P0,
                1,
                tok(&["Dragon"], (6, 6), &[Black, Red], &[K::Flying, K::Menace]),
            )[0];
            let ring = t.battlefield(P1, "Sol Ring");
            let stone = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Rest in Peace");
            let third = t.battlefield(P2, "Sol Ring");
            let mine = t.battlefield(P0, "Sol Ring");
            t.advance_to(P2, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            // Damage dealt to blockers, not to a player; another creature's to a player:
            // nothing.
            let b1 = t.battlefield(P1, "Storm Crow");
            let b2 = t.battlefield(P1, "Storm Crow");
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.answer_targets(P0, &[obj(stone)]);
            swing(t, &[(d, pl(P1)), (bears, pl(P1))], &[(b1, d), (b2, d)]);
            assert!(!t.on_battlefield(b1) && !t.on_battlefield(b2), "blocked");
            assert_eq!(t.life(P1), 18);
            assert_eq!(t.obj_now(stone).controller, P1, "no trigger");
            t.clear_answers();
            t.advance_to(P2, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            t.answer_targets(P0, &[obj(stone)]);
            swing(t, &[(d, pl(P1))], &[]);
            assert_eq!(t.life(P1), 12);
            offers(
                t,
                &[obj(ring), obj(stone)],
                &[obj(anthem), obj(third), obj(mine)],
            );
            assert_eq!(t.obj_now(stone).controller, P0);
            assert_eq!(t.obj_now(ring).controller, P1);
            // It has no duration: it lasts, even without the Dragon (CR 611.2a).
            kill(t, d);
            t.advance_to(P1, Step::Upkeep);
            assert_eq!(t.obj_now(stone).controller, P0);
            // "Flashback {6}{B}{R}"
            cr!("702.34a");
            *t = TestGame::new(2);
            flash_back(t, n, "6BR", &[]);
            assert_eq!(ntok(t, P0), 1);
        }),
        // "Create a 2/1 black Villain creature token with menace, then creatures you control
        // get +1/+0 until end of turn."
        ("Hire a Crew", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 1);
            // The token is there when the pump is applied.
            let v = toks(t, P0, 1, tok(&["Villain"], (3, 1), &[Black], &[K::Menace]))[0];
            assert_eq!(pt(t, b), (3, 2));
            crewed_later(t, copter);
            assert_eq!(pt(t, theirs), (2, 2), "creatures you control");
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pt(t, late), (2, 2), "not there when it resolved");
            after_turn(t);
            assert_eq!((pt(t, v), pt(t, b)), ((2, 1), (2, 2)), "until end of turn");
        }),
        // "Create a 4/4 white and blue Sphinx creature token with flying and vigilance."
        // (Warden; the other half is Warrant.)
        ("Warrant // Warden", |t, n| {
            let c = t.hand(P0, n);
            cast_for(t, c, CastMethod::Half(1), "3WU", &[]);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            assert_eq!(ntok(t, P0), 1);
            let s = toks(
                t,
                P0,
                1,
                tok(
                    &["Sphinx"],
                    (4, 4),
                    &[White, Blue],
                    &[K::Flying, K::Vigilance],
                ),
            )[0];
            assert!(!tapped(t, s));
        }),
        // "Create three 2/2 green and white Elf Knight creature tokens with vigilance."
        // (Assemble; the other half is Assure.)
        ("Assure // Assemble", |t, n| {
            let c = t.hand(P0, n);
            cast_for(t, c, CastMethod::Half(1), "4GW", &[]);
            assert_eq!(ntok(t, P0), 3);
            let ts = toks(
                t,
                P0,
                3,
                tok(&["Elf", "Knight"], (2, 2), &[White, Green], &[K::Vigilance]),
            );
            my_next_main(t);
            swing(t, &[(ts[0], pl(P1))], &[]);
            assert_eq!(t.life(P1), 18);
            assert!(!tapped(t, ts[0]), "vigilance");
        }),
    ]);
}

#[test]
fn a_token_gone_at_the_next_end_step() {
    cr!("603.7", "603.7a", "603.7b", "701.21a", "701.13a");
    cases(&[
        // "Create a 3/1 black and red Vampire creature token with trample, lifelink, and
        // haste. Sacrifice it at the beginning of the next end step."
        ("Hungry for More", |t, n| {
            let other = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 1);
            let v = toks(
                t,
                P0,
                1,
                tok(
                    &["Vampire"],
                    (3, 1),
                    &[Black, Red],
                    &[K::Trample, K::Lifelink, K::Haste],
                ),
            )[0];
            // Haste: it attacks this turn; trample over a 1/1; lifelink.
            let m = t.battlefield(P1, "Memnite");
            swing(t, &[(v, pl(P1))], &[(m, v)]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 18));
            // It died to the Memnite: a second one survives to the end step.
            assert!(!t.on_battlefield(v));
            t.set_step(P0, Step::PostcombatMain);
            cast_resolve(t, P0, n, &[]);
            let v = all_tokens(t, P0)[0];
            t.advance_to(P0, Step::End);
            assert!(t.on_battlefield(v));
            t.resolve_all();
            assert!(!t.on_battlefield(v) && was_sacrificed(t, P0, v));
            assert!(t.on_battlefield(other), "only it");
            anothers_isnt_sacrificed(t, n);
            // "Flashback {1}{B}{R}"
            cr!("702.34a");
            *t = TestGame::new(2);
            flash_back(t, n, "1BR", &[]);
            assert_eq!(ntok(t, P0), 1);
        }),
        // "Create a 5/5 blue Wall creature token with defender. Sacrifice it at the
        // beginning of the next end step."
        ("Tidal Wave", |t, n| {
            // On P1's turn, to block.
            t.set_step(P1, Step::PrecombatMain);
            let g = t.battlefield(P1, "Hill Giant");
            let old = t.battlefield(P0, "Wall of Ice");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 1);
            let w = toks(t, P0, 1, tok(&["Wall"], (5, 5), &[Blue], &[K::Defender]))[0];
            declare(t, &[(g, pl(P0))]);
            block(t, P0, &[(w, g)]);
            t.advance_to(P1, Step::End);
            assert!(!t.on_battlefield(g), "blocked by a 5/5");
            assert!(t.on_battlefield(w));
            t.resolve_all();
            assert!(!t.on_battlefield(w) && was_sacrificed(t, P0, w));
            assert!(t.on_battlefield(old), "only it");
            // Cast during an end step: the next end step is the next turn's.
            let mut t = TestGame::new(2);
            t.set_step(P0, Step::End);
            cast_resolve(&mut t, P0, n, &[]);
            let w = all_tokens(&t, P0)[0];
            t.advance_to(P1, Step::PostcombatMain);
            assert!(t.on_battlefield(w), "the next end step");
            t.advance_to(P1, Step::End);
            t.resolve_all();
            assert!(!t.on_battlefield(w));
            anothers_isnt_sacrificed(&mut t, n);
        }),
        // "Create a 3/3 blue Weird creature token with defender and flying. Exile it at the
        // beginning of the next end step."
        ("Thunderheads", |t, n| {
            t.set_step(P1, Step::PrecombatMain);
            let d = t.battlefield(P1, "Wind Drake");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 1, "replicate wasn't paid");
            let w = toks(
                t,
                P0,
                1,
                tok(&["Weird"], (3, 3), &[Blue], &[K::Defender, K::Flying]),
            )[0];
            declare(t, &[(d, pl(P0))]);
            block(t, P0, &[(w, d)]);
            t.advance_to(P1, Step::End);
            assert!(!t.on_battlefield(d), "a flying blocker");
            assert!(t.on_battlefield(w));
            t.resolve_all();
            assert!(!t.on_battlefield(w) && was_exiled(t, w));
            assert!(!was_sacrificed(t, P0, w));
        }),
        // "Cast this spell only during combat. Create a 4/4 white Angel creature token with
        // flying. Exile it at the beginning of the next end step."
        ("Angelic Favor", |t, n| {
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).try_go().is_err(), "only during combat");
            t.set_step(P0, Step::BeginningOfCombat);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1);
            let a = toks(t, P0, 1, tok(&["Angel"], (4, 4), &[White], &[K::Flying]))[0];
            t.advance_to(P0, Step::End);
            assert!(t.on_battlefield(a));
            t.resolve_all();
            assert!(!t.on_battlefield(a) && was_exiled(t, a));
            // "If you control a Plains, you may tap an untapped creature you control rather
            // than pay this spell's mana cost."
            cr!("118.9");
            *t = TestGame::new(2);
            t.set_step(P0, Step::BeginningOfCombat);
            let c = t.hand(P0, n);
            let [x, y, z] =
                ["Grizzly Bears", "Hill Giant", "Craw Wurm"].map(|m| t.battlefield(P0, m));
            t.g.tap(z);
            let theirs = t.battlefield(P1, "Air Elemental");
            t.battlefield(P1, "Plains");
            let axe = t.battlefield(P0, "Bonesplitter");
            let alt = |t: &TestGame| {
                let mut o = t.g.cast_options(P0, c).into_iter().map(|o| o.method);
                o.find(|m| matches!(m, CastMethod::Alternative(_)))
            };
            assert!(alt(t).is_none(), "you control no Plains");
            let p = t.battlefield(P0, "Plains");
            t.g.tap(p);
            let m = alt(t).expect("with a Plains");
            t.answer_choose(P0, &[obj(y)]);
            t.cast(P0, c).method(m).go();
            let o = last_offered(t);
            assert!(o.contains(&obj(x)) && o.contains(&obj(y)));
            assert!([z, theirs, axe].iter().all(|x| !o.contains(&obj(*x))));
            assert!(tapped(t, y) && !tapped(t, x));
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1);
        }),
        // "Create three 3/1 red Elemental creature tokens with haste. Exile them at the
        // beginning of the next end step."
        ("Feral Lightning", |t, n| {
            let other = t.battlefield(P0, "Air Elemental");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 3);
            let ts = toks(t, P0, 3, tok(&["Elemental"], (3, 1), &[Red], &[K::Haste]));
            swing(t, &ts.iter().map(|x| (*x, pl(P1))).collect::<Vec<_>>(), &[]);
            assert_eq!(t.life(P1), 11, "haste");
            t.advance_to(P0, Step::End);
            assert_eq!(ntok(t, P0), 3);
            t.resolve_all();
            assert!(ts.iter().all(|x| was_exiled(t, *x)));
            assert_eq!(ntok(t, P0), 0);
            assert!(t.on_battlefield(other), "only them");
        }),
        // "Create three 1/1 red Human creature tokens with haste. Sacrifice those tokens at
        // the beginning of the next end step."
        ("Thatcher Revolt", |t, n| {
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 5);
            let ts = toks(t, P0, 3, tok(&["Human"], (1, 1), &[Red], &[K::Haste]));
            swing(t, &ts.iter().map(|x| (*x, pl(P1))).collect::<Vec<_>>(), &[]);
            assert_eq!(t.life(P1), 17, "haste");
            t.advance_to(P0, Step::End);
            assert_eq!(ntok(t, P0), 5);
            t.resolve_all();
            assert!(ts.iter().all(|x| was_sacrificed(t, P0, *x)));
            assert_eq!(tokens(t, P0, "Soldier").len(), 2, "those tokens");
            assert_eq!(ntok(t, P0), 2);
            anothers_isnt_sacrificed(t, n);
        }),
    ]);
}

#[test]
fn waylay_exiles_its_knights_at_the_next_cleanup_step() {
    cr!("514.3a", "603.7a", "701.13a");
    cases(&[
        // "Create three 2/2 white Knight creature tokens. Exile them at the beginning of the
        // next cleanup step."
        ("Waylay", |t, n| {
            let other = t.battlefield(P0, "White Knight");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 3);
            let ts = toks(t, P0, 3, tok(&["Knight"], (2, 2), &[White], &[]));
            t.advance_to(P0, Step::End);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 3, "not at the end step");
            // The trigger gives players priority in the cleanup step.
            t.advance_to(P0, Step::Cleanup);
            t.settle();
            assert_eq!((t.stack_len(), ntok(t, P0)), (1, 3));
            t.resolve();
            assert_eq!(ntok(t, P0), 0);
            assert!(ts.iter().all(|x| was_exiled(t, *x)));
            assert!(t.on_battlefield(other), "only them");
        }),
    ]);
}

#[test]
fn a_bonus_for_the_zone_it_was_cast_from() {
    cr!("608.2c", "122.1", "702.34a", "702.108a");
    cases(&[
        // "Create a 1/1 blue and red Otter creature token with prowess. If this spell was
        // cast from anywhere other than your hand, put a +1/+1 counter on that creature.
        // Flashback {3}{U}"
        ("Otterball Antics", |t, n| {
            let otter = |pt| tok(&["Otter"], pt, &[Blue, Red], &[K::Prowess]);
            let mine = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 1);
            let o = toks(t, P0, 1, otter((1, 1)))[0];
            assert_eq!(t.counters(o, "+1/+1"), 0, "cast from your hand");
            // Prowess: a noncreature spell (the flashback one), not a creature spell.
            let m = t.hand(P0, "Memnite");
            t.cast(P0, m).go();
            t.resolve_all();
            assert_eq!(pt(t, o), (1, 1));
            let c = t.g.player(P0).graveyard[0];
            cast_for(t, c, FLASHBACK, "3U", &[]);
            assert_eq!(t.zone(c), Zone::Exile);
            assert_eq!(pt(t, o), (2, 2), "prowess");
            assert_eq!(t.counters(o, "+1/+1"), 0, "that creature only");
            assert_eq!(t.counters(mine, "+1/+1"), 0);
            let ts = all_tokens(t, P0);
            assert_eq!(ts.len(), 2);
            check_tok(t, ts[1], &otter((2, 2)));
            assert_eq!(t.counters(ts[1], "+1/+1"), 1);
            // From exile: not your hand either.
            let mut t = TestGame::new(2);
            cast_free_from_exile(&mut t, n);
            let o = all_tokens(&t, P0)[0];
            assert_eq!(t.counters(o, "+1/+1"), 1);
        }),
        // "Create a 3/3 blue Robot Warrior artifact creature token. Then if this spell was
        // cast from a graveyard, put two +1/+1 counters on that token. Flashback {5}{U}"
        ("Retrieve the Esper", |t, n| {
            let robot = |pt| tok(&["Robot", "Warrior"], pt, &[Blue], &[]).artifact();
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 1);
            let a = toks(t, P0, 1, robot((3, 3)))[0];
            let c = t.g.player(P0).graveyard[0];
            cast_for(t, c, FLASHBACK, "5U", &[]);
            assert_eq!(t.zone(c), Zone::Exile, "exiled after flashback");
            let ts = all_tokens(t, P0);
            assert_eq!(ts.len(), 2);
            check_tok(t, ts[1], &robot((5, 5)));
            assert_eq!(t.counters(ts[1], "+1/+1"), 2);
            assert_eq!(t.counters(a, "+1/+1"), 0, "that token only");
            // From exile: not a graveyard.
            let mut t = TestGame::new(2);
            cast_free_from_exile(&mut t, n);
            toks(&mut t, P0, 1, robot((3, 3)));
        }),
        // "Create two 2/2 red and white Spirit creature tokens. Then if this spell was cast
        // from anywhere other than your hand, put a +1/+1 counter on each Spirit you
        // control. Flashback {4}{W}{W}"
        ("Antiquities on the Loose", |t, n| {
            let spirit = |pt| tok(&["Spirit"], pt, &[White, Red], &[]);
            let kami = t.battlefield(P0, "Kami of Ancient Law");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Kami of Ancient Law");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(ntok(t, P0), 2);
            toks(t, P0, 2, spirit((2, 2)));
            assert_eq!(t.counters(kami, "+1/+1"), 0, "cast from your hand");
            let c = t.g.player(P0).graveyard[0];
            cast_for(t, c, FLASHBACK, "4WW", &[]);
            assert_eq!(t.zone(c), Zone::Exile, "exiled after flashback");
            assert_eq!(ntok(t, P0), 4);
            // The new ones, the old ones and the Kami.
            let ts = toks(t, P0, 4, spirit((3, 3)));
            assert!(ts.iter().all(|x| t.counters(*x, "+1/+1") == 1));
            assert_eq!(t.counters(kami, "+1/+1"), 1);
            assert_eq!(t.counters(bears, "+1/+1"), 0, "Spirits");
            assert_eq!(t.counters(theirs, "+1/+1"), 0, "you control");
            // From exile.
            let mut t = TestGame::new(2);
            cast_free_from_exile(&mut t, n);
            toks(&mut t, P0, 2, spirit((3, 3)));
        }),
    ]);
}

#[test]
fn a_token_then_populate() {
    cr!("701.36a", "707.2");
    cases(&[
        // "Create a 4/4 green Rhino creature token with trample, then populate."
        ("Horncaller's Chant", |t, n| {
            let rhino = || tok(&["Rhino"], (4, 4), &[Green], &[K::Trample]);
            // P0: two Soldiers (one with a counter, tapped), a Treasure and a nontoken
            // creature; P1: two Soldiers.
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            cast_resolve(t, P0, "Strike It Rich", &[]);
            cast_resolve(t, P1, "Raise the Alarm", &[]);
            let s = tokens(t, P0, "Soldier");
            let tr = tokens(t, P0, "Treasure")[0];
            let theirs = tokens(t, P1, "Soldier")[0];
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.g.add_counters(obj(s[0]), "+1/+1", 1, None);
            t.g.tap(s[0]);
            t.answer_choose(P0, &[obj(s[0])]);
            cast_resolve(t, P0, n, &[]);
            let r = toks(t, P0, 1, rhino())[0];
            let o = last_offered(t);
            assert_eq!(o.len(), 3, "the creature tokens you control: {o:?}");
            assert!(o.contains(&obj(r)) && o.contains(&obj(s[0])) && o.contains(&obj(s[1])));
            for d in [tr, theirs, bears] {
                assert!(!o.contains(&obj(d)));
            }
            ruling!(
                "Horncaller's Chant",
                "you may choose to copy the token you just created, or you may choose to copy another creature token you control"
            );
            ruling!(
                "Horncaller's Chant",
                "The new token doesn't copy whether the original token is tapped or untapped, whether it has any counters on it"
            );
            assert_eq!(ntok(t, P0), 5);
            let ss = tokens(t, P0, "Soldier");
            assert_eq!(ss.len(), 3);
            let new = *ss.iter().find(|x| !s.contains(x)).unwrap();
            check_tok(t, new, &tok(&["Soldier"], (1, 1), &[White], &[]));
            assert!(!tapped(t, new));
            // The Rhino just created.
            let mut t = TestGame::new(2);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(ntok(&t, P0), 2);
            toks(&mut t, P0, 2, rhino());
        }),
        // "Create a 1/1 white Bird creature token with flying, then populate."
        ("Eyes in the Skies", |t, n| {
            let bird = || tok(&["Bird"], (1, 1), &[White], &[K::Flying]);
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            cast_resolve(t, P1, "Raise the Alarm", &[]);
            let s = tokens(t, P0, "Soldier");
            let theirs = tokens(t, P1, "Soldier")[0];
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.answer_choose(P0, &[obj(s[1])]);
            cast_resolve(t, P0, n, &[]);
            let b = toks(t, P0, 1, bird())[0];
            let o = last_offered(t);
            assert_eq!(o.len(), 3, "the creature tokens you control: {o:?}");
            assert!(o.contains(&obj(b)) && o.contains(&obj(s[0])));
            assert!(!o.contains(&obj(theirs)) && !o.contains(&obj(bears)));
            toks(t, P0, 3, tok(&["Soldier"], (1, 1), &[White], &[]));
            // The Bird just created.
            let mut t = TestGame::new(2);
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(ntok(&t, P0), 2);
            toks(&mut t, P0, 2, bird());
        }),
    ]);
}
