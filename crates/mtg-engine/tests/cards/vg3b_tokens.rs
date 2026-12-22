//! Structure-coverage tests (item `verified-gap-3`, round 2): triggered abilities that
//! create tokens — on entering (with conditions and modes), at upkeep, on casting spells,
//! on dying or leaving, on other permanents entering, on drawing and discarding, and in
//! combat — each alone keeping a round-trip card from being verified. Each case provokes
//! its trigger, checks the tokens (count, types, colors, power and toughness, abilities),
//! and provokes a near miss for every qualifier of the trigger; every "may" is declined
//! once.

use super::vg3_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

use Color::{Black, Blue, Green, Red, White};
use KeywordKind as K;

fn kw(t: &TestGame, id: ObjectId, k: KeywordKind) -> bool {
    t.obj_now(id).has_keyword(k)
}

fn tapped(t: &TestGame, id: ObjectId) -> bool {
    t.obj_now(id).tapped
}

fn ntok(t: &TestGame, p: PlayerId) -> usize {
    all_tokens(t, p).len()
}

/// P1 casts `name` during its own turn (a Lightning Bolt or Lightning Helix aims at P0);
/// it resolves.
fn p1_casts(t: &mut TestGame, name: &str) {
    t.set_step(P1, Step::PrecombatMain);
    let targets = if name.starts_with("Lightning") {
        vec![pl(P0)]
    } else {
        vec![]
    };
    cast_resolve(t, P1, name, &targets);
}

/// P0 casts `name` (a Lightning Bolt or Lightning Helix aims at P1); it resolves.
fn p0_casts(t: &mut TestGame, name: &str) {
    let targets = if name.starts_with("Lightning") {
        vec![pl(P1)]
    } else {
        vec![]
    };
    cast_resolve(t, P0, name, &targets);
}

/// Moves to P1's upkeep and resolves what triggers there.
fn p1_upkeep(t: &mut TestGame) {
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
}

fn bounce(t: &mut TestGame, id: ObjectId) {
    let owner = t.obj_now(id).owner;
    let cur = t.g.current(id);
    t.g.move_object(cur, Zone::Hand(owner), MoveCause::Effect, None);
    t.resolve_all();
}

fn yes_no_asked(t: &TestGame) -> bool {
    t.asked()
        .iter()
        .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::YesNo { .. }))
}

fn mode(t: &mut TestGame, i: usize) {
    t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![i]));
}

#[test]
fn tokens_on_entering() {
    cr!("603.2", "603.6a", "111.1");
    cases(&[
        // "When this creature enters, create two 2/2 red Human Knight creature tokens with
        // trample and haste."
        ("Riders of Rohan", |t, n| {
            etb(t, P0, n);
            let ts = assert_tokens(t, P0, 2, "Knight", Some((2, 2)), &[Red], CardType::Creature);
            for x in ts {
                assert!(t.obj_now(x).chars.has_subtype("Human"));
                assert!(kw(t, x, K::Trample) && kw(t, x, K::Haste));
            }
            assert_eq!(ntok(t, P1), 0);
        }),
        // "When this creature enters, create four 1/1 green Insect creature tokens with
        // flying and deathtouch."
        ("Hornet Queen", |t, n| {
            etb(t, P0, n);
            let ts = assert_tokens(
                t,
                P0,
                4,
                "Insect",
                Some((1, 1)),
                &[Green],
                CardType::Creature,
            );
            assert!(ts
                .iter()
                .all(|x| kw(t, *x, K::Flying) && kw(t, *x, K::Deathtouch)));
        }),
        // "When this enchantment enters, create two 3/3 green Phyrexian Beast creature
        // tokens with toxic 1."
        ("Goliath Hatchery", |t, n| {
            etb(t, P0, n);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Beast",
                Some((3, 3)),
                &[Green],
                CardType::Creature,
            );
            let first = ts[0];
            for x in ts {
                assert!(t.obj_now(x).chars.has_subtype("Phyrexian"));
                assert!(kw(t, x, K::Toxic));
            }
            // Toxic 1: a Beast's combat damage gives the player one poison counter.
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[first]);
            assert_eq!(t.life(P1), 17);
            assert_eq!(
                t.g.player(P1).counters.get("poison").copied(),
                Some(1),
                "toxic 1"
            );
        }),
        // "When this creature enters, create a 1/1 black and green Pest creature token
        // with 'When this token dies, you gain 1 life.'"
        ("Professor of Zoomancy", |t, n| {
            etb(t, P0, n);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Pest",
                Some((1, 1)),
                &[Black, Green],
                CardType::Creature,
            );
            kill(t, ts[0]);
            assert_eq!(t.life(P0), 21, "the Pest's dies trigger");
        }),
        // "When this creature enters, create two 1/1 black Faerie Rogue creature tokens
        // with flying."
        ("Shadow Puppeteers", |t, n| {
            etb(t, P0, n);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Faerie",
                Some((1, 1)),
                &[Black],
                CardType::Creature,
            );
            for x in ts {
                assert!(t.obj_now(x).chars.has_subtype("Rogue") && kw(t, x, K::Flying));
            }
        }),
        // "When this creature enters, create a 1/1 green Squirrel creature token and a 0/3
        // blue Crab creature token."
        ("Specimen Collector", |t, n| {
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 2);
            let s = tokens(t, P0, "Squirrel");
            let c = tokens(t, P0, "Crab");
            assert_eq!((s.len(), c.len()), (1, 1));
            assert_eq!(t.pt(s[0]), (1, 1));
            assert_eq!(t.pt(c[0]), (0, 3));
            let colors = |x: ObjectId| t.obj_now(x).chars.colors.iter().collect::<Vec<_>>();
            assert_eq!(colors(s[0]), vec![Green], "a green Squirrel");
            assert_eq!(colors(c[0]), vec![Blue], "a blue Crab");
        }),
        // "When this enchantment enters, create two 1/1 white Human Soldier creature
        // tokens and you gain 2 life."
        ("Omen of the Sun", |t, n| {
            etb(t, P0, n);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Soldier",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            assert!(t.obj_now(ts[0]).chars.has_subtype("Human"));
            assert_eq!(t.life(P0), 22);
        }),
        // "When this creature enters, each opponent creates a 1/1 white Human creature
        // token."
        ("Slaughter Specialist", |t, n| {
            *t = TestGame::new(3);
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 0, "not you");
            for p in [P1, PlayerId(2)] {
                assert_tokens(t, p, 1, "Human", Some((1, 1)), &[White], CardType::Creature);
            }
        }),
        // "When this creature enters, it deals 1 damage to each opponent. Create a Blood
        // token."
        ("Voldaren Epicure", |t, n| {
            *t = TestGame::new(3);
            etb(t, P0, n);
            assert_eq!((t.life(P0), t.life(P1), t.life(PlayerId(2))), (20, 19, 19));
            assert_tokens(t, P0, 1, "Blood", None, &[], CardType::Artifact);
        }),
        // "When this creature enters, if you control two or more Gates, create a 2/2 white
        // Knight creature token with vigilance."
        ("Sunspire Gatekeepers", |t, n| {
            t.battlefield(P0, "Azorius Guildgate");
            t.battlefield(P1, "Azorius Guildgate");
            etb(t, P0, n);
            assert_eq!(
                ntok(t, P0),
                0,
                "one Gate you control (the other is an opponent's)"
            );
            t.battlefield(P0, "Azorius Guildgate");
            etb(t, P0, n);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Knight",
                Some((2, 2)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Vigilance));
        }),
        // "When this creature enters, if an opponent controls more lands than you, you
        // create a Treasure token."
        ("Ticket Tortoise", |t, n| {
            t.lands(P0, "Plains", 2);
            t.lands(P1, "Plains", 2);
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 0, "the same number of lands");
            t.battlefield(P1, "Plains");
            etb(t, P0, n);
            assert_tokens(t, P0, 1, "Treasure", None, &[], CardType::Artifact);
        }),
        // "When Nevinyrral enters, create a tapped 2/2 black Zombie creature token for
        // each creature that died this turn."
        ("Nevinyrral, Urborg Tyrant", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, a);
            kill(t, b);
            kill(t, r);
            etb(t, P0, n);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Zombie",
                Some((2, 2)),
                &[Black],
                CardType::Creature,
            );
            assert!(ts.iter().all(|x| tapped(t, *x)));
            // Creatures that died in an earlier turn don't count.
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P0, "Grizzly Bears");
            kill(&mut t2, a);
            next_turn(&mut t2);
            etb(&mut t2, P0, n);
            assert_eq!(ntok(&t2, P0), 0, "died last turn");
        }),
        // "When this creature enters, create a number of 2/2 white Knight creature tokens
        // with vigilance equal to the number of opponents you attacked this turn."
        ("Militant Angel", |t, n| {
            *t = TestGame::new(3);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[a, b]);
            etb(t, P0, n);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Knight",
                Some((2, 2)),
                &[White],
                CardType::Creature,
            );
            assert!(
                kw(t, ts[0], K::Vigilance),
                "two attackers, one opponent: one"
            );
            // A later turn in which you didn't attack: none.
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 1, "attacked in an earlier turn");
            let mut t2 = TestGame::new(3);
            let a = t2.battlefield(P0, "Grizzly Bears");
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.attack(&[(a, pl(P1)), (b, pl(PlayerId(2)))], &[]);
            t2.resolve_all();
            etb(&mut t2, P0, n);
            assert_eq!(ntok(&t2, P0), 2, "two opponents attacked");
            let mut t3 = TestGame::new(3);
            etb(&mut t3, P0, n);
            assert_eq!(ntok(&t3, P0), 0, "no opponent attacked");
            let mut t4 = TestGame::new(2);
            t4.set_step(P1, Step::PrecombatMain);
            let x = t4.battlefield(P1, "Grizzly Bears");
            t4.attack(&[(x, pl(P0))], &[]);
            t4.resolve_all();
            assert_eq!(t4.life(P0), 18);
            etb(&mut t4, P0, n);
            assert_eq!(ntok(&t4, P0), 0, "an opponent attacked you");
        }),
    ]);
}

#[test]
fn tokens_on_entering_modal() {
    cr!("603.2", "700.2a", "700.2b", "111.1");
    cases(&[
        // "When this creature enters, choose one — • Put a +1/+1 counter on this creature.
        // • Create a 1/1 white Spirit creature token with flying."
        ("Sandsteppe Outcast", |t, n| {
            mode(t, 1);
            let c = etb(t, P0, n);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Spirit",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Flying));
            assert_eq!(t.counters(c, "+1/+1"), 0, "one mode only");
            let mut t2 = TestGame::new(2);
            mode(&mut t2, 0);
            let c = etb(&mut t2, P0, n);
            assert_eq!(t2.counters(c, "+1/+1"), 1);
            assert_eq!(ntok(&t2, P0), 0);
        }),
        // "When this creature enters, choose one — • Create a 1/1 green and white Citizen
        // creature token. • Create a Treasure token."
        ("Exhibition Magician", |t, n| {
            mode(t, 0);
            etb(t, P0, n);
            assert_tokens(
                t,
                P0,
                1,
                "Citizen",
                Some((1, 1)),
                &[White, Green],
                CardType::Creature,
            );
            let mut t2 = TestGame::new(2);
            mode(&mut t2, 1);
            etb(&mut t2, P0, n);
            assert_tokens(&t2, P0, 1, "Treasure", None, &[], CardType::Artifact);
        }),
        // "When Shuri enters, choose one — • Create a 1/1 colorless Robot Hero artifact
        // creature token with flying. • Draw a card."
        ("Shuri, Vibranium Technologist", |t, n| {
            mode(t, 0);
            etb(t, P0, n);
            let ts = assert_tokens(t, P0, 1, "Robot", Some((1, 1)), &[], CardType::Artifact);
            assert!(t.obj_now(ts[0]).chars.has_subtype("Hero"));
            assert!(t.obj_now(ts[0]).is(CardType::Creature) && kw(t, ts[0], K::Flying));
            assert_eq!(t.hand_size(P0), 0);
            let mut t2 = TestGame::new(2);
            mode(&mut t2, 1);
            etb(&mut t2, P0, n);
            assert_eq!((t2.hand_size(P0), ntok(&t2, P0)), (1, 0));
        }),
        // "When this creature enters, choose one — • Create a 1/1 black and green Pest
        // creature token with 'When this token dies, you gain 1 life.' • You draw a card
        // and you lose 1 life. • Exile target player's graveyard."
        ("Callous Bloodmage", |t, n| {
            mode(t, 0);
            etb(t, P0, n);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Pest",
                Some((1, 1)),
                &[Black, Green],
                CardType::Creature,
            );
            kill(t, ts[0]);
            assert_eq!(t.life(P0), 21);
            let mut t2 = TestGame::new(2);
            mode(&mut t2, 1);
            etb(&mut t2, P0, n);
            assert_eq!((t2.hand_size(P0), t2.life(P0), ntok(&t2, P0)), (1, 19, 0));
            let mut t3 = TestGame::new(2);
            let g1 = t3.graveyard(P1, "Grizzly Bears");
            let g0 = t3.graveyard(P0, "Grizzly Bears");
            mode(&mut t3, 2);
            t3.answer_targets(P0, &[pl(P1)]);
            etb(&mut t3, P0, n);
            assert_eq!(t3.zone(g1), Zone::Exile, "target player's graveyard");
            assert_eq!(t3.zone(g0), Zone::Graveyard(P0), "only that player's");
            assert_eq!((t3.hand_size(P0), t3.life(P0), ntok(&t3, P0)), (0, 20, 0));
        }),
        // "When this creature enters, choose one — • You get {E}{E}{E}. • Put a +1/+1
        // counter on target creature. • Create a 1/1 colorless Servo artifact creature
        // token."
        ("Inspired Inventor", |t, n| {
            mode(t, 2);
            etb(t, P0, n);
            let ts = assert_tokens(t, P0, 1, "Servo", Some((1, 1)), &[], CardType::Artifact);
            assert!(t.obj_now(ts[0]).is(CardType::Creature));
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            let r = t2.battlefield(P1, "Sol Ring");
            mode(&mut t2, 1);
            t2.answer_targets(P0, &[obj(b)]);
            etb(&mut t2, P0, n);
            let offered = target_choices(&t2, P0).pop().expect("a target choice");
            assert!(!offered.contains(&obj(r)), "a creature");
            assert_eq!(t2.counters(b, "+1/+1"), 1);
            assert_eq!(ntok(&t2, P0), 0);
            let mut t3 = TestGame::new(2);
            mode(&mut t3, 0);
            etb(&mut t3, P0, n);
            let energy = t3.g.player(P0).counters.get("energy").copied();
            assert_eq!(energy, Some(3), "{{E}}{{E}}{{E}}");
            assert_eq!(ntok(&t3, P0), 0);
        }),
        // "When this creature enters, choose one — • Create a 1/1 black Rat creature token
        // with 'This token can't block.' • ... • Creatures you control gain menace until
        // end of turn."
        ("Lord Skitter's Butcher", |t, n| {
            mode(t, 0);
            etb(t, P0, n);
            let ts = assert_tokens(t, P0, 1, "Rat", Some((1, 1)), &[Black], CardType::Creature);
            assert!(!t.g.can_block_at_all(ts[0]), "the Rat can't block");
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            let theirs = t2.battlefield(P1, "Grizzly Bears");
            mode(&mut t2, 2);
            let c = etb(&mut t2, P0, n);
            assert!(kw(&t2, b, K::Menace) && kw(&t2, c, K::Menace));
            assert!(!kw(&t2, theirs, K::Menace), "creatures you control");
            assert_eq!(ntok(&t2, P0), 0);
            next_turn(&mut t2);
            assert!(!kw(&t2, b, K::Menace), "until end of turn");
            // "You may sacrifice another creature. If you do, scry 2, then draw a card."
            let mut t3 = TestGame::new(2);
            let b = t3.battlefield(P0, "Grizzly Bears");
            t3.battlefield(P0, "Sol Ring");
            mode(&mut t3, 1);
            t3.answer_yes(P0, true);
            t3.answer_choose(P0, &[obj(b)]);
            let c = etb(&mut t3, P0, n);
            let o = last_offered(&t3);
            assert!(!o.contains(&obj(c)), "another creature");
            assert_eq!(o, vec![obj(b)], "a creature");
            assert!(!t3.on_battlefield(b), "sacrificed");
            assert_eq!(scries(&t3), vec![2]);
            assert_eq!(
                (t3.hand_size(P0), ntok(&t3, P0)),
                (1, 0),
                "then draw a card"
            );
            let mut t4 = TestGame::new(2);
            let b = t4.battlefield(P0, "Grizzly Bears");
            mode(&mut t4, 1);
            t4.answer_yes(P0, false);
            etb(&mut t4, P0, n);
            assert!(t4.on_battlefield(b), "declined");
            assert!(scries(&t4).is_empty());
            assert_eq!(t4.hand_size(P0), 0, "declined: no draw");
        }),
    ]);
}

#[test]
fn tokens_at_upkeep() {
    cr!("503.1a", "603.2", "603.5", "111.1");
    cases(&[
        // "At the beginning of your upkeep, you may create a 1/1 white Spirit creature
        // token with flying."
        ("Luminous Angel", |t, n| {
            t.battlefield(P0, n);
            p1_upkeep(t);
            assert!(!yes_no_asked(t), "an opponent's upkeep");
            t.answer_yes(P0, true);
            p0_upkeep(t);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Spirit",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Flying));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            p1_upkeep(&mut t2);
            t2.answer_yes(P0, false);
            p0_upkeep(&mut t2);
            assert_eq!(ntok(&t2, P0), 0, "declined");
        }),
        // "At the beginning of your upkeep, you lose 1 life and create a 1/1 blue and black
        // Faerie creature token with flying."
        ("Bitterbloom Bearer", |t, n| {
            t.battlefield(P0, n);
            p1_upkeep(t);
            assert_eq!((t.life(P0), ntok(t, P0)), (20, 0), "an opponent's upkeep");
            p0_upkeep(t);
            assert_eq!(t.life(P0), 19);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Faerie",
                Some((1, 1)),
                &[Blue, Black],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Flying));
        }),
        // "At the beginning of your upkeep, create a 1/1 white Human Soldier creature
        // token." (The Human token entering also triggers "Whenever this creature or
        // another Human you control enters, tap target creature an opponent controls.")
        ("Lossarnach Captain", |t, n| {
            t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            p1_upkeep(t);
            assert_eq!(ntok(t, P0), 0, "an opponent's upkeep");
            t.answer_targets(P0, &[obj(theirs)]);
            p0_upkeep(t);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Soldier",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            assert!(t.obj_now(ts[0]).chars.has_subtype("Human"));
            assert!(tapped(t, theirs), "the Human token's entering tapped it");
        }),
        // "At the beginning of your upkeep, you may create a 0/1 colorless Eldrazi Spawn
        // creature token. It has 'Sacrifice this token: Add {C}.'"
        ("Awakening Zone", |t, n| {
            t.battlefield(P0, n);
            p1_upkeep(t);
            assert!(!yes_no_asked(t), "an opponent's upkeep");
            t.answer_yes(P0, true);
            p0_upkeep(t);
            let ts = assert_tokens(t, P0, 1, "Spawn", Some((0, 1)), &[], CardType::Creature);
            assert!(t.obj_now(ts[0]).chars.has_subtype("Eldrazi"));
            sac_for_c(t, ts[0]);
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            p1_upkeep(&mut t2);
            t2.answer_yes(P0, false);
            p0_upkeep(&mut t2);
            assert_eq!(ntok(&t2, P0), 0, "declined");
        }),
        // "At the beginning of your upkeep, create a 1/1 colorless Eldrazi Scion creature
        // token."
        ("From Beyond", |t, n| {
            ruling!(
                "From Beyond",
                "Eldrazi and Scion are each separate creature types."
            );
            ruling!("From Beyond", "Note that Eldrazi Scions are 1/1, not 0/1.");
            t.battlefield(P0, n);
            p1_upkeep(t);
            assert_eq!(ntok(t, P0), 0, "an opponent's upkeep");
            p0_upkeep(t);
            let ts = assert_tokens(t, P0, 1, "Scion", Some((1, 1)), &[], CardType::Creature);
            assert!(t.obj_now(ts[0]).chars.has_subtype("Eldrazi"));
            sac_for_c(t, ts[0]);
        }),
        // "At the beginning of your upkeep, if an opponent controls more lands than you,
        // create a Treasure token."
        ("Discerning Financier", |t, n| {
            t.battlefield(P0, n);
            t.lands(P0, "Plains", 1);
            t.lands(P1, "Plains", 2);
            p0_upkeep(t);
            assert_tokens(t, P0, 1, "Treasure", None, &[], CardType::Artifact);
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.lands(P0, "Plains", 2);
            t2.lands(P1, "Plains", 2);
            p0_upkeep(&mut t2);
            assert_eq!(ntok(&t2, P0), 0, "not more lands");
        }),
        // "At the beginning of each player's upkeep, you create a 3/3 green Forest Tentacle
        // land creature token."
        ("Verdant Kraken", |t, n| {
            t.battlefield(P0, n);
            p1_upkeep(t);
            let ts = assert_tokens(t, P0, 1, "Tentacle", Some((3, 3)), &[Green], CardType::Land);
            assert!(t.obj_now(ts[0]).is(CardType::Creature));
            assert!(t.obj_now(ts[0]).chars.has_subtype("Forest"));
            assert_eq!(ntok(t, P1), 0, "you create it");
            p0_upkeep(t);
            assert_eq!(ntok(t, P0), 2);
        }),
    ]);
}

#[test]
fn tokens_on_casting() {
    cr!("601.2i", "603.2", "111.1");
    cases(&[
        // "Whenever you cast a red spell, create a 2/2 red Soldier creature token."
        ("Zuko, Avatar Hunter", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Grizzly Bears");
            assert_eq!(ntok(t, P0), 0, "a green spell");
            p0_casts(t, "Lightning Bolt");
            assert_tokens(
                t,
                P0,
                1,
                "Soldier",
                Some((2, 2)),
                &[Red],
                CardType::Creature,
            );
            p1_casts(t, "Lightning Bolt");
            assert_eq!(ntok(t, P0) + ntok(t, P1), 1, "an opponent's spell");
        }),
        // "Whenever you cast a red spell, create a 2/1 colorless Robot Hero artifact
        // creature token with flying."
        ("Iron Man, Tony Stark", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Grizzly Bears");
            assert_eq!(ntok(t, P0), 0, "a green spell");
            p0_casts(t, "Lightning Bolt");
            let ts = assert_tokens(t, P0, 1, "Robot", Some((2, 1)), &[], CardType::Artifact);
            assert!(t.obj_now(ts[0]).chars.has_subtype("Hero") && kw(t, ts[0], K::Flying));
            p1_casts(t, "Lightning Bolt");
            assert_eq!(ntok(t, P0) + ntok(t, P1), 1, "an opponent's spell");
        }),
        // "Whenever you cast a creature spell, create a 1/1 green and white Human Soldier
        // creature token with training."
        ("Torens, Fist of the Angels", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Lightning Bolt");
            assert_eq!(ntok(t, P0), 0, "an instant");
            p0_casts(t, "Grizzly Bears");
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Soldier",
                Some((1, 1)),
                &[White, Green],
                CardType::Creature,
            );
            assert!(t.obj_now(ts[0]).chars.has_subtype("Human") && kw(t, ts[0], K::Training));
            p1_casts(t, "Grizzly Bears");
            assert_eq!(ntok(t, P0) + ntok(t, P1), 1, "an opponent's spell");
        }),
        // "Thopters you control have haste. Whenever you cast a noncreature spell, create
        // a 1/1 colorless Thopter artifact creature token with flying."
        ("Saheeli, Jewel of Avishkar", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Grizzly Bears");
            assert_eq!(ntok(t, P0), 0, "a creature spell");
            p0_casts(t, "Lightning Bolt");
            let ts = assert_tokens(t, P0, 1, "Thopter", Some((1, 1)), &[], CardType::Artifact);
            assert!(kw(t, ts[0], K::Flying) && kw(t, ts[0], K::Haste));
            p1_casts(t, "Lightning Bolt");
            assert_eq!(ntok(t, P0) + ntok(t, P1), 1, "an opponent's spell");
        }),
        // "Whenever an opponent casts an instant or sorcery spell, create a 1/2 green
        // Spider creature token with reach."
        ("Arasta of the Endless Web", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Lightning Bolt");
            assert_eq!(ntok(t, P0), 0, "your own spell");
            p1_casts(t, "Grizzly Bears");
            assert_eq!(ntok(t, P0), 0, "a creature spell");
            p1_casts(t, "Lightning Bolt");
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Spider",
                Some((1, 2)),
                &[Green],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Reach));
            p1_casts(t, "Divination");
            assert_eq!(ntok(t, P0), 2, "a sorcery");
        }),
        // "Whenever an opponent casts an artifact spell, you may create a 1/1 green Insect
        // creature token."
        ("Infested Roothold", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Sol Ring");
            p1_casts(t, "Grizzly Bears");
            assert!(
                !yes_no_asked(t),
                "your own artifact spell; a creature spell"
            );
            t.answer_yes(P0, true);
            p1_casts(t, "Sol Ring");
            assert_tokens(
                t,
                P0,
                1,
                "Insect",
                Some((1, 1)),
                &[Green],
                CardType::Creature,
            );
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            p1_casts(&mut t2, "Sol Ring");
            assert_eq!(ntok(&t2, P0), 0, "declined");
        }),
        // "Whenever you cast a multicolored spell, create a 4/4 red and white Golem
        // artifact creature token."
        ("General Ferrous Rokiric", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Lightning Bolt");
            assert_eq!(ntok(t, P0), 0, "a monocolored spell");
            p0_casts(t, "Lightning Helix");
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Golem",
                Some((4, 4)),
                &[White, Red],
                CardType::Artifact,
            );
            assert!(t.obj_now(ts[0]).is(CardType::Creature));
            p1_casts(t, "Lightning Helix");
            assert_eq!(ntok(t, P0) + ntok(t, P1), 1, "an opponent's spell");
        }),
        // "When you cycle this card, create a 2/2 black Zombie creature token."
        ("Stir the Sands", |t, n| {
            t.battlefield(P0, "Swamp");
            t.lands(P0, "Wastes", 3);
            let c = t.hand(P0, n);
            super::structure_activated_2::act(t, P0, c, "cycling", &[]).expect("cycling");
            t.resolve_all();
            assert_tokens(
                t,
                P0,
                1,
                "Zombie",
                Some((2, 2)),
                &[Black],
                CardType::Creature,
            );
            assert!(t.in_graveyard(P0, n));
            assert_eq!(t.hand_size(P0), 1, "cycling drew a card");
        }),
    ]);
}

#[test]
fn tokens_on_dying_or_leaving() {
    cr!("603.6c", "603.10a", "700.4", "111.1");
    cases(&[
        // "Whenever this creature or another Cleric dies, create a 2/2 black Zombie
        // creature token."
        ("Rotlung Reanimator", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            kill(t, b);
            assert_eq!(ntok(t, P0), 0, "not a Cleric");
            let k = t.battlefield(P1, "Keepers of the Faith");
            kill(t, k);
            assert_tokens(
                t,
                P0,
                1,
                "Zombie",
                Some((2, 2)),
                &[Black],
                CardType::Creature,
            );
            kill(t, c);
            assert_eq!(ntok(t, P0), 2, "itself");
        }),
        // "Whenever another non-Spirit creature you control dies, create a 1/1 white
        // Spirit creature token with flying."
        ("Requiem Angel", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            kill(t, theirs);
            let s = t.battlefield(P0, "Raging Poltergeist");
            kill(t, s);
            assert_eq!(ntok(t, P0), 0, "an opponent's creature; a Spirit");
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Spirit",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Flying));
            kill(t, c);
            assert_eq!(ntok(t, P0), 1, "another: not itself");
        }),
        // "Whenever another nontoken creature you control dies, create a 3/1 black and red
        // Graveborn creature token with haste."
        ("Sek'Kuar, Deathkeeper", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            kill(t, theirs);
            assert_eq!(ntok(t, P0), 0, "an opponent's creature");
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Graveborn",
                Some((3, 1)),
                &[Black, Red],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Haste));
            kill(t, ts[0]);
            assert_eq!(ntok(t, P0), 0, "a token dying doesn't trigger it");
            kill(t, c);
            assert_eq!(ntok(t, P0), 0, "another: not itself");
        }),
        // "Whenever another nontoken creature dies, you may create a 1/1 black Rat
        // creature token. Rats you control have deathtouch."
        ("Ogre Slumlord", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            kill(t, theirs);
            let ts = assert_tokens(t, P0, 1, "Rat", Some((1, 1)), &[Black], CardType::Creature);
            assert!(
                kw(t, ts[0], K::Deathtouch),
                "Rats you control have deathtouch"
            );
            ruling!(
                "Ogre Slumlord",
                "All Rats you control have deathtouch while Ogre Slumlord is on the battlefield"
            );
            let rat = t.battlefield(P0, "Muck Rats");
            let their_rat = t.battlefield(P1, "Muck Rats");
            assert!(kw(t, rat, K::Deathtouch), "a nontoken Rat you control");
            assert!(!kw(t, their_rat, K::Deathtouch), "Rats you control");
            t.answer_yes(P0, true);
            kill(t, ts[0]);
            t.clear_answers();
            assert_eq!(ntok(t, P0), 0, "a token dying doesn't trigger it");
            t.answer_yes(P0, true);
            kill(t, c);
            t.clear_answers();
            assert_eq!(ntok(t, P0), 0, "another: not itself");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let b = t2.battlefield(P0, "Grizzly Bears");
            t2.answer_yes(P0, false);
            kill(&mut t2, b);
            assert_eq!(ntok(&t2, P0), 0, "declined");
        }),
        // "Whenever Minotaur, Roxxon CEO or another nontoken creature dies, you create a
        // 2/1 black Villain creature token with menace."
        ("Minotaur, Roxxon CEO", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            kill(t, theirs);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Villain",
                Some((2, 1)),
                &[Black],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Menace));
            kill(t, ts[0]);
            assert_eq!(ntok(t, P0), 0, "a token dying doesn't trigger it");
            kill(t, c);
            assert_eq!(ntok(t, P0), 1, "itself");
        }),
        // "Whenever Rat King or another nontoken creature you control leaves the
        // battlefield, create a 1/1 black Rat creature token."
        ("Rat King, Pale Piper", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            bounce(t, theirs);
            assert_eq!(ntok(t, P0), 0, "an opponent's creature");
            let b = t.battlefield(P0, "Grizzly Bears");
            bounce(t, b);
            let ts = assert_tokens(t, P0, 1, "Rat", Some((1, 1)), &[Black], CardType::Creature);
            kill(t, ts[0]);
            assert_eq!(ntok(t, P0), 0, "a token leaving doesn't trigger it");
            kill(t, c);
            assert_eq!(ntok(t, P0), 1, "itself");
        }),
        // "When Spider-Girl leaves the battlefield, create a 1/1 green and white Human
        // Citizen creature token."
        ("Spider-Girl, Legacy Hero", |t, n| {
            let c = t.battlefield(P0, n);
            bounce(t, c);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Citizen",
                Some((1, 1)),
                &[White, Green],
                CardType::Creature,
            );
            assert!(t.obj_now(ts[0]).chars.has_subtype("Human"));
        }),
        // "When this creature leaves the battlefield, create a 0/1 colorless Eldrazi Spawn
        // creature token."
        ("Chittering Dispatcher", |t, n| {
            let c = t.battlefield(P0, n);
            bounce(t, c);
            let ts = assert_tokens(t, P0, 1, "Spawn", Some((0, 1)), &[], CardType::Creature);
            sac_for_c(t, ts[0]);
        }),
        // "When this creature leaves the battlefield, create a Mutagen token."
        ("Zoo Escapees", |t, n| {
            ruling!(
                "Zoo Escapees",
                "Each one is a colorless artifact with the artifact subtype Mutagen"
            );
            let c = t.battlefield(P0, n);
            kill(t, c);
            assert_tokens(t, P0, 1, "Mutagen", None, &[], CardType::Artifact);
        }),
        // "When this creature enters or dies, create a Food token."
        ("Vinereap Mentor", |t, n| {
            ruling!("Vinereap Mentor", "Food is an artifact type.");
            let c = etb(t, P0, n);
            assert_tokens(t, P0, 1, "Food", None, &[], CardType::Artifact);
            kill(t, c);
            assert_tokens(t, P0, 2, "Food", None, &[], CardType::Artifact);
        }),
    ]);
}

#[test]
fn tokens_on_other_events() {
    cr!("603.2", "603.6a", "111.1");
    cases(&[
        // "Whenever a land enters, its controller creates a 1/1 green Snake creature
        // token."
        ("Seed the Land", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Forest");
            assert_tokens(
                t,
                P1,
                1,
                "Snake",
                Some((1, 1)),
                &[Green],
                CardType::Creature,
            );
            assert_eq!(ntok(t, P0), 0, "its controller creates it");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(ntok(t, P0), 0, "not a land");
            etb(t, P0, "Forest");
            assert_eq!(ntok(t, P0), 1);
        }),
        // "Landfall — Whenever a land you control enters, you may create a 1/1 white Bird
        // creature token with flying."
        ("Emeria Angel", |t, n| {
            ruling!("Emeria Angel", "as well as whenever a spell or ability puts a land onto the battlefield under your control");
            t.battlefield(P0, n);
            etb(t, P1, "Plains");
            assert!(!yes_no_asked(t), "an opponent's land");
            t.answer_yes(P0, true);
            etb(t, P0, "Plains");
            let ts = assert_tokens(t, P0, 1, "Bird", Some((1, 1)), &[White], CardType::Creature);
            assert!(kw(t, ts[0], K::Flying));
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, "Plains");
            assert_eq!(ntok(&t2, P0), 0, "declined");
        }),
        // "Pegasus creatures you control have lifelink. Constellation — Whenever an
        // enchantment you control enters, create a 2/2 white Pegasus creature token with
        // flying."
        ("Archon of Sun's Grace", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Glorious Anthem");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(ntok(t, P0), 0, "an opponent's enchantment; a creature");
            etb(t, P0, "Glorious Anthem");
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Pegasus",
                Some((3, 3)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Flying) && kw(t, ts[0], K::Lifelink));
        }),
        // "Whenever this enchantment or another nontoken enchantment you control enters,
        // create a 1/1 white Soldier creature token."
        ("Historian's Boon", |t, n| {
            etb(t, P0, n);
            assert_tokens(
                t,
                P0,
                1,
                "Soldier",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            etb(t, P1, "Glorious Anthem");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(ntok(t, P0), 1, "an opponent's enchantment; a creature");
            etb(t, P0, "Glorious Anthem");
            assert_eq!(ntok(t, P0), 2);
            cast_resolve(t, P0, "Glimmerburst", &[]);
            assert_eq!(
                tokens(t, P0, "Glimmer").len(),
                1,
                "an enchantment token entered"
            );
            assert_eq!(tokens(t, P0, "Soldier").len(), 2, "nontoken");
        }),
        // "Whenever another nontoken Bird you control enters, create a 1/1 blue Fish
        // creature token."
        ("Knightfisher", |t, n| {
            etb(t, P0, n);
            assert_eq!(ntok(t, P0), 0, "another Bird (it is a Bird itself)");
            etb(t, P1, "Birds of Paradise");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(ntok(t, P0), 0, "an opponent's Bird; not a Bird");
            etb(t, P0, "Birds of Paradise");
            assert_tokens(t, P0, 1, "Fish", Some((1, 1)), &[Blue], CardType::Creature);
            cast_resolve(t, P0, "Rise of Eagles", &[]);
            assert_eq!(tokens(t, P0, "Bird").len(), 2, "two Bird tokens entered");
            assert_eq!(tokens(t, P0, "Fish").len(), 1, "nontoken");
        }),
        // "Whenever another nontoken Elf enters, you may create a 1/1 green Insect
        // creature token."
        ("Wirewood Hivemaster", |t, n| {
            t.battlefield(P0, n);
            etb(t, P0, "Grizzly Bears");
            assert!(!yes_no_asked(t), "not an Elf");
            t.answer_yes(P0, true);
            etb(t, P1, "Llanowar Elves");
            assert_tokens(
                t,
                P0,
                1,
                "Insect",
                Some((1, 1)),
                &[Green],
                CardType::Creature,
            );
            // An Elf token enters: no trigger.
            t.answer_yes(P0, true);
            cast_resolve(t, P0, "Elvish Promenade", &[]);
            t.clear_answers();
            assert_eq!(tokens(t, P0, "Insect").len(), 1, "a token Elf");
            assert_eq!(tokens(t, P0, "Elf").len(), 1);
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.answer_yes(P0, false);
            etb(&mut t2, P0, "Llanowar Elves");
            assert_eq!(ntok(&t2, P0), 0, "declined");
            let mut t3 = TestGame::new(2);
            t3.answer_yes(P0, true);
            etb(&mut t3, P0, n);
            assert!(!yes_no_asked(&t3), "another: not itself (an Elf)");
            assert_eq!(ntok(&t3, P0), 0);
        }),
        // "Enrage — Whenever this creature is dealt damage, create a 3/3 green Dinosaur
        // creature token with trample."
        ("Raptor Hatchling", |t, n| {
            ruling!("Raptor Hatchling", "If lethal damage is dealt to a creature with an enrage ability, that ability triggers.");
            let c = t.battlefield(P0, n);
            cast_resolve(t, P0, "Lightning Bolt", &[obj(c)]);
            assert!(!t.on_battlefield(c));
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Dinosaur",
                Some((3, 3)),
                &[Green],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Trample));
        }),
        // "Whenever you draw your second card each turn, create a 1/1 colorless Thopter
        // artifact creature token with flying."
        ("Thopter Fabricator", |t, n| {
            t.battlefield(P0, n);
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 0, "the first card");
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            let ts = assert_tokens(t, P0, 1, "Thopter", Some((1, 1)), &[], CardType::Artifact);
            assert!(kw(t, ts[0], K::Flying));
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1, "the third card");
            t.g.draw_cards(P1, 2);
            t.resolve_all();
            assert_eq!(ntok(t, P0) + ntok(t, P1), 1, "an opponent's draws");
            // Each turn: the count starts again in the next turn.
            next_turn(t);
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1, "the next turn's first card");
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 2, "the next turn's second card");
        }),
        // "Whenever you draw your second card each turn, create a 0/1 colorless Eldrazi
        // Spawn creature token."
        ("Emrakul's Messenger", |t, n| {
            t.battlefield(P0, n);
            t.g.draw_cards(P0, 1);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 0, "the first card");
            t.g.draw_cards(P0, 2);
            t.resolve_all();
            let ts = assert_tokens(t, P0, 1, "Spawn", Some((0, 1)), &[], CardType::Creature);
            t.g.draw_cards(P1, 2);
            t.resolve_all();
            assert_eq!(ntok(t, P0) + ntok(t, P1), 1, "an opponent's draws");
            sac_for_c(t, ts[0]);
            next_turn(t);
            t.g.draw_cards(P0, 2);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1, "the next turn's second card");
        }),
        // "Whenever you discard one or more cards, create a tapped 2/2 black Zombie
        // creature token. This ability triggers only once each turn."
        ("Dying to Serve", |t, n| {
            t.battlefield(P0, n);
            let a = t.hand(P0, "Grizzly Bears");
            let b = t.hand(P0, "Grizzly Bears");
            let theirs = t.hand(P1, "Grizzly Bears");
            t.g.discard(P1, theirs, None);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 0, "an opponent discarded");
            t.g.discard(P0, a, None);
            t.resolve_all();
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Zombie",
                Some((2, 2)),
                &[Black],
                CardType::Creature,
            );
            assert!(tapped(t, ts[0]));
            t.g.discard(P0, b, None);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            next_turn(t);
            let c = t.hand(P0, "Grizzly Bears");
            t.g.discard(P0, c, None);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 2, "a new turn");
        }),
        // "Whenever you discard one or more cards, create that many tapped 2/2 black
        // Zombie creature tokens."
        ("Cryptcaller Chariot", |t, n| {
            t.battlefield(P0, n);
            let theirs = t.hand(P1, "Grizzly Bears");
            t.g.discard(P1, theirs, None);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 0, "an opponent discarded");
            let a = t.hand(P0, "Grizzly Bears");
            let b = t.hand(P0, "Grizzly Bears");
            t.g.discard_together(&[(P0, a), (P0, b)], None);
            t.resolve_all();
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Zombie",
                Some((2, 2)),
                &[Black],
                CardType::Creature,
            );
            assert!(ts.iter().all(|x| tapped(t, *x)));
        }),
        // "Whenever a creature an opponent controls dies, you may pay {1}. If you do,
        // create a 1/1 white Spirit creature token with flying."
        ("Haunted Library", |t, n| {
            t.battlefield(P0, n);
            let w = t.battlefield(P0, "Wastes");
            let mine = t.battlefield(P0, "Grizzly Bears");
            kill(t, mine);
            assert!(!yes_no_asked(t), "your own creature");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_yes(P0, true);
            kill(t, theirs);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Spirit",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Flying));
            assert!(tapped(t, w), "paid {{1}}");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            let w = t2.battlefield(P0, "Wastes");
            let theirs = t2.battlefield(P1, "Grizzly Bears");
            t2.answer_yes(P0, false);
            kill(&mut t2, theirs);
            assert_eq!(ntok(&t2, P0), 0, "declined");
            assert!(!tapped(&t2, w));
        }),
    ]);
}

#[test]
fn tokens_in_combat() {
    cr!("508.1m", "510.2", "603.2", "111.1");
    cases(&[
        // "Whenever equipped creature attacks, create a 4/4 white Angel creature token
        // with flying."
        ("Moonsilver Spear", |t, n| {
            let e = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            assert!(t.g.attach(e, obj(b)));
            t.g.recompute();
            assert!(kw(t, b, K::FirstStrike));
            attack_p1(t, &[b, other]);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Angel",
                Some((4, 4)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Flying));
        }),
        // "Whenever this creature deals combat damage to a player, create that many
        // tapped Treasure tokens."
        ("Prosperous Bandit", |t, n| {
            let c = t.battlefield(P0, n);
            attack_p1(t, &[c]);
            assert_eq!(t.life(P1), 18);
            let ts = assert_tokens(t, P0, 2, "Treasure", None, &[], CardType::Artifact);
            assert!(ts.iter().all(|x| tapped(t, *x)));
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let bl = t2.battlefield(P1, "Grizzly Bears");
            t2.attack(&[(c, pl(P1))], &[(bl, c)]);
            t2.resolve_all();
            assert_eq!(ntok(&t2, P0), 0, "blocked: no damage to a player");
        }),
        // "Whenever a creature you control deals combat damage to a player, create that
        // many Treasure tokens."
        ("Old Gnawbone", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[b]);
            let ts = assert_tokens(t, P0, 2, "Treasure", None, &[], CardType::Artifact);
            assert!(!tapped(t, ts[0]));
            // An opponent's creature dealing combat damage: no trigger.
            t.set_step(P1, Step::PrecombatMain);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(theirs, pl(P0))], &[]);
            t.resolve_all();
            assert_eq!(t.life(P0), 18);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 2);
        }),
        // "Whenever a Dragon you control attacks, create a 6/6 red Dragon creature token
        // with flying."
        ("Utvara Hellkite", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[c, b]);
            let ts = assert_tokens(t, P0, 1, "Dragon", Some((6, 6)), &[Red], CardType::Creature);
            assert!(kw(t, ts[0], K::Flying));
            t.set_step(P1, Step::PrecombatMain);
            let d = t.battlefield(P1, "Shivan Dragon");
            t.attack(&[(d, pl(P0))], &[]);
            t.resolve_all();
            assert_eq!(
                ntok(t, P0) + ntok(t, P1),
                1,
                "an opponent's Dragon attacked"
            );
        }),
        // "Raid — At the beginning of your end step, if you attacked this turn, create a
        // Food token."
        ("Midnight Snack", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[b]);
            p0_end(t);
            assert_tokens(t, P0, 1, "Food", None, &[], CardType::Artifact);
            next_turn(t);
            p0_end(t);
            assert_eq!(ntok(t, P0), 1, "attacked in an earlier turn");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            p0_end(&mut t2);
            assert_eq!(ntok(&t2, P0), 0, "didn't attack");
        }),
        // "Whenever this creature attacks, create a 1/1 colorless Soldier artifact
        // creature token."
        ("Skystrike Officer", |t, n| {
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            attack_p1(t, &[b]);
            assert_eq!(ntok(t, P0), 0, "another creature attacked");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[c]);
            let ts = assert_tokens(t, P0, 1, "Soldier", Some((1, 1)), &[], CardType::Artifact);
            assert!(t.obj_now(ts[0]).is(CardType::Creature));
        }),
    ]);
}
