//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger as a spell is
//! cast or targets something, a creature attacks or is exerted, or a permanent enters, dies,
//! becomes tapped or is turned face up, and that draw cards; each alone keeping a round-trip
//! card from being verified.

use super::vg6b_common::*;

/// P0 casts `name` at `targets`; exactly `n` abilities trigger, and they resolve before the
/// spell does (it's still on the stack): the change they make.
#[track_caller]
fn cast_and(t: &mut TestGame, name: &str, targets: &[Entity], n: usize) -> Vec<[i32; 4]> {
    cast_n(t, P0, name, targets, n);
    let old = have_now(t);
    down_to(t, 1);
    let d = change(t, &old);
    t.resolve_all();
    d
}

/// As `cast_and`, with a card P1 owns (see `theirs`), and the abilities resolve while P1
/// controls the spell and their source, `src`: "you" is P0 all the same.
#[track_caller]
fn cast_and_lent(
    t: &mut TestGame,
    src: ObjectId,
    name: &str,
    targets: &[Entity],
    n: usize,
) -> Vec<[i32; 4]> {
    cast_theirs(t, name, targets, n);
    let d = doing(t, |t| down_to_lent(t, src, 1));
    t.resolve_all();
    d
}

/// What resolving everything on the stack changes, while P1 controls `src` (see
/// `resolve_lent`).
fn outcome_lent(t: &mut TestGame, src: ObjectId) -> Vec<[i32; 4]> {
    doing(t, |t| resolve_lent(t, src))
}

/// Other creatures P0 controls attack P1 (whose life total is set so that they survive), and
/// nothing triggers: a legendary black and red one, a colorless one with a +1/+1 counter, and
/// one that stays untapped.
#[track_caller]
fn others_attack(t: &mut TestGame) {
    jump(t, P0);
    set_life(t, P1, 90);
    let v = ["Barktooth Warbeard", "Memnite", "Alpine Watchdog"].map(|c| t.battlefield(P0, c));
    put(t, v[1], "+1/+1", 1);
    attack_n(t, &v, 0);
}

/// As `stray`, but untapped.
fn awake(t: &mut TestGame, name: &str) -> ObjectId {
    let id = stray(t, name);
    untap(t, id);
    id
}

#[test]
fn a_spell_is_cast_mana_is_spent_or_a_crime_is_committed() {
    cr!("601.2i", "603.2", "121.1");
    cases(&[
        // "Whenever you cast an Equipment spell or a spell that targets a creature you control, draw
        // a card. This ability triggers only once each turn."
        ("Danitha, Sword of Hope", |t, n| {
            cr!("115.1", "205.3g");
            let d = borrow(t, n);
            let mine = stray(t, "Hill Giant");
            let wurm = t.battlefield(P0, "Craw Wurm");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Hill Giant");
            casts(t, P0, "Memnite", &[], 0);
            casts(t, P0, "Mind Stone", &[], 0);
            casts(t, P0, "Shock", &[obj(theirs)], 0);
            casts(t, P0, "Shock", &[pl(P0)], 0);
            casts(t, P0, "Naturalize", &[obj(ring)], 0);
            p1_casts(t, "Bonesplitter", &[], 0);
            casts(t, P1, "Shock", &[obj(mine)], 0);
            assert_eq!(cast_and(t, "Bonesplitter", &[], 1), [D1, NO]);
            casts(t, P0, "Holy Strength", &[obj(mine)], 0);
            next_main(t, P1);
            assert_eq!(cast_and(t, "Shock", &[obj(wurm)], 1), [D1, NO]);
            t.battlefield(P0, "Vedalken Orrery");
            casts(t, P0, "Bonesplitter", &[], 0);
            // P1's cards: a red Equipment; a black and red instant.
            next_main(t, P0);
            assert_eq!(
                cast_and_lent(t, d, "Hexplate Wallbreaker", &[], 1),
                [D1, NO]
            );
            next_main(t, P1);
            assert_eq!(cast_and_lent(t, d, "Terminate", &[obj(mine)], 1), [D1, NO]);
            // Danitha is a creature P0 controls too.
            next_main(t, P0);
            let aura = "Holy Strength";
            assert_eq!(cast_and(t, aura, &[obj(d)], 1), [D1, NO]);
            unasked(t);
        }),
        // "Whenever you cast an instant or sorcery spell with mana value 3 or greater, roll a d20.
        // 1-9 | Each player draws a card. 10-19 | You draw a card. 20 | Copy that spell. You may
        // choose new targets for the copy."
        ("Mathise, Surge Channeler", |t, n| {
            cr!("706.2", "706.3a", "707.10c", "202.3");
            let m = borrow(t, n);
            casts(t, P0, "Shock", &[pl(P0)], 0);
            let ring = t.battlefield(P0, "Sol Ring");
            casts(t, P0, "Shatter", &[obj(ring)], 0);
            casts(t, P0, "Hill Giant", &[], 0);
            p1_casts(t, "Divination", &[], 0);
            for (roll, d) in [(1, [D1, D1]), (9, [D1, D1])] {
                t.g.dice.loaded.push_back(roll);
                assert_eq!(cast_and(t, "Divination", &[], 1), d, "{roll}");
            }
            // (A colorless one.)
            t.g.dice.loaded.push_back(19);
            let ghost = "Ghostfire";
            assert_eq!(cast_and(t, ghost, &[pl(P1)], 1), [D1, NO]);
            t.g.dice.loaded.push_back(10);
            assert_eq!(cast_and_lent(t, m, "Divination", &[], 1), [D1, NO]);
            // An instant with mana value 4, in an opponent's turn.
            jump(t, P1);
            t.g.dice.loaded.push_back(15);
            assert_eq!(cast_and_lent(t, m, "Inspiration", &[pl(P1)], 1), [D1, NO]);
            for new in [true, false] {
                let old = have_now(t);
                cast_n(t, P0, "Inspiration", &[pl(P0)], 1);
                t.g.dice.loaded.push_back(20);
                may(t, new);
                t.answer_targets(P0, &[pl(P1)]);
                give(t, m, P1);
                t.resolve();
                give(t, m, P0);
                t.clear_answers();
                stacked(t, 2, "the spell and its copy");
                assert_eq!(change(t, &old), [NO, NO]);
                assert_eq!(whose(t, *t.g.stack.last().unwrap()), P0);
                t.resolve();
                let two = [0, 2, -2, 0];
                assert_eq!(change(t, &old), if new { [NO, two] } else { [two, NO] });
                t.resolve_all();
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
            assert_eq!(die_rolls(t), [(P0, 20); 7]);
        }),
        // "Whenever you cast your first spell during each opponent's turn, draw three cards, then put
        // two cards from your hand on top of your library in any order."
        ("Gustha Ebbasdotter", |_, n| {
            cr!("603.2", "608.2c", "401.4");
            let t = &mut TestGame::new(3);
            let g = borrow(t, n);
            t.hand(P1, "Forest");
            casts(t, P0, "Shock", &[pl(P1)], 0);
            for (p, order) in [(P1, [0, 1]), (P2, [1, 0])] {
                next_main(t, p);
                casts(t, p, "Shock", &[pl(P1)], 0);
                for c in hand_now(t, P0) {
                    vanish(t, c);
                }
                let kept = t.hand(P0, "Forest");
                let [c, b, a] = ["Shock", "Memnite", "Swamp"].map(|c| t.library_top(P0, c));
                t.answer_choose_moved(P0, &[obj(kept), obj(b)]);
                t.answer(P0, DecisionKind::Order, Answer::Indices(order.to_vec()));
                let d = if p == P1 {
                    cast_and(t, "Shock", &[pl(P1)], 1)
                } else {
                    cast_and_lent(t, g, "Shock", &[pl(P1)], 1)
                };
                assert_eq!(d, [[0, 1, -1, 0], NO, NO]);
                assert_eq!((last_offered(t).len(), choice_bounds(t)), (4, (2, 2)));
                assert_eq!(last_asked(t), P0);
                assert_eq!([a, c].map(|x| t.zone(x)), [HAND, HAND]);
                // The order P0 chose: the last one put there is on top.
                let ordered = t.offered().into_iter().rev().find_map(|(p, d)| match d {
                    Decision::Order { items, .. } => Some((p, items)),
                    _ => None,
                });
                let (who, items) = ordered.expect("an order");
                assert_eq!((who, items.len()), (P0, 2));
                let lib = &t.player(P0).library;
                let top = [lib[lib.len() - 2], lib[lib.len() - 1]];
                let names = top.map(|x| t.obj(x).chars.name.to_string());
                for (name, i) in names.iter().zip(order) {
                    assert!(items[i].starts_with(name.as_str()), "{items:?}, {names:?}");
                }
                assert!(["Forest", "Memnite"]
                    .iter()
                    .all(|x| names.iter().any(|y| y == x)));
                casts(t, P0, "Shock", &[pl(P1)], 0);
            }
            unasked(t);
        }),
        // "Whenever you commit a crime, you may draw a card. If you do, discard a card. This ability
        // triggers only once each turn."
        ("Duelist of the Mind", |_, n| {
            cr!("700.13", "608.2c");
            ruling!(
                "Duelist of the Mind",
                "that targets at least one opponent, at least one permanent, spell, or ability an opponent controls, and/or at least one card in an opponent’s graveyard."
            );
            let t = &mut TestGame::new(3);
            let d = borrow(t, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let [g0, g1] = [P0, P1].map(|p| t.graveyard(p, "Memnite"));
            t.hand(P1, "Forest");
            casts(t, P0, "Shock", &[obj(mine)], 0);
            casts(t, P0, "Shock", &[pl(P0)], 0);
            casts(t, P0, "Cremate", &[obj(g0)], 0);
            casts(t, P1, "Shock", &[obj(mine)], 0);
            casts(t, P1, "Shock", &[pl(P2)], 0);
            assert_eq!(asked_yes(t, P0), 0);
            // An opponent; their permanent; a card in their graveyard; their spell.
            let loot = |t: &mut TestGame, name: &str, at: Entity, lent: bool| {
                let c = t.hand(P0, "Shock");
                may(t, true);
                t.answer_choose(P0, &[obj(c)]);
                let did = if lent {
                    cast_and_lent(t, d, name, &[at], 1)
                } else {
                    cast_and(t, name, &[at], 1)
                };
                assert_eq!(did, [LOOT, NO, NO]);
                assert_eq!((t.zone(c), choice_bounds(t)), (GY, (1, 1)));
                assert!(last_offered(t).len() > 1);
            };
            loot(t, "Shock", pl(P2), false);
            casts(t, P0, "Shock", &[pl(P2)], 0);
            next_main(t, P1);
            loot(t, "Shock", obj(theirs), true);
            next_main(t, P2);
            loot(t, "Cremate", obj(g1), false);
            next_main(t, P0);
            let s = cast_n(t, P1, "Reach Through Mists", &[], 0);
            may(t, false);
            cast_n(t, P0, "Counterspell", &[obj(s)], 1);
            let old = have_now(t);
            t.resolve();
            assert_eq!(change(t, &old), [NO, NO, NO]);
            t.resolve_all();
            casts(t, P0, "Shock", &[pl(P2)], 0);
            assert!(t.on_battlefield(d));
            assert_eq!([P0, P1, P2].map(|p| asked_yes(t, p)), [4, 0, 0]);
        }),
        // "Whenever you expend 4, you may discard your hand. If you do, draw two cards."
        ("Byway Barterer", |t, n| {
            cr!("700.14", "608.2c");
            ruling!(
                "Byway Barterer",
                "Abilities that trigger whenever you “expend N” only trigger when you reach that specific amount of mana spent on casting spells that turn."
            );
            ruling!(
                "Byway Barterer",
                "You may choose to discard your hand even if your hand contains zero cards."
            );
            ruling!(
                "Byway Barterer",
                "will see mana you spent to cast spells the turn it enters, including mana you spent before it entered."
            );
            ruling!(
                "Byway Barterer",
                "expend counts only the mana you actually spent."
            );
            // Cast for three mana: the next one is the fourth.
            let b = cast_theirs(t, n, &[], 0);
            t.resolve_all();
            let b = t.g.current(b);
            assert!(t.on_battlefield(b) && whose(t, b) == P0);
            t.hand(P1, "Forest");
            casts(t, P1, "Opportunity", &[pl(P1)], 0);
            for c in ["Memnite", "Forest", "Swamp"] {
                t.hand(P0, c);
            }
            may(t, true);
            assert_eq!(cast_and(t, "Shock", &[pl(P1)], 1), [[0, -1, -2, 3], NO]);
            casts(t, P0, "Opportunity", &[pl(P1)], 0);
            next_main(t, P1);
            t.hand(P0, "Memnite");
            may(t, true);
            assert_eq!(
                cast_and_lent(t, b, "Opportunity", &[pl(P1)], 1),
                [[0, -1, -2, 3], NO]
            );
            next_main(t, P0);
            may(t, false);
            assert_eq!(cast_and(t, "Inspiration", &[pl(P1)], 1), [NO, NO]);
            next_main(t, P1);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            may(t, true);
            assert_eq!(
                cast_and(t, "Inspiration", &[pl(P1)], 1),
                [[0, 2, -2, 0], NO]
            );
            // "Instant and sorcery spells you cast cost {1} less to cast.": three mana, then
            // the fourth.
            next_main(t, P0);
            let e = t.battlefield(P0, "Goblin Electromancer");
            casts(t, P0, "Inspiration", &[pl(P1)], 0);
            may(t, false);
            casts(t, P0, "Shock", &[pl(P1)], 1);
            vanish(t, e);
            // "Spells cost {1} more to cast.": two mana each.
            next_main(t, P1);
            t.battlefield(P1, "Sphere of Resistance");
            for k in [0, 1] {
                t.lands(P0, "Wastes", 1);
                may(t, false);
                casts(t, P0, "Shock", &[pl(P1)], k);
                t.clear_answers();
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [6, 0]);
        }),
        // "Whenever you play a land or cast a spell, draw a card if you have no cards in hand.
        // Otherwise, discard a card."
        ("Flubs, the Fool", |t, n| {
            cr!("116.2a", "608.2c", "701.9b");
            let f = borrow(t, n);
            t.hand(P1, "Shock");
            p1_casts(t, "Memnite", &[], 0);
            let land = |t: &mut TestGame, p, k| {
                let c = t.hand(p, "Forest");
                t.play_land(p, c).expect("a land drop");
                stacked(t, k, "a land was played");
                outcome(t)
            };
            assert_eq!(land(t, P0, 1), [D1, NO]);
            enters(t, P0, "Forest", 0);
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            let drop = [0, -1, 0, 1];
            t.answer_choose(P0, &[obj(b)]);
            assert_eq!(land(t, P0, 1), [drop, NO]);
            assert_eq!((t.zone(b), choice_bounds(t)), (GY, (1, 1)));
            t.answer_choose(P0, &[obj(a)]);
            assert_eq!(cast_and(t, "Shock", &[pl(P1)], 1), [drop, NO]);
            assert_eq!(t.zone(a), GY);
            assert_eq!(cast_and(t, "Memnite", &[], 1), [drop, NO]);
            // In P1's turn, without a card in hand, then with one.
            jump(t, P1);
            assert_eq!(cast_and(t, "Shock", &[pl(P1)], 1), [D1, NO]);
            assert_eq!(cast_and(t, "Shock", &[pl(P1)], 1), [drop, NO]);
            assert_eq!(land(t, P1, 0), [NO, NO]);
            // P1's cards: a green land, an instant; then a land that enters tapped.
            next_main(t, P0);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            let c = theirs(t, "Dryad Arbor");
            t.play_land(P0, c).expect("a land drop");
            stacked(t, 1, "a land was played");
            let arbor = t.g.current(c);
            let d = doing(t, |t| resolve_all_lent(t, &[f, arbor]));
            assert_eq!(d, [D1, NO]);
            assert_eq!(cast_and_lent(t, f, "Shock", &[pl(P1)], 1), [drop, NO]);
            let c = t.hand(P0, "Contaminated Aquifer");
            t.play_land(P0, c).expect("another land drop");
            assert!(tapped(t, c));
            stacked(t, 1, "a land was played");
            assert_eq!(outcome(t), [D1, NO]);
            unasked(t);
        }),
    ]);
}

#[test]
fn something_becomes_a_target_or_tapped_or_gets_counters_or_is_sacrificed() {
    cr!("603.2", "121.1");
    cases(&[
        // "Whenever you or a permanent you control becomes the target of a spell or ability an
        // opponent controls, you may draw a card."
        ("Leovold, Emissary of Trest", |t, n| {
            cr!("115.1", "603.2e");
            ruling!(
                "Leovold, Emissary of Trest",
                "If you and a permanent you control each become the target of the same spell or ability an opponent controls, Leovold’s ability will trigger twice."
            );
            let l = borrow(t, n);
            let giant = stray(t, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let foe = t.battlefield(P1, "Hill Giant");
            let tim = t.battlefield(P1, "Prodigal Sorcerer");
            casts(t, P1, "Shock", &[obj(foe)], 0);
            casts(t, P1, "Shock", &[pl(P1)], 0);
            casts(t, P0, "Shock", &[pl(P0)], 0);
            casts(t, P0, "Holy Strength", &[obj(giant)], 0);
            let c = cast_n(t, P0, "Memnite", &[], 0);
            cast_n(t, P1, "Counterspell", &[obj(c)], 0);
            t.resolve_all();
            let g = t.graveyard(P0, "Memnite");
            casts(t, P1, "Cremate", &[obj(g)], 0);
            assert_eq!(asked_yes(t, P0), 0);
            // You; a permanent; for an ability. (P1 controls Leovold as the first resolves: P0,
            // an opponent of theirs then, may draw one card this turn. P1 controls the ring as
            // the last does.)
            for (yes, at, name) in [
                (true, pl(P0), "Shock"),
                (false, obj(giant), "Shock"),
                (true, obj(ring), "Naturalize"),
            ] {
                may(t, yes);
                cast_n(t, P1, name, &[at], 1);
                let old = have_now(t);
                if at == pl(P0) {
                    give(t, l, P1);
                }
                if at == obj(ring) {
                    hand_over(t, ring, P1);
                }
                t.resolve();
                hand_over(t, ring, P0);
                give(t, l, P0);
                assert_eq!(change(t, &old), [if yes { D1 } else { NO }, NO]);
                t.resolve_all();
            }
            act(t, P1, tim, "deals 1 damage", &[obj(l)]).unwrap();
            stacked(t, 2, "an opponent's ability");
            may(t, true);
            assert_eq!(outcome(t), [D1, NO]);
            // Both at once, in another turn.
            next_main(t, P1);
            cast_n(t, P1, "Arc Trail", &[pl(P0), obj(giant)], 2);
            [true, true].iter().for_each(|y| may(t, *y));
            let old = have_now(t);
            down_to(t, 1);
            assert_eq!(change(t, &old), [[0, 2, -2, 0], NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [6, 0]);
        }),
        // "Whenever this creature becomes the target of a spell or ability you control for the first
        // time each turn, you may discard a card. If you do, draw a card."
        ("Whiskerquill Scribe", |t, n| {
            cr!("115.1", "603.2e", "608.2c");
            ruling!(
                "Whiskerquill Scribe",
                "Valiant abilities will resolve before the spell or ability that caused them to trigger."
            );
            ruling!(
                "Whiskerquill Scribe",
                "If you create a copy of a spell on the stack and target a creature you control with a valiant ability, that ability will trigger"
            );
            ruling!(
                "Whiskerquill Scribe",
                "has one or more of its targets changed to a creature you control with a valiant ability, that ability will trigger"
            );
            let s = borrow(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let wolf = t.battlefield(P0, "Wyluli Wolf");
            let theirs = t.battlefield(P1, n);
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            casts(t, P1, "Battlegrowth", &[obj(s)], 0);
            casts(t, P0, "Holy Strength", &[obj(bears)], 0);
            casts(t, P0, "Holy Strength", &[obj(theirs)], 0);
            may(t, true);
            t.answer_choose(P0, &[obj(b)]);
            assert_eq!(cast_and(t, "Holy Strength", &[obj(s)], 1), [LOOT, NO]);
            assert_eq!((t.zone(b), choice_bounds(t)), (GY, (1, 1)));
            assert!(last_offered(t).contains(&obj(a)) && last_offered(t).len() == 2);
            casts(t, P0, "Holy Strength", &[obj(s)], 0);
            // An ability, in P1's turn.
            next_main(t, P1);
            may(t, true);
            t.answer_choose(P0, &[obj(a)]);
            act(t, P0, wolf, "gets +1/+1", &[obj(s)]).unwrap();
            stacked(t, 2, "an ability");
            assert_eq!(outcome_lent(t, s), [LOOT, NO]);
            assert_eq!(t.zone(a), GY);
            casts(t, P0, "Battlegrowth", &[obj(s)], 0);
            next_main(t, P0);
            may(t, false);
            assert_eq!(cast_and(t, "Battlegrowth", &[obj(s)], 1), [NO, NO]);
            assert_eq!(asked_yes(t, P0), 3);
            // The copy of a spell gets a new target; a spell's target is changed.
            for (name, k) in [("Twincast", 3), ("Redirect", 2)] {
                next_main(t, P1);
                let spell = cast_n(t, P0, "Battlegrowth", &[obj(bears)], 0);
                cast_n(t, P0, name, &[obj(spell)], 0);
                may(t, true);
                t.answer_targets(P0, &[obj(s)]);
                t.resolve();
                t.clear_answers();
                stacked(t, k, name);
                may(t, true);
                assert_eq!(doing(t, |t| down_to(t, k - 1)), [LOOT, NO], "{name}");
                t.resolve_all();
                next_main(t, P0);
            }
            // The hand is empty.
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            may(t, true);
            assert_eq!(cast_and(t, "Battlegrowth", &[obj(s)], 1), [NO, NO]);
            assert_eq!(asked_yes(t, P1), 0);
        }),
        // "Whenever Sulu becomes tapped, if an Equipment or Spacecraft entered the battlefield under
        // your control this turn, draw a card."
        ("Sulu, Space Swashbuckler", |t, n| {
            cr!("603.2e", "603.4", "701.26a");
            ruling!(
                "Sulu, Space Swashbuckler",
                "It doesn't matter if any such Equipment or Spacecraft are still on the battlefield or under your control."
            );
            let s = borrow(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let taps = |t: &mut TestGame, x: ObjectId, k| {
                untap(t, x);
                assert!(t.g.tap(x));
                stacked(t, k, "it became tapped");
                outcome_lent(t, x)
            };
            taps(t, s, 0);
            let ring = enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Sky Skiff", 0);
            enters(t, P1, "Bonesplitter", 0);
            enters(t, P1, "Wurmwall Sweeper", 1);
            taps(t, s, 0);
            let e = enters(t, P0, "Bonesplitter", 0);
            for x in [bears, ring] {
                taps(t, x, 0);
            }
            vanish(t, e);
            assert_eq!(taps(t, s, 1), [D1, NO]);
            untap(t, s);
            stacked(t, 0, "it became untapped");
            assert_eq!(taps(t, s, 1), [D1, NO]);
            // A Spacecraft; a token of each kind; an Equipment P1 controls now.
            next_main(t, P1);
            taps(t, s, 0);
            enters(t, P0, "Wurmwall Sweeper", 1);
            assert_eq!(taps(t, s, 1), [D1, NO]);
            for (name, k) in [("Bonesplitter", 0), ("Wurmwall Sweeper", 1)] {
                next_main(t, P0);
                taps(t, s, 0);
                token_enters(t, P0, name, k);
                assert_eq!(taps(t, s, 1), [D1, NO]);
            }
            next_main(t, P1);
            let e = enters(t, P0, "Bonesplitter", 0);
            give(t, e, P1);
            assert_eq!(taps(t, s, 1), [D1, NO]);
            // Two.
            next_main(t, P0);
            enters(t, P0, "Bonesplitter", 0);
            enters(t, P0, "Bonesplitter", 0);
            assert_eq!(taps(t, s, 1), [D1, NO]);
            unasked(t);
        }),
        // "Whenever you put one or more +1/+1 counters on Chekov and McCoy, you may draw that many
        // cards. Do this only once each turn."
        ("Chekov and McCoy", |t, n| {
            cr!("603.2h", "122.6");
            let c = borrow(t, n);
            grows(t, P1, c, 0);
            // (The second is legendary, black and red.)
            for name in ["Grizzly Bears", "Barktooth Warbeard"] {
                let other = t.battlefield(P0, name);
                grows(t, P0, other, 0);
            }
            put(t, c, "charge", 1);
            stacked(t, 0, "another kind of counter");
            let two = |t: &mut TestGame, yes| {
                cast_n(t, P0, "Soldier On", &[obj(c)], 0);
                t.resolve();
                stacked(t, 1, "you put two counters on it");
                may(t, yes);
                outcome_lent(t, c)
            };
            // Declined, it can be done later in the turn.
            assert_eq!(two(t, false), [NO, NO]);
            assert_eq!(two(t, false), [NO, NO]);
            assert_eq!(two(t, true), [[0, 2, -2, 0], NO]);
            grows(t, P0, c, 0);
            next_main(t, P1);
            may(t, true);
            cast_n(t, P0, "Battlegrowth", &[obj(c)], 0);
            t.resolve();
            stacked(t, 1, "you put a counter on it");
            assert_eq!(outcome(t), [D1, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [4, 0]);
        }),
        // "Whenever you sacrifice another permanent, draw a card."
        ("Tecton, Malignant Ruin", |t, n| {
            cr!("701.21a");
            let x = borrow(t, n);
            // Tapped tokens; a card P1 owns.
            let [a, b] = ["Grizzly Bears", "Sol Ring"].map(|c| stray(t, c));
            let c = t.battlefield(P0, "Hill Giant");
            let land = borrow(t, "Forest");
            let foe = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(doing(t, |t| sacs(t, P0, a, 1)), [D1, NO]);
            sacs(t, P1, foe, 0);
            dying(t, c, 0);
            // In P1's next turn: permanents from an earlier turn.
            next_main(t, P1);
            assert_eq!(doing(t, |t| sacs(t, P0, b, 1)), [D1, NO]);
            let d = doing(t, |t| lent(t, x, 1, |t| t.g.sacrifice(land, P0)));
            assert_eq!(d, [D1, [0, 0, 0, 1]]);
            sacs(t, P0, x, 0);
            unasked(t);
        }),
        // "Whenever you exert a creature, you may discard a card. If you do, draw a card."
        ("Battlefield Scavenger", |t, n| {
            cr!("701.43a", "701.43d", "608.2c");
            ruling!(
                "Battlefield Scavenger",
                "These abilities trigger when you exert that creature or any other creature you control."
            );
            let s = borrow(t, n);
            let o = awake(t, "Oasis Ritualist");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let foe = t.battlefield(P1, "Oasis Ritualist");
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            // It attacks without being exerted, then exerted (and untapped: it has vigilance).
            may(t, false);
            attack_n(t, &[s, bears], 0);
            assert!(!t.obj_now(s).exerted);
            t.battlefield(P0, "Serra's Blessing");
            again(t, s);
            may(t, true);
            attack_n(t, &[s], 1);
            assert!(t.obj_now(s).exerted && !tapped(t, s));
            may(t, true);
            t.answer_choose(P0, &[obj(b)]);
            assert_eq!(outcome(t), [LOOT, NO]);
            offered_cards(t, (1, 1), &[a, b]);
            // Another creature, in an opponent's turn.
            jump(t, P1);
            act(t, P1, foe, "exert", &[]).unwrap();
            assert!(t.obj_now(foe).exerted);
            stacked(t, 0, "an opponent exerted one");
            for (yes, d) in [(false, NO), (true, LOOT)] {
                untap(t, o);
                act(t, P0, o, "exert", &[]).unwrap();
                stacked(t, 1, "another creature was exerted");
                may(t, yes);
                let did = doing(t, |t| resolve_all_lent(t, &[s, o]));
                assert_eq!(did, [d, NO]);
            }
            assert_eq!(asked_yes(t, P0), 5, "twice to exert it");
            // "{R}, {T}, Exert this land: Add {R}{R}."
            let arena = t.battlefield(P0, "Arena of Glory");
            t.battlefield(P0, "Mountain");
            act(t, P0, arena, "exert", &[]).unwrap();
            assert!(t.obj_now(arena).exerted);
            stacked(t, 0, "a land was exerted");
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            untap(t, o);
            act(t, P0, o, "exert", &[]).unwrap();
            may(t, true);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!(asked_yes(t, P1), 0);
        }),
    ]);
}

#[test]
fn it_attacks_and_cards_are_drawn() {
    cr!("508.1m", "121.1");
    cases(&[
        // "Whenever Goldbug and at least one Human attack, draw a card and convert Goldbug."
        (
            "Goldbug, Humanity's Ally // Goldbug, Scrappy Scout",
            |t, n| {
                cr!("508.3a", "701.28a", "702.161a");
                ruling!(
                "Goldbug, Humanity's Ally // Goldbug, Scrappy Scout",
                "to convert a permanent on the battlefield, turn it over so that its other face is up."
            );
                set_life(t, P1, 60);
                let g = borrow_back(t, n);
                let [h, h2, bears] =
                    ["Border Guard", "Border Guard", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
                // (A legendary Human, black and red.)
                let legend = t.battlefield(P0, "Barktooth Warbeard");
                let up = |t: &TestGame| t.obj_now(g).chars.name.to_string();
                tap(t, h2);
                attack_n(t, &[g, bears], 0);
                again(t, bears);
                attack_n(t, &[h, legend, bears], 0);
                assert_eq!(up(t), "Goldbug, Scrappy Scout");
                again(t, h);
                untap(t, g);
                attack_n(t, &[g, h], 1);
                assert_eq!(outcome(t), [D1, NO]);
                assert_eq!(
                    (up(t).as_str(), tapped(t, g)),
                    ("Goldbug, Humanity's Ally", true)
                );
                again(t, g);
                untap(t, h);
                attack_n(t, &[g, h], 0);
                end_combat(t);
                // Two Humans; one that stays untapped, a red and white legendary token P1
                // created, with an Aura and an Equipment (P1 controls Goldbug then).
                let r = awake(t, "Commander William Riker");
                for e in ["Holy Strength", "Bonesplitter"] {
                    let e = t.battlefield(P0, e);
                    attach(t, e, r);
                }
                for v in [vec![g, h, h2], vec![g, r]] {
                    mtg_engine::dfc::transform(&mut t.g, g);
                    assert_eq!(up(t), "Goldbug, Scrappy Scout");
                    for x in &v {
                        untap(t, *x);
                    }
                    jump(t, P0);
                    attack_n(t, &v, 1);
                    let d = if v.len() == 2 {
                        outcome_lent(t, g)
                    } else {
                        outcome(t)
                    };
                    assert_eq!(d, [D1, NO]);
                    assert_eq!(up(t), "Goldbug, Humanity's Ally");
                }
                unasked(t);
            },
        ),
        // "Whenever this creature attacks, defending player may have you draw a card. If they do,
        // untap this creature and remove it from combat."
        ("Shakedown Heavy", |_, n| {
            cr!("506.4", "508.5", "608.2d");
            let t = &mut TestGame::new(3);
            let s = borrow(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            // (The third time its controller changes as the ability is on the stack, so that it
            // leaves combat: the player it was attacking decides, and you draw.)
            for (yes, lend) in [(true, false), (false, false), (true, true)] {
                attack_as(t, &[(s, pl(P2)), (bears, pl(P1))], 1);
                t.answer_yes(P2, yes);
                let d = if lend { outcome_lent(t, s) } else { outcome(t) };
                assert_eq!(d, [if yes { D1 } else { NO }, NO, NO]);
                assert_eq!([s, bears].map(|x| t.g.is_attacking(x)), [!yes, true]);
                assert_eq!([s, bears].map(|x| tapped(t, x)), [!yes, true]);
                again(t, bears);
                untap(t, s);
            }
            assert_eq!([P0, P1, P2].map(|p| asked_yes(t, p)), [0, 0, 3]);
            assert_eq!(t.life(P2), 14);
            attack_as(t, &[(bears, pl(P2))], 0);
        }),
        // "Whenever Memnarch attacks, draw a card for each artifact you control."
        ("Memnarch, the Warden", |t, n| {
            cr!("608.2h");
            let m = borrow(t, n);
            stray(t, "Sol Ring");
            for c in ["Mind Stone", "Memnite"] {
                t.battlefield(P0, c);
            }
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            attack_n(t, &[m, bears], 1);
            assert_eq!(outcome(t), [[0, 4, -4, 0], NO]);
            // Again this turn; P1 controls it as the ability resolves, so it isn't counted.
            again(t, m);
            attack_n(t, &[m], 1);
            assert_eq!(outcome_lent(t, m), [[0, 3, -3, 0], NO]);
            others_attack(t);
            unasked(t);
        }),
        // "Whenever Shuri attacks, draw a card if you control three or more artifacts. Then if you
        // control six or more artifacts, creatures you control get +2/+2 until end of turn."
        ("Shuri, the Black Panther", |t, n| {
            cr!("608.2c", "611.2c", "514.2");
            let s = borrow(t, n);
            let bears = stray(t, "Grizzly Bears");
            let foe = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            // Two artifacts; then Shuri is the third.
            stray(t, "Sol Ring");
            let coat = t.battlefield(P0, "Liquimetal Coating");
            for d in [NO, D1] {
                if d == D1 {
                    act(t, P0, coat, "becomes an artifact", &[obj(s)]).unwrap();
                    t.resolve_all();
                }
                attack_n(t, &[s], 1);
                assert_eq!(outcome(t), [d, NO]);
                again(t, s);
            }
            for p in [P1, P0] {
                next_main(t, p);
            }
            let mut have = 2;
            for (k, d, grown) in [(3, D1, 0), (5, D1, 0), (6, D1, 2), (7, D1, 4)] {
                let others = if k == 6 { 5 } else { k };
                while have < others {
                    stray(t, "Sol Ring");
                    have += 1;
                }
                if k == 6 {
                    // Shuri is the sixth.
                    act(t, P0, coat, "becomes an artifact", &[obj(s)]).unwrap();
                    t.resolve_all();
                }
                attack_n(t, &[s], 1);
                // The last time P1 controls Shuri as the ability resolves: Shuri isn't one of
                // your creatures.
                let did = if k == 7 {
                    outcome_lent(t, s)
                } else {
                    outcome(t)
                };
                assert_eq!(did, [d, NO], "{k} artifacts");
                let own = if k == 7 { 2 } else { grown };
                let want = [(2 + own, 3 + own), (2 + grown, 2 + grown), (2, 2)];
                assert_eq!(pts(t, [s, bears, foe]), want, "{k} artifacts");
                again(t, s);
            }
            let factory = t.battlefield(P0, "Mishra's Factory");
            attack_n(t, &[s], 1);
            assert_eq!(outcome(t), [D1, NO]);
            wakes_unchanged(t, factory);
            others_attack(t);
            let late = t.battlefield(P0, "Grizzly Bears");
            t.advance_to(P0, Step::End);
            assert_eq!(pts(t, [s, bears, late]), [(6, 7), (8, 8), (2, 2)]);
            next_main(t, P1);
            assert_eq!(pts(t, [s, bears]), [(2, 3), (2, 2)]);
            unasked(t);
        }),
        // "Whenever Braulios attacks, draw a card, then you may put a land card from your hand onto
        // the battlefield."
        ("Braulios of Pheres Band", |t, n| {
            cr!("608.2c", "608.2d");
            let b = borrow(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            for p in [P0, P1] {
                t.lands(p, "Forest", 3);
            }
            let [l, _] = ["Swamp", "Memnite"].map(|c| t.hand(P0, c));
            t.hand(P1, "Swamp");
            // The card it draws: a green land creature.
            let top = t.library_top(P0, "Dryad Arbor");
            attack_n(t, &[b, bears], 1);
            may(t, true);
            t.answer_choose_moved(P0, &[obj(top)]);
            assert_eq!(outcome_lent(t, b), [[0, 0, -1, 0], NO]);
            let mut offered: Vec<String> = last_offered(t)
                .iter()
                .map(|e| t.obj(e.object().unwrap()).chars.name.to_string())
                .collect();
            offered.sort();
            assert_eq!(
                (offered.join(", ").as_str(), choice_bounds(t)),
                ("Dryad Arbor, Swamp", (1, 1))
            );
            assert_eq!(t.zone(l), HAND);
            let now = t.g.current(top);
            assert!(t.on_battlefield(top) && whose(t, now) == P0);
            assert!(!tapped(t, now) && !t.obj(now).face_down && !t.g.is_attacking(now));
            again(t, b);
            may(t, false);
            attack_n(t, &[b], 1);
            assert_eq!(outcome(t), [D1, NO]);
            assert_eq!(t.zone(l), HAND);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
            others_attack(t);
        }),
        // "Parley — Whenever this creature attacks, each player reveals the top card of their
        // library. For each nonland card revealed this way, attacking creatures you control get
        // +1/+1 until end of turn. Then each player draws a card."
        ("Woodvine Elemental", |_, n| {
            cr!("207.2c", "701.20a", "611.2c", "514.2");
            ruling!(
                "Woodvine Elemental",
                "Except in some very rare cases, the card each player draws will be the card revealed from the top of their library."
            );
            let t = &mut TestGame::new(3);
            let w = borrow(t, n);
            // (It stays untapped.)
            let dog = awake(t, "Alpine Watchdog");
            let home = t.battlefield(P0, "Hill Giant");
            let foe = t.battlefield(P1, "Grizzly Bears");
            tap(t, home);
            let tops =
                [(P0, "Shock"), (P1, "Memnite"), (P2, "Forest")].map(|(p, c)| t.library_top(p, c));
            attack_as(t, &[(w, pl(P1)), (dog, pl(P2))], 1);
            assert_eq!(outcome(t), [D1, D1, D1]);
            assert!(tops.iter().all(|c| revealed(t, *c)));
            assert_eq!(
                [P0, P1, P2].map(|p| t.zone(tops[p.0 as usize]) == Zone::Hand(p)),
                [true; 3]
            );
            let v = [w, dog, home, foe];
            assert_eq!(pts(t, v), [(6, 6), (4, 4), (3, 3), (2, 2)]);
            // Only lands.
            again(t, w);
            for p in [P0, P1, P2] {
                t.library_top(p, "Forest");
            }
            attack_as(t, &[(w, pl(P1))], 1);
            assert_eq!(outcome(t), [D1, D1, D1]);
            assert_eq!(pts(t, v), [(6, 6), (4, 4), (3, 3), (2, 2)]);
            again(t, dog);
            others_attack(t);
            t.advance_to(P0, Step::End);
            assert_eq!(pts(t, [w, dog]), [(6, 6), (4, 4)]);
            next_main(t, P1);
            assert_eq!(pts(t, [w, dog]), [(4, 4), (2, 2)]);
            unasked(t);
        }),
        // "Parley — Whenever this creature attacks, each player reveals the top card of their
        // library. For each nonland card revealed this way, you investigate. Then each player draws
        // a card."
        ("Innocuous Researcher", |_, n| {
            cr!("207.2c", "701.20a", "701.16a", "111.10f");
            ruling!(
                "Innocuous Researcher",
                "Except in some very unusual cases, the card each player reveals is the one they'll draw."
            );
            let t = &mut TestGame::new(3);
            let w = borrow(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let tops =
                [(P0, "Forest"), (P1, "Memnite"), (P2, "Shock")].map(|(p, c)| t.library_top(p, c));
            attack_as(t, &[(w, pl(P1)), (bears, pl(P2))], 1);
            assert_eq!(outcome_lent(t, w), [D1, D1, D1]);
            assert!(tops.iter().all(|c| revealed(t, *c)));
            assert_eq!(
                [P0, P1, P2].map(|p| t.zone(tops[p.0 as usize]) == Zone::Hand(p)),
                [true; 3]
            );
            let clues = |t: &TestGame| [P0, P1, P2].map(|p| all_tokens(t, p).len());
            assert_eq!(clues(t), [2, 0, 0]);
            only(t, P0, 2, "colorless Clue artifact +1", &[]);
            again(t, w);
            for p in [P0, P1, P2] {
                t.library_top(p, "Forest");
            }
            attack_as(t, &[(w, pl(P1))], 1);
            assert_eq!(outcome(t), [D1, D1, D1]);
            assert_eq!(clues(t), [2, 0, 0]);
            others_attack(t);
            unasked(t);
        }),
        // "Whenever Iron Man attacks, if an artifact entered the battlefield under your control this
        // turn, draw a card."
        ("Iron Man, Master of Machines", |t, n| {
            cr!("603.4", "508.3a");
            let i = borrow(t, n);
            enters(t, P1, "Sol Ring", 0);
            enters(t, P0, "Glorious Anthem", 0);
            attack_n(t, &[i], 0);
            again(t, i);
            let r = enters(t, P0, "Sol Ring", 0);
            others_attack(t);
            again(t, i);
            vanish(t, r);
            attack_n(t, &[i], 1);
            assert_eq!(outcome_lent(t, i), [D1, NO]);
            // The next turns: a token; an artifact creature P1 controls now; itself.
            let turn = |t: &mut TestGame| {
                next_main(t, P1);
                next_main(t, P0);
                attack_n(t, &[i], 0);
                again(t, i);
            };
            turn(t);
            token_enters(t, P0, "Sol Ring", 0);
            attack_n(t, &[i], 1);
            assert_eq!(outcome_lent(t, i), [D1, NO]);
            turn(t);
            let r = enters(t, P0, "Memnite", 0);
            give(t, r, P1);
            attack_n(t, &[i], 1);
            assert_eq!(outcome(t), [D1, NO]);
            // Two; and again in the same turn.
            turn(t);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Memnite", 0);
            for _ in 0..2 {
                attack_n(t, &[i], 1);
                assert_eq!(outcome(t), [D1, NO]);
                again(t, i);
            }
            turn(t);
            vanish(t, i);
            t.battlefield(P0, "Fires of Yavimaya");
            let i = enters(t, P0, n, 0);
            attack_n(t, &[i], 1);
            assert_eq!(outcome(t), [D1, NO]);
            unasked(t);
        }),
        // "Whenever Adrestia attacks, if an Assassin crewed it this turn, draw a card. Adrestia
        // becomes an Assassin in addition to its other types until end of turn."
        ("Adrestia", |t, n| {
            cr!("603.4", "702.122c", "205.1b", "514.2");
            ruling!(
                "Adrestia",
                "even if that creature has left the battlefield or stopped being an Assassin since."
            );
            ruling!(
                "Adrestia",
                "already been crewed by an Assassin this turn, its second ability"
            );
            ruling!(
                "Adrestia",
                "crewed this turn by a creature that was an Assassin when it was tapped to pay the cost"
            );
            let a = borrow(t, n);
            let [k, bears] = ["Silent Assassin", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
            let skiff = t.battlefield(P0, "Sky Skiff");
            let is_assassin =
                |t: &TestGame, x| t.obj_now(x).chars.subtypes.iter().any(|s| *s == "Assassin");
            crew(t, a, &[bears]);
            crew(t, skiff, &[k]);
            attack_n(t, &[a, skiff], 0);
            again(t, a);
            untap(t, k);
            untap(t, skiff);
            crew(t, a, &[k]);
            attack_n(t, &[skiff], 0);
            again(t, a);
            vanish(t, k);
            attack_n(t, &[a], 1);
            assert!(!is_assassin(t, a));
            assert_eq!(outcome(t), [D1, NO]);
            assert_eq!([a, skiff].map(|x| is_assassin(t, x)), [true, false]);
            let o = t.obj_now(a);
            assert!(o.is_creature() && o.chars.subtypes.iter().any(|s| *s == "Vehicle"));
            // Again this turn.
            again(t, a);
            attack_n(t, &[a], 1);
            assert_eq!(outcome_lent(t, a), [D1, NO]);
            assert_eq!([a, skiff].map(|x| is_assassin(t, x)), [true, false]);
            t.advance_to(P0, Step::End);
            assert!(is_assassin(t, a));
            next_main(t, P1);
            untap(t, bears);
            crew(t, a, &[bears]);
            assert!(!is_assassin(t, a), "a creature again");
            // The next turn: the bears become Assassins after they were tapped to crew it.
            next_main(t, P0);
            untap(t, bears);
            crew(t, a, &[bears]);
            choose_type(t, "Assassin");
            enters(t, P0, "Arcane Adaptation", 0);
            assert!(is_assassin(t, bears));
            attack_n(t, &[a], 0);
            unasked(t);
        }),
        // "Whenever this creature attacks, if you control a Teferi planeswalker, draw a card."
        ("Historian of Zhalfir", |t, n| {
            cr!("603.4", "205.3j");
            let h = borrow(t, n);
            t.battlefield(P1, "Teferi, Temporal Archmage");
            t.battlefield(P0, "Jace Beleren");
            attack_n(t, &[h], 0);
            let w = stray(t, "Teferi, Hero of Dominaria");
            others_attack(t);
            again(t, h);
            attack_n(t, &[h], 1);
            assert_eq!(outcome_lent(t, h), [D1, NO]);
            again(t, h);
            attack_n(t, &[h], 1);
            vanish(t, w);
            assert_eq!(outcome(t), [NO, NO], "no longer");
            // A card, untapped.
            again(t, h);
            t.battlefield(P0, "Teferi, Temporal Archmage");
            attack_n(t, &[h], 1);
            assert_eq!(outcome(t), [D1, NO]);
            unasked(t);
        }),
        // "Whenever Iron Man attacks, if you control another artifact creature, draw a card."
        ("Iron Man, Modern Marvel", |t, n| {
            cr!("603.4", "205.2b");
            let i = borrow(t, n);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Memnite");
            // ("Creatures you control have vigilance.")
            t.battlefield(P0, "Serra's Blessing");
            attack_n(t, &[i], 0);
            let m = awake(t, "Automated Warfare System");
            again(t, i);
            attack_n(t, &[i], 1);
            assert_eq!(outcome_lent(t, i), [D1, NO]);
            again(t, i);
            attack_n(t, &[i], 1);
            vanish(t, m);
            assert_eq!(outcome(t), [NO, NO], "no longer");
            again(t, i);
            t.battlefield(P0, "Memnite");
            attack_n(t, &[i], 1);
            assert_eq!(outcome(t), [D1, NO]);
            others_attack(t);
            unasked(t);
        }),
        // "Whenever Wasp attacks, up to one other target creature gets -3/-0 until your next turn.
        // Then draw a card for each creature with power less than 0 on the battlefield."
        ("Wasp, Shrinking Savior", |t, n| {
            cr!("115.1d", "107.1b", "611.2a", "608.2c");
            let w = borrow(t, n);
            let mine = stray(t, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            let foe = t.battlefield(P1, "Memnite");
            t.battlefield(P1, "Wall of Stone");
            t.battlefield(P1, "Sol Ring");
            // (A creature card with power -1.)
            t.graveyard(P0, "Char-Rumbler");
            tap(t, theirs);
            let v = [w, mine, theirs, foe];
            for (at, d) in [
                (Some(mine), 1),
                (Some(foe), 2),
                (None, 2),
                (Some(theirs), 2),
            ] {
                let at: Vec<Entity> = at.iter().map(|x| obj(*x)).collect();
                t.answer_targets(P0, &at);
                attack_n(t, &[w], 1);
                let did = if at.is_empty() {
                    outcome_lent(t, w)
                } else {
                    outcome(t)
                };
                assert_eq!(did, [[0, d, -d, 0], NO]);
                again(t, w);
            }
            for o in target_choices(t, P0) {
                assert_eq!(o.len(), 4);
                assert!(!o.contains(&obj(w)));
            }
            assert_eq!(all_bounds(t), [(0, 1); 4]);
            assert_eq!(pts(t, v), [(1, 3), (-1, 2), (0, 3), (-2, 1)]);
            // Wasp's own power is -1.
            p1_casts(t, "Enfeeblement", &[obj(w)], 0);
            t.answer_targets(P0, &[]);
            attack_n(t, &[w], 1);
            assert_eq!(outcome(t), [[0, 3, -3, 0], NO]);
            others_attack(t);
            let low = [(-1, 1), (-1, 2), (0, 3), (-2, 1)];
            assert_eq!(pts(t, v), low);
            next_main(t, P1);
            t.advance_to(P1, Step::End);
            assert_eq!(pts(t, v), low);
            next_main(t, P0);
            assert_eq!(pts(t, v), [(-1, 1), (2, 2), (3, 3), (1, 1)]);
            unasked(t);
        }),
        // "Battlefront — Whenever Kurn attacks, you draw X cards and lose X life, where X is the
        // number of opponents you attacked this turn."
        ("Kurn, Son of Mogh", |_, n| {
            cr!("207.2c", "508.6", "608.2h");
            ruling!(
                "Kurn, Son of Mogh",
                "Battlefront abilities won't count an opponent if you attacked only planeswalkers that player controlled"
            );
            ruling!(
                "Kurn, Son of Mogh",
                "Opponents you attacked this turn that left the game later in the turn are still counted by battlefront abilities."
            );
            let t = &mut TestGame::new(4);
            let k = borrow(t, n);
            let [a, b] = ["Grizzly Bears", "Memnite"].map(|c| t.battlefield(P0, c));
            let jace = t.battlefield(P3, "Jace Beleren");
            let x = |n: i32| [[-n, n, -n, 0], NO, NO, NO];
            attack_as(t, &[(k, pl(P1)), (a, pl(P1)), (b, obj(jace))], 1);
            assert_eq!(outcome(t), x(1));
            again(t, a);
            attack_as(t, &[(a, pl(P2))], 0);
            again(t, k);
            attack_as(t, &[(k, pl(P1))], 1);
            assert_eq!(outcome_lent(t, k), x(2));
            for p in [P1, P0] {
                next_main(t, p);
            }
            attack_as(t, &[(k, obj(jace))], 1);
            assert_eq!(outcome(t), x(0));
            again(t, k);
            attack_as(t, &[(k, pl(P1)), (a, pl(P2)), (b, pl(P3))], 1);
            assert_eq!(outcome(t), x(3));
            // P2 leaves the game.
            again(t, k);
            t.g.player_loses(P2);
            attack_as(t, &[(k, pl(P1))], 1);
            assert_eq!(outcome(t), x(3));
            others_attack(t);
            unasked(t);
        }),
    ]);
}

#[test]
fn it_attacks_and_something_may_be_done_to_draw() {
    cr!("508.1m", "121.1", "608.2c");
    cases(&[
        // "Whenever Astonishing Spider-Man attacks, you may discard your hand. If you do, draw a
        // card for each card you've discarded this turn."
        ("Astonishing Spider-Man", |t, n| {
            cr!("701.9a", "608.2h");
            let s = borrow(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.hand(P1, "Forest");
            let [x, _, _] = ["Forest", "Shock", "Memnite"].map(|c| t.hand(P0, c));
            let y = t.hand(P1, "Shock");
            discards_n(t, P0, &[x], 0);
            discards_n(t, P1, &[y], 0);
            // (It counts wherever it is now.)
            vanish(t, x);
            may(t, false);
            attack_n(t, &[s, bears], 1);
            assert_eq!(outcome(t), [NO, NO]);
            for (hand, drawn) in [(2, 3), (3, 6)] {
                again(t, s);
                may(t, true);
                attack_n(t, &[s], 1);
                let d = if hand == 3 {
                    outcome_lent(t, s)
                } else {
                    outcome(t)
                };
                assert_eq!(d, [[0, drawn - hand, -drawn, hand], NO]);
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
            others_attack(t);
            // The next turn.
            next_main(t, P1);
            next_main(t, P0);
            let k = hand_now(t, P0).len() as i32;
            may(t, true);
            attack_n(t, &[s], 1);
            assert_eq!(outcome(t), [[0, 0, -k, k], NO]);
        }),
        // "Whenever Smellerbee attacks, you may discard your hand. If you do, draw cards equal to
        // the number of attacking creatures."
        ("Smellerbee, Rebel Fighter", |t, n| {
            cr!("701.9a", "608.2h", "506.4");
            let s = borrow(t, n);
            // (The second attacker stays untapped.)
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = awake(t, "Alpine Watchdog");
            let home = t.battlefield(P0, "Hill Giant");
            tap(t, home);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Memnite");
            t.battlefield(P1, "Memnite");
            t.hand(P1, "Forest");
            for c in ["Forest", "Shock"] {
                t.hand(P0, c);
            }
            may(t, false);
            attack_n(t, &[s, a, b], 1);
            assert_eq!(outcome(t), [NO, NO]);
            // The second and third times P1 gains control of Smellerbee, who leaves combat.
            for (with, lend, hand, drawn) in
                [(true, false, 2, 3), (true, true, 3, 2), (false, true, 2, 0)]
            {
                again(t, s);
                untap(t, a);
                may(t, true);
                let v = if with { vec![s, a, b] } else { vec![s] };
                attack_n(t, &v, 1);
                let d = if lend { outcome_lent(t, s) } else { outcome(t) };
                assert_eq!(d, [[0, drawn - hand, -drawn, hand], NO]);
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [4, 0]);
            others_attack(t);
        }),
        // "Whenever this creature attacks, you may pay {E}{E}{E}. If you do, draw a card."
        ("Robobrain War Mind", |t, n| {
            cr!("107.14", "118.3");
            ruling!(
                "Robobrain War Mind",
                "You can't pay that amount multiple times to multiply the effect."
            );
            ruling!(
                "Robobrain War Mind",
                "You can't pay more energy counters than you have."
            );
            let r = borrow(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            put_on_player(t, P1, "energy", 7);
            for (have, yes, d, left) in [
                (2, true, NO, 2),
                (7, false, NO, 7),
                (7, true, D1, 4),
                (4, true, D1, 1),
            ] {
                let k = have - energy(t, P0);
                put_on_player(t, P0, "energy", k);
                may(t, yes);
                attack_n(t, &[r, bears], 1);
                let did = if left == 1 {
                    outcome_lent(t, r)
                } else {
                    outcome(t)
                };
                assert_eq!(did, [d, NO]);
                assert_eq!([P0, P1].map(|p| energy(t, p)), [left, 7]);
                t.clear_answers();
                again(t, r);
                untap(t, bears);
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
            put_on_player(t, P0, "energy", 9);
            others_attack(t);
        }),
        // "Whenever Azor attacks, you may pay {X}{W}{U}{U}. If you do, you gain X life and draw X
        // cards."
        ("Azor, the Lawbringer", |t, n| {
            cr!("107.3f", "118.3", "119.3");
            set_life(t, P1, 90);
            let a = borrow(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            for l in ["Island", "Island", "Plains", "Wastes"] {
                t.battlefield(P1, l);
            }
            t.lands(P0, "Island", 2);
            t.lands(P0, "Wastes", 4);
            // There's no {W}.
            attack_n(t, &[a, bears], 1);
            may(t, true);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!(asked_yes(t, P0), 0);
            t.clear_answers();
            again(t, a);
            t.battlefield(P0, "Plains");
            for (yes, x, paid) in [(false, 0, 0), (true, 2, 5), (true, 1, 4)] {
                may(t, yes);
                attack_n(t, &[a], 1);
                for k in [DecisionKind::X, DecisionKind::Number] {
                    t.answer(P0, k, Answer::Number(x));
                }
                let d = if x == 1 {
                    outcome_lent(t, a)
                } else {
                    outcome(t)
                };
                let x = x as i32;
                assert_eq!(d, [[x, x, -x, 0], NO]);
                t.clear_answers();
                let lands: Vec<ObjectId> = t
                    .permanents()
                    .filter(|o| o.is(CardType::Land) && o.tapped)
                    .map(|o| o.id)
                    .collect();
                assert_eq!(lands.len(), paid);
                assert!(lands.iter().all(|l| whose(t, *l) == P0));
                for l in lands {
                    untap(t, l);
                }
                again(t, a);
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
            others_attack(t);
        }),
        // "Whenever Hakbal attacks, you may put a land card from your hand onto the battlefield. If
        // you don't, draw a card."
        ("Hakbal of the Surging Soul", |t, n| {
            cr!("608.2d");
            let h = borrow(t, n);
            // (The second is a green creature too.)
            let [l, l2, _] = ["Swamp", "Dryad Arbor", "Memnite"].map(|c| t.hand(P0, c));
            t.hand(P1, "Swamp");
            // (It explores as combat begins: a nonland card stays on top.)
            let shock = |t: &mut TestGame| t.library_top(P0, "Shock");
            let go = |t: &mut TestGame, put: Option<ObjectId>, lend: bool| {
                shock(t);
                attack_n(t, &[h], 1);
                t.clear_answers();
                may(t, put.is_some());
                if let Some(x) = put {
                    t.answer_choose(P0, &[obj(x)]);
                }
                let asked = asked_yes(t, P0);
                let d = if lend { outcome_lent(t, h) } else { outcome(t) };
                let asked = asked_yes(t, P0) - asked;
                (d, asked)
            };
            assert_eq!(go(t, Some(l2), true), (vec![[0, -1, 0, 0], NO], 1));
            offered_cards(t, (1, 1), &[l, l2]);
            assert!(t.on_battlefield(l2) && !tapped(t, l2) && !t.obj_now(l2).face_down);
            assert_eq!(
                (whose(t, l2), t.g.is_attacking(t.g.current(l2))),
                (P0, false)
            );
            again(t, h);
            assert_eq!(go(t, None, true), (vec![D1, NO], 1));
            assert_eq!(t.zone(l), HAND);
            again(t, h);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            t.hand(P0, "Memnite");
            assert_eq!(go(t, Some(h), false), (vec![D1, NO], 0), "no land card");
            assert_eq!(asked_yes(t, P1), 0);
            shock(t);
            others_attack(t);
        }),
        // "Whenever this creature attacks, you may sacrifice another creature or artifact. If you
        // do, draw a card."
        ("Automated Warfare System", |t, n| {
            cr!("701.21a");
            let s = borrow(t, n);
            // Tapped tokens; the player's own, untapped.
            let [a, b] = ["Grizzly Bears", "Sol Ring"].map(|c| stray(t, c));
            let [c, e, mill, land] =
                ["Memnite", "Hill Giant", "Millstone", "Forest"].map(|c| t.battlefield(P0, c));
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P1, "Memnite");
            attack_n(t, &[s], 1);
            may(t, true);
            t.answer_choose(P0, &[obj(b)]);
            assert_eq!(outcome(t), [D1, NO]);
            offered_cards(t, (1, 1), &[a, b, c, e, mill]);
            assert_eq!(
                [a, b, c, e, land].map(|x| t.on_battlefield(x)),
                [true, false, true, true, true]
            );
            again(t, s);
            attack_n(t, &[s], 1);
            may(t, true);
            t.answer_choose(P0, &[obj(e)]);
            assert_eq!(outcome_lent(t, s), [[0, 1, -1, 1], NO]);
            again(t, s);
            attack_n(t, &[s], 1);
            may(t, false);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
            again(t, s);
            for x in [a, c, mill] {
                vanish(t, x);
            }
            attack_n(t, &[s], 1);
            may(t, true);
            assert_eq!(outcome(t), [NO, NO], "nothing to sacrifice");
            t.clear_answers();
            others_attack(t);
        }),
        // "Whenever Venom attacks, you may sacrifice another creature. If you do, draw X cards, then
        // you may put a permanent card with mana value X or less from your hand onto the
        // battlefield, where X is the sacrificed creature's mana value."
        ("Eddie Brock // Venom, Lethal Protector", |t, n| {
            cr!("701.21a", "202.3", "608.2h", "608.2d");
            ruling!(
                "Eddie Brock // Venom, Lethal Protector",
                "If a creature or a card in a player's hand or graveyard has {X} in its mana cost, X is 0 when determining its mana value."
            );
            ruling!(
                "Eddie Brock // Venom, Lethal Protector",
                "you consider only the characteristics of a modal double-faced card's front face to see if that card qualifies."
            );
            let v = borrow_back(t, n);
            let giant = stray(t, "Hill Giant");
            let [bears, ring] = ["Grizzly Bears", "Sol Ring"].map(|c| t.battlefield(P0, c));
            t.battlefield(P1, "Hill Giant");
            t.hand(P1, "Memnite");
            let memnite = t.battlefield(P0, "Memnite");
            // (A creature card with {X}{X}; cards with a land on the back, whose front faces
            // are a creature with mana value 2 and an instant.)
            let hand = [
                "Air Elemental",
                "Inspiration",
                "Glorious Anthem",
                "Giant Spider",
                "Hangarback Walker",
                "Tangled Florahedron // Tangled Vale",
                "Malakir Rebirth // Malakir Mire",
            ]
            .map(|c| t.hand(P0, c));
            let tops = ["Forest", "Shock", "Craw Wurm", "Sol Ring"].map(|c| t.library_top(P0, c));
            attack_n(t, &[v, bears], 1);
            may(t, true);
            t.answer_choose(P0, &[obj(giant)]);
            may(t, true);
            t.answer_choose(P0, &[obj(hand[3])]);
            // (The sacrificed creature was a token.)
            assert_eq!(outcome_lent(t, v), [[0, 3, -4, 0], NO]);
            let drawn = [tops[0], tops[3]].map(|x| t.g.current(x));
            offered_cards(
                t,
                (1, 1),
                &[hand[2], hand[3], hand[4], hand[5], drawn[0], drawn[1]],
            );
            assert!(t.on_battlefield(hand[3]) && !t.on_battlefield(giant));
            let spider = t.g.current(hand[3]);
            assert!(!tapped(t, spider) && !t.g.is_attacking(spider));
            assert!(!t.obj(spider).face_down && whose(t, spider) == P0);
            again(t, v);
            attack_n(t, &[v], 1);
            may(t, true);
            t.answer_choose(P0, &[obj(bears)]);
            may(t, false);
            assert_eq!(outcome(t), [[0, 2, -2, 1], NO]);
            offered_cards(t, (1, 1), &[bears, spider, memnite]);
            again(t, v);
            attack_n(t, &[v], 1);
            may(t, false);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [5, 0]);
            assert!(t.on_battlefield(ring));
            others_attack(t);
        }),
    ]);
}

#[test]
fn it_enters_or_attacks() {
    cr!("603.6a", "508.1m", "121.1");
    cases(&[
        // "Whenever V'Ger enters or attacks, choose one — • Look at target opponent's hand, then
        // draw a card. • Creatures your opponents control get -1/-0 until your next turn."
        ("V'Ger, the Intruder", |_, n| {
            cr!("700.2b", "115.1d", "611.2c", "611.2a");
            let t = &mut TestGame::new(3);
            let a = arrive_token(t, P1, "Grizzly Bears");
            let b = t.battlefield(P2, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let factory = t.battlefield(P1, "Mishra's Factory");
            modes(t, &[0]);
            t.answer_targets(P0, &[pl(P2)]);
            let old = have_now(t);
            let v = enters_lent(t, n, 1);
            assert_eq!(change(t, &old), [D1, NO, NO]);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            assert!(exactly(&target_choices(t, P0)[0], &[pl(P1), pl(P2)]));
            assert_eq!([P1, P2].map(|p| looked_at_hand(t, p)), [false, true]);
            t.clear_answers();
            next_main(t, P0);
            modes(t, &[1]);
            attack_as(t, &[(v, pl(P1)), (mine, pl(P1))], 1);
            assert_eq!(outcome(t), [NO; 3]);
            let late = t.battlefield(P1, "Grizzly Bears");
            wakes_unchanged(t, factory);
            let w = [a, b, mine, late, v];
            let low = [(1, 2), (1, 2), (2, 2), (2, 2), (5, 7)];
            assert_eq!(pts(t, w), low);
            // P1 controls it as the ability resolves: it's an opponent's creature then.
            again(t, v);
            modes(t, &[1]);
            attack_as(t, &[(v, pl(P2))], 1);
            assert_eq!(outcome_lent(t, v), [NO; 3]);
            let low = [(0, 2), (0, 2), (2, 2), (1, 2), (4, 7)];
            assert_eq!(pts(t, w), low);
            again(t, v);
            modes(t, &[0]);
            t.answer_targets(P0, &[pl(P1)]);
            attack_as(t, &[(v, pl(P2))], 1);
            assert_eq!(outcome_lent(t, v), [D1, NO, NO]);
            assert!(looked_at_hand(t, P1));
            assert_eq!(all_bounds(t), [(1, 1); 2]);
            enters(t, P0, "Memnite", 0);
            token_enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Grizzly Bears", 0);
            others_attack(t);
            next_main(t, P2);
            t.advance_to(P2, Step::End);
            assert_eq!(pts(t, w), low);
            next_main(t, P0);
            assert_eq!(pts(t, w), [(2, 2), (2, 2), (2, 2), (2, 2), (5, 7)]);
            unasked(t);
        }),
        // "Whenever Yuma enters or attacks, you may sacrifice a land. If you do, draw a card."
        ("Yuma, Proud Protector", |t, n| {
            cr!("701.21a", "608.2c");
            let [a, _] = ["Forest", "Sol Ring"].map(|c| t.battlefield(P0, c));
            // (A tapped token P1 created.)
            let b = stray(t, "Swamp");
            t.battlefield(P1, "Forest");
            may(t, true);
            t.answer_choose(P0, &[obj(b)]);
            let old = have_now(t);
            let y = enters_lent(t, n, 1);
            assert_eq!(change(t, &old), [D1, NO]);
            offered_cards(t, (1, 1), &[a, b]);
            assert!(!t.on_battlefield(b) && t.on_battlefield(a));
            set_life(t, P1, 90);
            // A legendary white and blue creature.
            enters(t, P0, "Jedit Ojanen", 0);
            // ("This artifact enters tapped.")
            token_enters(t, P0, "Coldsteel Heart", 0);
            let bears = enters(t, P0, "Grizzly Bears", 0);
            next_main(t, P0);
            may(t, false);
            attack_n(t, &[y, bears], 1);
            assert_eq!(outcome(t), [NO, NO]);
            others_attack(t);
            again(t, y);
            may(t, true);
            attack_n(t, &[y], 1);
            assert_eq!(outcome_lent(t, y), [[0, 1, -1, 1], NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
            again(t, y);
            attack_n(t, &[y], 1);
            may(t, true);
            assert_eq!(outcome(t), [NO, NO], "no land");
        }),
    ]);
}

#[test]
fn it_or_another_enters_dies_or_is_turned_face_up() {
    cr!("603.6a", "603.2", "121.1");
    cases(&[
        // "Whenever this creature or another Ally you control enters, you gain 1 life. If this is
        // the second time this ability has resolved this turn, draw a card."
        ("South Pole Voyager", |t, n| {
            cr!("205.3m", "119.3", "608.2c");
            let gain = [1, 0, 0, 0];
            let both = [1, 1, -1, 0];
            let old = have_now(t);
            let v = enters_lent(t, n, 1);
            assert_eq!(change(t, &old), [gain, NO]);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Reckless Cohort", 0);
            // A token; P1's cards. (P1 controls it and the first one as the ability resolves.)
            let old = have_now(t);
            let x = arrive_token(t, P0, "Reckless Cohort");
            stacked(t, 1, "another Ally");
            resolve_all_lent(t, &[v, x]);
            assert_eq!(change(t, &old), [both, NO]);
            // (The last is white and black.)
            for (p, d, name) in [
                (P0, gain, "Reckless Cohort"),
                (P1, gain, "Reckless Cohort"),
                (P1, both, "Drana's Emissary"),
            ] {
                if t.g.turn.active != p {
                    next_main(t, p);
                }
                assert_eq!(
                    doing(t, |t| lent(t, v, 1, |t| arrive(t, P0, name))),
                    [d, NO]
                );
            }
            // Each of two of them counts how often its own ability has resolved. (They enter
            // tapped.)
            next_main(t, P0);
            t.battlefield(P1, "Kismet");
            assert_eq!(doing(t, |t| enters(t, P0, n, 2)), [[2, 0, 0, 0], NO]);
            assert_eq!(
                doing(t, |t| enters(t, P0, "Reckless Cohort", 2)),
                [[2, 2, -2, 0], NO]
            );
            unasked(t);
        }),
        // "Whenever this creature or another artifact you control enters, you may draw a card. If
        // you do, discard a card."
        ("Transplant Theorist", |t, n| {
            cr!("608.2c", "701.9b");
            t.hand(P1, "Forest");
            let s = loots_as_it_enters(t, n, None, false);
            // (A blue one.)
            loots_as_it_enters(t, "Scepter of Insight", Some(s), false);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Sol Ring", 0);
            jump(t, P1);
            // ("Artifacts, creatures, and lands your opponents control enter tapped.")
            t.battlefield(P1, "Kismet");
            may(t, false);
            assert_eq!(doing(t, |t| enters(t, P0, "Memnite", 1)), [NO, NO]);
            loots_as_it_enters(t, "Memnite", Some(s), true);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [4, 0]);
        }),
        // "Whenever this creature or another Detective you control enters and whenever a Detective
        // you control is turned face up, you may draw a card. If you do, discard a card."
        ("Projektor Inspector", |t, n| {
            cr!("608.2c", "708.3", "708.8", "205.3m");
            t.hand(P1, "Forest");
            let s = loots_as_it_enters(t, n, None, false);
            loots_as_it_enters(t, "Mistway Spy", Some(s), false);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Exit Specialist", 0);
            // One enters face down, then is turned face up (with an ability of its own).
            let d = face_down(t, "Mistway Spy", K::Disguise, 0);
            let b = face_down(t, "Spined Basher", K::Morph, 0);
            let x = face_down(t, "Mistway Spy", K::Disguise, 0);
            give(t, x, P1);
            turn_up(t, P0, b, &["Swamp"; 3], 0);
            t.clear_answers();
            turn_up(t, P0, d, &["Island"; 2], 2);
            let c = t.library_top(P0, "Shock");
            may(t, true);
            t.answer_choose_moved(P0, &[obj(c)]);
            assert_eq!(outcome(t), [LOOT, NO]);
            assert_eq!(t.zone(c), GY);
            // It enters tapped.
            t.battlefield(P1, "Kismet");
            may(t, false);
            assert_eq!(doing(t, |t| enters(t, P0, "Mistway Spy", 1)), [NO, NO]);
            jump(t, P1);
            turn_up(t, P1, x, &["Island"; 2], 1);
            assert_eq!(outcome(t), [NO, NO]);
            // (A white and blue one.)
            loots_as_it_enters(t, "Wraith, Vicious Vigilante", Some(s), true);
            let e = face_down_for(t, "Mistway Spy");
            turn_up(t, P0, e, &["Island"; 2], 2);
            may(t, false);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [6, 0]);
            // P1's own card, manifested under P0's control, is turned face up.
            let t = &mut TestGame::new(2);
            let c = t.library_top(P1, n);
            let kind = mtg_engine::kwa::manifest::MANIFESTED;
            let me = mtg_engine::kwa::manifest::put_face_down(&mut t.g, c, P0, kind, None).unwrap();
            stacked(t, 0, "it entered face down");
            turn_up(t, P0, me, &["Island"; 3], 1);
            let c = t.library_top(P0, "Shock");
            may(t, true);
            t.answer_choose_moved(P0, &[obj(c)]);
            assert_eq!(outcome_lent(t, me), [LOOT, NO]);
        }),
        // "Whenever Giott or another Dwarf you control enters and whenever an Equipment you control
        // enters, you may discard a card. If you do, draw a card."
        ("Giott, King of the Dwarves", |t, n| {
            cr!("608.2c", "205.3m", "205.3g");
            t.hand(P1, "Forest");
            let a = t.hand(P0, "Forest");
            let mut s = None;
            for (i, name) in [n, "Dwarven Miner", "Bonesplitter"].into_iter().enumerate() {
                if i == 2 {
                    jump(t, P1);
                }
                let b = t.hand(P0, "Shock");
                may(t, true);
                t.answer_choose(P0, &[obj(b)]);
                let old = have_now(t);
                // (The last is a token.)
                let id = if i == 2 {
                    arrive_token(t, P0, name)
                } else {
                    arrive(t, P0, name)
                };
                stacked(t, 1, name);
                let s = *s.get_or_insert(id);
                resolve_lent(t, s);
                assert_eq!(change(t, &old), [LOOT, NO], "{name}");
                assert_eq!((t.zone(b), t.zone(a)), (GY, HAND));
                assert_eq!((last_offered(t).len(), choice_bounds(t)), (2 + i, (1, 1)));
            }
            // (A legendary black and red creature.)
            for name in ["Sol Ring", "Grizzly Bears", "Barktooth Warbeard"] {
                enters(t, P0, name, 0);
            }
            enters(t, P1, "Bonesplitter", 0);
            enters(t, P1, "Dwarven Miner", 0);
            // They enter tapped.
            t.battlefield(P1, "Kismet");
            may(t, false);
            let d = doing(t, |t| token_enters(t, P0, "Dwarven Miner", 1));
            assert_eq!(d, [NO, NO]);
            // A red and white one.
            may(t, false);
            let d = doing(t, |t| enters(t, P0, "Koll, the Forgemaster", 1));
            assert_eq!(d, [NO, NO]);
            may(t, false);
            let d = doing(t, |t| enters(t, P0, "Bonesplitter", 1));
            assert_eq!(d, [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [6, 0]);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            may(t, true);
            assert_eq!(doing(t, |t| enters(t, P0, "Bonesplitter", 1)), [NO, NO]);
        }),
        // "Whenever Shadow the Hedgehog or another creature you control with flash or haste dies,
        // draw a card."
        ("Shadow the Hedgehog", |t, n| {
            cr!("603.10a", "700.4");
            let s = borrow(t, n);
            // (A token; P1's card. The legend is black and red.)
            let a = stray(t, "Pouncing Cheetah");
            let b = borrow(t, "Bloodbraid Elf");
            let [c, d, legend] = ["Grizzly Bears", "Raging Cougar", "Barktooth Warbeard"]
                .map(|c| t.battlefield(P0, c));
            let foe = t.battlefield(P1, "Raging Cougar");
            // (An artifact with flash.)
            let trap = t.battlefield(P0, "Springjaw Trap");
            assert_eq!(doing(t, |t| dying(t, a, 1)), [D1, NO]);
            // A red and green one, in a later turn than it entered.
            next_main(t, P1);
            let died = [0, 0, 0, 1];
            let did = doing(t, |t| lent(t, s, 1, |t| t.g.destroy(b, None)));
            assert_eq!(did, [D1, died]);
            for x in [c, legend, foe, trap] {
                dying(t, x, 0);
            }
            goes(t, d, Zone::Exile, 0);
            assert_eq!(doing(t, |t| dying(t, s, 1)), [D1, died]);
            unasked(t);
        }),
        // "Whenever this creature or another Wolf or Werewolf you control dies, draw a card."
        ("Wolfkin Outcast // Wedding Crasher", |t, n| {
            cr!("603.10a", "700.4", "205.3m");
            let s = borrow_back(t, n);
            // (A token; P1's card.)
            let a = stray(t, "Wyluli Wolf");
            let b = borrow(t, "Greater Werewolf");
            let [c, d] = ["Grizzly Bears", "Wyluli Wolf"].map(|c| t.battlefield(P0, c));
            let foe = t.battlefield(P1, "Greater Werewolf");
            assert_eq!(doing(t, |t| dying(t, a, 1)), [D1, NO]);
            // In a later turn than it entered.
            next_main(t, P1);
            let died = [0, 0, 0, 1];
            let did = doing(t, |t| lent(t, s, 1, |t| t.g.destroy(b, None)));
            assert_eq!(did, [D1, died]);
            // A Wolf card, untapped, green and white; a Werewolf token.
            let e = t.battlefield(P0, "Watchwolf");
            assert_eq!(doing(t, |t| dying(t, e, 1)), [[0, 1, -1, 1], NO]);
            let f = stray(t, "Greater Werewolf");
            assert_eq!(doing(t, |t| dying(t, f, 1)), [D1, NO]);
            dying(t, c, 0);
            dying(t, foe, 0);
            goes(t, d, Zone::Exile, 0);
            assert_eq!(t.obj_now(s).chars.name, "Wedding Crasher");
            assert_eq!(doing(t, |t| dying(t, s, 1)), [D1, died]);
            unasked(t);
        }),
        // "Whenever this enchantment or another permanent you control is turned face up, scry 1,
        // then draw a card. This ability triggers only once each turn."
        ("True Identity", |t, n| {
            cr!("708.8", "116.2b", "701.22a", "702.168d");
            // P1's card, which P0 casts face down.
            t.lands(P0, "Wastes", 3);
            let c = theirs(t, n);
            cast_card_as(t, P0, c, CastMethod::FaceDown(K::Disguise), &[], 0);
            t.resolve_all();
            let me = t.g.current(c);
            assert!(t.obj(me).face_down && whose(t, me) == P0);
            let [a, c] = [0, 1].map(|_| face_down(t, "Spined Basher", K::Morph, 0));
            give(t, c, P1);
            let ls = ["Swamp"; 3];
            turn_up(t, P0, a, &ls, 0);
            let go = |t: &mut TestGame| {
                let top = ["Forest", "Shock"].map(|c| t.library_top(P0, c));
                scry_away(t, &[top[1]]);
                assert_eq!(outcome_lent(t, me), [D1, NO]);
                assert!(at_bottom(t, top[1]) && t.zone(top[0]) == HAND);
            };
            // In a later turn than it entered.
            next_main(t, P1);
            next_main(t, P0);
            turn_up(t, P0, me, &["Plains"], 1);
            go(t);
            let d = face_down(t, "Spined Basher", K::Morph, 0);
            turn_up(t, P0, d, &ls, 0);
            // P1's green and white card, manifested under P0's control and tapped.
            next_main(t, P1);
            turn_up(t, P1, c, &ls, 0);
            t.g.turn.priority = Some(P0);
            let x = t.library_top(P1, "Watchwolf");
            let kind = mtg_engine::kwa::manifest::MANIFESTED;
            let x = mtg_engine::kwa::manifest::put_face_down(&mut t.g, x, P0, kind, None).unwrap();
            t.g.recompute();
            tap(t, x);
            turn_up(t, P0, x, &["Forest", "Plains"], 1);
            go(t);
            // A black one, untapped, that entered in an earlier turn.
            next_main(t, P0);
            let d = face_down(t, "Spined Basher", K::Morph, 0);
            next_main(t, P1);
            t.g.turn.priority = Some(P0);
            turn_up(t, P0, d, &ls, 1);
            go(t);
            assert_eq!(scries(t), [1, 1, 1]);
            assert!(only_p0_looks(t));
            unasked(t);
        }),
        // "I, II — You may discard a card. If you do, draw a card."
        ("Summon: G.F. Ifrit", |t, n| {
            cr!("715.2b", "715.2c", "608.2c");
            ruling!(
                "Summon: G.F. Ifrit",
                "For example, the third lore counter put on a Saga causes the chapter III ability to trigger, but chapters I and II won't trigger again."
            );
            ruling!(
                "Summon: G.F. Ifrit",
                "If multiple chapter abilities trigger at the same time, their controller puts them on the stack in any order."
            );
            let s = borrow(t, n);
            t.hand(P1, "Shock");
            let [a, b, c] = ["Forest", "Shock", "Memnite"].map(|c| t.hand(P0, c));
            for (k, x) in [(1, b), (2, a)] {
                if k == 2 {
                    jump(t, P1);
                }
                chapter(t, s, k);
                may(t, true);
                t.answer_choose(P0, &[obj(x)]);
                assert_eq!(outcome_lent(t, s), [LOOT, NO]);
                assert_eq!((t.zone(x), t.zone(c)), (GY, HAND));
                assert_eq!((last_offered(t).len(), choice_bounds(t)), (3, (1, 1)));
                chapter(t, s, k);
                may(t, false);
                assert_eq!(outcome(t), [NO, NO]);
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [4, 0]);
            chapter(t, s, 3);
            assert_eq!(outcome(t), [NO, NO]);
            // I and II at once.
            t.g.objects[s.0 as usize].counters.insert("lore".into(), 0);
            put(t, s, "lore", 2);
            stacked(t, 2, "both chapter abilities");
            may(t, true);
            may(t, true);
            assert_eq!(outcome(t), [[0, 0, -2, 2], NO]);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            chapter(t, s, 1);
            may(t, true);
            assert_eq!(outcome(t), [NO, NO]);
        }),
    ]);
}

/// A new `name` enters under P0's control (P1's card, or a `token`), and one ability triggers,
/// which resolves while P1 controls its source, `src` (that permanent itself if `None`): P0
/// draws the Shock on top of the library and discards it. Returns the permanent.
#[track_caller]
fn loots_as_it_enters(
    t: &mut TestGame,
    name: &str,
    src: Option<ObjectId>,
    token: bool,
) -> ObjectId {
    t.hand(P0, "Forest");
    let c = t.library_top(P0, "Shock");
    may(t, true);
    t.answer_choose_moved(P0, &[obj(c)]);
    let hand = t.hand_size(P0);
    let old = have_now(t);
    let id = if token {
        arrive_token(t, P0, name)
    } else {
        arrive(t, P0, name)
    };
    stacked(t, 1, name);
    resolve_lent(t, src.unwrap_or(id));
    assert_eq!(change(t, &old), [LOOT, NO], "{name}");
    assert_eq!(t.zone(c), GY);
    assert_eq!(
        (last_offered(t).len(), choice_bounds(t)),
        (hand + 1, (1, 1))
    );
    id
}

/// A face-down `name` of P0's in P1's turn.
fn face_down_for(t: &mut TestGame, name: &str) -> ObjectId {
    let ap = t.g.turn.active;
    jump(t, P0);
    let e = face_down(t, name, K::Disguise, 0);
    jump(t, ap);
    t.g.turn.priority = Some(P0);
    e
}
