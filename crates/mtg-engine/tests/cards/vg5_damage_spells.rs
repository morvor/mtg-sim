//! verified-gap-5: spells that grant damage abilities until end of turn, deal damage to
//! each creature after changing base power and toughness, prevent combat damage or read the
//! damage dealt this turn, and a cost reduction that looks at damage dealt this turn.

use super::vg5_damage_common::*;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

#[test]
fn vg5_spells_granting_damage_abilities() {
    cr!("611.2a", "611.2c", "613.1f", "514.2");
    cases(&[
        ("Brawl", |t, n| {
            // "Until end of turn, all creatures gain "{T}: This creature deals damage equal to
            // its power to target creature.""
            cr!("302.6", "608.2h");
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let sick = t.battlefield_sick(P0, "Hill Giant");
            let big = t.battlefield(P1, "Ancient Brontodon");
            let axe = t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P0, n, &[]);
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!(
                [mine, theirs, sick, big, axe, late].map(|x| activated(t, x).len()),
                [1, 1, 1, 1, 1, 0],
                "all creatures there as it resolved (Bonesplitter: its equip)"
            );
            assert!(!has_act(t, axe, "equal to its power"));
            let text = "equal to its power";
            assert!(refused(t, P0, sick, text, &[obj(big)]), "summoning sick");
            assert!(refused(t, P0, theirs, text, &[obj(big)]), "P1's creature");
            act(t, P0, mine, text, &[obj(big)]).expect("{T}");
            offers(
                t,
                &[obj(mine), obj(theirs), obj(big), obj(late)],
                &[obj(axe), pl(P0), pl(P1)],
            );
            assert!(tapped(t, mine));
            // Its power as the ability resolves.
            t.g.add_counters(obj(mine), "+1/+1", 1, None);
            t.resolve_all();
            assert_eq!((damage(t, big), damage(t, mine)), (4, 0));
            act(t, P1, theirs, text, &[obj(big)]).expect("{T}");
            t.resolve_all();
            assert_eq!(damage(t, big), 6);
            after_turn(t);
            assert_eq!([mine, big].map(|x| activated(t, x).len()), [0, 0]);
        }),
        ("Gruesome Slaughter", |t, n| {
            // "Until end of turn, colorless creatures you control gain "{T}: This creature
            // deals damage equal to its power to target creature.""
            let text = "equal to its power";
            let mine = t.battlefield(P0, "Venser's Sliver");
            let red = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Venser's Sliver");
            let big = t.battlefield(P1, "Ancient Brontodon");
            let axe = t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P0, n, &[]);
            let late = t.battlefield(P0, "Venser's Sliver");
            assert_eq!(
                [mine, red, theirs, axe, late].map(|x| has_act(t, x, text)),
                [true, false, false, false, false]
            );
            act(t, P0, mine, text, &[obj(big)]).expect("{T}");
            offers(
                t,
                &[obj(mine), obj(red), obj(theirs), obj(big)],
                &[obj(axe), pl(P1)],
            );
            assert!(tapped(t, mine));
            t.resolve_all();
            assert_eq!(damage(t, big), 3);
            after_turn(t);
            assert!(!has_act(t, mine, text));
        }),
        ("Commando Raid", |_, n| {
            // "Until end of turn, target creature you control gains "When this creature deals
            // combat damage to a player, you may have it deal damage equal to its power to
            // target creature that player controls.""
            cr!("603.2", "608.2h");
            // P0's Hill Giant and Grizzly Bears attack P2; `blocker` stops the Giant.
            // Returns the game, the Giant, P2's Brontodon and the number of target choices
            // the trigger asked for, with the trigger still on the stack.
            let raid = |blocked_by_p2: bool| {
                let mut t = TestGame::new(3);
                let c = t.battlefield(P0, "Hill Giant");
                let bears = t.battlefield(P0, "Grizzly Bears");
                let p1s = t.battlefield(P1, "Ancient Brontodon");
                let p2s = t.battlefield(P2, "Ancient Brontodon");
                let wall = t.battlefield(P2, "Wall of Ice");
                let axe = t.battlefield(P2, "Bonesplitter");
                cast_resolve(&mut t, P0, n, &[obj(c)]);
                offers(&t, &[obj(c), obj(bears)], &[obj(p1s), obj(p2s), obj(axe)]);
                let asked = target_choices(&t, P0).len();
                declare(&mut t, &[(c, pl(P2)), (bears, pl(P2))]);
                if blocked_by_p2 {
                    block(&mut t, P2, &[(wall, c)]);
                }
                go_to(&mut t, Step::CombatDamage);
                assert_eq!(t.life(P2), if blocked_by_p2 { 18 } else { 15 });
                assert_eq!(damage(&t, wall), if blocked_by_p2 { 3 } else { 0 });
                t.answer_targets(P0, &[obj(p2s)]);
                t.settle();
                let asked = target_choices(&t, P0).len() - asked;
                if asked > 0 {
                    offers(
                        &t,
                        &[obj(p2s), obj(wall)],
                        &[obj(p1s), obj(c), obj(bears), obj(axe), pl(P2)],
                    );
                }
                (t, c, p2s, asked)
            };
            let (mut t, c, p2s, asked) = raid(false);
            assert_eq!(asked, 1, "the target creature only");
            // Its power as the ability resolves, not the combat damage dealt.
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!(damage(&t, p2s), 4);
            // Next turn it no longer has the ability.
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            let before = target_choices(&t, P0).len();
            t.attack(&[(c, pl(P2))], &[]);
            t.resolve_all();
            assert_eq!(t.life(P2), 11);
            assert_eq!(target_choices(&t, P0).len(), before, "until end of turn");
            // Declined.
            let (mut t, _, p2s, _) = raid(false);
            t.answer_yes(P0, false);
            t.resolve_all();
            assert_eq!(damage(&t, p2s), 0);
            // Blocked: no combat damage to a player from it.
            let (_, _, _, asked) = raid(true);
            assert_eq!(asked, 0);
        }),
        ("Open into Wonder", |t, n| {
            // "X target creatures can't be blocked this turn. Until end of turn, those
            // creatures gain "Whenever this creature deals combat damage to a player, draw a
            // card.""
            cr!("107.3a", "601.2c", "509.1b", "121.1");
            let [a, b, other] =
                ["Hill Giant", "Grizzly Bears", "Craw Wurm"].map(|x| t.battlefield(P0, x));
            let wall = t.battlefield(P1, "Wall of Ice");
            let land = t.battlefield(P1, "Forest");
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 2);
            t.cast(P0, c).x(2).targets(&[obj(a), obj(b)]).go();
            assert_eq!(open_mana(t, P0), 0, "{{2}}{{U}}{{U}}");
            assert_eq!(target_range(t), (2, 2), "X targets");
            offers(
                t,
                &[obj(a), obj(b), obj(other), obj(wall)],
                &[obj(land), pl(P1)],
            );
            t.resolve_all();
            declare(t, &[a, b, other].map(|x| (x, pl(P1))));
            go_to(t, Step::DeclareAttackers);
            assert_eq!(
                [a, b, other].map(|x| t.g.can_block(wall, x)),
                [false, false, true]
            );
            go_to(t, Step::EndOfCombat);
            assert_eq!(t.life(P1), 20 - 3 - 2 - 6);
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (2, 0), "one for each");
            p0_next_main(t);
            let hand = t.hand_size(P0);
            declare(t, &[a, b].map(|x| (x, pl(P1))));
            go_to(t, Step::DeclareAttackers);
            assert!(t.g.can_block(wall, a), "this turn");
            go_to(t, Step::EndOfCombat);
            assert_eq!(t.life(P1), 4);
            assert_eq!(t.hand_size(P0), hand, "until end of turn");
        }),
    ]);
}

#[test]
fn vg5_spells_about_damage() {
    cases(&[
        ("Hostile Takeover", |t, n| {
            // "Up to one target creature has base power and toughness 1/1 until end of turn. Up
            // to one other target creature has base power and toughness 4/4 until end of turn.
            // Then Hostile Takeover deals 3 damage to each creature."
            cr!("608.2c", "613.4b", "613.4c", "115.6", "514.2", "120.3e");
            let shrunk = with_p1p1(t, P1, "Ancient Brontodon", 1);
            let grown = with_p1p1(t, P0, "Grizzly Bears", 1);
            let [giant, wurm] = ["Hill Giant", "Craw Wurm"].map(|x| t.battlefield(P0, x));
            let jace = t.battlefield(P1, "Nicol Bolas, Planeswalker");
            let axe = t.battlefield(P1, "Bonesplitter");
            let all = [obj(shrunk), obj(grown), obj(giant), obj(wurm)];
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(shrunk)]);
            t.answer_targets(P0, &[obj(grown)]);
            t.cast(P0, c).go();
            let slots = target_choices(t, P0);
            assert_eq!(slots.len(), 2);
            assert!(all.iter().all(|e| slots[0].contains(e)));
            assert!(![obj(jace), obj(axe), pl(P1)]
                .iter()
                .any(|e| slots[0].contains(e)));
            offers(t, &all[1..], &[obj(shrunk), obj(jace), obj(axe), pl(P1)]);
            assert_eq!(target_range(t), (0, 1));
            t.resolve_all();
            assert!(!t.on_battlefield(shrunk), "2/2 with 3 damage");
            assert_eq!((pt(t, grown), damage(t, grown)), ((5, 5), 3));
            assert!(!t.on_battlefield(giant));
            assert_eq!((pt(t, wurm), damage(t, wurm)), ((6, 4), 3));
            assert_eq!(t.counters(jace, "loyalty"), 5, "only creatures");
            assert_eq!((t.life(P0), t.life(P1)), (20, 20));
            after_turn(t);
            assert_eq!(pt(t, grown), (3, 3));
            // 1/1 until end of turn, on a creature that survives (indestructible).
            let mut t = TestGame::new(2);
            let myr = with_p1p1(&mut t, P1, "Darksteel Myr", 4);
            let bears = t.battlefield(P0, "Craw Wurm");
            let c = pay(&mut t, P0, n);
            t.answer_targets(P0, &[obj(myr)]);
            t.answer_targets(P0, &[]);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!((pt(&mut t, myr), damage(&t, myr)), ((5, 5), 3));
            assert_eq!((pt(&mut t, bears), damage(&t, bears)), ((6, 4), 3));
            after_turn(&mut t);
            assert_eq!(pt(&mut t, myr), (4, 5));
            // No targets at all: still 3 damage to each creature.
            let mut t = TestGame::new(2);
            let wurm = t.battlefield(P1, "Craw Wurm");
            let c = pay(&mut t, P0, n);
            t.answer_targets(P0, &[]);
            t.answer_targets(P0, &[]);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!((pt(&mut t, wurm), damage(&t, wurm)), ((6, 4), 3));
        }),
        ("Fog of War", |t, n| {
            // "You gain 1 life for each creature on the battlefield. Prevent all combat damage
            // that would be dealt this turn by creatures with power 3 or less."
            cr!("119.3", "609.7b", "615.6", "611.2c", "514.2");
            let [three, four] = ["Hill Giant", "Alpine Grizzly"].map(|x| t.battlefield(P0, x));
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Bonesplitter");
            t.graveyard(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[]);
            assert_eq!((t.life(P0), t.life(P1)), (23, 20), "three creatures");
            attack_p1(t, &[three, four]);
            assert_eq!(t.life(P1), 16, "power 4 only");
            assert_eq!(deal(t, three, pl(P1), 3, false), 3, "noncombat damage");
            assert_eq!(deal(t, theirs, obj(four), 1, true), 0, "any recipient");
            // The power is checked as the damage would be dealt, whatever it was before.
            let late = t.battlefield(P1, "Grizzly Bears");
            assert_eq!(deal(t, late, pl(P0), 2, true), 0);
            t.g.add_counters(obj(three), "+1/+1", 1, None);
            t.g.recompute();
            assert_eq!(deal(t, three, pl(P1), 4, true), 4);
            after_turn(t);
            assert_eq!(deal(t, late, pl(P0), 2, true), 2, "this turn");
        }),
        ("Reverse Polarity", |t, n| {
            // "You gain X life, where X is twice the damage dealt to you so far this turn by
            // artifacts."
            cr!("608.2i", "119.3");
            let golem = t.battlefield(P1, "Stone Golem");
            let giant = t.battlefield(P1, "Hill Giant");
            assert_eq!(deal(t, golem, pl(P0), 5, false), 5, "last turn");
            after_turn(t);
            // An artifact that has left the battlefield counts.
            let pipe = t.battlefield(P1, "Aeolipile");
            t.battlefield(P1, "Wastes");
            act(t, P1, pipe, "2 damage", &[pl(P0)]).expect("{1}, {T}, Sacrifice");
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Aeolipile"));
            assert_eq!(deal(t, golem, pl(P0), 1, true), 1);
            assert_eq!(deal(t, giant, pl(P0), 4, true), 4, "not an artifact");
            assert_eq!(deal(t, golem, pl(P1), 3, false), 3, "not to you");
            assert_eq!((t.life(P0), t.life(P1)), (8, 17));
            cast_resolve(t, P0, n, &[]);
            assert_eq!((t.life(P0), t.life(P1)), (8 + 2 * 3, 17));
        }),
        ("Bitter Downfall", |t, n| {
            // "This spell costs {3} less to cast if it targets a creature that was dealt damage
            // this turn. / Destroy target creature. Its controller loses 2 life."
            cr!("601.2f", "118.7a", "701.8a", "119.3");
            let hurt = t.battlefield(P1, "Craw Wurm");
            let other = t.battlefield(P1, "Craw Wurm");
            let axe = t.battlefield(P1, "Bonesplitter");
            let src = t.battlefield(P0, "Hill Giant");
            assert_eq!(deal(t, src, obj(hurt), 1, false), 1);
            let c = t.hand(P0, n);
            t.battlefield(P0, "Wastes");
            assert!(
                t.cast(P0, c).target(hurt).try_go().is_err(),
                "{{B}} is left"
            );
            t.clear_answers();
            t.battlefield(P0, "Swamp");
            t.lands(P0, "Wastes", 1);
            assert!(t.cast(P0, c).target(other).try_go().is_err(), "undamaged");
            t.clear_answers();
            t.lands(P0, "Wastes", 1);
            t.cast(P0, c).target(hurt).go();
            offers(t, &[obj(hurt), obj(other), obj(src)], &[obj(axe), pl(P1)]);
            assert_eq!(open_mana(t, P0), 3, "{{B}}");
            t.resolve_all();
            assert_eq!(t.zone(hurt), Zone::Graveyard(P1));
            assert!(t.on_battlefield(other));
            assert_eq!((t.life(P0), t.life(P1)), (20, 18));
            // An undamaged creature: the full {3}{B}.
            cast_resolve(t, P0, n, &[obj(other)]);
            assert_eq!(open_mana(t, P0), 3, "the three lands left over");
            assert_eq!((t.on_battlefield(other), t.life(P1)), (false, 16));
            // Dealt damage in an earlier turn.
            let mut t = TestGame::new(2);
            let hurt = t.battlefield(P1, "Craw Wurm");
            let src = t.battlefield(P0, "Hill Giant");
            assert_eq!(deal(&mut t, src, obj(hurt), 1, false), 1);
            after_turn(&mut t);
            let c = t.hand(P0, n);
            t.battlefield(P0, "Swamp");
            assert!(t.cast(P0, c).target(hurt).try_go().is_err(), "this turn");
        }),
    ]);
}
