//! Structure-coverage tests (item `verified-gap-5`): spells that create creature, Food,
//! Lander or Treasure tokens as one of their modes or with damage, and Garruk Relentless's
//! Wolves — each alone keeping a round-trip card from being verified. Each case checks
//! every mode with decoys for its targets, the tokens' characteristics, what their
//! abilities do, and keywords that end with the turn.

use super::vg5_p1p1_common::*;
use super::vg5_spell_tokens::cast_for;
use mtg_engine::events::{Event, MoveCause};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

use Color::{Black, Blue, Green, Red, White};
use KeywordKind as K;

/// Asserts that P0 controls exactly `n` tokens: creatures with these characteristics.
fn made(t: &TestGame, n: usize, sub: &str, pt: (i32, i32), colors: &[Color]) -> Vec<ObjectId> {
    assert_tokens(t, P0, n, sub, Some(pt), colors, CardType::Creature)
}

/// Uses a Food: "{2}, {T}, Sacrifice this token: You gain 3 life."
fn eat(t: &mut TestGame, food: ObjectId) {
    let life = t.life(P0);
    assert!(act(t, P0, food, "gain 3 life", &[]).is_err(), "{{2}}");
    t.lands(P0, "Wastes", 2);
    act(t, P0, food, "gain 3 life", &[]).expect("Food");
    assert!(!t.on_battlefield(food) && untapped_lands(t, P0) == 0);
    t.resolve_all();
    assert_eq!(t.life(P0), life + 3);
}

#[test]
fn tokens_with_damage_or_costs() {
    cr!(
        "107.3a", "111.4", "111.10b", "111.10u", "115.1a", "118.12a", "120.3e", "120.10", "601.2f",
        "606.3", "608.2b", "608.2c", "701.6a", "701.8a", "702.172a"
    );
    cases(&[
        // "0: Create a 2/2 green Wolf creature token."
        ("Garruk Relentless // Garruk, the Veil-Cursed", |t, n| {
            let g = t.battlefield(P0, n);
            t.activate(P0, g, 1, &[]).expect("0");
            assert_eq!(all_tokens(t, P0).len(), 0, "not until it resolves");
            t.resolve_all();
            made(t, 1, "Wolf", (2, 2), &[Green]);
            assert_eq!(t.counters(g, "loyalty"), 3);
            assert_eq!(t.obj_now(g).chars.name, "Garruk Relentless");
            assert!(t.activate(P0, g, 1, &[]).is_err(), "once each turn");
            next_main(t, P0);
            t.activate(P0, g, 1, &[]).expect("another turn");
            t.resolve_all();
            made(t, 2, "Wolf", (2, 2), &[Green]);
            // "When Garruk has two or fewer loyalty counters on him, transform him."
            let giant = t.battlefield(P1, "Hill Giant");
            hit(t, giant, obj(g), 1);
            t.resolve_all();
            assert_eq!(t.counters(g, "loyalty"), 2);
            assert_eq!(t.obj_now(g).chars.name, "Garruk, the Veil-Cursed");
        }),
        // "Spree / + {3} — Create a 2/2 white Spirit creature token with flying. / + {1} —
        // Counter target spell unless its controller pays {2}."
        ("Phantom Interference", |t, n| {
            t.battlefield(P0, "Island");
            t.lands(P0, "Wastes", 2);
            let c = t.hand(P0, n);
            assert!(t.cast(P0, c).modes(&[0]).try_go().is_err(), "+ {{3}}");
            t.clear_answers();
            t.battlefield(P0, "Wastes");
            t.cast(P0, c).modes(&[0]).go();
            assert_eq!(untapped_lands(t, P0), 0);
            t.resolve_all();
            let s = made(t, 1, "Spirit", (2, 2), &[White]);
            works(t, s[0], &[K::Flying]);
            // P1's Shock at P0, with this many other lands: paid for, not paid for though
            // P1 could, and P1 can't.
            for (lands, pays, life) in [(2, true, 18), (2, false, 20), (1, true, 20)] {
                *t = TestGame::new(2);
                t.battlefield(P0, "Island");
                let c = t.hand(P0, n);
                let shock = pay(t, P1, "Shock");
                let shock = t.cast(P1, shock).target(P0).go();
                assert!(
                    t.cast(P0, c).modes(&[1]).target(shock).try_go().is_err(),
                    "+ {{1}}"
                );
                t.clear_answers();
                t.battlefield(P0, "Wastes");
                t.lands(P1, "Wastes", lands);
                t.answer_yes(P1, pays);
                t.cast(P0, c).modes(&[1]).target(shock).go();
                offers(t, &[obj(shock)], &[pl(P1)]);
                t.resolve_all();
                assert_eq!(t.life(P0), life, "{lands} lands, pays: {pays}");
                let left = if life == 18 { 0 } else { lands };
                assert_eq!(untapped_lands(t, P1), left);
                assert!(all_tokens(t, P0).is_empty(), "only the mode chosen");
            }
            // Both.
            *t = TestGame::new(2);
            t.battlefield(P0, "Island");
            t.lands(P0, "Wastes", 3);
            let c = t.hand(P0, n);
            let shock = pay(t, P1, "Shock");
            let shock = t.cast(P1, shock).target(P0).go();
            let r = t.cast(P0, c).modes(&[0, 1]).target(shock).try_go();
            assert!(r.is_err(), "+ {{3}} and + {{1}}");
            t.clear_answers();
            t.battlefield(P0, "Wastes");
            t.cast(P0, c).modes(&[0, 1]).target(shock).go();
            assert_eq!(untapped_lands(t, P0), 0);
            t.resolve_all();
            made(t, 1, "Spirit", (2, 2), &[White]);
            assert_eq!(t.life(P0), 20);
        }),
        // "Orbital Plunge deals 6 damage to target creature. If excess damage was dealt this
        // way, create a Lander token."
        ("Orbital Plunge", |t, n| {
            let b = board(t);
            // Toughness 8, undamaged; toughness 6; toughness 8 with 3 damage.
            let wall = t.battlefield(P1, "Wall of Stone");
            let exact = t.battlefield(P1, "Colossal Dreadmaw");
            cast_slots(t, n, &[&[obj(wall)]]);
            b.offered_creatures(t);
            assert_eq!(damage(t, wall), 6);
            assert_eq!(t.life(P1), 20);
            cast_slots(t, n, &[&[obj(exact)]]);
            assert!(!t.on_battlefield(exact));
            assert!(all_tokens(t, P0).is_empty(), "6 is no more than lethal");
            let hurt = t.battlefield(P1, "Wall of Stone");
            hit(t, b.mine, obj(hurt), 3);
            cast_slots(t, n, &[&[obj(hurt)]]);
            ruling!(
                "Orbital Plunge",
                "damage already marked on the creature is taken into account"
            );
            assert!(!t.on_battlefield(hurt));
            let l = assert_tokens(t, P0, 1, "Lander", None, &[], CardType::Artifact);
            cast_slots(t, n, &[&[obj(b.theirs)]]);
            assert_eq!(tokens(t, P0, "Lander").len(), 2);
            // "{2}, {T}, Sacrifice this token: Search your library for a basic land card, put
            // it onto the battlefield tapped, then shuffle."
            let basic = t.library_top(P0, "Forest");
            let nonbasic = t.library_top(P0, "Strip Mine");
            assert!(act(t, P0, l[0], "search", &[]).is_err(), "{{2}}");
            t.lands(P0, "Wastes", 2);
            t.clear_answers();
            t.answer_choose(P0, &[obj(basic)]);
            act(t, P0, l[0], "search", &[]).expect("Lander");
            assert!(!t.on_battlefield(l[0]));
            t.resolve_all();
            assert_eq!(last_offered(t), vec![obj(basic)]);
            assert!(t.on_battlefield(basic) && tapped(t, basic));
            assert!(is_in(t, nonbasic, Zone::Library(P0)) && shuffled(t, P0));
        }),
        // "Fell the Pheasant deals 5 damage to target creature with flying. Create a Food
        // token."
        ("Fell the Pheasant", |t, n| {
            let b = board(t);
            let mine = t.battlefield(P0, "Wind Drake");
            let flier = t.battlefield(P1, "Sphinx of Uthuun");
            let reach = t.battlefield(P1, "Giant Spider");
            cast_slots(t, n, &[&[obj(flier)]]);
            offers(t, &[obj(mine)], &[obj(reach), obj(b.theirs), pl(P1)]);
            assert_eq!(damage(t, flier), 5);
            assert_eq!((damage(t, reach), t.life(P1)), (0, 20));
            let f = assert_tokens(t, P0, 1, "Food", None, &[], CardType::Artifact);
            eat(t, f[0]);
            cast_losing_target(t, n, flier);
            ruling!("Fell the Pheasant", "You won't create any Food tokens.");
            assert!(all_tokens(t, P0).is_empty());
        }),
        // "Subterranean Tremors deals X damage to each creature without flying. If X is 4 or
        // more, destroy all artifacts. If X is 8 or more, create an 8/8 red Lizard creature
        // token."
        ("Subterranean Tremors", |t, n| {
            for x in [3, 4, 7, 8] {
                *t = TestGame::new(2);
                let mine = t.battlefield(P0, "Darksteel Colossus");
                let theirs = t.battlefield(P1, "Wall of Stone");
                let flier = t.battlefield(P1, "Shivan Dragon");
                let thopter = t.battlefield(P0, "Ornithopter");
                let rock = t.battlefield(P1, "Voltaic Key");
                let ench = t.battlefield(P1, "Propaganda");
                cast_x(t, n, x, &[]);
                assert_eq!(damage(t, mine), x as i32);
                if x < 8 {
                    assert_eq!(damage(t, theirs), x as i32);
                }
                assert_eq!(t.on_battlefield(theirs), x < 8);
                assert_eq!(damage(t, flier), 0, "a creature with flying");
                assert!(t.on_battlefield(flier) && t.on_battlefield(ench));
                assert_eq!((t.life(P0), t.life(P1)), (20, 20));
                assert_eq!(t.on_battlefield(rock), x < 4, "X = {x}");
                assert_eq!(t.on_battlefield(thopter), x < 4, "X = {x}");
                if x < 8 {
                    assert!(all_tokens(t, P0).is_empty(), "X = {x}");
                } else {
                    let l = made(t, 1, "Lizard", (8, 8), &[Red]);
                    assert_eq!(damage(t, l[0]), 0);
                }
            }
        }),
    ]);
}

#[test]
fn choose_damage_or_tokens() {
    cr!(
        "111.4", "115.1a", "115.4", "120.3c", "120.3e", "509.1b", "601.2b", "608.2h", "611.2a",
        "611.2c", "700.2a", "701.9a", "701.20a", "702.10b", "702.164c"
    );
    cases(&[
        // "Choose one — • Stingerquill Charm deals 3 damage to any target. • Target creature
        // gains first strike and deathtouch until end of turn. • Create a 2/2 colorless
        // Wizard Soldier creature token named Cadet. It gains haste until end of turn."
        ("Stingerquill Charm", |t, n| {
            let b = board(t);
            let big = t.battlefield(P1, "Colossal Dreadmaw");
            let kiora = t.battlefield(P1, "Kiora, Behemoth Beckoner");
            cast_modes(t, n, &[0], &[obj(big)]);
            offers(
                t,
                &[obj(b.mine), obj(kiora), pl(P0), pl(P1)],
                &[obj(b.rock), obj(b.dead)],
            );
            assert_eq!(damage(t, big), 3);
            cast_modes(t, n, &[0], &[pl(P1)]);
            assert_eq!(t.life(P1), 17);
            assert!(all_tokens(t, P0).is_empty() && !kw(t, big, K::FirstStrike));
            cast_modes(t, n, &[1], &[obj(b.mine)]);
            b.offered_creatures(t);
            assert_eq!(damage(t, b.mine), 0);
            until_eot(t, b.mine, b.other, &[K::FirstStrike, K::Deathtouch]);
            assert!(all_tokens(t, P0).is_empty());
            *t = TestGame::new(2);
            let b = board(t);
            cast_modes(t, n, &[2], &[]);
            let c = made(t, 1, "Wizard", (2, 2), &[]);
            assert!(t.obj_now(c[0]).chars.has_subtype("Soldier"));
            assert_eq!(t.obj_now(c[0]).chars.name, "Cadet");
            assert!(t.g.can_attack(c[0]), "haste");
            until_eot(t, c[0], b.mine, &[K::Haste]);
        }),
        // "Choose one — • Burn Down the House deals 5 damage to each creature and each
        // planeswalker. • Create three 1/1 red Devil creature tokens with "When this token
        // dies, it deals 1 damage to any target." They gain haste until end of turn."
        ("Burn Down the House", |t, n| {
            let b = board(t);
            let mine = t.battlefield(P0, "Colossal Dreadmaw");
            let theirs = t.battlefield(P1, "Colossal Dreadmaw");
            let kiora = t.battlefield(P0, "Kiora, Behemoth Beckoner");
            let jace = t.battlefield(P1, "Jace Beleren");
            cast_modes(t, n, &[0], &[]);
            assert_eq!((damage(t, mine), damage(t, theirs)), (5, 5));
            assert_eq!(t.counters(kiora, "loyalty"), 2);
            assert!(!t.on_battlefield(jace));
            assert!(!t.on_battlefield(b.mine) && t.on_battlefield(b.rock));
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
            assert!(all_tokens(t, P0).is_empty());
            *t = TestGame::new(2);
            let b = board(t);
            let big = t.battlefield(P1, "Colossal Dreadmaw");
            cast_modes(t, n, &[1], &[]);
            let d = made(t, 3, "Devil", (1, 1), &[Red]);
            assert_eq!(damage(t, b.mine) + damage(t, big), 0);
            for (c, to) in [(d[0], pl(P1)), (d[1], obj(big))] {
                assert!(t.g.can_attack(c), "haste");
                t.answer_targets(P0, &[to]);
                kill(t, c);
                offers(t, &[obj(b.mine), obj(big), pl(P0), pl(P1)], &[obj(b.rock)]);
            }
            assert_eq!((t.life(P1), damage(t, big)), (19, 1));
            until_eot(t, d[2], b.mine, &[K::Haste]);
        }),
        // "Choose one — • Artistic Process deals 6 damage to target creature. • Artistic
        // Process deals 2 damage to each creature you don't control. • Create a 3/3 blue and
        // red Elemental creature token with flying. It gains haste until end of turn."
        ("Artistic Process", |t, n| {
            let b = board(t);
            let wall = t.battlefield(P1, "Wall of Stone");
            let jace = t.battlefield(P1, "Jace Beleren");
            cast_modes(t, n, &[0], &[obj(wall)]);
            b.offered_creatures(t);
            assert_eq!((damage(t, wall), damage(t, b.theirs)), (6, 0));
            after_turn(t);
            next_main(t, P0);
            cast_modes(t, n, &[1], &[]);
            assert_eq!((damage(t, wall), damage(t, b.theirs)), (2, 2));
            assert_eq!((damage(t, b.mine), damage(t, b.other)), (0, 0));
            assert_eq!((t.life(P1), t.counters(jace, "loyalty")), (20, 3));
            assert!(all_tokens(t, P0).is_empty());
            cast_modes(t, n, &[2], &[]);
            assert_eq!(damage(t, wall), 2, "only the mode chosen");
            let e = made(t, 1, "Elemental", (3, 3), &[Blue, Red]);
            assert!(t.g.can_attack(e[0]), "haste");
            until_eot(t, e[0], b.mine, &[K::Haste]);
            works(t, e[0], &[K::Flying]); // not only this turn
        }),
        // "Choose one — • Mardu Charm deals 4 damage to target creature. • Create two 1/1
        // white Warrior creature tokens. They gain first strike until end of turn. • Target
        // opponent reveals their hand. You choose a noncreature, nonland card from it. That
        // player discards that card."
        ("Mardu Charm", |t, n| {
            let b = board(t);
            let big = t.battlefield(P1, "Colossal Dreadmaw");
            cast_modes(t, n, &[0], &[obj(big)]);
            b.offered_creatures(t);
            assert_eq!(damage(t, big), 4);
            let bolt = t.hand(P1, "Lightning Bolt");
            let key = t.hand(P1, "Voltaic Key");
            let bears = t.hand(P1, "Grizzly Bears");
            let myr = t.hand(P1, "Darksteel Myr");
            let land = t.hand(P1, "Forest");
            t.answer_choose(P0, &[obj(key)]);
            cast_modes(t, n, &[2], &[pl(P1)]);
            assert_eq!(offered(t), vec![pl(P1)], "target opponent");
            for c in [bolt, key, bears, myr, land] {
                assert!(revealed(t, c), "the whole hand is revealed");
            }
            // P0's choice (P1 then discards the card chosen).
            assert_eq!(p0_chose_among(t), vec![obj(bolt), obj(key)]);
            assert_eq!(choice_range(t), (1, 1), "a card, not \"you may\"");
            assert!(is_in(t, key, Zone::Graveyard(P1)));
            assert!(t
                .g
                .turn_events
                .iter()
                .any(|e| matches!(e, Event::Discarded { player, .. } if *player == P1)));
            assert_eq!(t.hand_size(P1), 4);
            assert!(all_tokens(t, P0).is_empty());
            cast_modes(t, n, &[1], &[]);
            let w = made(t, 2, "Warrior", (1, 1), &[White]);
            assert!(kw(t, w[1], K::FirstStrike));
            until_eot(t, w[0], b.mine, &[K::FirstStrike]);
            assert!(!kw(t, w[1], K::FirstStrike));
        }),
        // "Choose one — • Charge of the Mites deals damage equal to the number of creatures
        // you control to target creature or planeswalker. • Create two 1/1 colorless
        // Phyrexian Mite artifact creature tokens with toxic 1 and "This token can't
        // block.""
        ("Charge of the Mites", |t, n| {
            by_creatures_you_control(t, n);
            *t = TestGame::new(2);
            cast_modes(t, n, &[1], &[]);
            let m = made(t, 2, "Mite", (1, 1), &[]);
            for c in &m {
                assert!(t.obj_now(*c).is(CardType::Artifact));
                assert!(t.obj_now(*c).chars.has_subtype("Phyrexian"));
            }
            next_main(t, P0);
            t.attack(&[(m[0], pl(P1)), (m[1], pl(P1))], &[]);
            t.resolve_all();
            ruling!(
                "Charge of the Mites",
                "Toxic doesn't change the amount of combat damage a creature deals."
            );
            assert_eq!((t.life(P1), t.g.player(P1).poison()), (18, 2));
            // They're untapped, but can't block.
            let a = t.battlefield(P1, "Grizzly Bears");
            let blocker = t.battlefield(P0, "Wall of Stone");
            next_main(t, P1);
            for c in &m {
                t.g.untap(*c);
            }
            let ap = [(a, pl(P0))];
            declare(t, &ap);
            t.advance_to(P1, mtg_engine::turn::Step::DeclareAttackers);
            assert!(t.g.can_block(blocker, a));
            assert!(!t.g.can_block(m[0], a) && !t.g.can_block(m[1], a));
            block(t, P0, &[(m[0], a)]);
            t.advance_to(P1, mtg_engine::turn::Step::EndOfCombat);
            assert_eq!(t.life(P0), 18, "not blocked");
        }),
        // "Choose one — • Cabaretti Charm deals damage equal to the number of creatures you
        // control to target creature or planeswalker. • Creatures you control get +1/+1 and
        // gain trample until end of turn. • Create two 1/1 green and white Citizen creature
        // tokens."
        ("Cabaretti Charm", |t, n| {
            by_creatures_you_control(t, n);
            *t = TestGame::new(2);
            let b = board(t);
            let copter = t.battlefield(P0, "Smuggler's Copter");
            cast_modes(t, n, &[1], &[]);
            crewed_later(t, copter);
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((pt(t, b.mine), pt(t, b.other)), ((3, 3), (4, 4)));
            assert_eq!((pt(t, b.theirs), pt(t, late)), ((3, 3), (2, 2)));
            assert!(kw(t, b.other, K::Trample) && !kw(t, late, K::Trample));
            assert!(!kw(t, b.rock, K::Trample), "not a creature");
            assert!(all_tokens(t, P0).is_empty());
            until_eot(t, b.mine, b.theirs, &[K::Trample]);
            assert_eq!((pt(t, b.mine), pt(t, b.other)), ((2, 2), (3, 3)));
            cast_modes(t, n, &[2], &[]);
            made(t, 2, "Citizen", (1, 1), &[White, Green]);
            assert_eq!(pt(t, b.mine), (2, 2));
        }),
    ]);
}

/// The first mode of `n`: "~ deals damage equal to the number of creatures you control to
/// target creature or planeswalker."
fn by_creatures_you_control(t: &mut TestGame, n: &str) {
    let b = board(t);
    t.lands(P0, "Memnite", 2);
    let kiora = t.battlefield(P1, "Kiora, Behemoth Beckoner");
    let wall = t.battlefield(P1, "Wall of Stone");
    // P0 controls four creatures, P1 two.
    cast_modes(t, n, &[0], &[obj(wall)]);
    offers(
        t,
        &[obj(b.mine), obj(b.theirs), obj(kiora)],
        &b.not_creatures(),
    );
    assert_eq!((damage(t, wall), damage(t, b.theirs)), (4, 0));
    cast_modes(t, n, &[0], &[obj(kiora)]);
    assert_eq!(t.counters(kiora, "loyalty"), 7 - 4);
    assert!(all_tokens(t, P0).is_empty());
}

#[test]
fn choose_to_destroy_or_create_tokens() {
    cr!(
        "111.4", "111.10a", "111.10b", "115.1a", "115.6", "121.1", "601.2b", "611.2a", "615.1",
        "609.7a", "700.2a", "701.8a", "701.49a", "702.20b", "702.42a", "702.108a"
    );
    cases(&[
        // "Convoke / Choose one — • Create a 2/2 green and white Elf Knight creature token
        // with vigilance. • Destroy target artifact or enchantment."
        ("Sprouting Renewal", |t, n| {
            let b = board(t);
            let ench = t.battlefield(P1, "Propaganda");
            t.battlefield(P0, "Propaganda");
            cast_modes(t, n, &[1], &[obj(b.their_rock)]);
            offers(
                t,
                &[obj(b.rock), obj(ench)],
                &[obj(b.mine), obj(b.theirs), pl(P1)],
            );
            assert!(!t.on_battlefield(b.their_rock) && t.on_battlefield(ench));
            cast_modes(t, n, &[1], &[obj(ench)]);
            assert!(!t.on_battlefield(ench) && t.on_battlefield(b.rock));
            assert!(all_tokens(t, P0).is_empty());
            cast_modes(t, n, &[0], &[]);
            let e = made(t, 1, "Elf", (2, 2), &[White, Green]);
            assert!(t.obj_now(e[0]).chars.has_subtype("Knight"));
            next_main(t, P0);
            declared(t, &[e[0], b.mine]);
            assert!(!tapped(t, e[0]) && tapped(t, b.mine), "vigilance");
        }),
        // "Choose one — • Create a 5/5 green Beast creature token. • Create five 1/1 green
        // Insect creature tokens. / Entwine {G}{G}{G}"
        ("One Dozen Eyes", |t, n| {
            for (mode, sub, count, size) in [(0, "Beast", 1, (5, 5)), (1, "Insect", 5, (1, 1))] {
                *t = TestGame::new(2);
                let c = pay(t, P0, n);
                t.cast(P0, c).kicked(false).modes(&[mode]).go();
                assert_eq!(mode_range(t), (1, 1), "choose one");
                t.resolve_all();
                made(t, count, sub, size, &[Green]);
            }
            // Entwining it isn't offered with one mana less than {G}{G}{G}.
            *t = TestGame::new(2);
            let c = pay(t, P0, n);
            t.lands(P0, "Forest", 2);
            t.cast(P0, c).modes(&[0]).go();
            assert!(!extra_cost_offered(t), "{{G}}{{G}}{{G}}");
            t.resolve_all();
            assert_eq!(all_tokens(t, P0).len(), 1, "one mode only");
            *t = TestGame::new(2);
            let c = pay(t, P0, n);
            t.lands(P0, "Forest", 3);
            t.cast(P0, c).kicked(true).go();
            assert!(extra_cost_offered(t));
            assert_eq!(untapped_lands(t, P0), 0);
            t.resolve_all();
            assert_eq!(all_tokens(t, P0).len(), 6);
            let (b, i) = (tokens(t, P0, "Beast"), tokens(t, P0, "Insect"));
            assert_eq!((b.len(), i.len()), (1, 5));
            assert_eq!((t.pt(b[0]), t.pt(i[0])), ((5, 5), (1, 1)));
        }),
        // "Choose one — • Create two 1/1 white Monk creature tokens with prowess. • Up to
        // two target creatures you control each get +2/+2 until end of turn. • Destroy
        // target creature with power 4 or greater."
        ("Rally the Monastery", |t, n| {
            let b = board(t);
            let four = t.battlefield(P1, "Air Elemental");
            let mine4 = t.battlefield(P0, "Serra Angel");
            cast_modes(t, n, &[2], &[obj(four)]);
            offers(
                t,
                &[obj(mine4)],
                &[obj(b.mine), obj(b.other), obj(b.theirs), obj(b.rock)],
            );
            assert!(!t.on_battlefield(four) && t.on_battlefield(mine4));
            // Two, one and no creatures.
            for k in [2, 1, 0] {
                let c = pay(t, P0, n);
                let to = [obj(b.mine), obj(b.other)];
                t.cast(P0, c).modes(&[1]).targets(&to[..k]).go();
                t.resolve_all();
                let s = slots(t, 1);
                slot_offers(&s[0], &[obj(mine4)], &b.not_my_creatures());
                assert_eq!((s[0].1, s[0].2), (0, 2), "up to two");
                let want = [(2, 2), (3, 3)];
                for (i, c) in [b.mine, b.other].into_iter().enumerate() {
                    let up = if i < k { 2 } else { 0 };
                    assert_eq!(pt(t, c), (want[i].0 + up, want[i].1 + up));
                }
                assert_eq!(pt(t, mine4), (4, 4));
                after_turn(t);
                assert_eq!((pt(t, b.mine), pt(t, b.other)), ((2, 2), (3, 3)));
                next_main(t, P0);
            }
            assert!(all_tokens(t, P0).is_empty());
            cast_modes(t, n, &[0], &[]);
            let m = made(t, 2, "Monk", (1, 1), &[White]);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            assert_eq!(pt(t, m[0]), (1, 1), "a noncreature spell");
            cast_resolve(t, P1, "Shock", &[pl(P1)]);
            assert_eq!(pt(t, m[0]), (1, 1), "you cast");
            cast_resolve(t, P0, "Shock", &[pl(P1)]);
            assert_eq!((pt(t, m[0]), pt(t, m[1])), ((2, 2), (2, 2)), "prowess");
            after_turn(t);
            assert_eq!(pt(t, m[0]), (1, 1));
            // "This spell costs {2} less to cast if you've cast another spell this turn."
            *t = TestGame::new(2);
            cast_resolve(t, P0, "Ornithopter", &[]);
            next_main(t, P0);
            cast_resolve(t, P1, "Shock", &[pl(P0)]);
            let c = t.hand(P0, n);
            cast_for(t, c, CastMethod::Normal, "3W", &[]);
            made(t, 2, "Monk", (1, 1), &[White]);
            let c = t.hand(P0, n);
            cast_for(t, c, CastMethod::Normal, "1W", &[]);
            assert_eq!(tokens(t, P0, "Monk").len(), 4);
        }),
        // "Choose one — • Destroy target creature with flying. • Destroy target enchantment.
        // • Create a 2/2 black and green Elf creature token."
        ("Unforgiving Aim", |t, n| {
            flier_or_enchantment(t, n);
            cast_modes(t, n, &[2], &[]);
            made(t, 1, "Elf", (2, 2), &[Black, Green]);
        }),
        // "Choose one — • Destroy target creature with flying. • Destroy target enchantment.
        // • Draw a card. Create a Food token."
        ("Pawpatch Formation", |t, n| {
            flier_or_enchantment(t, n);
            assert_eq!(t.hand_size(P0), 0);
            cast_modes(t, n, &[2], &[]);
            assert_eq!(t.hand_size(P0), 1);
            let f = assert_tokens(t, P0, 1, "Food", None, &[], CardType::Artifact);
            eat(t, f[0]);
        }),
        // "Choose one — • Destroy target nonbasic land. • Create three 1/1 green Saproling
        // creature tokens. • Prevent all damage a source of your choice would deal this
        // turn."
        ("Rith's Charm", |t, n| {
            let b = board(t);
            let basic = t.battlefield(P1, "Forest");
            let land = t.battlefield(P1, "Strip Mine");
            let mine = t.battlefield(P0, "Strip Mine");
            cast_modes(t, n, &[0], &[obj(land)]);
            offers(t, &[obj(mine)], &[obj(basic), obj(b.theirs), obj(b.rock)]);
            assert!(!t.on_battlefield(land) && t.on_battlefield(basic));
            assert!(all_tokens(t, P0).is_empty());
            cast_modes(t, n, &[1], &[]);
            made(t, 3, "Saproling", (1, 1), &[Green]);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            let second = t.battlefield(P1, "Centaur Courser");
            t.answer_choose(P0, &[obj(b.theirs)]);
            cast_modes(t, n, &[2], &[]);
            let o = last_offered(t);
            assert!([b.theirs, second, b.mine, basic]
                .iter()
                .all(|c| o.contains(&obj(*c))));
            // All of its damage, to anything.
            for _ in 0..2 {
                hit(t, b.theirs, pl(P0), 3);
                hit(t, b.theirs, obj(ox), 1);
                hit(t, b.theirs, pl(P1), 1);
            }
            assert_eq!((t.life(P0), damage(t, ox), t.life(P1)), (20, 0, 20));
            hit(t, second, pl(P0), 3);
            assert_eq!(t.life(P0), 17, "another source");
            after_turn(t);
            hit(t, b.theirs, pl(P0), 3);
            assert_eq!(t.life(P0), 14, "this turn");
        }),
        // "Choose one — • Smash It — Destroy target artifact. • Lift the Curse — Destroy
        // target enchantment. • Steal Its Eyes — Create a Treasure token and venture into the
        // dungeon."
        ("You Find a Cursed Idol", |t, n| {
            let b = board(t);
            let e = t.battlefield(P1, "Propaganda");
            let mine = t.battlefield(P0, "Propaganda");
            let mine_dungeon = (*card("Lost Mine of Phandelver")).clone();
            t.custom(P0, mine_dungeon, Zone::Outside(P0));
            cast_modes(t, n, &[0], &[obj(b.their_rock)]);
            offers(t, &[obj(b.rock)], &[obj(e), obj(b.theirs)]);
            assert!(!t.on_battlefield(b.their_rock) && t.on_battlefield(b.rock));
            cast_modes(t, n, &[1], &[obj(e)]);
            offers(t, &[obj(mine)], &[obj(b.rock), obj(b.theirs)]);
            assert!(!t.on_battlefield(e) && t.on_battlefield(mine));
            assert!(all_tokens(t, P0).is_empty());
            assert!(dungeons::marker(&t.g, P0).is_none());
            assert_eq!(scries(t).len(), 0);
            cast_modes(t, n, &[2], &[]);
            assert_tokens(t, P0, 1, "Treasure", None, &[], CardType::Artifact);
            let (d, room) = dungeons::marker(&t.g, P0).expect("in a dungeon");
            assert_eq!(t.obj_now(d).chars.name, "Lost Mine of Phandelver");
            ruling!(
                "You Find a Cursed Idol",
                "Moving into a dungeon room will cause its room ability to trigger."
            );
            assert_eq!((room, scries(t)), (0, vec![1]), "Cave Entrance: Scry 1");
            cast_modes(t, n, &[2], &[]);
            let (_, room) = dungeons::marker(&t.g, P0).expect("in a dungeon");
            assert!(room == 1 || room == 2, "the next room");
            // The Treasure pays for a spell of any color.
            let before = tokens(t, P0, "Treasure").len();
            let shock = t.hand(P0, "Shock");
            assert_eq!(untapped_lands(t, P0), 0);
            t.cast(P0, shock).target(P1).go();
            assert_eq!(tokens(t, P0, "Treasure").len(), before - 1);
            t.resolve_all();
            assert_eq!(t.life(P1), 18);
        }),
    ]);
}

/// The first two modes of `n`: "Destroy target creature with flying" and "Destroy target
/// enchantment".
fn flier_or_enchantment(t: &mut TestGame, n: &str) {
    let b = board(t);
    let flier = t.battlefield(P1, "Air Elemental");
    let mine = t.battlefield(P0, "Wind Drake");
    let reach = t.battlefield(P1, "Giant Spider");
    let e = t.battlefield(P1, "Propaganda");
    let my_e = t.battlefield(P0, "Propaganda");
    cast_modes(t, n, &[0], &[obj(flier)]);
    offers(t, &[obj(mine)], &[obj(reach), obj(b.theirs), obj(e)]);
    assert!(!t.on_battlefield(flier) && t.on_battlefield(mine) && t.on_battlefield(e));
    cast_modes(t, n, &[1], &[obj(e)]);
    offers(t, &[obj(my_e)], &[obj(mine), obj(b.rock), obj(b.theirs)]);
    assert!(!t.on_battlefield(e) && t.on_battlefield(my_e) && t.on_battlefield(mine));
    assert!(all_tokens(t, P0).is_empty() && t.hand_size(P0) == 0);
}

#[test]
fn choose_one_or_both() {
    cr!(
        "111.4", "115.1a", "601.2b", "601.2c", "611.2a", "700.2a", "702.11b", "702.12b", "702.42a",
        "702.42b", "702.122a", "702.171a", "702.194a", "702.194b"
    );
    cases(&[
        // "Choose one — • Target permanent you control gains hexproof and indestructible
        // until end of turn. • Create a 1/1 colorless Pilot creature token with "This token
        // saddles Mounts and crews Vehicles as though its power were 2 greater.""
        ("Defend the Rider", |t, n| {
            let b = board(t);
            cast_modes(t, n, &[0], &[obj(b.rock)]);
            offers(
                t,
                &[obj(b.mine), obj(b.other)],
                &[obj(b.theirs), obj(b.their_rock), obj(b.dead), pl(P0)],
            );
            assert!(kw(t, b.rock, K::Hexproof) && kw(t, b.rock, K::Indestructible));
            kill(t, b.rock);
            assert!(t.on_battlefield(b.rock));
            cast_modes(t, n, &[0], &[obj(b.mine)]);
            until_eot(t, b.mine, b.other, &[K::Hexproof, K::Indestructible]);
            assert!(all_tokens(t, P0).is_empty());
            *t = TestGame::new(2);
            cast_modes(t, n, &[1], &[]);
            let p = made(t, 1, "Pilot", (1, 1), &[])[0];
            let elves = t.battlefield(P0, "Llanowar Elves");
            // Saddle 3 and crew 3: a 1/1 can't, the Pilot can.
            let mount = t.battlefield(P0, "Giant Beaver");
            let ship = t.battlefield(P0, "Skysovereign, Consul Flagship");
            for (what, word) in [(mount, "saddle"), (ship, "crew")] {
                if what == ship {
                    t.g.tap(mount);
                }
                t.g.tap(p);
                t.answer_choose(P0, &[obj(elves)]);
                assert!(act(t, P0, what, word, &[]).is_err(), "{word} 3");
                t.clear_answers();
                t.g.untap(p);
                t.answer_choose(P0, &[obj(p)]);
                act(t, P0, what, word, &[]).expect(word);
                assert!(tapped(t, p) && !tapped(t, elves));
                t.resolve_all();
            }
            assert!(is_a(t, ship, CardType::Creature));
            assert!(mtg_engine::kw::saddle::is_saddled(&t.g, mount));
        }),
        // "Choose one — • Target player creates a 2/2 black Zombie creature token. • Return
        // target creature card from your graveyard to your hand. / Entwine {2}"
        ("Gravedig", |t, n| {
            for (entwine, modes) in [(false, 0), (false, 1), (true, 2)] {
                *t = TestGame::new(2);
                let b = board(t);
                let spell = t.graveyard(P0, "Lightning Bolt");
                let c = pay(t, P0, n);
                t.lands(P0, "Wastes", 2);
                if modes != 1 {
                    t.answer_targets(P0, &[pl(P1)]);
                }
                if modes != 0 {
                    t.answer_targets(P0, &[obj(b.dead)]);
                }
                let k = t.cast(P0, c).kicked(entwine);
                if entwine {
                    k.go();
                } else {
                    k.modes(&[modes]).go();
                    assert_eq!(mode_range(t), (1, 1), "choose one");
                }
                assert!(extra_cost_offered(t));
                assert_eq!(untapped_lands(t, P0), if entwine { 0 } else { 2 });
                t.resolve_all();
                let s = slots(t, if entwine { 2 } else { 1 });
                if modes != 1 {
                    slot_offers(&s[0], &[pl(P0), pl(P1)], &[obj(b.mine)]);
                    assert_tokens(
                        t,
                        P1,
                        1,
                        "Zombie",
                        Some((2, 2)),
                        &[Black],
                        CardType::Creature,
                    );
                } else {
                    assert!(all_tokens(t, P1).is_empty());
                }
                if modes != 0 {
                    slot_offers(
                        s.last().unwrap(),
                        &[obj(b.dead)],
                        &[obj(b.their_dead), obj(spell), obj(b.mine)],
                    );
                }
                assert_eq!(is_in(t, b.dead, Zone::Hand(P0)), modes != 0);
                assert!(all_tokens(t, P0).is_empty());
            }
            // Entwining it isn't offered with one mana less than {2}.
            *t = TestGame::new(2);
            let b = board(t);
            let c = pay(t, P0, n);
            t.battlefield(P0, "Wastes");
            t.cast(P0, c).modes(&[0]).target(P1).go();
            assert!(!extra_cost_offered(t), "{{2}} more");
            t.resolve_all();
            assert_eq!(all_tokens(t, P1).len(), 1);
            assert!(!is_in(t, b.dead, Zone::Hand(P0)), "one mode only");
        }),
        // "Teamwork 4 / Choose one. If this spell was cast using teamwork, choose both
        // instead. • Target player creates a 6/5 blue Leviathan creature token with
        // hexproof. • Return one or two target nonland permanents to their owners' hands."
        ("Atlantis Attacks", |t, n| {
            let b = board(t);
            let land = t.battlefield(P1, "Forest");
            let stolen = t.battlefield(P0, "Craw Wurm");
            let mc = t.battlefield(P1, "Mind Control");
            t.g.attach(mc, obj(stolen));
            let c = pay(t, P0, n);
            t.cast(P0, c)
                .kicked(false)
                .modes(&[1])
                .targets(&[obj(b.theirs), obj(stolen)])
                .go();
            assert!(!tapped(t, b.mine) && !tapped(t, b.other), "no teamwork");
            assert_eq!(mode_range(t), (1, 1), "choose one");
            t.resolve_all();
            let s = slots(t, 1);
            slot_offers(
                &s[0],
                &[obj(b.mine), obj(b.rock), obj(b.their_rock), obj(mc)],
                &[obj(land), obj(b.dead), pl(P1)],
            );
            assert_eq!((s[0].1, s[0].2), (1, 2), "one or two");
            assert!(is_in(t, b.theirs, Zone::Hand(P1)));
            assert!(is_in(t, stolen, Zone::Hand(P0)), "its owner's hand");
            assert!(t.on_battlefield(b.mine) && t.on_battlefield(b.their_rock));
            assert!(all_tokens(t, P0).is_empty() && all_tokens(t, P1).is_empty());
            let c = pay(t, P0, n);
            t.cast(P0, c).kicked(false).modes(&[0]).target(P0).go();
            t.resolve_all();
            offers(t, &[pl(P1)], &[obj(b.mine)]);
            let l = made(t, 1, "Leviathan", (6, 5), &[Blue])[0];
            assert!(!p1_can_target(t, l) && p1_can_target(t, b.mine), "hexproof");
            assert!(t.on_battlefield(b.their_rock));
            // Teamwork: both.
            *t = TestGame::new(2);
            let b = board(t);
            let c = pay(t, P0, n);
            t.cast(P0, c)
                .kicked(true)
                .modes(&[0, 1])
                .target(P1)
                .targets(&[obj(b.their_rock)])
                .go();
            assert!(tapped(t, b.mine) && tapped(t, b.other), "total power 4");
            assert_eq!(mode_range(t), (2, 2), "choose both instead");
            assert!(!tapped(t, b.theirs));
            t.resolve_all();
            assert_tokens(
                t,
                P1,
                1,
                "Leviathan",
                Some((6, 5)),
                &[Blue],
                CardType::Creature,
            );
            assert!(is_in(t, b.their_rock, Zone::Hand(P1)));
            assert!(t.on_battlefield(b.theirs) && t.on_battlefield(b.rock));
        }),
    ]);
}
