//! verified-gap-5: static abilities that grant "whenever this creature deals combat damage
//! (to a player), ..." (Auras, Equipment, a Background), and static abilities that change
//! or prevent damage. Each trigger is shown to come from the affected creature's combat
//! damage only; each change of damage, with a decoy for its source and its recipient.

use super::vg5_damage_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The Clues `p` controls.
fn clues(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    tokens(t, p, "Clue")
}

/// `c` attacks P1 and is blocked by P1's `blocker`; combat runs to its end step with its
/// triggers resolved.
fn blocked_combat(t: &mut TestGame, c: ObjectId, blocker: ObjectId) {
    blocked(t, &[(c, pl(P1))], P1, &[(blocker, c)]);
    go_to(t, Step::EndOfCombat);
    t.resolve_all();
}

#[test]
fn vg5_granted_combat_damage_triggers_auras() {
    cr!("604.2", "613.1f", "603.2", "510.3a");
    cases(&[
        ("Curious Inquiry", |t, n| {
            // "Enchanted creature gets +1/+1 and has "Whenever this creature deals combat
            // damage to a player, investigate.""
            cr!("701.16a", "111.10f");
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Grizzly Bears");
            let aura = on(t, n, c);
            assert_eq!((pt(t, c), pt(t, other)), ((4, 4), (2, 2)));
            assert_eq!(deal(t, c, pl(P1), 1, false), 1);
            t.resolve_all();
            assert!(clues(t, P0).is_empty(), "noncombat damage");
            attack_p1(t, &[c, other]);
            assert_eq!(t.life(P1), 13);
            let clue = clues(t, P0);
            assert_eq!(clue.len(), 1, "once, for the enchanted creature");
            assert!(clues(t, P1).is_empty());
            let hand = t.hand_size(P0);
            t.lands(P0, "Wastes", 2);
            act(t, P0, clue[0], "draw a card", &[]).expect("{2}, Sacrifice this token");
            assert!(!t.on_battlefield(clue[0]));
            t.resolve_all();
            assert_eq!(t.hand_size(P0), hand + 1);
            kill(t, aura);
            assert_eq!(pt(t, c), (3, 3));
            // Damage to a creature only.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            on(&mut t, n, c);
            let wall = t.battlefield(P1, "Wall of Ice");
            blocked_combat(&mut t, c, wall);
            assert_eq!(damage(&t, wall), 4);
            assert!(clues(&t, P0).is_empty());
            // On an opponent's creature, that opponent investigates.
            let mut t = TestGame::new(2);
            let theirs = t.battlefield(P1, "Hill Giant");
            on(&mut t, n, theirs);
            t.set_step(P1, Step::PrecombatMain);
            t.attack(&[(theirs, pl(P0))], &[]);
            t.resolve_all();
            assert_eq!(t.life(P0), 16);
            assert_eq!((clues(&t, P0).len(), clues(&t, P1).len()), (0, 1));
        }),
        ("Lost in Memories", |t, n| {
            // "Enchanted creature gets +1/+1 and has "Whenever this creature deals combat
            // damage to a player, target instant or sorcery card in your graveyard gains
            // flashback until end of turn. The flashback cost is equal to its mana cost.""
            cr!("702.34a", "115.1", "514.2");
            ruling!(
                "Lost in Memories",
                "A spell cast using flashback will always be exiled afterward, whether it resolves, is countered, or leaves the stack in some other way."
            );
            let setup = |t: &mut TestGame| {
                let c = t.battlefield(P0, "Hill Giant");
                t.battlefield(P0, "Hill Giant");
                let aura = on(t, n, c);
                assert_eq!(pt(t, c), (4, 4));
                alone(t, c);
                let [bolt, sorcery, creature] =
                    ["Incinerate", "Divination", "Grizzly Bears"].map(|x| t.graveyard(P0, x));
                let theirs = t.graveyard(P1, "Incinerate");
                t.answer_targets(P0, &[obj(bolt)]);
                attack_p1(t, &[c]);
                assert_eq!(t.life(P1), 16);
                offers(
                    t,
                    &[obj(bolt), obj(sorcery)],
                    &[obj(creature), obj(theirs), obj(c), obj(aura)],
                );
                (c, aura, bolt, sorcery)
            };
            let (c, aura, bolt, sorcery) = setup(t);
            // {1}{R}: one Mountain isn't enough.
            t.battlefield(P0, "Mountain");
            let r = t.cast(P0, bolt).method(flashback()).target(P1).try_go();
            assert!(r.is_err(), "{{1}}{{R}}");
            t.clear_answers();
            t.battlefield(P0, "Forest");
            t.cast(P0, bolt).method(flashback()).target(P1).go();
            assert_eq!(open_mana(t, P0), 0);
            t.resolve_all();
            assert_eq!(t.life(P1), 13);
            assert_eq!(t.zone(bolt), Zone::Exile);
            // The other card didn't gain it.
            t.advance_to(P0, Step::PostcombatMain);
            t.lands(P0, "Island", 3);
            assert!(t.cast(P0, sorcery).method(flashback()).try_go().is_err());
            kill(t, aura);
            assert_eq!(pt(t, c), (3, 3));
            // Next turn, the instant no longer has flashback.
            let mut t = TestGame::new(2);
            let (_, _, bolt, _) = setup(&mut t);
            t.lands(P0, "Mountain", 2);
            after_turn(&mut t);
            let r = t.cast(P0, bolt).method(flashback()).target(P1).try_go();
            assert!(r.is_err(), "until end of turn");
        }),
        ("Fly", |t, n| {
            // "Enchanted creature has flying and "Whenever this creature deals combat damage
            // to a player, venture into the dungeon.""
            cr!("701.49a", "701.49b", "309.4c", "702.9b");
            ruling!(
                "Fly",
                "Moving into a dungeon room will cause its room ability to trigger."
            );
            lost_mine(t);
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Grizzly Bears");
            let aura = on(t, n, c);
            assert!(kw(t, c, K::Flying) && !kw(t, other, K::Flying));
            let ground = t.battlefield(P1, "Wall of Ice");
            let air = t.battlefield(P1, "Hover Barrier");
            declare(t, &[(c, pl(P1)), (other, pl(P1))]);
            go_to(t, Step::DeclareAttackers);
            assert!(!t.g.can_block(ground, c) && t.g.can_block(air, c));
            assert!(t.g.can_block(ground, other));
            go_to(t, Step::EndOfCombat);
            t.resolve_all();
            assert_eq!(t.life(P1), 15, "both unblocked");
            let room = |i| Some(("Lost Mine of Phandelver".to_string(), i));
            assert_eq!(marker(t), room(0), "ventured once");
            assert_eq!(scries(t), [1], "Cave Entrance");
            // Again next turn, into the next room: Goblin Lair (creates a 1/1 red Goblin).
            p0_next_main(t);
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            attack_p1(t, &[c]);
            assert_eq!(marker(t), room(1));
            assert_eq!(tokens(t, P0, "Goblin").len(), 1);
            // Blocked, it deals no combat damage to a player.
            p0_next_main(t);
            blocked_combat(t, c, air);
            assert_eq!(damage(t, air), 3);
            assert_eq!(marker(t), room(1));
            kill(t, aura);
            assert!(!kw(t, c, K::Flying));
        }),
        ("Mark of Sakiko", |t, n| {
            // "Enchanted creature has "Whenever this creature deals combat damage to a player,
            // add that much {G}. Until end of turn, you don't lose this mana as steps and
            // phases end.""
            cr!("106.4", "500.5", "702.19b");
            let green = |t: &TestGame| t.g.player(P0).mana_pool.count(ManaType::G);
            // The damage dealt to the player, not the creature's power: 6 trample, 2 of it
            // to the blocker.
            let c = t.battlefield(P0, "Colossal Dreadmaw");
            let other = t.battlefield(P0, "Craw Wurm");
            let aura = on(t, n, c);
            let bears = t.battlefield(P1, "Grizzly Bears");
            blocked(t, &[(c, pl(P1)), (other, pl(P1))], P1, &[(bears, c)]);
            t.g.players[0].mana_pool.add_type(ManaType::R, 1);
            go_to(t, Step::CombatDamage);
            assert_eq!(t.life(P1), 20 - 4 - 6);
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 0, "lost");
            t.resolve_all();
            assert_eq!(green(t), 4, "that much, for this creature only");
            assert_eq!(t.g.player(P0).mana_pool.total(), 4);
            t.g.players[0].mana_pool.add_type(ManaType::G, 2);
            assert_eq!(green(t), 6);
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(green(t), 4, "only this mana is kept");
            t.advance_to(P0, Step::End);
            assert_eq!(green(t), 4);
            after_turn(t);
            assert_eq!(green(t), 0, "until end of turn");
            // Without the Aura, no mana.
            t.advance_to(P0, Step::PrecombatMain);
            kill(t, aura);
            attack_p1(t, &[c]);
            assert_eq!((t.life(P1), green(t)), (4, 0));
        }),
    ]);
}

#[test]
fn vg5_granted_combat_damage_triggers_equipment() {
    cr!("604.2", "613.1f", "613.4c", "603.2", "510.3a");
    cases(&[
        ("Vibranium Strike Gauntlets", |t, n| {
            // "Equipped creature gets +3/+0 and has trample and "Whenever this creature deals
            // combat damage to a player, draw a card.""
            cr!("702.19b", "121.1");
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Craw Wurm");
            let glove = on(t, n, c);
            assert_eq!((pt(t, c), pt(t, other)), ((6, 3), (6, 4)));
            assert!(kw(t, c, K::Trample) && !kw(t, other, K::Trample));
            assert_eq!(deal(t, c, pl(P1), 1, false), 1);
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 0, "noncombat damage");
            let bears = t.battlefield(P1, "Grizzly Bears");
            blocked(t, &[(c, pl(P1)), (other, pl(P1))], P1, &[(bears, c)]);
            go_to(t, Step::EndOfCombat);
            assert_eq!(t.life(P1), 19 - 4 - 6, "4 tramples over");
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0), "once");
            kill(t, glove);
            assert_eq!(pt(t, c), (3, 3));
            assert!(!kw(t, c, K::Trample));
            // No damage to a player: no card.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            on(&mut t, n, c);
            let wall = t.battlefield(P1, "Wall of Ice");
            blocked_combat(&mut t, c, wall);
            assert_eq!((damage(&t, wall), t.life(P1)), (6, 20));
            assert_eq!(t.hand_size(P0), 0);
        }),
        ("Quintessential Katana", |t, n| {
            // "Equipped creature gets +1/+1 and has "Whenever this creature deals combat
            // damage, untap it and you gain 2 life.""
            cr!("603.2c", "701.26b");
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Craw Wurm");
            let katana = on(t, n, c);
            assert_eq!((pt(t, c), pt(t, other)), ((4, 4), (6, 4)));
            declare(t, &[(c, pl(P1)), (other, pl(P1))]);
            go_to(t, Step::CombatDamage);
            assert!(tapped(t, c) && tapped(t, other), "attacking tapped them");
            t.resolve_all();
            assert!(!tapped(t, c) && tapped(t, other));
            assert_eq!((t.life(P0), t.life(P1)), (22, 10));
            // Noncombat damage doesn't count.
            t.g.tap(c);
            assert_eq!(deal(t, c, pl(P1), 1, false), 1);
            t.resolve_all();
            assert!(tapped(t, c));
            assert_eq!(t.life(P0), 22);
            kill(t, katana);
            assert_eq!(pt(t, c), (3, 3));
            // Damage to creatures counts, once for two blockers.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            on(&mut t, n, c);
            let walls = [0, 1].map(|_| t.battlefield(P1, "Wall of Ice"));
            blocked(&mut t, &[(c, pl(P1))], P1, &[(walls[0], c), (walls[1], c)]);
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![3, 1]));
            go_to(&mut t, Step::CombatDamage);
            assert_eq!(walls.map(|w| damage(&t, w)), [3, 1]);
            t.resolve_all();
            assert!(!tapped(&t, c));
            assert_eq!((t.life(P0), t.life(P1)), (22, 20));
        }),
        ("Ninja's Blades", |t, n| {
            // "Equipped creature gets +1/+1, is a Ninja in addition to its other types, and
            // has "Whenever this creature deals combat damage to a player, draw a card, then
            // discard a card. That player loses life equal to the discarded card's mana
            // value.""
            cr!("608.2c", "701.9a", "202.3e");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let blades = on(t, n, c);
            assert_eq!((pt(t, c), pt(t, other)), ((4, 4), (3, 3)));
            let ninja = |t: &TestGame, x: ObjectId| {
                ["Ninja", "Giant"].map(|s| t.obj_now(x).chars.has_subtype(s))
            };
            assert_eq!(ninja(t, c), [true, true]);
            assert_eq!(ninja(t, other), [false, true]);
            let wurm = t.hand(P0, "Craw Wurm");
            let kept = t.hand(P0, "Opt");
            let drawn = t.library_top(P0, "Shock");
            t.answer_choose(P0, &[obj(wurm)]);
            t.attack(&[(c, pl(P2)), (other, pl(P1))], &[]);
            t.resolve_all();
            let offered = last_offered(t);
            let drawn = t.g.current(drawn);
            assert_eq!(offered.len(), 3);
            assert!([wurm, kept, drawn]
                .iter()
                .all(|x| offered.contains(&obj(*x))));
            assert_eq!(t.zone(wurm), Zone::Graveyard(P0));
            assert_eq!(t.hand_size(P0), 2, "Opt and the card drawn");
            assert_eq!(t.zone(drawn), Zone::Hand(P0));
            assert_eq!([P0, P1, P2].map(|p| t.life(p)), [20, 17, 20 - 4 - 6]);
            kill(t, blades);
            assert_eq!(pt(t, c), (3, 3));
            assert_eq!(ninja(t, c), [false, true]);
            // X is 0 in the discarded card's mana value.
            ruling!(
                "Ninja's Blades",
                "If the discarded card has {X} in its mana cost, X is 0 for the purpose of determining its mana value."
            );
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            on(&mut t, n, c);
            let x = t.hand(P0, "Blaze");
            t.answer_choose(P0, &[obj(x)]);
            attack_p1(&mut t, &[c]);
            assert!(t.in_graveyard(P0, "Blaze"));
            assert_eq!(t.life(P1), 20 - 4 - 1);
        }),
    ]);
}

#[test]
fn vg5_popular_entertainer() {
    cr!("604.2", "603.2", "603.2c", "701.15a", "903.3");
    cases(&[(
        "Popular Entertainer",
        // "Commander creatures you own have "Whenever one or more creatures you control deal
        // combat damage to a player, goad target creature that player controls.""
        |t, n| {
            ruling!(
                "Popular Entertainer",
                "each of them will have that ability."
            );
            ruling!(
                "Popular Entertainer",
                "If a card refers to a commander creature you own, a Background won't usually be counted or included for that effect."
            );
            let commander = |t: &mut TestGame, id: ObjectId| {
                t.g.objects[id.0 as usize].is_commander = true;
                t.g.recompute();
            };
            // The Background is a commander too, but no creature.
            let setup = |t: &mut TestGame| {
                *t = TestGame::new(3);
                let bg = t.battlefield(P0, n);
                commander(t, bg);
                [
                    t.battlefield(P0, "Craw Wurm"),
                    t.battlefield(P0, "Hill Giant"),
                    t.battlefield(P0, "Grizzly Bears"),
                    t.battlefield(P1, "Hill Giant"),
                    t.battlefield(P1, "Grizzly Bears"),
                    t.battlefield(P2, "Hill Giant"),
                ]
            };
            let goaded = |t: &TestGame, x: ObjectId| t.obj_now(x).goaded_by.clone();
            // The commander stays home; two other creatures deal the damage: one trigger. A
            // commander P1 owns doesn't have the ability under P0's control.
            let [cmd, a, b, x, y, z] = setup(t);
            commander(t, cmd);
            let stolen = owned_by(t, P1, P0, "Hill Giant");
            commander(t, stolen);
            t.answer_targets(P0, &[obj(x)]);
            attack_p1(t, &[a, b]);
            assert_eq!(t.life(P1), 15);
            assert_eq!(target_choices(t, P0).len(), 1, "one trigger");
            offers(t, &[obj(x), obj(y)], &[obj(z), obj(a), obj(cmd), pl(P1)]);
            assert_eq!([x, y, z].map(|c| goaded(t, c)), [vec![P0], vec![], vec![]]);
            t.advance_to(P2, Step::End);
            assert_eq!(goaded(t, x), [P0], "until P0's next turn");
            t.advance_to(P0, Step::Upkeep);
            assert!(goaded(t, x).is_empty());
            // No commander creature: nothing. Two of them: two triggers.
            let [cmd, a, b, x, y, _] = setup(t);
            attack_p1(t, &[a]);
            assert_eq!(t.life(P1), 17);
            assert!(target_choices(t, P0).is_empty(), "no commander creature");
            p0_next_main(t);
            commander(t, cmd);
            commander(t, b);
            t.answer_targets(P0, &[obj(x)]);
            t.answer_targets(P0, &[obj(y)]);
            attack_p1(t, &[a]);
            assert_eq!(target_choices(t, P0).len(), 2, "each of them has it");
            assert_eq!([x, y].map(|c| goaded(t, c)), [[P0], [P0]]);
            // Without the Background, the commanders don't have it.
            p0_next_main(t);
            let bg = t.named_on_battlefield(n)[0];
            kill(t, bg);
            attack_p1(t, &[a]);
            assert_eq!(t.life(P1), 11);
            assert_eq!(target_choices(t, P0).len(), 2);
            // P0's commander under P1's control: "you" is P1.
            let [_, a, _, x, _, z] = setup(t);
            let lent = owned_by(t, P0, P1, "Hill Giant");
            commander(t, lent);
            t.set_step(P1, Step::PrecombatMain);
            t.answer_targets(P1, &[obj(a)]);
            t.attack(&[(x, pl(P0))], &[]);
            t.resolve_all();
            assert_eq!(t.life(P0), 17);
            assert!(target_choices(t, P0).is_empty());
            offers_to(t, P1, &[obj(a)], &[obj(x), obj(z)]);
            assert_eq!(goaded(t, a), [P1]);
            // Combat damage to two players at once: a trigger for each of them, about that
            // player's creatures.
            let [cmd, a, b, x, y, z] = setup(t);
            commander(t, cmd);
            t.answer_targets(P0, &[obj(y)]);
            t.answer_targets(P0, &[obj(z)]);
            t.attack(&[(a, pl(P1)), (b, pl(P2))], &[]);
            t.resolve_all();
            assert_eq!((t.life(P1), t.life(P2)), (17, 18));
            assert_eq!(
                target_choices(t, P0),
                [vec![obj(x), obj(y)], vec![obj(z)]],
                "each player's creatures"
            );
            assert_eq!(
                [x, y, z].map(|c| goaded(t, c)),
                [vec![], vec![P0], vec![P0]]
            );
        },
    )]);
}

#[test]
fn vg5_more_damage() {
    cr!("604.2", "614.1a", "614.2");
    cases(&[
        ("Akki Lavarunner // Tok-Tok, Volcano Born", |t, n| {
            // Tok-Tok: "If a red source would deal damage to a player, it deals that much
            // damage plus 1 to that player instead."
            cr!("710.2");
            let akki = t.battlefield(P0, n);
            let [red, green] = ["Hill Giant", "Craw Wurm"].map(|x| t.battlefield(P0, x));
            let theirs = t.battlefield(P1, "Hill Giant");
            assert_eq!(deal(t, red, pl(P1), 2, false), 2, "not flipped yet");
            attack_p1(t, &[akki]);
            assert_eq!(t.life(P1), 17);
            assert_eq!(t.obj_now(akki).chars.name, "Tok-Tok, Volcano Born");
            assert_eq!(pt(t, akki), (2, 2));
            assert_eq!(deal(t, red, pl(P1), 2, false), 3);
            assert_eq!(deal(t, red, pl(P1), 3, true), 4, "combat damage too");
            assert_eq!(deal(t, red, pl(P0), 2, false), 3, "any player");
            assert_eq!(deal(t, theirs, pl(P0), 2, false), 3, "any red source");
            assert_eq!(deal(t, akki, pl(P1), 2, false), 3, "itself");
            assert_eq!(deal(t, green, pl(P1), 2, false), 2, "not red");
            assert_eq!(deal(t, red, obj(green), 2, false), 2, "not a player");
            kill(t, akki);
            assert_eq!(deal(t, red, pl(P1), 2, false), 2);
        }),
        ("Thor, Asgard's Avenger", |t, n| {
            // "If another source you control would deal damage to an opponent or a permanent an
            // opponent controls, it deals that much damage plus 1 instead."
            *t = TestGame::new(3);
            let thor = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let own = t.battlefield(P0, "Ancient Brontodon");
            let walker = t.battlefield(P0, "Karn Liberated");
            let theirs = t.battlefield(P1, "Ancient Brontodon");
            let jace = t.battlefield(P1, "Nicol Bolas, Planeswalker");
            assert_eq!(deal(t, mine, pl(P1), 2, false), 3);
            assert_eq!(deal(t, mine, pl(P2), 3, true), 4, "any opponent");
            assert_eq!(deal(t, mine, obj(theirs), 2, false), 3);
            assert_eq!(deal(t, mine, obj(jace), 2, true), 3);
            assert_eq!(deal(t, thor, pl(P1), 4, true), 4, "another source");
            assert_eq!(deal(t, theirs, pl(P2), 2, false), 2, "a source P1 controls");
            assert_eq!(deal(t, mine, pl(P0), 2, false), 2, "not an opponent");
            assert_eq!(deal(t, mine, obj(own), 2, false), 2, "P0's creature");
            assert_eq!(deal(t, mine, obj(walker), 2, false), 2);
            kill(t, thor);
            assert_eq!(deal(t, mine, pl(P1), 2, false), 2);
        }),
        ("Tor Wauki the Younger", |t, n| {
            // "If another source you control would deal noncombat damage to a permanent or
            // player, it deals that much damage plus 1 to that permanent or player instead."
            ruling!(
                "Tor Wauki the Younger",
                "Tor Wauki the Younger's triggered ability resolves before the spell that caused it to trigger."
            );
            let tor = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Ancient Brontodon");
            let jace = t.battlefield(P1, "Nicol Bolas, Planeswalker");
            assert_eq!(deal(t, mine, pl(P1), 2, false), 3);
            assert_eq!(deal(t, mine, pl(P0), 2, false), 3, "any player");
            assert_eq!(deal(t, mine, obj(theirs), 2, false), 3);
            assert_eq!(deal(t, mine, obj(jace), 2, false), 3);
            assert_eq!(deal(t, mine, pl(P1), 3, true), 3, "combat damage");
            assert_eq!(deal(t, theirs, pl(P0), 2, false), 2, "a source P1 controls");
            // Shock is another source (2 + 1); the trigger it causes is Tor Wauki's own, and
            // resolves first (2, and Tor Wauki has lifelink).
            let (p0, p1, dmg) = (t.life(P0), t.life(P1), damage(t, theirs));
            let shock = pay(t, P0, "Shock");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[obj(theirs)]);
            t.cast(P0, shock).go();
            t.settle();
            assert_eq!(t.stack_len(), 2);
            t.g.resolve_top();
            assert_eq!((damage(t, theirs), t.life(P1)), (dmg + 2, p1));
            assert_eq!(t.life(P0), p0 + 2);
            t.resolve_all();
            assert_eq!((damage(t, theirs), t.life(P1)), (dmg + 2, p1 - 3));
            kill(t, tor);
            assert_eq!(deal(t, mine, pl(P1), 2, false), 2);
        }),
    ]);
}

#[test]
fn vg5_damage_prevented_by_statics() {
    cr!("604.2", "615.1", "615.6");
    cases(&[
        ("Sphere of Purity", |t, n| {
            // "If an artifact would deal damage to you, prevent 1 of that damage."
            let sphere = t.battlefield(P0, n);
            let golem = t.battlefield(P1, "Stone Golem");
            let giant = t.battlefield(P1, "Hill Giant");
            let own = t.battlefield(P0, "Craw Wurm");
            let jace = t.battlefield(P0, "Jace Beleren");
            assert_eq!(deal(t, golem, pl(P0), 4, true), 3);
            assert_eq!(deal(t, golem, pl(P0), 2, false), 1, "each time");
            assert_eq!(deal(t, golem, pl(P0), 1, false), 0);
            assert_eq!(deal(t, giant, pl(P0), 2, false), 2, "not an artifact");
            assert_eq!(deal(t, golem, pl(P1), 2, false), 2, "not you");
            assert_eq!(deal(t, golem, obj(own), 2, false), 2, "your creature");
            assert_eq!(deal(t, golem, obj(jace), 1, false), 1);
            // An artifact that isn't a creature, sacrificed for its ability's cost.
            let pipe = t.battlefield(P1, "Aeolipile");
            t.battlefield(P1, "Wastes");
            let life = t.life(P0);
            act(t, P1, pipe, "2 damage", &[pl(P0)]).expect("{1}, {T}, Sacrifice");
            t.resolve_all();
            assert_eq!(t.life(P0), life - 1);
            kill(t, sphere);
            assert_eq!(deal(t, golem, pl(P0), 2, false), 2);
        }),
        ("Enchanted Being", |t, n| {
            // "Prevent all combat damage that would be dealt to this creature by enchanted
            // creatures."
            let being = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Craw Wurm");
            let [plain, equipped, enchanted, another] =
                ["Raging Goblin", "Memnite", "Hill Giant", "Hill Giant"]
                    .map(|x| t.battlefield(P1, x));
            on(t, "Bonesplitter", equipped);
            on(t, "Holy Strength", enchanted);
            on(t, "Holy Strength", another);
            blocked(
                t,
                &[(being, pl(P1)), (other, pl(P1))],
                P1,
                &[
                    (plain, being),
                    (equipped, being),
                    (enchanted, being),
                    (another, other),
                ],
            );
            go_to(t, Step::CombatDamage);
            assert_eq!(damage(t, being), 1 + 3, "not the enchanted creature's 4");
            assert_eq!(damage(t, other), 4, "another creature");
            // Noncombat damage; the creature no longer enchanted.
            let mut t = TestGame::new(2);
            let being = with_p1p1(&mut t, P0, n, 9);
            let c = t.battlefield(P1, "Hill Giant");
            let aura = on(&mut t, "Holy Strength", c);
            assert_eq!(deal(&mut t, c, obj(being), 2, false), 2, "noncombat");
            assert_eq!(deal(&mut t, c, obj(being), 2, true), 0);
            assert_eq!(deal(&mut t, c, pl(P0), 2, true), 2);
            kill(&mut t, aura);
            assert_eq!(deal(&mut t, c, obj(being), 2, true), 2);
        }),
        ("Dolmen Gate", |t, n| {
            // "Prevent all combat damage that would be dealt to attacking creatures you
            // control."
            let gate = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            blocked(t, &[(mine, pl(P1))], P1, &[(theirs, mine)]);
            assert_eq!(deal(t, theirs, obj(mine), 1, false), 1, "noncombat");
            go_to(t, Step::CombatDamage);
            assert_eq!((damage(t, mine), damage(t, theirs)), (1, 3));
            t.settle();
            assert!(t.on_battlefield(mine));
            // Once the Gate is gone, the attacking creature is dealt combat damage.
            kill(t, gate);
            assert_eq!(deal(t, theirs, obj(mine), 1, true), 1);
            // P0's blocking creature and P1's attacking creature.
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            t.set_step(P1, Step::PrecombatMain);
            blocked(&mut t, &[(theirs, pl(P0))], P0, &[(mine, theirs)]);
            go_to(&mut t, Step::CombatDamage);
            assert_eq!((damage(&t, mine), damage(&t, theirs)), (6, 3));
        }),
        ("Indentured Oaf", |t, n| {
            // "Prevent all damage that this creature would deal to red creatures."
            let oaf = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let [red, both, green, walker] = [
                "Hill Giant",
                "Livonya Silone",
                "Ancient Brontodon",
                "Chandra, Flamecaller",
            ]
            .map(|x| t.battlefield(P1, x));
            assert_eq!(deal(t, oaf, obj(red), 4, true), 0);
            assert_eq!(deal(t, oaf, obj(red), 2, false), 0, "all damage");
            assert_eq!(deal(t, oaf, obj(both), 2, false), 0, "red and green");
            assert_eq!(deal(t, oaf, obj(mine), 2, false), 0, "any red creature");
            assert_eq!(deal(t, oaf, obj(green), 4, true), 4);
            assert_eq!(deal(t, oaf, obj(walker), 2, false), 2, "not a creature");
            assert_eq!(deal(t, oaf, pl(P1), 4, true), 4);
            assert_eq!(deal(t, mine, obj(red), 2, false), 2, "another source");
            assert_eq!(deal(t, red, obj(oaf), 2, true), 2, "dealt to it");
        }),
        ("Argothian Pixies", |t, n| {
            // "Prevent all damage that would be dealt to this creature by artifact creatures."
            let pixies = with_p1p1(t, P0, n, 9);
            let other = t.battlefield(P0, "Ancient Brontodon");
            let golem = t.battlefield(P1, "Stone Golem");
            let giant = t.battlefield(P1, "Hill Giant");
            assert_eq!(deal(t, golem, obj(pixies), 4, true), 0);
            assert_eq!(deal(t, golem, obj(pixies), 2, false), 0, "all damage");
            assert_eq!(deal(t, golem, obj(other), 2, true), 2);
            assert_eq!(deal(t, golem, pl(P0), 2, false), 2);
            assert_eq!(deal(t, giant, obj(pixies), 2, true), 2, "not an artifact");
            // An artifact that isn't a creature.
            let pipe = t.battlefield(P1, "Aeolipile");
            t.battlefield(P1, "Wastes");
            act(t, P1, pipe, "2 damage", &[obj(pixies)]).expect("{1}, {T}, Sacrifice");
            t.resolve_all();
            assert_eq!(damage(t, pixies), 4);
            // "This creature can't be blocked by artifact creatures."
            *t = TestGame::new(2);
            let pixies = t.battlefield(P0, n);
            let [golem, giant] = ["Stone Golem", "Hill Giant"].map(|m| t.battlefield(P1, m));
            declared(t, &[pixies]);
            assert!(!t.g.can_block(golem, pixies) && t.g.can_block(giant, pixies));
        }),
        ("Desert Nomads", |t, n| {
            // "Prevent all damage that would be dealt to this creature by Deserts."
            let nomads = with_p1p1(t, P0, n, 3);
            let other = t.battlefield(P0, "Hill Giant");
            let [d1, d2] = [0, 1].map(|_| t.battlefield(P1, "Desert"));
            let giant = t.battlefield(P1, "Hill Giant");
            let mountain = t.battlefield(P1, "Mountain");
            t.attack(&[(nomads, pl(P1)), (other, pl(P1))], &[]);
            // "{T}: This land deals 1 damage to target attacking creature. Activate only
            // during the end of combat step."
            act(t, P1, d1, "1 damage", &[obj(nomads)]).expect("Desert");
            act(t, P1, d2, "1 damage", &[obj(other)]).expect("Desert");
            t.resolve_all();
            assert_eq!((damage(t, nomads), damage(t, other)), (0, 1));
            assert_eq!(deal(t, d1, obj(nomads), 3, false), 0, "all damage");
            assert_eq!(deal(t, d1, pl(P0), 1, false), 1);
            assert_eq!(deal(t, mountain, obj(nomads), 1, false), 1, "no Desert");
            assert_eq!(deal(t, giant, obj(nomads), 1, true), 1);
        }),
        ("Inner Sanctum", |t, n| {
            // "Prevent all damage that would be dealt to creatures you control."
            let sanctum = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Hill Giant");
            let walker = t.battlefield(P0, "Karn Liberated");
            let theirs = t.battlefield(P1, "Craw Wurm");
            assert_eq!(deal(t, theirs, obj(mine), 6, true), 0);
            assert_eq!(deal(t, theirs, obj(mine), 2, false), 0, "all damage");
            assert_eq!(deal(t, mine, obj(mine), 2, false), 0, "any source");
            assert_eq!(deal(t, mine, obj(theirs), 2, false), 2);
            assert_eq!(deal(t, theirs, pl(P0), 2, true), 2, "not a creature");
            assert_eq!(deal(t, theirs, obj(walker), 2, false), 2);
            // A creature that comes later is covered too.
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(deal(t, theirs, obj(late), 1, false), 0);
            kill(t, sanctum);
            assert_eq!(deal(t, theirs, obj(late), 1, false), 1);
        }),
        ("Light of Sanction", |t, n| {
            // "Prevent all damage that would be dealt to creatures you control by sources you
            // control."
            let light = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Craw Wurm");
            let walker = t.battlefield(P0, "Karn Liberated");
            let theirs = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, "Pyroclasm", &[]);
            assert_eq!((damage(t, mine), damage(t, theirs)), (0, 2));
            let c = pay(t, P1, "Shock");
            t.cast(P1, c).target(mine).go();
            t.resolve_all();
            assert_eq!(damage(t, mine), 2, "a source P1 controls");
            assert_eq!(deal(t, mine, obj(mine), 1, true), 0, "combat damage");
            assert_eq!(deal(t, mine, pl(P0), 1, false), 1, "not a creature");
            assert_eq!(deal(t, mine, obj(walker), 1, false), 1);
            kill(t, light);
            assert_eq!(deal(t, mine, obj(mine), 1, false), 1);
        }),
    ]);
}
