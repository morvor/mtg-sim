//! Structure-coverage tests (item `verified-gap-3`, round 2): instants and sorceries that
//! create tokens — fixed, counted (X, domain, Forests, life gained, opponents), with modes,
//! with riders (draw, scry, life, damage, destroy, exile), "when that creature dies this
//! turn" delayed triggers — each alone keeping a round-trip card from being verified. Each
//! case casts its card and checks the tokens (count, types, colors, power and toughness,
//! abilities) and every rider, with the false case of every condition.

use super::vg3_common::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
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

fn offered(t: &TestGame) -> Vec<Entity> {
    target_choices(t, P0).pop().expect("no target choice")
}

/// Casts `name` from P0's hand choosing `modes`, one target per slot, and resolves it.
fn cast_modes(t: &mut TestGame, name: &str, modes: &[usize], targets: &[Entity]) {
    let c = pay(t, P0, name);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).modes(modes).go();
    t.resolve_all();
}

/// Casts `name` with X = `x` (paid with `x` extra Wastes), one target per slot.
fn cast_x(t: &mut TestGame, name: &str, x: i64, targets: &[Entity]) {
    let c = pay(t, P0, name);
    t.lands(P0, "Wastes", x as usize);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).x(x).go();
    t.resolve_all();
}

#[test]
fn spell_tokens_plain_and_counted() {
    cr!("608.2", "111.1", "111.4");
    cases(&[
        // "This spell costs {1} less to cast for each creature your opponents control.
        // Create a 0/4 colorless Wall creature token with defender. You gain 4 life."
        ("Wall Off", |t, n| {
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Plains");
            t.battlefield(P0, "Wastes");
            let c = t.hand(P0, n);
            t.cast(P0, c).go();
            t.resolve_all();
            let ts = assert_tokens(t, P0, 1, "Wall", Some((0, 4)), &[], CardType::Creature);
            assert!(kw(t, ts[0], K::Defender));
            assert_eq!(t.life(P0), 24);
        }),
        // "Create two 2/2 blue Bird enchantment creature tokens with flying. Scry 1."
        ("Rise of Eagles", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Bird",
                Some((2, 2)),
                &[Blue],
                CardType::Enchantment,
            );
            assert!(t.obj_now(ts[0]).is(CardType::Creature) && kw(t, ts[0], K::Flying));
            assert_eq!(scries(t), vec![1]);
        }),
        // "Create X 2/2 white Cat creature tokens. Shuffle White Sun's Zenith into its
        // owner's library."
        ("White Sun's Zenith", |t, n| {
            cast_x(t, n, 2, &[]);
            assert_tokens(t, P0, 2, "Cat", Some((2, 2)), &[White], CardType::Creature);
            assert!(!t.in_graveyard(P0, n));
            assert_eq!(t.library_size(P0), 31, "shuffled into the library");
        }),
        // "Create two 1/1 white Spirit creature tokens with flying. You gain 2 life."
        ("Spectral Reserves", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Spirit",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[1], K::Flying));
            assert_eq!(t.life(P0), 22);
        }),
        // "As an additional cost to cast this spell, discard a card. Draw two cards and
        // create a 1/1 white Human Soldier creature token."
        ("Quarrel's End", |t, n| {
            let h = t.hand(P0, "Grizzly Bears");
            t.answer_choose(P0, &[obj(h)]);
            cast_resolve(t, P0, n, &[]);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            assert_eq!(t.hand_size(P0), 2);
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
        }),
        // "As an additional cost to cast this spell, sacrifice a creature. Create X 0/1
        // black Insect creature tokens, where X is the sacrificed creature's power."
        ("Carrion", |t, n| {
            let w = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Craw Wurm");
            t.answer_choose(P0, &[obj(w)]);
            cast_resolve(t, P0, n, &[]);
            assert_eq!(
                last_offered(t),
                vec![obj(w)],
                "sacrifice a creature (yours)"
            );
            assert!(!t.on_battlefield(w));
            assert_tokens(
                t,
                P0,
                3,
                "Insect",
                Some((0, 1)),
                &[Black],
                CardType::Creature,
            );
        }),
        // "Create X 1/1 white Ally creature tokens, then put a +1/+1 counter on each
        // creature you control."
        ("United Front", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_x(t, n, 2, &[]);
            assert_tokens(t, P0, 2, "Ally", Some((2, 2)), &[White], CardType::Creature);
            assert_eq!(
                (t.counters(b, "+1/+1"), t.counters(theirs, "+1/+1")),
                (1, 0)
            );
        }),
        // "Devoid. Draw three cards and create a 0/1 colorless Eldrazi Spawn creature
        // token."
        ("Unfathomable Truths", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 3);
            let ts = assert_tokens(t, P0, 1, "Spawn", Some((0, 1)), &[], CardType::Creature);
            sac_for_c(t, ts[0]);
        }),
        // "Vampires' Vengeance deals 2 damage to each non-Vampire creature. Create a Blood
        // token."
        ("Vampires' Vengeance", |t, n| {
            let v = t.battlefield(P1, "Voldaren Epicure");
            let b = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[]);
            assert!(t.on_battlefield(v), "a Vampire");
            assert_eq!(t.obj_now(v).damage, 0, "a Vampire");
            assert!(!t.on_battlefield(b) && !t.on_battlefield(mine));
            assert_eq!(t.obj_now(g).damage, 2, "2 damage");
            assert_tokens(t, P0, 1, "Blood", None, &[], CardType::Artifact);
        }),
        // "Each player creates a 1/1 green Cat creature token for each untapped Forest they
        // control."
        ("Waiting in the Weeds", |t, n| {
            t.lands(P0, "Forest", 2);
            let tf = t.battlefield(P0, "Forest");
            t.g.tap(tf);
            t.lands(P1, "Forest", 3);
            t.battlefield(P1, "Plains");
            cast_resolve(t, P0, n, &[]);
            assert_tokens(t, P0, 2, "Cat", Some((1, 1)), &[Green], CardType::Creature);
            assert_tokens(t, P1, 3, "Cat", Some((1, 1)), &[Green], CardType::Creature);
        }),
        // "Exile target opponent's graveyard. For each creature card exiled this way,
        // create a 1/1 colorless Spirit creature token."
        ("Release to Memory", |t, n| {
            t.graveyard(P1, "Grizzly Bears");
            t.graveyard(P1, "Hill Giant");
            t.graveyard(P1, "Forest");
            t.graveyard(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert!(!offered(t).contains(&pl(P0)), "an opponent");
            assert_eq!(t.graveyard_size(P1), 0);
            assert_tokens(t, P0, 2, "Spirit", Some((1, 1)), &[], CardType::Creature);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }),
        // "Create X 1/1 red Mercenary creature tokens with '{T}: Target creature you
        // control gets +1/+0 until end of turn. Activate only as a sorcery.'"
        ("Form a Posse", |t, n| {
            cast_x(t, n, 3, &[]);
            let ts = assert_tokens(
                t,
                P0,
                3,
                "Mercenary",
                Some((1, 1)),
                &[Red],
                CardType::Creature,
            );
            // "{T}: Target creature you control gets +1/+0 until end of turn. Activate only
            // as a sorcery."
            next_turn(t);
            t.advance_to(P0, mtg_engine::turn::Step::PrecombatMain);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.activate(P0, ts[0], 0, &[obj(b)])
                .expect("the Mercenary's ability");
            t.resolve_all();
            assert!(!offered(t).contains(&obj(theirs)), "a creature you control");
            assert_eq!(t.pt(b), (3, 2));
            assert!(tapped(t, ts[0]));
            t.advance_to(P0, mtg_engine::turn::Step::BeginningOfCombat);
            assert!(
                t.activate(P0, ts[1], 0, &[obj(b)]).is_err(),
                "only as a sorcery"
            );
            next_turn(t);
            assert_eq!(t.pt(b), (2, 2), "until end of turn");
        }),
        // "Return target artifact or creature card from your graveyard to your hand.
        // Create a 1/1 colorless Soldier artifact creature token."
        ("Emergency Weld", |t, n| {
            let r = t.graveyard(P0, "Sol Ring");
            let f = t.graveyard(P0, "Forest");
            let b = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(
                !offered(t).contains(&obj(f)),
                "an artifact or creature card"
            );
            assert!(offered(t).contains(&obj(b)), "a creature card");
            assert!(!offered(t).contains(&obj(theirs)), "your graveyard");
            assert!(t.in_hand(P0, "Sol Ring"));
            let ts = assert_tokens(t, P0, 1, "Soldier", Some((1, 1)), &[], CardType::Artifact);
            assert!(t.obj_now(ts[0]).is(CardType::Creature));
        }),
        // "Create two tapped 1/1 white Spirit creature tokens with flying."
        ("Shadow Summoning", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Spirit",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            assert!(ts.iter().all(|x| tapped(t, *x) && kw(t, *x, K::Flying)));
        }),
        // "Create X 2/2 colorless Wizard Soldier creature tokens named Cadet, where X is
        // the amount of life you gained this turn."
        ("Germinate Recruits", |t, n| {
            t.g.gain_life(P0, 2);
            t.g.gain_life(P0, 1);
            t.g.gain_life(P1, 5);
            cast_resolve(t, P0, n, &[]);
            let ts = assert_tokens(t, P0, 3, "Wizard", Some((2, 2)), &[], CardType::Creature);
            assert!(t.obj_now(ts[0]).chars.has_subtype("Soldier"));
            assert_eq!(t.obj_now(ts[0]).chars.name, "Cadet");
            let mut t2 = TestGame::new(2);
            t2.g.gain_life(P0, 4);
            next_turn(&mut t2);
            t2.g.gain_life(P0, 1);
            cast_resolve(&mut t2, P0, n, &[]);
            assert_eq!(
                ntok(&t2, P0),
                1,
                "life gained in an earlier turn: not counted"
            );
        }),
        // "Each opponent discards a card. You create a 1/1 black and green Pest creature
        // token with 'Whenever this token attacks, you gain 1 life.'"
        ("Send in the Pest", |t, n| {
            t.hand(P1, "Grizzly Bears");
            t.hand(P0, "Hill Giant");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Pest",
                Some((1, 1)),
                &[Black, Green],
                CardType::Creature,
            );
            next_turn(t);
            t.advance_to(P0, mtg_engine::turn::Step::PrecombatMain);
            attack_p1(t, &[ts[0]]);
            assert_eq!(t.life(P0), 21, "the Pest's attack trigger");
        }),
        // "Destroy target nonblack creature. Create two 0/1 colorless Eldrazi Spawn
        // creature tokens."
        ("Corpsehatch", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let k = t.battlefield(P1, "Dross Crocodile");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(k)), "nonblack");
            assert!(!t.on_battlefield(b));
            let ts = assert_tokens(t, P0, 2, "Spawn", Some((0, 1)), &[], CardType::Creature);
            sac_for_c(t, ts[0]);
            sac_for_c(t, ts[1]);
        }),
        // "Domain — Create a 1/1 green Saproling creature token for each basic land type
        // among lands you control."
        ("Spore Burst", |t, n| {
            t.battlefield(P0, "Plains");
            t.battlefield(P0, "Swamp");
            t.battlefield(P0, "Swamp");
            t.battlefield(P1, "Island");
            cast_resolve(t, P0, n, &[]);
            assert_tokens(
                t,
                P0,
                3,
                "Saproling",
                Some((1, 1)),
                &[Green],
                CardType::Creature,
            );
        }),
        // "Destroy target creature with flying. If that creature was blue or black, create
        // a 1/2 green Spider creature token with reach."
        ("Gloomwidow's Feast", |t, n| {
            let f = t.battlefield(P1, "Sunspire Griffin");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(b)), "with flying");
            assert!(!t.on_battlefield(f));
            assert_eq!(ntok(t, P0), 0, "white");
            let u = t.battlefield(P1, "Emrakul's Messenger");
            let k = t.battlefield(P1, "Bellowing Fiend");
            cast_resolve(t, P0, n, &[obj(k)]);
            assert!(!t.on_battlefield(k));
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
            cast_resolve(t, P0, n, &[obj(u)]);
            assert_eq!(ntok(t, P0), 1, "colorless (devoid), not blue");
            let a = t.battlefield(P1, "Air Elemental");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert_eq!(ntok(t, P0), 2, "blue");
        }),
        // "Spawning Breath deals 1 damage to any target. Create a 0/1 colorless Eldrazi
        // Spawn creature token."
        ("Spawning Breath", |t, n| {
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.life(P1), 19);
            let ts = assert_tokens(t, P0, 1, "Spawn", Some((0, 1)), &[], CardType::Creature);
            sac_for_c(t, ts[0]);
        }),
        // "Make Mischief deals 1 damage to any target. Create a 1/1 red Devil creature
        // token. It has 'When this token dies, it deals 1 damage to any target.'"
        ("Make Mischief", |t, n| {
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(t.life(P1), 19);
            let ts = assert_tokens(t, P0, 1, "Devil", Some((1, 1)), &[Red], CardType::Creature);
            t.answer_targets(P0, &[pl(P1)]);
            kill(t, ts[0]);
            assert_eq!(t.life(P1), 18, "the Devil's dies trigger");
        }),
        // "Return target permanent card from your graveyard to your hand. Create a Food
        // token."
        ("Revive the Shire", |t, n| {
            let f = t.graveyard(P0, "Forest");
            let i = t.graveyard(P0, "Lightning Bolt");
            let theirs = t.graveyard(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(f)]);
            assert!(!offered(t).contains(&obj(i)), "a permanent card");
            assert!(!offered(t).contains(&obj(theirs)), "your graveyard");
            assert!(t.in_hand(P0, "Forest"));
            assert_tokens(t, P0, 1, "Food", None, &[], CardType::Artifact);
        }),
        // "Create X tapped 2/1 white and black Inkling creature tokens with flying. If X is
        // 6 or more, destroy all noncreature, nonland permanents."
        ("Blot Out the Sky", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            cast_x(t, n, 2, &[]);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Inkling",
                Some((2, 1)),
                &[White, Black],
                CardType::Creature,
            );
            assert!(ts.iter().all(|x| tapped(t, *x) && kw(t, *x, K::Flying)));
            assert!(t.on_battlefield(r), "X is less than 6");
            let mut t2 = TestGame::new(2);
            let r = t2.battlefield(P1, "Sol Ring");
            let a = t2.battlefield(P0, "Glorious Anthem");
            let f = t2.battlefield(P1, "Forest");
            let b = t2.battlefield(P1, "Grizzly Bears");
            cast_x(&mut t2, n, 6, &[]);
            assert_eq!(ntok(&t2, P0), 6);
            assert!(
                !t2.on_battlefield(r) && !t2.on_battlefield(a),
                "noncreature, nonland"
            );
            assert!(t2.on_battlefield(f) && t2.on_battlefield(b));
        }),
        // "Create a 1/1 green Insect creature token for each Forest you control. Shuffle
        // Beacon of Creation into its owner's library."
        ("Beacon of Creation", |t, n| {
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[]);
            assert_tokens(
                t,
                P0,
                2,
                "Insect",
                Some((1, 1)),
                &[Green],
                CardType::Creature,
            );
            assert_eq!(t.library_size(P0), 31);
        }),
        // "Destroy target creature with mana value 3 or less. If it's your turn, create a
        // Food token."
        ("Feed the Cauldron", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let g = t.battlefield(P1, "Hill Giant");
            let k = t.battlefield(P1, "Keepers of the Faith");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(g)), "mana value 3 or less");
            assert!(offered(t).contains(&obj(k)), "mana value 3");
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(!t.on_battlefield(b));
            assert_tokens(t, P0, 1, "Food", None, &[], CardType::Artifact);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            t2.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
            cast_resolve(&mut t2, P0, n, &[obj(b)]);
            assert!(!t2.on_battlefield(b));
            assert_eq!(ntok(&t2, P0), 0, "not your turn");
        }),
        // "Create X 2/2 white Soldier creature tokens with vigilance. If X is 10 or more,
        // also create X 4/4 white Angel creature tokens with flying and vigilance."
        ("Finale of Glory", |t, n| {
            cast_x(t, n, 2, &[]);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Soldier",
                Some((2, 2)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Vigilance));
            let mut t2 = TestGame::new(2);
            cast_x(&mut t2, n, 10, &[]);
            let soldiers = tokens(&t2, P0, "Soldier");
            let angels = tokens(&t2, P0, "Angel");
            assert_eq!((soldiers.len(), angels.len()), (10, 10), "X is 10");
            assert_eq!(t2.pt(angels[0]), (4, 4));
            assert!(kw(&t2, angels[0], K::Flying) && kw(&t2, angels[0], K::Vigilance));
        }),
        // "Create a 3/3 green Beast creature token. Then if an opponent controls more
        // creatures than you, return Pulse of the Tangle to its owner's hand."
        ("Pulse of the Tangle", |t, n| {
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_tokens(
                t,
                P0,
                1,
                "Beast",
                Some((3, 3)),
                &[Green],
                CardType::Creature,
            );
            assert!(t.in_hand(P0, n), "the opponent controls more creatures");
            let mut t2 = TestGame::new(2);
            t2.battlefield(P1, "Grizzly Bears");
            cast_resolve(&mut t2, P0, n, &[]);
            assert!(t2.in_graveyard(P0, n), "the same number");
        }),
        // "Draw three cards. Create a 1/1 blue Faerie creature token with flying and 'This
        // token can block only creatures with flying.'"
        ("Into the Fae Court", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 3);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Faerie",
                Some((1, 1)),
                &[Blue],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Flying));
            t.set_step(P1, mtg_engine::turn::Step::PrecombatMain);
            let b = t.battlefield(P1, "Grizzly Bears");
            let f = t.battlefield(P1, "Birds of Paradise");
            declare(t, &[(b, pl(P0)), (f, pl(P0))]);
            t.advance_to(P1, mtg_engine::turn::Step::DeclareAttackers);
            assert!(!t.g.can_block(ts[0], b), "only creatures with flying");
            assert!(t.g.can_block(ts[0], f));
        }),
        // "Draw two cards. Create a 1/1 white Glimmer enchantment creature token."
        ("Glimmerburst", |t, n| {
            cast_resolve(t, P0, n, &[]);
            assert_eq!(t.hand_size(P0), 2);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Glimmer",
                Some((1, 1)),
                &[White],
                CardType::Enchantment,
            );
            assert!(t.obj_now(ts[0]).is(CardType::Creature));
        }),
        // "Create a 2/2 green Wolf creature token. Morbid — Create three 2/2 green Wolf
        // creature tokens instead if a creature died this turn."
        ("Predator's Howl", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            kill(t, r);
            cast_resolve(t, P0, n, &[]);
            assert_tokens(t, P0, 1, "Wolf", Some((2, 2)), &[Green], CardType::Creature);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            kill(&mut t2, b);
            cast_resolve(&mut t2, P0, n, &[]);
            assert_tokens(
                &t2,
                P0,
                3,
                "Wolf",
                Some((2, 2)),
                &[Green],
                CardType::Creature,
            );
            let mut t3 = TestGame::new(2);
            let b = t3.battlefield(P1, "Grizzly Bears");
            kill(&mut t3, b);
            next_turn(&mut t3);
            cast_resolve(&mut t3, P0, n, &[]);
            assert_eq!(ntok(&t3, P0), 1, "died in an earlier turn");
        }),
        // "Destroy target creature. Its controller creates a 1/1 white and black Inkling
        // creature token with flying."
        ("Harsh Annotation", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(!t.on_battlefield(b));
            assert_eq!(ntok(t, P0), 0);
            let ink = all_tokens(t, P1);
            assert!(ink.len() == 1 && kw(t, ink[0], K::Flying));
            assert_tokens(
                t,
                P1,
                1,
                "Inkling",
                Some((1, 1)),
                &[White, Black],
                CardType::Creature,
            );
        }),
        // "Exile target artifact or creature. Its controller creates a 4/4 blue and red
        // Elemental creature token."
        ("Resculpt", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let f = t.battlefield(P1, "Forest");
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(!offered(t).contains(&obj(f)));
            assert!(offered(t).contains(&obj(b)), "a creature");
            assert_eq!(t.zone(r), Zone::Exile);
            assert_tokens(
                t,
                P1,
                1,
                "Elemental",
                Some((4, 4)),
                &[Blue, Red],
                CardType::Creature,
            );
        }),
        // "For each creature you control, create a 1/2 white Moogle creature token with
        // lifelink. Then creatures you control gain indestructible until end of turn."
        ("Moogles' Valor", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Moogle",
                Some((1, 2)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Lifelink));
            assert!(kw(t, a, K::Indestructible) && kw(t, ts[0], K::Indestructible));
            assert!(!kw(t, theirs, K::Indestructible));
            next_turn(t);
            assert!(!kw(t, a, K::Indestructible), "until end of turn");
        }),
        // "Up to two target creatures each get +2/+1 until end of turn. Create a Food
        // token."
        ("Second Breakfast", |t, n| {
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(a), obj(b)]);
            t.cast(P0, c).go();
            t.resolve_all();
            assert!(!offered(t).contains(&obj(r)), "creatures");
            assert_eq!((t.pt(a), t.pt(b)), ((4, 3), (4, 3)));
            assert_tokens(t, P0, 1, "Food", None, &[], CardType::Artifact);
            next_turn(t);
            assert_eq!(t.pt(a), (2, 2));
        }),
        // "Create a number of 3/3 green Tyranid Warrior creature tokens with trample equal
        // to the number of opponents you have."
        ("Tyranid Invasion", |t, n| {
            *t = TestGame::new(3);
            cast_resolve(t, P0, n, &[]);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Tyranid",
                Some((3, 3)),
                &[Green],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Trample));
        }),
        // "Each player who controls an artifact or enchantment creates a 2/2 green Bear
        // creature token. Then destroy all artifacts and enchantments."
        ("Fade from History", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[]);
            assert_tokens(t, P1, 1, "Bear", Some((2, 2)), &[Green], CardType::Creature);
            assert_eq!(ntok(t, P0), 0, "no artifact or enchantment");
            assert!(!t.on_battlefield(r));
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P0, "Glorious Anthem");
            cast_resolve(&mut t2, P0, n, &[]);
            assert_eq!(ntok(&t2, P0), 1, "an enchantment");
            assert_eq!(ntok(&t2, P1), 0);
            assert!(!t2.on_battlefield(a));
        }),
        // "Target opponent discards two cards. You create a 2/2 black Zombie creature
        // token with decayed."
        ("No Way Out", |t, n| {
            for _ in 0..3 {
                t.hand(P1, "Grizzly Bears");
            }
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert!(!offered(t).contains(&pl(P0)));
            assert_eq!(t.hand_size(P1), 1);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Zombie",
                Some((2, 2)),
                &[Black],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Decayed));
        }),
        // "Destroy target creature. It can't be regenerated. Its controller creates a 1/1
        // white Spirit creature token with flying."
        ("Afterlife", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P1, "Regenerate", &[obj(b)]);
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert!(!t.on_battlefield(b), "can't be regenerated");
            let ts = assert_tokens(
                t,
                P1,
                1,
                "Spirit",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Flying));
        }),
        // "Destroy target artifact or enchantment. Create a Treasure token."
        ("Crack Open", |t, n| {
            let a = t.battlefield(P1, "Glorious Anthem");
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(a)]);
            assert!(!offered(t).contains(&obj(b)));
            assert!(offered(t).contains(&obj(r)), "an artifact");
            assert!(!t.on_battlefield(a));
            assert_tokens(t, P0, 1, "Treasure", None, &[], CardType::Artifact);
        }),
        // "Create three 2/2 white Samurai creature tokens with vigilance. Scry 3."
        ("Imperial Oath", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let ts = assert_tokens(
                t,
                P0,
                3,
                "Samurai",
                Some((2, 2)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[2], K::Vigilance));
            assert_eq!(scries(t), vec![3]);
        }),
        // "Exile target card from a graveyard. Its owner creates a 1/1 white Spirit
        // creature token with flying."
        ("Funeral Pyre", |t, n| {
            let g = t.graveyard(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(g)]);
            assert_eq!(t.zone(g), Zone::Exile);
            assert_eq!(ntok(t, P0), 0, "its owner");
            let sp = all_tokens(t, P1);
            assert!(sp.len() == 1 && kw(t, sp[0], K::Flying));
            assert_tokens(
                t,
                P1,
                1,
                "Spirit",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
        }),
        // "Return target creature to its owner's hand. Create a Treasure token."
        ("Depths of Desire", |t, n| {
            let b = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.zone(b), Zone::Hand(P1));
            assert_tokens(t, P0, 1, "Treasure", None, &[], CardType::Artifact);
        }),
        // "Domain — Create a 1/1 blue Bird creature token with flying for each basic land
        // type among lands you control."
        ("Ordered Migration", |t, n| {
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Mountain");
            cast_resolve(t, P0, n, &[]);
            let ts = assert_tokens(t, P0, 3, "Bird", Some((1, 1)), &[Blue], CardType::Creature);
            assert!(kw(t, ts[0], K::Flying), "Plains, Island and Forest");
        }),
        // "Create X 1/1 green and white Citizen creature tokens. Creatures you control gain
        // indestructible until end of turn."
        ("Grand Crescendo", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_x(t, n, 2, &[]);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Citizen",
                Some((1, 1)),
                &[White, Green],
                CardType::Creature,
            );
            assert!(kw(t, b, K::Indestructible) && kw(t, ts[0], K::Indestructible));
            assert!(!kw(t, theirs, K::Indestructible));
            next_turn(t);
            assert!(!kw(t, b, K::Indestructible), "until end of turn");
        }),
        // "Exile target nonland permanent. Its controller creates a Treasure token."
        ("Buy Your Silence", |t, n| {
            let r = t.battlefield(P1, "Sol Ring");
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[obj(r)]);
            assert!(!offered(t).contains(&obj(f)), "nonland");
            assert_eq!(t.zone(r), Zone::Exile);
            assert_tokens(t, P1, 1, "Treasure", None, &[], CardType::Artifact);
            assert_eq!(ntok(t, P0), 0);
        }),
        // "Create X 1/1 white Soldier creature tokens, where X is the number of creatures
        // on the battlefield."
        ("Deploy to the Front", |t, n| {
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[]);
            assert_tokens(
                t,
                P0,
                3,
                "Soldier",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
        }),
        // "Create two 1/1 white Human Soldier creature tokens. Humans you control gain
        // haste until end of turn."
        ("Rally at the Hornburg", |t, n| {
            let h = t.battlefield_sick(P0, "Elite Vanguard");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Elite Vanguard");
            cast_resolve(t, P0, n, &[]);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Soldier",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Haste) && kw(t, h, K::Haste));
            assert!(!kw(t, b, K::Haste) && !kw(t, theirs, K::Haste));
            next_turn(t);
            assert!(!kw(t, h, K::Haste), "until end of turn");
        }),
        // "Target player loses 3 life. You gain 3 life and create three 0/1 colorless
        // Eldrazi Spawn creature tokens."
        ("Essence Feed", |t, n| {
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 17));
            let ts = assert_tokens(t, P0, 3, "Spawn", Some((0, 1)), &[], CardType::Creature);
            for x in ts {
                sac_for_c(t, x);
            }
        }),
        // "Create two 1/1 green Phyrexian Insect creature tokens with infect."
        ("Carrion Call", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let ts = assert_tokens(
                t,
                P0,
                2,
                "Insect",
                Some((1, 1)),
                &[Green],
                CardType::Creature,
            );
            assert!(t.obj_now(ts[0]).chars.has_subtype("Phyrexian") && kw(t, ts[0], K::Infect));
        }),
        // "Put a +1/+1 counter on up to one target creature you control. Create a Food
        // token."
        ("The Art of Tea", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert_eq!(t.counters(b, "+1/+1"), 1);
            assert_tokens(t, P0, 1, "Food", None, &[], CardType::Artifact);
        }),
    ]);
}

#[test]
fn spell_tokens_modal_and_delayed() {
    cr!("608.2", "700.2a", "603.7a", "111.1");
    cases(&[
        // "Choose one — • Target player sacrifices a creature or planeswalker of their
        // choice. • Create a 2/1 white and black Inkling creature token with flying."
        ("Umbral Juke", |t, n| {
            cast_modes(t, n, &[1], &[]);
            let ts = assert_tokens(
                t,
                P0,
                1,
                "Inkling",
                Some((2, 1)),
                &[White, Black],
                CardType::Creature,
            );
            assert!(kw(t, ts[0], K::Flying));
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            let pw = t2.battlefield(P1, "Ajani Goldmane");
            let r = t2.battlefield(P1, "Sol Ring");
            t2.answer_choose(P1, &[obj(b)]);
            cast_modes(&mut t2, n, &[0], &[pl(P1)]);
            let o = last_offered(&t2);
            assert!(
                o.contains(&obj(pw)) && !o.contains(&obj(r)),
                "a creature or planeswalker"
            );
            assert!(!t2.on_battlefield(b) && t2.on_battlefield(pw));
            assert_eq!(ntok(&t2, P0), 0);
        }),
        // "Target creature gets +1/+0 until end of turn. When that creature dies this turn,
        // create a 3/2 red and white Spirit creature token."
        ("Make Your Mark", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(r)), "a creature");
            assert_eq!(t.pt(b), (3, 2));
            kill(t, other);
            assert_eq!(ntok(t, P0), 0, "another creature died");
            kill(t, b);
            assert_tokens(
                t,
                P0,
                1,
                "Spirit",
                Some((3, 2)),
                &[White, Red],
                CardType::Creature,
            );
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t2, P0, n, &[obj(b)]);
            next_turn(&mut t2);
            assert_eq!(t2.pt(b), (2, 2), "until end of turn");
            kill(&mut t2, b);
            assert_eq!(ntok(&t2, P0), 0, "died a later turn");
        }),
        // "Target creature you control gets +2/+0 and gains haste until end of turn. When
        // that creature dies this turn, create a 2/2 white and blue Detective creature
        // token."
        ("Felonious Rage", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert_eq!(t.pt(b), (4, 2));
            assert!(kw(t, b, K::Haste));
            kill(t, other);
            assert_eq!(ntok(t, P0), 0, "another creature died");
            kill(t, b);
            assert_tokens(
                t,
                P0,
                1,
                "Detective",
                Some((2, 2)),
                &[White, Blue],
                CardType::Creature,
            );
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t2, P0, n, &[obj(b)]);
            next_turn(&mut t2);
            assert!(!kw(&t2, b, K::Haste));
            kill(&mut t2, b);
            assert_eq!(ntok(&t2, P0), 0, "died a later turn");
        }),
        // "Choose one — • Create a 1/1 green Insect creature token. • Target creature gets
        // +1/+1 and gains trample until end of turn. • Regenerate target Beast."
        ("Vitality Charm", |t, n| {
            cast_modes(t, n, &[0], &[]);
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
            let b = t2.battlefield(P0, "Grizzly Bears");
            let r = t2.battlefield(P0, "Sol Ring");
            cast_modes(&mut t2, n, &[1], &[obj(b)]);
            assert!(!offered(&t2).contains(&obj(r)), "a creature");
            assert_eq!(t2.pt(b), (3, 3));
            assert!(kw(&t2, b, K::Trample));
            next_turn(&mut t2);
            assert_eq!(t2.pt(b), (2, 2));
            assert!(!kw(&t2, b, K::Trample), "until end of turn");
            let mut t3 = TestGame::new(2);
            let beast = t3.battlefield(P0, "Leopard-Spotted Jiao");
            let bear = t3.battlefield(P0, "Grizzly Bears");
            cast_modes(&mut t3, n, &[2], &[obj(beast)]);
            assert!(!offered(&t3).contains(&obj(bear)), "a Beast");
            cast_resolve(&mut t3, P0, "Cleansing Nova", &[]);
            assert!(t3.on_battlefield(beast), "regenerated");
            assert!(!t3.on_battlefield(bear));
        }),
        // "Choose one — • Create two 1/1 colorless Soldier artifact creature tokens. •
        // Creatures you control get +2/+0 until end of turn."
        ("Mishra's Onslaught", |t, n| {
            cast_modes(t, n, &[0], &[]);
            assert_tokens(t, P0, 2, "Soldier", Some((1, 1)), &[], CardType::Artifact);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            let theirs = t2.battlefield(P1, "Grizzly Bears");
            cast_modes(&mut t2, n, &[1], &[]);
            assert_eq!((t2.pt(b), t2.pt(theirs)), ((4, 2), (2, 2)));
            next_turn(&mut t2);
            assert_eq!(t2.pt(b), (2, 2));
        }),
        // "Target creature you control gains deathtouch and lifelink until end of turn.
        // When that creature dies this turn, create a 2/2 black and green Elf creature
        // token."
        ("Scarblade's Malice", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert!(kw(t, b, K::Deathtouch) && kw(t, b, K::Lifelink));
            kill(t, other);
            assert_eq!(ntok(t, P0), 0, "another creature died");
            kill(t, b);
            assert_tokens(
                t,
                P0,
                1,
                "Elf",
                Some((2, 2)),
                &[Black, Green],
                CardType::Creature,
            );
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t2, P0, n, &[obj(b)]);
            next_turn(&mut t2);
            assert!(!kw(&t2, b, K::Deathtouch));
            kill(&mut t2, b);
            assert_eq!(ntok(&t2, P0), 0, "died a later turn");
        }),
        // "Choose one — • Create a 1/1 colorless Robot artifact creature token. • Target
        // creature gets +3/+0 and gains first strike until end of turn."
        ("Mouser Attack!", |t, n| {
            cast_modes(t, n, &[0], &[]);
            assert_tokens(t, P0, 1, "Robot", Some((1, 1)), &[], CardType::Artifact);
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            let r = t2.battlefield(P0, "Sol Ring");
            cast_modes(&mut t2, n, &[1], &[obj(b)]);
            assert!(!offered(&t2).contains(&obj(r)), "a creature");
            assert_eq!(t2.pt(b), (5, 2));
            assert!(kw(&t2, b, K::FirstStrike));
            next_turn(&mut t2);
            assert_eq!(t2.pt(b), (2, 2));
        }),
        // "Choose one — • Stall for Time — Tap up to three target creatures. • Call for
        // Aid — Create three 1/1 white Soldier creature tokens."
        ("You're Confronted by Robbers", |t, n| {
            cast_modes(t, n, &[1], &[]);
            assert_tokens(
                t,
                P0,
                3,
                "Soldier",
                Some((1, 1)),
                &[White],
                CardType::Creature,
            );
            let mut t2 = TestGame::new(2);
            let a = t2.battlefield(P1, "Grizzly Bears");
            let b = t2.battlefield(P1, "Grizzly Bears");
            let c = t2.battlefield(P1, "Grizzly Bears");
            let r = t2.battlefield(P1, "Sol Ring");
            let ch = pay(&mut t2, P0, n);
            t2.answer_targets(P0, &[obj(a), obj(b)]);
            t2.cast(P0, ch).modes(&[0]).go();
            t2.resolve_all();
            assert!(!offered(&t2).contains(&obj(r)), "creatures");
            assert!(tapped(&t2, a) && tapped(&t2, b) && !tapped(&t2, c));
        }),
        // "Target creature you control gets +2/+0 and gains lifelink until end of turn.
        // When that creature dies this turn, create a 1/1 white Spirit creature token with
        // flying."
        ("Blessed Defiance", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            assert!(!offered(t).contains(&obj(theirs)), "you control");
            assert_eq!(t.pt(b), (4, 2));
            assert!(kw(t, b, K::Lifelink));
            kill(t, other);
            assert_eq!(ntok(t, P0), 0, "another creature died");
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
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P0, "Grizzly Bears");
            cast_resolve(&mut t2, P0, n, &[obj(b)]);
            next_turn(&mut t2);
            assert_eq!(t2.pt(b), (2, 2));
            kill(&mut t2, b);
            assert_eq!(ntok(&t2, P0), 0, "died a later turn");
        }),
        // "Choose one — • Create a 2/2 black Zombie creature token. • Destroy target
        // nonartifact, nonblack creature. It can't be regenerated."
        ("Feast or Famine", |t, n| {
            cast_modes(t, n, &[0], &[]);
            assert_tokens(
                t,
                P0,
                1,
                "Zombie",
                Some((2, 2)),
                &[Black],
                CardType::Creature,
            );
            let mut t2 = TestGame::new(2);
            let b = t2.battlefield(P1, "Grizzly Bears");
            let k = t2.battlefield(P1, "Dross Crocodile");
            let o = t2.battlefield(P1, "Ornithopter");
            cast_resolve(&mut t2, P1, "Regenerate", &[obj(b)]);
            cast_modes(&mut t2, n, &[1], &[obj(b)]);
            assert!(!offered(&t2).contains(&obj(k)) && !offered(&t2).contains(&obj(o)));
            assert!(!t2.on_battlefield(b), "can't be regenerated");
        }),
    ]);
}

#[test]
fn spell_tokens_rulings() {
    cr!("608.2b", "601.2c");
    cases(&[
        ("Emergency Weld", |t, n| {
            ruling!("Emergency Weld", "You can't cast Emergency Weld without an artifact or creature card in your graveyard to target.");
            t.graveyard(P0, "Forest");
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).try_go().is_err(), "no legal target");
            let mut t2 = TestGame::new(2);
            ruling!("Emergency Weld", "you won't create a token");
            let r = t2.graveyard(P0, "Sol Ring");
            cast_losing_target(&mut t2, n, r);
            assert_eq!(ntok(&t2, P0), 0);
        }),
        ("Harsh Annotation", |t, n| {
            ruling!(
                "Harsh Annotation",
                "No player will create an Inkling token."
            );
            let b = t.battlefield(P1, "Grizzly Bears");
            cast_losing_target(t, n, b);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0);
        }),
        ("Second Breakfast", |t, n| {
            ruling!("Second Breakfast", "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve.");
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_losing_target(t, n, b);
            assert_eq!(ntok(t, P0), 0, "no Food");
        }),
        ("No Way Out", |t, n| {
            ruling!(
                "No Way Out",
                "\"Decayed\" means \"This creature can't block\""
            );
            cast_resolve(t, P0, n, &[pl(P1)]);
            let z = all_tokens(t, P0)[0];
            assert!(!t.g.can_block_at_all(z));
        }),
    ]);
}
