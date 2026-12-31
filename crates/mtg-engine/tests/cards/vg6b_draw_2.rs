//! Structure-coverage tests (item `verified-gap-6`): abilities that trigger as something
//! dies, transforms, becomes a target, deals combat damage, enters, is turned face up,
//! attacks or is cast, and that draw cards; each alone keeping a round-trip card from being
//! verified.

use super::vg6b_common::*;

/// "Whenever a creature you control with a counter on it deals combat damage to a player,
/// ...": which damage counts, each time with the change `each` for P0; `ready` queues the
/// answers of one ability.
fn counted_creature_connects(
    t: &mut TestGame,
    n: &str,
    each: [i32; 4],
    ready: fn(&mut TestGame, usize),
) {
    cr!("510.3a", "122.1", "603.2c");
    set_life(t, P1, 60);
    let src = borrow(t, n);
    let a = stray(t, "Grizzly Bears");
    untap(t, a);
    let b = t.battlefield(P0, "Alpine Watchdog");
    let foe = t.battlefield(P1, "Hill Giant");
    put(t, a, "charge", 1);
    put(t, foe, "charge", 1);
    ready(t, 1);
    strikes(t, P1, &[a, b], 1);
    assert_eq!(outcome(t), [each, NO]);
    again(t, a);
    // The permanent itself; and two at once.
    put(t, src, "+1/+1", 1);
    put(t, b, "stun", 1);
    ready(t, 2);
    strikes(t, P1, &[src, b], 2);
    let d = doing(t, |t| resolve_lent(t, src));
    assert_eq!(d, [each.map(|x| 2 * x), NO]);
    end_combat(t);
    pings_n(t, a, pl(P1), 0);
    untap(t, a);
    jump(t, P0);
    let wall = t.battlefield(P1, "Wall of Stone");
    blocked_quietly(t, a, wall);
    p1_strikes_quietly(t, foe);
    ready(t, 1);
    hits_you(t, src, 1);
    assert_eq!(outcome(t)[0], each);
}

#[test]
fn a_creature_with_a_counter_deals_combat_damage_or_dies() {
    cr!("603.2", "121.1");
    cases(&[
        // "Whenever a creature you control with a counter on it deals combat damage to a player,
        // draw a card."
        ("Ray Fillet, Wave Warrior", |t, n| {
            counted_creature_connects(t, n, D1, |_, _| ());
            unasked(t);
        }),
        // "Whenever a creature you control with a counter on it deals combat damage to a player,
        // draw a card."
        ("Phlox, Unorthodox Doctor", |t, n| {
            counted_creature_connects(t, n, D1, |_, _| ());
            unasked(t);
        }),
        // "Whenever a creature you control with a counter on it deals combat damage to a player, you
        // draw a card and you lose 1 life."
        ("Yathan Tombguard", |t, n| {
            counted_creature_connects(t, n, D1L1, |_, _| ());
            unasked(t);
        }),
        // "Whenever a creature you control with a counter on it deals combat damage to a player, you
        // may pay {U}. If you do, draw a card."
        ("Venus, Torn Between Worlds", |t, n| {
            cr!("608.2c", "608.2g");
            t.lands(P0, "Forest", 4);
            t.battlefield(P1, "Island");
            counted_creature_connects(t, n, D1, |t, k| {
                for _ in 0..k {
                    t.battlefield(P0, "Island");
                    may(t, true);
                }
            });
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [4, 0]);
            // {U} isn't paid; and can't be.
            next_main(t, P0);
            let v = t.named_on_battlefield(n)[0];
            may(t, false);
            strikes(t, P1, &[v], 1);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!(asked_yes(t, P0), 5);
            again(t, v);
            for i in t.named_on_battlefield("Island") {
                tap(t, i);
            }
            may(t, true);
            strikes(t, P1, &[v], 1);
            assert_eq!(outcome(t), [NO, NO]);
        }),
        // "Whenever a creature you control with a legendary Equipment attached to it deals combat
        // damage to a player, draw a card."
        ("Kassandra, Eagle Bearer", |t, n| {
            cr!("510.3a", "205.4a", "301.5");
            set_life(t, P1, 60);
            let k = borrow(t, n);
            let a = stray(t, "Grizzly Bears");
            untap(t, a);
            let [b, c] = ["Alpine Watchdog", "Memnite"].map(|c| t.battlefield(P0, c));
            let foe = t.battlefield(P1, "Hill Giant");
            let e = t.battlefield(P0, "Blackblade Reforged");
            let f = arrive_token(t, P1, "Blackblade Reforged");
            t.battlefield(P0, "Forest");
            let bone = t.battlefield(P0, "Bonesplitter");
            attach(t, bone, b);
            strikes(t, P1, &[k, a, b, c], 0);
            again(t, k);
            attach(t, e, a);
            attach(t, f, foe);
            [a, b, c].iter().for_each(|x| untap(t, *x));
            strikes(t, P1, &[k, a, b, c], 1);
            assert_eq!(outcome(t), [D1, NO]);
            // An opponent's Equipment, a token, counts; and so does an untapped creature.
            again(t, k);
            attach(t, e, b);
            attach(t, f, k);
            strikes(t, P1, &[b, k], 2);
            assert!(!tapped(t, b));
            let d = doing(t, |t| resolve_lent(t, k));
            assert_eq!(d, [[0, 2, -2, 0], NO]);
            // Two of them; a legendary Aura isn't one.
            let aura = t.battlefield(P0, "In Bolas's Clutches");
            attach(t, aura, c);
            again(t, a);
            attach(t, e, a);
            attach(t, f, a);
            [c, k].iter().for_each(|x| untap(t, *x));
            strikes(t, P1, &[a, c, k], 1);
            assert_eq!(outcome(t), [D1, NO]);
            end_combat(t);
            attach(t, f, foe);
            pings_n(t, a, pl(P1), 0);
            untap(t, a);
            jump(t, P0);
            let wall = t.battlefield(P1, "Wall of Stone");
            blocked_quietly(t, a, wall);
            p1_strikes_quietly(t, foe);
            hits_you(t, a, 1);
            assert_eq!(outcome(t)[0], D1);
            unasked(t);
        }),
        // "Xenos Cunning — Whenever a creature you control with a counter on it dies, draw a card."
        ("The Swarmlord", |t, n| {
            cr!("603.10a", "122.2", "700.4");
            let s = borrow(t, n);
            let v = ["Grizzly Bears", "Memnite", "Sol Ring"].map(|c| t.battlefield(P0, c));
            let big = stray(t, "Hill Giant");
            let foe = t.battlefield(P1, "Grizzly Bears");
            for x in [big, v[1], v[2], foe] {
                put(t, x, "charge", 1);
            }
            jump(t, P1);
            for x in [v[0], v[2], foe] {
                dying(t, x, 0);
            }
            goes(t, v[1], Zone::Exile, 0);
            let d = doing(t, |t| lent(t, s, 1, |t| t.g.destroy(big, None)));
            assert_eq!(d, [D1, NO]);
            // Two at once, itself one of them.
            let b = t.battlefield(P0, "Grizzly Bears");
            put(t, b, "-1/-1", 2);
            put(t, s, "-1/-1", 5);
            stacked(t, 2, "both died");
            assert_eq!(outcome(t), [[0, 2, -2, 0], NO]);
            assert!(!t.on_battlefield(s) && !t.on_battlefield(b));
            unasked(t);
        }),
    ]);
}

#[test]
fn it_dies_transforms_or_something_becomes_a_target() {
    cr!("603.2", "121.1");
    cases(&[
        // "When this Aura is put into a graveyard from the battlefield, you may pay {1}. If you do,
        // scry 1, then draw a card."
        ("Bitter Chill", |t, n| {
            cr!("603.6c", "704.5m", "608.2c", "701.22a");
            ruling!(
                "Bitter Chill",
                "It's put into the graveyard from the stack, not the battlefield, so its last ability won't trigger."
            );
            let bears = t.battlefield(P1, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            let on = |t: &mut TestGame, x| {
                let e = borrow(t, n);
                attach(t, e, x);
                e
            };
            jump(t, P1);
            let [a, b] = [on(t, bears), on(t, giant)];
            let top = ["Forest", "Shock"].map(|c| t.library_top(P0, c));
            // It can't be paid.
            may(t, true);
            assert_eq!(doing(t, |t| dying(t, a, 1)), [NO, [0, 0, 0, 1]]);
            assert_eq!(asked_yes(t, P0), 0);
            let l = t.battlefield(P0, "Forest");
            t.battlefield(P1, "Forest");
            t.clear_answers();
            // The creature dies.
            may(t, true);
            scry_away(t, &[top[1]]);
            t.g.destroy(giant, None);
            stacked(t, 1, "the Aura was put into a graveyard");
            assert_eq!(t.zone(b), Zone::Graveyard(P1));
            assert_eq!(outcome(t), [D1, NO]);
            assert_eq!((scries(t), tapped(t, l)), (vec![1], true));
            assert!(at_bottom(t, top[1]) && t.zone(top[0]) == HAND && only_p0_looks(t));
            untap(t, l);
            may(t, false);
            let a = on(t, bears);
            assert_eq!(doing(t, |t| dying(t, a, 1)), [NO, [0, 0, 0, 1]]);
            assert!(!tapped(t, l));
            let a = on(t, bears);
            goes(t, a, Zone::Hand(P1), 0);
            on(t, bears);
            let e = t.battlefield(P0, "Glorious Anthem");
            dying(t, e, 0);
            // The creature is gone as the Aura spell resolves.
            jump(t, P0);
            let m = t.battlefield(P1, "Memnite");
            let c = cast_n(t, P0, n, &[obj(m)], 0);
            vanish(t, m);
            t.resolve();
            stacked(t, 0, "it was put into a graveyard from the stack");
            assert_eq!(t.zone(c), GY);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
        }),
        // "When this creature transforms into Revealing Eye, target opponent reveals their hand. You
        // may choose a nonland card from it. If you do, that player discards that card, then draws a
        // card."
        ("Concealing Curtains // Revealing Eye", |_, n| {
            cr!("701.27a", "115.1d", "701.20a", "608.2d");
            let t = &mut TestGame::new(3);
            t.hand(P0, "Shock");
            t.hand(P2, "Divination");
            let [a, b, c] = ["Forest", "Shock", "Memnite"].map(|c| t.hand(P1, c));
            let first = borrow(t, n);
            for (pick, want) in [(Some(b), LOOT), (None, NO)] {
                let e = enters(t, P0, n, 0);
                t.lands(P0, "Swamp", 3);
                act(t, P0, e, "transform", &[]).unwrap();
                t.answer_targets(P0, &[pl(P1)]);
                let chosen: Vec<Entity> = pick.iter().map(|x| obj(*x)).collect();
                t.answer_choose(P0, &chosen);
                t.resolve();
                assert_eq!((t.pt(e), t.pt(first)), ((3, 4), (0, 4)));
                stacked(t, 1, "one of them transformed");
                assert_eq!(doing(t, |t| resolve_lent(t, e)), [NO, want, NO]);
                assert_eq!((last_asked(t), choice_bounds(t)), (P0, (0, 1)));
                let offered = last_offered(t);
                if pick.is_some() {
                    assert!(exactly(&offered, &[obj(b), obj(c)]), "nonland");
                }
            }
            for v in target_choices(t, P0) {
                assert!(exactly(&v, &[pl(P1), pl(P2)]));
            }
            assert_eq!(all_bounds(t), [(1, 1); 2]);
            assert!([a, b, c].iter().all(|x| revealed(t, *x)));
            let zones = [a, b, c].map(|x| t.zone(x));
            assert_eq!(zones, [Zone::Hand(P1), Zone::Graveyard(P1), Zone::Hand(P1)]);
            // Another permanent transforms.
            let h = t.battlefield(P0, "Henrika Domnathi // Henrika, Infernal Seer");
            mtg_engine::dfc::transform(&mut t.g, h);
            stacked(t, 0, "another permanent transformed");
            unasked(t);
        }),
        // "Whenever a card leaves your graveyard, draw a card. This ability triggers only once each
        // turn."
        ("Vash, Freelance Archaeologist", |t, n| {
            cr!("603.2c");
            let v = borrow(t, n);
            let c = ["Forest", "Shock", "Memnite", "Divination"].map(|c| t.graveyard(P0, c));
            let d = t.graveyard(P1, "Shock");
            goes(t, d, Zone::Exile, 0);
            let x = t.hand(P0, "Forest");
            goes(t, x, GY, 0);
            // (A token that ceases to exist there isn't a card.)
            let x = arrive_token(t, P0, "Memnite");
            dying(t, x, 0);
            let take = |t: &mut TestGame| {
                t.g.move_object(c[1], HAND, MoveCause::Effect, None);
            };
            assert_eq!(doing(t, |t| lent(t, v, 1, take)), [[0, 2, -1, -1], NO]);
            goes(t, c[3], Zone::Exile, 0);
            // In an opponent's turn, two at once.
            next_main(t, P1);
            for x in [c[0], c[2]] {
                t.g.move_object(x, Zone::Exile, MoveCause::Effect, None);
            }
            stacked(t, 1, "cards left the graveyard");
            assert_eq!(outcome(t), [D1, NO]);
            unasked(t);
        }),
        // "Whenever a creature you control or a creature spell you control becomes the target of a
        // spell or ability an opponent controls, draw a card."
        ("Surrak, Elusive Hunter", |t, n| {
            cr!("115.1", "601.2c", "603.2e");
            let s = borrow(t, n);
            let bears = stray(t, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let foe = t.battlefield(P1, "Hill Giant");
            let tim = t.battlefield(P1, "Prodigal Sorcerer");
            for (p, name, at, k) in [
                (P1, "Disfigure", obj(s), 1),
                (P1, "Shock", obj(foe), 0),
                (P1, "Shock", pl(P0), 0),
                (P1, "Naturalize", obj(ring), 0),
                (P0, "Holy Strength", obj(bears), 0),
                (P0, "Shock", obj(foe), 0),
            ] {
                cast_n(t, p, name, &[at], k);
                down_to(t, 1);
                t.resolve_all();
            }
            // A spell; an ability; two creatures.
            cast_n(t, P1, "Shock", &[obj(bears)], 1);
            // (P1 controls the creature as well as the ability resolves.)
            hand_over(t, bears, P1);
            assert_eq!(doing(t, |t| down_to_lent(t, s, 1)), [D1, NO]);
            hand_over(t, bears, P0);
            t.resolve_all();
            let e = enters(t, P0, "Runeclaw Bear", 0);
            act(t, P1, tim, "deals 1 damage", &[obj(e)]).unwrap();
            stacked(t, 2, "an opponent's ability");
            assert_eq!(outcome(t), [D1, NO]);
            // Spells on the stack.
            let c = cast_theirs(t, "Air Elemental", &[], 0);
            cast_n(t, P1, "Counterspell", &[obj(c)], 1);
            assert_eq!(doing(t, |t| down_to_lent(t, s, 2)), [D1, NO]);
            t.resolve_all();
            let c = cast_n(t, P0, "Divination", &[], 0);
            cast_n(t, P1, "Counterspell", &[obj(c)], 0);
            t.resolve_all();
            let c = t.graveyard(P0, "Memnite");
            casts(t, P1, "Cremate", &[obj(c)], 0);
            jump(t, P1);
            let c = cast_n(t, P1, "Air Elemental", &[], 0);
            cast_n(t, P1, "Counterspell", &[obj(c)], 0);
            t.resolve_all();
            let c = cast_n(t, P1, "Air Elemental", &[], 0);
            cast_n(t, P0, "Counterspell", &[obj(c)], 0);
            t.resolve_all();
            cast_n(t, P1, "Shock", &[obj(e)], 1);
            let old = have_now(t);
            t.resolve();
            assert_eq!(change(t, &old), [D1, NO]);
            unasked(t);
        }),
    ]);
}

#[test]
fn a_permanent_enters_or_is_turned_face_up() {
    cr!("603.6a", "121.1");
    cases(&[
        // "Whenever a creature you control with power equal to its toughness enters, you may pay
        // {1}. If you do, draw a card."
        ("Symmetry Matrix", |t, n| {
            cr!("608.2c", "608.2g");
            ruling!(
                "Symmetry Matrix",
                "those abilities are considered when determining whether or not Symmetry Matrix's ability triggers."
            );
            let m = borrow(t, n);
            t.battlefield(P1, "Forest");
            enters(t, P0, "Savannah Lions", 0);
            enters(t, P0, "Wall of Stone", 0);
            enters(t, P0, "Intangible Virtue", 0);
            enters(t, P1, "Grizzly Bears", 0);
            may(t, true);
            assert_eq!(doing(t, |t| enters(t, P0, "Grizzly Bears", 1)), [NO, NO]);
            assert_eq!(asked_yes(t, P0), 0, "it can't be paid");
            t.clear_answers();
            jump(t, P1);
            let l = t.battlefield(P0, "Forest");
            may(t, false);
            assert_eq!(
                doing(t, |t| token_enters(t, P0, "Grizzly Bears", 1)),
                [NO, NO]
            );
            may(t, true);
            let x = arrive(t, P0, "Air Elemental");
            stacked(t, 1, "it entered");
            assert_eq!(doing(t, |t| resolve_all_lent(t, &[m, x])), [D1, NO]);
            assert!(tapped(t, l));
            // +0/+2: 3/1 becomes 3/3, 2/2 becomes 2/4.
            t.battlefield(P0, "Builder's Blessing");
            untap(t, l);
            enters(t, P0, "Grizzly Bears", 0);
            may(t, true);
            assert_eq!(doing(t, |t| enters(t, P0, "Raptor Companion", 1)), [D1, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
        }),
        // "Whenever a face-down creature you control enters, draw a card."
        ("They Came from the Pipes", |t, n| {
            cr!("708.3", "701.62a");
            use mtg_engine::kwa::manifest::{manifest_dread, put_face_down, MANIFESTED};
            let p = borrow(t, n);
            enters(t, P0, "Spined Basher", 0);
            enters(t, P0, "Memnite", 0);
            let old = have_now(t);
            manifest_dread(&mut t.g, P0, None);
            stacked(t, 1, "a creature was manifested");
            t.resolve_all();
            assert_eq!(change(t, &old), [[0, 1, -3, 1], NO]);
            manifest_dread(&mut t.g, P1, None);
            stacked(t, 0, "an opponent manifested one");
            let e = face_down(t, "Spined Basher", K::Morph, 1);
            turn_up(t, P0, e, &["Swamp", "Swamp", "Swamp"], 0);
            jump(t, P1);
            manifest_dread(&mut t.g, P0, None);
            stacked(t, 1, "in an opponent's turn");
            assert_eq!(outcome(t), [D1, NO]);
            // A card P1 owns, as P1 controls both.
            let c = t.library_top(P1, "Forest");
            let c = put_face_down(&mut t.g, c, P0, MANIFESTED, None).unwrap();
            stacked(t, 1, "P1's card was manifested");
            assert_eq!(doing(t, |t| resolve_all_lent(t, &[p, c])), [D1, NO]);
            // Face down as "a Forest land. (It has no other types or abilities.)"
            t.battlefield(P0, "Yedora, Grave Gardener");
            let x = t.battlefield(P0, "Memnite");
            may(t, true);
            t.g.destroy(x, None);
            stacked(t, 1, "Yedora's ability");
            t.resolve();
            stacked(t, 0, "a face-down land entered");
            let x = t.g.current(x);
            assert!(t.on_battlefield(x) && t.obj(x).face_down);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [1, 0]);
        }),
        // "Whenever a land card is put into your graveyard from your library, you may pay {1}. If
        // you do, draw a card."
        ("Pedantic Learning", |t, n| {
            cr!("603.6", "608.2c", "608.2g");
            let e = borrow(t, n);
            let l = t.battlefield(P0, "Island");
            t.battlefield(P1, "Island");
            let dig = |t: &mut TestGame, c: &str, k| {
                let c = t.library_top(P0, c);
                goes(t, c, GY, k);
            };
            dig(t, "Shock", 0);
            dig(t, "Memnite", 0);
            let x = t.hand(P0, "Forest");
            goes(t, x, GY, 0);
            let x = t.battlefield(P0, "Forest");
            goes(t, x, GY, 0);
            let x = t.library_top(P0, "Forest");
            goes(t, x, Zone::Exile, 0);
            let x = t.library_top(P1, "Forest");
            goes(t, x, Zone::Graveyard(P1), 0);
            may(t, false);
            assert_eq!(doing(t, |t| dig(t, "Forest", 1)), [[0, 0, 0, 1], NO]);
            may(t, true);
            let x = t.library_top(P0, "Forest");
            let bin = |t: &mut TestGame| {
                t.g.move_object(x, GY, MoveCause::Effect, None);
            };
            assert_eq!(doing(t, |t| lent(t, e, 1, bin)), [[0, 1, -2, 1], NO]);
            assert!(tapped(t, l));
            may(t, true);
            assert_eq!(doing(t, |t| dig(t, "Dryad Arbor", 1)), [[0, 0, 0, 1], NO]);
            t.clear_answers();
            // Two at once, in an opponent's turn.
            jump(t, P1);
            t.lands(P0, "Island", 2);
            t.library_top(P0, "Forest");
            t.library_top(P0, "Darksteel Citadel");
            [true, true].iter().for_each(|y| may(t, *y));
            let old = have_now(t);
            t.g.mill(P0, 3);
            stacked(t, 2, "two lands were milled");
            t.resolve_all();
            assert_eq!(change(t, &old), [[0, 2, -5, 3], NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [4, 0]);
        }),
        // "Whenever a non-Human creature enters, you may pay {1}. If you do, draw a card."
        ("Uhura, Xenolinguist", |t, n| {
            cr!("205.3m", "608.2c", "608.2g");
            // It's Human itself.
            enters(t, P0, n, 0);
            t.battlefield(P1, "Forest");
            enters(t, P0, "Prodigal Sorcerer", 0);
            token_enters(t, P0, "Prodigal Sorcerer", 0);
            enters(t, P1, "Border Guard", 0);
            enters(t, P0, "Intangible Virtue", 0);
            may(t, true);
            assert_eq!(doing(t, |t| enters(t, P0, "Memnite", 1)), [NO, NO]);
            assert_eq!(asked_yes(t, P0), 0, "it can't be paid");
            t.clear_answers();
            jump(t, P1);
            let ls = t.lands(P0, "Forest", 2);
            for (p, yes, d) in [(P1, true, D1), (P0, false, NO), (P0, true, D1)] {
                may(t, yes);
                let come = if p == P1 { token_enters } else { enters };
                assert_eq!(doing(t, |t| come(t, p, "Grizzly Bears", 1)), [d, NO]);
            }
            assert!(ls.iter().all(|l| tapped(t, *l)));
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
        }),
        // "Whenever a nontoken creature you control enters during combat, draw a card."
        ("The Blue Spirit", |t, n| {
            cr!("506.1", "111.1");
            let b = borrow(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            enters(t, P0, "Memnite", 0);
            t.advance_to(P0, Step::BeginningOfCombat);
            assert_eq!(doing(t, |t| enters(t, P0, "Memnite", 1)), [D1, NO]);
            jump(t, P0);
            attacks(t, &[bears], 0);
            enters(t, P1, "Memnite", 0);
            enters(t, P0, "Sol Ring", 0);
            let old = all_tokens(t, P0).len();
            cast_n(t, P0, "Raise the Alarm", &[], 0);
            t.resolve();
            stacked(t, 0, "tokens entered");
            assert_eq!(all_tokens(t, P0).len(), old + 2);
            assert_eq!(doing(t, |t| enters(t, P0, "Hill Giant", 1)), [D1, NO]);
            t.advance_to(P0, Step::EndOfCombat);
            // Itself, but not as a token.
            vanish(t, b);
            let b = token_enters(t, P0, n, 0);
            vanish(t, b);
            assert_eq!(doing(t, |t| enters_lent(t, n, 1)), [D1, NO]);
            t.advance_to(P0, Step::PostcombatMain);
            enters(t, P0, "Memnite", 0);
            t.advance_to(P1, Step::BeginningOfCombat);
            assert_eq!(doing(t, |t| enters(t, P0, "Memnite", 1)), [D1, NO]);
            unasked(t);
        }),
        // "Whenever a permanent you control is turned face up, you draw a card and you lose 1 life."
        ("Roshan, Hidden Magister", |t, n| {
            cr!("708.8", "116.2b");
            use mtg_engine::kwa::manifest::{put_face_down, MANIFESTED};
            let r = borrow(t, n);
            let ls = ["Swamp"; 3];
            let [a, b, c] = [0, 1, 2].map(|_| face_down(t, "Spined Basher", K::Morph, 0));
            give(t, b, P1);
            turn_up(t, P0, a, &ls, 1);
            assert_eq!(outcome(t), [D1L1, NO]);
            // A tapped one, P1's card, as P1 controls both.
            let x = t.library_top(P1, "Baleful Strix");
            let x = put_face_down(&mut t.g, x, P0, MANIFESTED, None).unwrap();
            tap(t, x);
            turn_up(t, P0, x, &["Island", "Swamp"], 1);
            assert_eq!(doing(t, |t| resolve_all_lent(t, &[r, x])), [D1L1, NO]);
            // Itself.
            vanish(t, r);
            let x = t.library_top(P0, n);
            let x = put_face_down(&mut t.g, x, P0, MANIFESTED, None).unwrap();
            turn_up(t, P0, x, &["Swamp"; 4], 1);
            assert_eq!(outcome(t), [D1L1, NO]);
            next_main(t, P1);
            turn_up(t, P1, b, &ls, 0);
            t.g.turn.priority = Some(P0);
            turn_up(t, P0, c, &ls, 1);
            assert_eq!(outcome(t), [D1L1, NO]);
            unasked(t);
        }),
        // "Whenever a Spider you control enters, draw a card. This ability triggers only once each
        // turn."
        ("Mary Jane Watson", |t, n| {
            cr!("205.3m", "603.2c");
            let m = borrow(t, n);
            enters(t, P0, "Memnite", 0);
            enters(t, P1, "Giant Spider", 0);
            assert_eq!(doing(t, |t| enters(t, P0, "Giant Spider", 1)), [D1, NO]);
            enters(t, P0, "Giant Spider", 0);
            next_main(t, P1);
            let x = arrive_token(t, P0, "Giant Spider");
            stacked(t, 1, "a token entered");
            assert_eq!(doing(t, |t| resolve_all_lent(t, &[m, x])), [D1, NO]);
            enters(t, P0, "Giant Spider", 0);
            unasked(t);
        }),
        // "Alliance — Whenever another creature you control enters, scry 1. If this is the second
        // time this ability has resolved this turn, draw a card instead."
        ("Rumor Gatherer", |t, n| {
            cr!("603.6a", "207.2c", "701.22a", "608.2c");
            let g = enters(t, P0, n, 0);
            enters(t, P1, "Memnite", 0);
            enters(t, P0, "Sol Ring", 0);
            for p in [P0, P1] {
                let c = t.library_top(P0, "Shock");
                scry_away(t, &[c]);
                let x = arrive(t, P0, "Memnite");
                stacked(t, 1, "it entered");
                assert_eq!(doing(t, |t| resolve_all_lent(t, &[g, x])), [NO, NO]);
                let k = 2 * p.0 as usize;
                assert_eq!((scries(t), at_bottom(t, c)), (vec![1; k + 1], true));
                let x = arrive_token(t, P0, "Hill Giant");
                stacked(t, 1, "it entered");
                assert_eq!(doing(t, |t| resolve_all_lent(t, &[g, x])), [D1, NO]);
                assert_eq!(doing(t, |t| enters(t, P0, "Memnite", 1)), [NO, NO]);
                assert_eq!(scries(t), vec![1; k + 2]);
                next_main(t, P1);
            }
            assert!(only_p0_looks(t));
            // "This ability" is each one's own: the second time for one, the first for the other.
            enters(t, P0, n, 1);
            assert_eq!(doing(t, |t| enters(t, P0, "Memnite", 2)), [D1, NO]);
            assert_eq!(scries(t), vec![1; 6]);
            unasked(t);
        }),
        // "Whenever another legendary Elf you control enters, draw two cards, then discard a card."
        ("Thranduil, the Elvenking", |t, n| {
            cr!("205.3m", "205.4a", "701.9b");
            let th = enters(t, P0, n, 0);
            assert!(t.on_battlefield(th));
            enters(t, P0, "Elvish Mystic", 0);
            enters(t, P0, "Barktooth Warbeard", 0);
            let x = enters(t, P1, "Kaysa", 0);
            vanish(t, x);
            t.hand(P1, "Forest");
            jump(t, P1);
            let kept = t.hand(P0, "Forest");
            let [b, a] = ["Shock", "Memnite"].map(|c| t.library_top(P0, c));
            t.answer_choose_moved(P0, &[obj(b)]);
            let x = arrive(t, P0, "Kaysa");
            stacked(t, 1, "it entered");
            let d = doing(t, |t| resolve_all_lent(t, &[th, x]));
            assert_eq!(d, [[0, 1, -2, 1], NO]);
            assert_eq!([kept, a, b].map(|x| t.zone(x)), [HAND, HAND, GY]);
            assert_eq!((last_offered(t).len(), choice_bounds(t)), (3, (1, 1)));
            // A Selesnya one, a token.
            let d = doing(t, |t| token_enters(t, P0, "Rhys the Redeemed", 1));
            assert_eq!(d, [[0, 1, -2, 1], NO]);
            unasked(t);
        }),
        // "Whenever one or more artifact creatures you control die, draw a card. This ability
        // triggers only once each turn."
        ("Thopter Shop", |t, n| {
            cr!("603.2c", "603.10a", "700.4");
            let s = borrow(t, n);
            let die = |t: &mut TestGame, p, c: &str, k| {
                let x = t.battlefield(p, c);
                doing(t, |t| dying(t, x, k))
            };
            die(t, P0, "Sol Ring", 0);
            die(t, P0, "Grizzly Bears", 0);
            die(t, P1, "Memnite", 0);
            let x = t.battlefield(P0, "Memnite");
            goes(t, x, Zone::Exile, 0);
            let v = [0, 1].map(|_| t.battlefield(P0, "Memnite"));
            v.iter().for_each(|x| put(t, *x, "-1/-1", 1));
            stacked(t, 1, "two died at once");
            assert_eq!(outcome(t), [D1, NO]);
            die(t, P0, "Memnite", 0);
            next_main(t, P1);
            let x = stray(t, "Memnite");
            let d = doing(t, |t| lent(t, s, 1, |t| t.g.destroy(x, None)));
            assert_eq!(d, [D1, NO]);
            die(t, P0, "Memnite", 0);
            unasked(t);
        }),
    ]);
}

#[test]
fn a_player_draws_casts_flips_or_loses_life() {
    cr!("603.2", "121.1");
    cases(&[
        // "Whenever a player casts a spell, that player may pay {2}. If the player does, they draw a
        // card."
        ("Unifying Theory", |_, n| {
            cr!("601.2i", "608.2c", "608.2g");
            let t = &mut TestGame::new(3);
            borrow(t, n);
            // One mana isn't enough.
            for p in [P0, P1] {
                t.battlefield(p, "Wastes");
            }
            t.lands(P2, "Wastes", 2);
            let shock = |t: &mut TestGame, p| {
                let s = cast_n(t, p, "Shock", &[pl(P2)], 1);
                // (P2 has gained control of the spell.)
                hand_over(t, s, P2);
                let old = have_now(t);
                t.resolve();
                let d = change(t, &old);
                t.resolve_all();
                d
            };
            assert_eq!(shock(t, P1), [NO; 3]);
            assert_eq!([P0, P1, P2].map(|p| asked_yes(t, p)), [0; 3]);
            for (p, i) in [(P1, 1), (P0, 0)] {
                let l = t.battlefield(p, "Wastes");
                t.answer_yes(p, false);
                assert_eq!(shock(t, p), [NO; 3]);
                assert!(!tapped(t, l));
                t.answer_yes(p, true);
                let mut want = [NO; 3];
                want[i] = D1;
                assert_eq!(shock(t, p), want);
                assert!(tapped(t, l));
            }
            assert_eq!([P0, P1, P2].map(|p| asked_yes(t, p)), [2, 2, 0]);
            casts(t, P0, "Memnite", &[], 1);
        }),
        // "Whenever a player draws their second card each turn, you draw a card."
        ("King T'Challa // Black Panther, Hope Enduring", |t, n| {
            cr!("121.2", "603.2c");
            borrow(t, n);
            draws_n(t, P1, 1, 0);
            assert_eq!(doing(t, |t| draws_n(t, P1, 1, 1)), [D1, D1]);
            draws_n(t, P1, 1, 0);
            // (That was P0's first.)
            assert_eq!(doing(t, |t| draws_n(t, P0, 1, 1)), [[0, 2, -2, 0], NO]);
            draws_n(t, P0, 1, 0);
            // A new turn, in which P1 has drawn one.
            next_main(t, P1);
            assert_eq!(doing(t, |t| draws_n(t, P1, 2, 1)), [D1, [0, 2, -2, 0]]);
            unasked(t);
        }),
        // "Whenever a player wins a coin flip, draw a card."
        ("Zndrsplt, Eye of Wisdom", |t, n| {
            cr!("705.2");
            ruling!(
                "Zndrsplt, Eye of Wisdom",
                "If an effect has a player flip a coin but refers to whether the flip came up heads or tails, that flip has no winner or loser."
            );
            ruling!(
                "Zndrsplt, Eye of Wisdom",
                "If that player loses the flip, nobody wins the flip."
            );
            borrow(t, n);
            // "Flip a coin. If you win the flip, ... deals 1 damage to each creature and each
            // player. If you lose the flip, each player draws a card."
            for (p, win, k) in [(P0, true, 1), (P0, false, 0), (P1, true, 1), (P1, false, 0)] {
                jump(t, p);
                cast_n(t, p, "Winter Sky", &[], 0);
                t.g.dice.loaded_coins.push_back(win);
                t.resolve();
                stacked(t, k, "a coin was flipped");
                assert_eq!(outcome(t), [if win { D1 } else { NO }, NO]);
            }
            // "If it comes up heads, counter target instant or sorcery spell."
            let s = cast_n(t, P1, "Shock", &[pl(P0)], 0);
            let c = t.hand(P0, "Odds // Ends");
            t.battlefield(P0, "Island");
            t.battlefield(P0, "Mountain");
            cast_card_as(t, P0, c, CastMethod::Half(0), &[obj(s)], 0);
            t.g.dice.loaded_coins.push_back(true);
            t.resolve();
            stacked(t, 0, "the coin came up heads");
            // Its own: two wins, then a loss.
            t.g.dice.loaded_coins.extend([true, true, false]);
            trigger_at(t, P0, Step::BeginningOfCombat, 1);
            t.resolve();
            stacked(t, 2, "two flips were won");
            assert_eq!(outcome(t), [[0, 2, -2, 0], NO]);
            // An opponent wins one in your turn.
            cast_n(t, P1, "Puppet's Verdict", &[], 0);
            t.g.dice.loaded_coins.push_back(true);
            t.resolve();
            stacked(t, 1, "an opponent won a flip");
            unasked(t);
        }),
        // "Whenever a time counter is removed from this card while it's exiled, draw a card."
        ("Aeon Chronicler", |t, n| {
            cr!("702.62a", "113.6b", "603.2c");
            ruling!(
                "Aeon Chronicler",
                "both its triggered ability and the \"you may cast this spell\" part of the suspend ability will trigger."
            );
            let a = t.exile(P0, n);
            let other = t.exile(P0, "Rift Bolt");
            let b = borrow(t, n);
            for x in [a, b] {
                put(t, x, "time", 2);
                put(t, x, "charge", 1);
            }
            put(t, other, "time", 5);
            t.g.remove_counters(obj(a), "charge", 1);
            t.g.remove_counters(obj(b), "time", 1);
            stacked(t, 0, "other counters, or on the battlefield");
            // In an opponent's turn.
            put(t, a, "time", 1);
            jump(t, P1);
            t.g.remove_counters(obj(a), "time", 1);
            stacked(t, 1, "a time counter was removed");
            assert_eq!(outcome(t), [D1, NO]);
            // "Remove two time counters from target permanent or suspended card."
            put(t, a, "time", 2);
            modes(t, &[2]);
            cast_n(t, P1, "Fury Charm", &[obj(a)], 0);
            t.resolve();
            stacked(t, 2, "two time counters were removed");
            assert_eq!(outcome(t), [[0, 2, -2, 0], NO]);
            // Each of two suspended cards loses one.
            for (left, k) in [(1, 1), (0, 2)] {
                trigger_at(t, P0, Step::Upkeep, 2);
                t.resolve();
                t.resolve();
                stacked(t, k, "the time counters were removed");
                assert_eq!((t.counters(a, "time"), on_stack_from(t, a)), (left, k));
                may(t, false);
                assert_eq!(outcome(t), [D1, NO]);
                t.clear_answers();
            }
            assert_eq!(t.zone(a), Zone::Exile);
        }),
        // "Whenever an opponent casts a black spell, you may pay {G}{G}. If you do, you draw a
        // card."
        ("Freyalise's Charm", |t, n| {
            cr!("601.2i", "105.2", "608.2c", "608.2g");
            borrow(t, n);
            let giant = t.battlefield(P1, "Hill Giant");
            casts(t, P0, "Disfigure", &[obj(giant)], 0);
            p1_casts(t, "Divination", &[], 0);
            p1_casts(t, "Memnite", &[], 0);
            // {G}{G} can't be paid.
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Swamp");
            may(t, true);
            assert_eq!(
                doing(t, |t| p1_casts(t, "Walking Corpse", &[], 1)),
                [NO, NO]
            );
            assert_eq!(asked_yes(t, P0), 0);
            t.clear_answers();
            let l = t.battlefield(P0, "Forest");
            t.lands(P1, "Forest", 2);
            may(t, false);
            assert_eq!(
                doing(t, |t| p1_casts(t, "Walking Corpse", &[], 1)),
                [NO, NO]
            );
            assert!(!tapped(t, l));
            may(t, true);
            let b = t.battlefield(P1, "Grizzly Bears");
            let d = doing(t, |t| casts(t, P1, "Terminate", &[obj(b)], 1));
            assert_eq!(d, [D1, [0, 0, 0, 2]]);
            assert!(tapped(t, l));
            // Again, in P1's turn.
            t.lands(P0, "Forest", 2);
            may(t, true);
            let d = doing(t, |t| p1_casts(t, "Walking Corpse", &[], 1));
            assert_eq!(d, [D1, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
        }),
        // "Whenever an opponent casts a noncreature spell, you may draw a card unless that player
        // pays {4}."
        ("Mystic Remora", |_, n| {
            cr!("601.2i", "608.2c", "118.12a");
            let t = &mut TestGame::new(3);
            let r = borrow(t, n);
            casts(t, P0, "Reach Through Mists", &[], 0);
            jump(t, P1);
            casts(t, P1, "Memnite", &[], 0);
            let recall = |t: &mut TestGame, p| {
                let s = cast_n(t, p, "Reach Through Mists", &[], 1);
                // (Another opponent has gained control of the spell.)
                hand_over(t, s, if p == P1 { P2 } else { P1 });
                let d = doing(t, |t| down_to_lent(t, r, 1));
                t.resolve_all();
                d
            };
            // {4} can't be paid.
            t.lands(P1, "Wastes", 3);
            t.lands(P2, "Wastes", 4);
            may(t, true);
            assert_eq!(recall(t, P1), [D1, NO, NO]);
            assert_eq!([P0, P1, P2].map(|p| asked_yes(t, p)), [1, 0, 0]);
            // It isn't paid; and P0 may decline.
            let l = t.battlefield(P1, "Wastes");
            for yes in [true, false] {
                t.answer_yes(P1, false);
                may(t, yes);
                assert_eq!(recall(t, P1), [if yes { D1 } else { NO }, NO, NO]);
                assert!(!tapped(t, l));
            }
            // It's paid.
            t.answer_yes(P1, true);
            assert_eq!(recall(t, P1), [NO; 3]);
            assert!(tapped(t, l));
            t.answer_yes(P2, true);
            assert_eq!(recall(t, P2), [NO; 3]);
            let asked = [P0, P1, P2].map(|p| asked_yes(t, p));
            assert_eq!(asked[1..], [3, 1]);
            jump(t, P1);
            may(t, true);
            assert_eq!(doing(t, |t| casts(t, P1, "Sol Ring", &[], 1))[0], D1);
        }),
        // "Whenever an opponent loses life during your turn, you draw that many cards."
        ("Kefka, Court Mage // Kefka, Ruler of Ruin", |_, n| {
            cr!("119.3", "120.3a", "603.2c");
            let t = &mut TestGame::new(3);
            borrow_back(t, n);
            let src = t.battlefield(P0, "Hill Giant");
            t.g.lose_life(P1, 3);
            stacked(t, 1, "an opponent lost life");
            assert_eq!(outcome(t), [[0, 3, -3, 0], NO, NO]);
            t.g.deal_damage(src, pl(P2), 2, false);
            stacked(t, 1, "an opponent was dealt damage");
            assert_eq!(outcome(t), [[0, 2, -2, 0], NO, NO]);
            t.g.lose_life(P0, 3);
            t.g.gain_life(P1, 3);
            stacked(t, 0, "you lost life, an opponent gained life");
            casts(t, P0, "Winter Sky", &[], 0);
            jump(t, P1);
            t.g.lose_life(P1, 3);
            t.g.lose_life(P2, 3);
            stacked(t, 0, "not in your turn");
            unasked(t);
        }),
    ]);
}

#[test]
fn something_attacks_and_cards_are_drawn() {
    cr!("508.1m", "121.1");
    cases(&[
        // "Whenever a Samurai or Warrior you control attacks alone, you may discard a card. If you
        // do, draw a card."
        ("Akki Ronin", |t, n| {
            cr!("506.5", "205.3m", "608.2c");
            let r = borrow(t, n);
            let [w, bears] = ["Fearless Halberdier", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
            let foe = t.battlefield(P1, "Fearless Halberdier");
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            attack_n(t, &[bears], 0);
            again(t, bears);
            attack_n(t, &[r, w], 0);
            again(t, w);
            may(t, true);
            t.answer_choose(P0, &[obj(a)]);
            attack_n(t, &[w], 1);
            assert_eq!(outcome(t), [LOOT, NO]);
            offered_cards(t, (1, 1), &[a, b]);
            again(t, r);
            may(t, false);
            attack_n(t, &[r], 1);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
            // A Samurai and a Warrior, tokens with vigilance, as P1 controls all of them.
            for c in ["Konda, Lord of Eiganjo", "Herald of Dromoka"] {
                let x = stray(t, c);
                again(t, x);
                may(t, true);
                attack_n(t, &[x], 1);
                assert!(!tapped(t, x));
                assert_eq!(doing(t, |t| resolve_all_lent(t, &[r, x])), [LOOT, NO]);
            }
            // The hand is empty.
            again(t, r);
            attack_n(t, &[r], 1);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            may(t, true);
            assert_eq!(outcome(t), [NO, NO]);
            t.clear_answers();
            p1_attacks_quietly(t, foe);
        }),
        // "Whenever enchanted creature attacks, you draw a card and lose 1 life."
        ("Coercive Impetus", |_, n| {
            cr!("303.4", "508.3a");
            let t = &mut TestGame::new(3);
            let [a, b] = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P1, c));
            let e = borrow(t, n);
            attach(t, e, a);
            jump(t, P1);
            attack_as(t, &[(b, pl(P2)), (a, pl(P2))], 1);
            assert_eq!(outcome(t), [D1L1, NO, NO]);
            again(t, b);
            tap(t, a);
            attack_as(t, &[(b, pl(P2))], 0);
            // Each time it attacks.
            again(t, a);
            attack_as(t, &[(a, pl(P2))], 1);
            assert_eq!(doing(t, |t| resolve_lent(t, e)), [D1L1, NO, NO]);
            let mine = t.battlefield(P0, "Hill Giant");
            attach(t, e, mine);
            next_main(t, P0);
            attack_as(t, &[(mine, pl(P1))], 1);
            assert_eq!(outcome(t), [D1L1, NO, NO]);
            unasked(t);
        }),
        // "Whenever the Ring tempts you, if you chose a creature other than Gandalf as your
        // Ring-bearer, draw a card."
        ("Gandalf, Friend of the Shire", |t, n| {
            cr!("701.54a", "701.54d", "603.4");
            use mtg_engine::kwa::ring::tempt;
            ruling!(
                "Gandalf, Friend of the Shire",
                "If the creature you choose as your Ring-bearer was already your Ring-bearer, that still counts"
            );
            let g = borrow(t, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let go = |t: &mut TestGame, p, on: ObjectId, k| {
                t.answer_choose(p, &[obj(on)]);
                assert_eq!(tempt(&mut t.g, p, None), Some(on));
                stacked(t, k, "the Ring tempted a player");
                t.clear_answers();
                outcome(t)
            };
            assert_eq!(go(t, P0, g, 0), [NO, NO]);
            let bears = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(go(t, P0, g, 0), [NO, NO]);
            assert_eq!(go(t, P0, bears, 1), [D1, NO]);
            jump(t, P1);
            assert_eq!(go(t, P0, bears, 1), [D1, NO]);
            assert_eq!(go(t, P1, theirs, 0), [NO, NO]);
            // P1 controls both creatures as the ability resolves.
            t.answer_choose(P0, &[obj(bears)]);
            tempt(&mut t.g, P0, None);
            stacked(t, 1, "the Ring tempted P0");
            let d = doing(t, |t| resolve_all_lent(t, &[g, bears]));
            assert_eq!(d, [D1, NO]);
            // Gandalf is all there is; then there's no creature.
            vanish(t, bears);
            assert_eq!(go(t, P0, g, 0), [NO, NO]);
            let star = t.battlefield(P0, "One with the Stars");
            attach(t, star, g);
            assert_eq!(tempt(&mut t.g, P0, None), None);
            stacked(t, 0, "no creature was chosen");
            unasked(t);
        }),
        // "Whenever you attack enchanted player, that player loses 2 life. You draw a card and gain
        // 2 life."
        ("Archnemesis", |_, n| {
            cr!("508.3e", "303.4");
            let t = &mut TestGame::new(3);
            let e = t.battlefield(P2, n);
            give(t, e, P0);
            assert!(t.g.attach(e, pl(P1)));
            let v = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P0, c));
            let dog = stray(t, "Alpine Watchdog");
            untap(t, dog);
            let jace = t.battlefield(P1, "Jace Beleren");
            let foe = t.battlefield(P2, "Hill Giant");
            let want = [[2, 1, -1, 0], [-2, 0, 0, 0], NO];
            attack_as(t, &[(dog, pl(P2)), (v[0], pl(P1)), (v[1], pl(P1))], 1);
            // P2 controls it as the ability resolves (P1 is an opponent of theirs too).
            give(t, e, P2);
            assert_eq!(outcome(t), want);
            give(t, e, P0);
            end_combat(t);
            jump(t, P0);
            v.iter().for_each(|x| untap(t, *x));
            attack_as(t, &[(v[0], pl(P2)), (v[1], obj(jace))], 0);
            again(t, dog);
            attack_as(t, &[(dog, pl(P1))], 1);
            assert!(!tapped(t, dog));
            assert_eq!(outcome(t), want);
            next_main(t, P2);
            attack_as(t, &[(foe, pl(P1))], 0);
            unasked(t);
        }),
        // "Whenever you attack, if a Pirate and a Vehicle attacked this combat, draw three cards,
        // then discard two cards."
        ("Fearless Swashbuckler", |t, n| {
            cr!("508.3d", "603.4", "205.3m", "701.9b");
            ruling!(
                "Fearless Swashbuckler",
                "If you attack with a single creature that is both a Pirate and a Vehicle, the last ability triggers."
            );
            set_life(t, P1, 60);
            let s = borrow(t, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let car = t.battlefield(P0, "Sleek Schooner");
            let crew_it = |t: &mut TestGame| {
                untap(t, car);
                untap(t, s);
                let c = t.battlefield(P0, "Memnite");
                crew(t, car, &[c]);
            };
            attack_n(t, &[s, bears], 0);
            again(t, bears);
            crew_it(t);
            attack_n(t, &[car, bears], 0);
            again(t, bears);
            crew_it(t);
            let kept = t.hand(P0, "Forest");
            t.hand(P1, "Forest");
            let [c, b, a] = ["Shock", "Memnite", "Swamp"].map(|c| t.library_top(P0, c));
            // Two of each.
            let more = ["Swab Goblin", "Sleek Schooner"].map(|c| t.battlefield(P0, c));
            let c2 = t.battlefield(P0, "Memnite");
            crew(t, more[1], &[c2]);
            t.answer_choose_moved(P0, &[obj(a), obj(kept)]);
            attack_n(t, &[car, s, more[0], more[1]], 1);
            assert_eq!(outcome(t), [[0, 1, -3, 2], NO]);
            assert_eq!((last_offered(t).len(), choice_bounds(t)), (4, (2, 2)));
            assert_eq!([a, b, c, kept].map(|x| t.zone(x)), [GY, HAND, HAND, GY]);
            // Again this turn: tokens P1 made, with vigilance.
            let v = ["Iguana Parrot", "Heart of Kiran"].map(|c| stray(t, c));
            again(t, v[0]);
            untap(t, v[1]);
            let c2 = t.battlefield(P0, "Craw Wurm");
            crew(t, v[1], &[c2]);
            attack_n(t, &v, 1);
            assert_eq!(v.map(|x| tapped(t, x)), [false; 2]);
            assert_eq!(doing(t, |t| resolve_lent(t, s)), [[0, 1, -3, 2], NO]);
            // "As this enchantment enters, choose a creature type. Creatures you control are the
            // chosen type in addition to their other types."
            end_combat(t);
            choose_type(t, "Pirate");
            enters(t, P0, "Arcane Adaptation", 0);
            again(t, v[1]);
            attack_n(t, &v[1..], 1);
            assert_eq!(outcome(t), [[0, 1, -3, 2], NO]);
            for x in t.named_on_battlefield("Arcane Adaptation") {
                vanish(t, x);
            }
            end_combat(t);
            let foes = ["Fearless Swashbuckler", "Sleek Schooner"].map(|c| t.battlefield(P1, c));
            next_main(t, P1);
            let c = t.battlefield(P1, "Memnite");
            tap_for(t, P1, foes[1], "Crew", &[c]).unwrap();
            attack_n(t, &foes, 1);
            assert_eq!(outcome(t), [NO, [0, 1, -3, 2]], "theirs");
            unasked(t);
        }),
        // "Whenever you attack, you may discard a card. If you do, draw a card."
        ("Cool but Rude", |t, n| {
            cr!("508.3d", "608.2c");
            let e = borrow(t, n);
            let v = ["Grizzly Bears", "Hill Giant"].map(|c| t.battlefield(P0, c));
            let foe = t.battlefield(P1, "Hill Giant");
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            may(t, true);
            t.answer_choose(P0, &[obj(b)]);
            attack_n(t, &v, 1);
            assert_eq!(doing(t, |t| resolve_lent(t, e)), [LOOT, NO]);
            offered_cards(t, (1, 1), &[a, b]);
            again(t, v[0]);
            may(t, false);
            attack_n(t, &v[..1], 1);
            assert_eq!(outcome(t), [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
            // The hand is empty.
            again(t, v[0]);
            attack_n(t, &v[..1], 1);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            may(t, true);
            assert_eq!(outcome(t), [NO, NO]);
            t.clear_answers();
            p1_attacks_quietly(t, foe);
        }),
        // "Whenever you attack, you may sacrifice another creature. If you do, draw a card, then
        // Klingons and Warriors you control get +2/+2 until end of turn."
        ("Kor, Cause of Vengeance", |t, n| {
            cr!("508.3d", "608.2c", "701.21a", "611.2c", "514.2");
            let k = borrow(t, n);
            let [war, bears] =
                ["Fearless Halberdier", "Grizzly Bears"].map(|c| t.battlefield(P0, c));
            let [pilot, war2, food] =
                ["Warship Flight Crew", "Fearless Halberdier", "Hill Giant"].map(|c| stray(t, c));
            untap(t, war2);
            let crew = t.battlefield(P0, "Warship Flight Crew");
            t.battlefield(P0, "Sol Ring");
            let memnite = t.battlefield(P0, "Memnite");
            let foe = t.battlefield(P1, "Fearless Halberdier");
            may(t, false);
            attack_n(t, &[bears], 1);
            assert_eq!(outcome(t), [NO, NO]);
            again(t, bears);
            may(t, true);
            t.answer_choose(P0, &[obj(food)]);
            attack_n(t, &[bears, war], 1);
            assert_eq!(outcome(t), [D1, NO]);
            offered_cards(t, (1, 1), &[pilot, crew, war, war2, bears, food, memnite]);
            assert!(!t.on_battlefield(food));
            let late = t.battlefield(P0, "Fearless Halberdier");
            let v = [k, pilot, war, war2, bears, foe, late];
            let now = [(6, 6), (4, 4), (5, 4), (5, 4), (2, 2), (3, 2), (3, 2)];
            assert_eq!(pts(t, v), now);
            assert_eq!(t.pt(crew), (4, 4));
            // Again this turn, as P1 controls Kor.
            again(t, bears);
            may(t, true);
            t.answer_choose(P0, &[obj(memnite)]);
            attack_n(t, &[bears], 1);
            let d = doing(t, |t| resolve_lent(t, k));
            assert_eq!(d, [[0, 1, -1, 1], NO]);
            let now = [(6, 6), (6, 6), (7, 6), (7, 6), (2, 2), (3, 2), (5, 4)];
            assert_eq!(pts(t, v), now);
            t.advance_to(P0, Step::End);
            assert_eq!(pts(t, [k, pilot, war]), [(6, 6), (6, 6), (7, 6)]);
            next_main(t, P1);
            assert_eq!(pts(t, [k, pilot, war]), [(4, 4), (2, 2), (3, 2)]);
            p1_attacks_quietly(t, foe);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
        }),
    ]);
}

#[test]
fn you_cast_a_spell_and_draw() {
    cr!("601.2i", "603.2", "121.1");
    cases(&[
        // "Whenever you cast a creature spell, if three or more mana from creatures was spent to
        // cast it, draw a card."
        ("Inga and Esika", |t, n| {
            cr!("603.4", "106.3");
            let i = borrow(t, n);
            tap(t, i);
            // The new `h` ({3}{R}) is cast for mana of the new creatures `c` and `l` Mountains.
            let giant = |t: &mut TestGame, h: ObjectId, c: &[&str], l: usize, k: usize| {
                for x in c {
                    t.battlefield(P0, x);
                }
                t.lands(P0, "Mountain", l);
                cast_card_as(t, P0, h, CastMethod::Normal, &[], k);
                let d = doing(t, |t| down_to_lent(t, i, 1));
                t.resolve_all();
                for x in t.named_on_battlefield("Hill Giant") {
                    tap(t, x);
                }
                d
            };
            let h = t.hand(P0, "Hill Giant");
            giant(t, h, &["Elvish Mystic"; 2], 2, 0);
            // "{T}: Add {G}{G}." and "{T}: Add {C}{C}.": two mana of one creature, then three
            // of two.
            let h = t.hand(P0, "Hill Giant");
            giant(t, h, &["Greenweaver Druid"], 2, 0);
            let h = t.hand(P0, "Hill Giant");
            let d = giant(t, h, &["Palladium Myr", "Elvish Mystic"], 1, 1);
            assert_eq!(d, [D1, NO]);
            // Four of four, for a card P1 owns.
            let h = theirs(t, "Hill Giant");
            assert_eq!(giant(t, h, &["Elvish Mystic"; 4], 0, 1), [D1, NO]);
            // A noncreature spell for {G}{G}{G}.
            for _ in 0..3 {
                t.battlefield(P0, "Elvish Mystic");
            }
            let c = t.hand(P0, "Coalition Relic");
            cast_card_as(t, P0, c, CastMethod::Normal, &[], 0);
            t.resolve_all();
            // An opponent's.
            jump(t, P1);
            for _ in 0..4 {
                t.battlefield(P1, "Elvish Mystic");
            }
            let c = t.hand(P1, "Craw Wurm");
            t.lands(P1, "Forest", 2);
            cast_card_as(t, P1, c, CastMethod::Normal, &[], 0);
            t.resolve_all();
            // P0's, in P1's turn.
            t.battlefield(P0, "Vedalken Orrery");
            let h = t.hand(P0, "Hill Giant");
            assert_eq!(giant(t, h, &["Elvish Mystic"; 4], 0, 1), [D1, NO]);
            unasked(t);
        }),
        // "Whenever you cast a creature spell, you may discard a card. If you do, draw a card."
        ("Hazoret's Monument", |t, n| {
            cr!("608.2c");
            ruling!(
                "Hazoret's Monument",
                "resolves before that creature spell resolves. The ability will resolve even if that creature spell is countered."
            );
            ruling!(
                "Hazoret's Monument",
                "not just a creature spell of that color."
            );
            let m = borrow(t, n);
            let [a, b] = ["Forest", "Shock"].map(|c| t.hand(P0, c));
            casts(t, P0, "Divination", &[], 0);
            p1_casts(t, "Memnite", &[], 0);
            may(t, true);
            t.answer_choose(P0, &[obj(b)]);
            let c = cast_n(t, P0, "Memnite", &[], 1);
            let old = have_now(t);
            // (P1 has gained control of the spell.)
            hand_over(t, c, P1);
            t.resolve();
            hand_over(t, c, P0);
            assert_eq!(change(t, &old), [LOOT, NO]);
            assert_eq!((t.zone(c), t.zone(a)), (Zone::Stack, HAND));
            assert_eq!((last_offered(t).len(), choice_bounds(t)), (4, (1, 1)));
            t.resolve_all();
            may(t, false);
            assert_eq!(doing(t, |t| casts(t, P0, "Memnite", &[], 1)), [NO, NO]);
            // P1's card, in P1's turn, as P1 controls the Monument; and it's countered.
            with_flash_in_their_turn(t);
            may(t, true);
            let c = cast_theirs(t, "Grizzly Bears", &[], 1);
            cast_n(t, P1, "Counterspell", &[obj(c)], 0);
            t.resolve();
            assert_eq!(t.zone(c), Zone::Graveyard(P1), "it was countered");
            assert_eq!(doing(t, |t| resolve_lent(t, m)), [LOOT, NO]);
            for c in hand_now(t, P0) {
                vanish(t, c);
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
            may(t, true);
            assert_eq!(doing(t, |t| casts(t, P0, "Memnite", &[], 1)), [NO, NO]);
        }),
        // "Whenever you cast a creature spell, you may pay {1}. If you do, draw a card, then discard
        // a card."
        ("Customs Depot", |t, n| {
            cr!("608.2c", "608.2g", "701.9b");
            let d = borrow(t, n);
            casts(t, P0, "Divination", &[], 0);
            p1_casts(t, "Memnite", &[], 0);
            may(t, true);
            assert_eq!(doing(t, |t| casts(t, P0, "Memnite", &[], 1)), [NO, NO]);
            assert_eq!(asked_yes(t, P0), 0, "it can't be paid");
            t.clear_answers();
            with_flash_in_their_turn(t);
            t.battlefield(P1, "Swamp");
            may(t, true);
            assert_eq!(
                doing(t, |t| casts(t, P0, "Grizzly Bears", &[], 1)),
                [NO, NO]
            );
            t.clear_answers();
            let l = t.battlefield(P0, "Swamp");
            may(t, false);
            assert_eq!(doing(t, |t| casts(t, P0, "Memnite", &[], 1)), [NO, NO]);
            assert!(!tapped(t, l));
            let c = t.library_top(P0, "Shock");
            t.hand(P1, "Shock");
            may(t, true);
            t.answer_choose_moved(P0, &[obj(c)]);
            cast_theirs(t, "Memnite", &[], 1);
            assert_eq!(doing(t, |t| down_to_lent(t, d, 1)), [LOOT, NO]);
            t.resolve_all();
            assert_eq!((tapped(t, l), t.zone(c)), (true, GY));
            assert_eq!((last_offered(t).len(), choice_bounds(t)), (3, (1, 1)));
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [2, 0]);
        }),
        // "Whenever you cast a noncreature spell, choose one that hasn't been chosen this turn — / •
        // Solar Beam — The Vision gains double strike until end of turn. / • Density Control — The
        // Vision gains indestructible until end of turn. / • Technopathy — Draw a card."
        ("The Vision", |t, n| {
            cr!("700.2b", "611.2a", "514.2");
            let v = borrow(t, n);
            let foe = t.battlefield(P0, "Memnite");
            casts(t, P0, "Ornithopter", &[], 0);
            cast_theirs(t, "Ornithopter", &[], 0);
            t.resolve_all();
            p1_casts(t, "Divination", &[], 0);
            let cast = |t: &mut TestGame, m: &[usize], k| {
                t.clear_answers();
                modes(t, m);
                if m == [0] {
                    cast_n(t, P0, "Sol Ring", &[], k);
                } else {
                    cast_n(t, P0, "Shock", &[pl(P1)], k);
                }
                let old = have_now(t);
                down_to(t, 1);
                let d = change(t, &old);
                t.resolve_all();
                d
            };
            assert_eq!(cast(t, &[2], 1), [D1, NO]);
            assert_eq!(last_modes(t), (vec![0, 1, 2], 1, 1));
            assert_eq!(cast(t, &[0], 1), [NO, NO]);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            assert_eq!(cast(t, &[1], 1), [NO, NO]);
            assert_eq!(last_modes(t), (vec![1], 1, 1));
            cast(t, &[1], 0);
            t.advance_to(P0, Step::End);
            assert_eq!(have(t, K::DoubleStrike, [v, foe]), [true, false]);
            assert_eq!(have(t, K::Indestructible, [v, foe]), [true, false]);
            // The next turn each can be chosen again.
            next_main(t, P1);
            assert_eq!(
                [K::DoubleStrike, K::Indestructible].map(|k| kw(t, v, k)),
                [false; 2]
            );
            assert_eq!(cast(t, &[1], 1), [NO, NO]);
            assert_eq!(last_modes(t), (vec![0, 1, 2], 1, 1));
            assert_eq!(
                [K::DoubleStrike, K::Indestructible].map(|k| kw(t, v, k)),
                [false, true]
            );
            // A card P1 owns, as P1 controls The Vision.
            t.clear_answers();
            modes(t, &[2]);
            cast_theirs(t, "Shock", &[pl(P1)], 1);
            assert_eq!(doing(t, |t| down_to_lent(t, v, 1)), [D1, NO]);
            unasked(t);
        }),
        // "Whenever you cast a noncreature spell, you may draw X cards, where X is the amount of mana
        // spent to cast that spell. If you do, discard two cards."
        ("Uncover the Moon-Letters", |t, n| {
            cr!("608.2c", "601.2h", "701.9b", "118.12");
            let u = borrow(t, n);
            casts(t, P0, "Grizzly Bears", &[], 0);
            cast_theirs(t, "Memnite", &[], 0);
            t.resolve_all();
            p1_casts(t, "Divination", &[], 0);
            for c in ["Forest", "Shock"] {
                t.hand(P0, c);
            }
            may(t, true);
            cast_n(t, P0, "Divination", &[], 1);
            let old = have_now(t);
            down_to(t, 1);
            assert_eq!(change(t, &old), [[0, 1, -3, 2], NO]);
            assert_eq!((last_offered(t).len(), choice_bounds(t)), (5, (2, 2)));
            t.resolve_all();
            // Mana value 2, for {2}{U}, in an opponent's turn.
            jump(t, P1);
            may(t, true);
            flashback_n(
                t,
                P0,
                "Think Twice",
                &["Island", "Island", "Island"],
                &[],
                1,
            );
            let old = have_now(t);
            down_to(t, 1);
            assert_eq!(change(t, &old), [[0, 1, -3, 2], NO]);
            t.resolve_all();
            may(t, false);
            cast_n(t, P0, "Shock", &[pl(P1)], 1);
            let old = have_now(t);
            down_to(t, 1);
            assert_eq!(change(t, &old), [NO, NO]);
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [3, 0]);
            t.resolve_all();
            jump(t, P0);
            // {2}, for a card P1 owns, as P1 controls the enchantment.
            let v = ["Forest", "Shock", "Island"].map(|c| t.hand(P0, c));
            may(t, true);
            t.answer_choose(P0, &[obj(v[0]), obj(v[1])]);
            cast_theirs(t, "Mind Stone", &[], 1);
            assert_eq!(doing(t, |t| down_to_lent(t, u, 1)), [[0, 0, -2, 2], NO]);
            assert_eq!(v.map(|c| t.zone(c)), [GY, GY, HAND]);
            t.resolve_all();
            // No mana was spent: P0 may draw no cards and discard two, or neither.
            for (yes, d) in [(false, NO), (true, [0, -2, 0, 2])] {
                may(t, yes);
                cast_n(t, P0, "Tormod's Crypt", &[], 1);
                assert_eq!(doing(t, |t| down_to(t, 1)), [d, NO]);
                t.resolve_all();
            }
            assert_eq!([P0, P1].map(|p| asked_yes(t, p)), [6, 0]);
        }),
        // "Whenever you cast a spell during an opponent's turn, you may pay 1 life. If you do, draw a
        // card."
        ("Voracious Tome-Skimmer", |_, n| {
            cr!("608.2c", "119.4");
            let t = &mut TestGame::new(3);
            let v = borrow(t, n);
            casts(t, P0, "Shock", &[pl(P1)], 0);
            for p in [P1, P2] {
                jump(t, p);
                casts(t, p, "Shock", &[pl(P1)], 0);
                for yes in [true, false] {
                    may(t, yes);
                    if p == P2 {
                        cast_theirs(t, "Shock", &[pl(P1)], 1);
                    } else {
                        cast_n(t, P0, "Shock", &[pl(P1)], 1);
                    }
                    let d = doing(t, |t| down_to_lent(t, v, 1));
                    assert_eq!(d, [if yes { D1L1 } else { NO }, NO, NO]);
                    t.resolve_all();
                }
            }
            assert_eq!([P0, P1, P2].map(|p| asked_yes(t, p)), [4, 0, 0]);
            t.battlefield(P0, "Vedalken Orrery");
            casts(t, P0, "Sol Ring", &[], 1);
        }),
        // "Whenever you cast an Aura spell that targets a creature an opponent controls, draw a card.
        // This ability triggers only once each turn."
        ("Grakk the Pacifist", |t, n| {
            cr!("115.1b", "205.3h");
            let g = borrow(t, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let land = t.battlefield(P1, "Forest");
            casts(t, P0, "Holy Strength", &[obj(mine)], 0);
            casts(t, P0, "Shock", &[obj(theirs)], 0);
            casts(t, P0, "Wild Growth", &[obj(land)], 0);
            p1_casts(t, "Holy Strength", &[obj(theirs)], 0);
            p1_casts(t, "Holy Strength", &[obj(mine)], 0);
            cast_n(t, P0, "Pacifism", &[obj(theirs)], 1);
            let old = have_now(t);
            down_to(t, 1);
            assert_eq!(change(t, &old), [D1, NO]);
            t.resolve_all();
            casts(t, P0, "Pacifism", &[obj(theirs)], 0);
            next_main(t, P1);
            // P1's card, a green and white one, on a token, as P1 controls Grakk.
            with_flash_in_their_turn(t);
            let token = arrive_token(t, P1, "Hill Giant");
            cast_theirs(t, "Unflinching Courage", &[obj(token)], 1);
            assert_eq!(doing(t, |t| down_to_lent(t, g, 1)), [D1, NO]);
            unasked(t);
        }),
        // "Whenever you cast an Eldrazi creature spell with mana value 7 or greater, draw two cards."
        ("Emrakul's Influence", |t, n| {
            cr!("202.3", "205.3m");
            ruling!(
                "Emrakul's Influence",
                "Emrakul's Influence doesn't care about how much mana you paid for an Eldrazi creature spell, only what its mana value is."
            );
            borrow(t, n);
            casts(t, P0, "Kozilek's Channeler", &[], 0);
            casts(t, P0, "Scaled Wurm", &[], 0);
            casts(t, P0, "All Is Dust", &[], 0);
            let e = borrow(t, n);
            p1_casts(t, "Eldrazi Devastator", &[], 0);
            casts(t, P0, "Deathless Behemoth", &[], 0);
            enters(t, P0, "Eldrazi Devastator", 0);
            let free = |t: &TestGame| {
                let lands = t.g.permanents().filter(|o| o.is(CardType::Land));
                lands.filter(|o| o.controller == P0 && !o.tapped).count()
            };
            // {7} for mana value 6, and {5} for mana value 7.
            let tax = t.battlefield(P0, "Sphere of Resistance");
            let l = t.battlefield(P0, "Wastes");
            casts(t, P0, "Deathless Behemoth", &[], 0);
            assert!(tapped(t, l));
            vanish(t, tax);
            t.battlefield(P0, "Eye of Ugin");
            let old = free(t);
            cast_n(t, P0, "Sire of Seven Deaths", &[], 1);
            assert_eq!(free(t), old + 2, "seven lands more, five of them tapped");
            assert_eq!(doing(t, |t| down_to(t, 1)), [[0, 2, -2, 0], NO]);
            t.resolve_all();
            // P1's card, in P1's turn, as P1 controls the enchantment.
            with_flash_in_their_turn(t);
            cast_theirs(t, "Eldrazi Devastator", &[], 1);
            let d = doing(t, |t| down_to_lent(t, e, 1));
            assert_eq!(d, [[0, 2, -2, 0], NO]);
            t.resolve_all();
            // A green one: "The same is true for creature spells you control".
            t.battlefield(P0, "Maskwood Nexus");
            cast_n(t, P0, "Enormous Baloth", &[], 1);
            assert_eq!(doing(t, |t| down_to(t, 1)), [[0, 2, -2, 0], NO]);
            t.resolve_all();
            unasked(t);
        }),
    ]);
}
