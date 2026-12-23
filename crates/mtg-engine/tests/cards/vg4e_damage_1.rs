//! Structure-coverage tests (item `verified-gap-4`): Equipment and "one or more creatures"
//! abilities that trigger on combat damage, and abilities that deal damage when a spell is
//! cast, a card is drawn or discarded, life is gained, a coin flip is lost or an artifact is
//! sacrificed. Each case provokes its trigger, checks what it did exactly, and provokes a
//! near miss for every qualifier.

use super::vg4e_common::*;
use mtg_engine::events::Event;
use mtg_engine::*;

/// `only_combat_damage` for the Equipment `n`, attached to a creature.
fn equipped_creature_only(n: &str) {
    only_combat_damage(PLAYER, &|| {
        let mut t = TestGame::new(2);
        let e = t.battlefield(P0, n);
        let c = t.battlefield(P0, "Grizzly Bears");
        attach(&mut t, e, c);
        (t, c)
    });
}

#[test]
fn equipped_creature_deals_combat_damage_to_a_player() {
    cr!("301.5a", "510.2", "510.3a", "603.2", "702.6a");
    cases(&[
        // "Whenever equipped creature deals combat damage to a player, it connives X, where X
        // is the amount of damage it dealt to that player."
        ("Mask of the Schemer", |t, n| {
            cr!("701.50a", "701.50b");
            ruling!(
                "Mask of the Schemer",
                "put a number of +1/+1 counters on the conniving permanent equal to the number of nonland cards discarded this way"
            );
            equipped_creature_only(n);
            let e = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Hill Giant");
            let idle = t.battlefield(P0, "Grizzly Bears");
            equip(t, e, 2, c);
            let old = t.hand(P0, "Mountain");
            let lib = stack_library(t, P0, &["Memnite", "Ornithopter", "Forest", "Sol Ring"]);
            t.answer_choose_moved(P0, &[obj(old), obj(lib[0]), obj(lib[1])]);
            swing(t, &[c]);
            assert_eq!(t.life(P1), 17);
            assert_eq!(hand_names(t, P0), ["Forest"], "drew 3, then discarded 3");
            assert_eq!(gy(t, P0).len(), 3);
            assert_eq!(t.zone(lib[3]), Zone::Library(P0), "three cards were drawn");
            assert_eq!(t.counters(c, "+1/+1"), 2, "two nonland cards discarded");
            assert_eq!(t.counters(idle, "+1/+1"), 0);
            // The creature has left the battlefield: it still connives, for the damage dealt.
            ruling!(
                "Mask of the Schemer",
                "If a resolving spell or ability instructs a specific creature to connive but that creature has left the battlefield, the creature still connives."
            );
            let mut t = TestGame::new(2);
            let e = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Hill Giant");
            attach(&mut t, e, c);
            let lib = stack_library(&mut t, P0, &["Memnite", "Ornithopter", "Forest"]);
            assert_eq!(connect(&mut t, &[c]), 1);
            kill(&mut t, c);
            assert_eq!(t.library_size(P0), 30, "drew three");
            assert!(lib.iter().all(|l| t.zone(*l) == Zone::Graveyard(P0)));
        }),
        // "Whenever equipped creature deals combat damage to a player, scry 1, then draw a
        // card."
        ("Goggles of Night", |t, n| {
            cr!("701.22a", "608.2c");
            equipped_creature_only(n);
            let e = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Hill Giant");
            equip(t, e, 2, c);
            let lib = stack_library(t, P0, &["Memnite", "Forest", "Island"]);
            t.answer(P0, DecisionKind::Scry, Answer::Split(vec![], vec![lib[0]]));
            swing(t, &[c]);
            assert_eq!(scries(t), [1]);
            assert_eq!(hand_names(t, P0), ["Forest"], "scry first, then draw one");
            only_you(t, 0);
            assert_eq!(t.g.player(P0).library[0], lib[0], "on the bottom");
            // Kept on top: that card is drawn.
            let mut t = TestGame::new(2);
            let e = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Hill Giant");
            attach(&mut t, e, c);
            let lib = stack_library(&mut t, P0, &["Memnite", "Forest"]);
            t.answer(P0, DecisionKind::Scry, Answer::Split(vec![lib[0]], vec![]));
            swing(&mut t, &[c]);
            assert_eq!(hand_names(&t, P0), ["Memnite"]);
        }),
        // "Equipped creature gets +1/+0. Whenever equipped creature deals combat damage to a
        // player, that player discards a card."
        ("Specter's Shroud", |t, n| {
            cr!("701.9b");
            equipped_creature_only(n);
            let e = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Hill Giant");
            equip(t, e, 1, c);
            assert_eq!(t.pt(c), (4, 3), "+1/+0");
            let keep = t.hand(P1, "Memnite");
            let pitch = t.hand(P1, "Forest");
            t.hand(P0, "Island");
            t.answer_choose(P1, &[obj(pitch)]);
            swing(t, &[c]);
            assert_eq!(t.life(P1), 16);
            assert_eq!(offered_names(t, P1), ["Forest", "Memnite"], "P1 chooses");
            assert_eq!(t.zone(pitch), Zone::Graveyard(P1));
            assert_eq!(t.zone(keep), Zone::Hand(P1), "one card");
            assert_eq!(t.hand_size(P0), 1, "that player only");
            let (mut t, e) = two_opponents(n);
            let c = t.battlefield(P0, "Hill Giant");
            attach(&mut t, e, c);
            only_p2(&mut t, c);
        }),
        // "Whenever equipped creature deals combat damage to a player, you draw that many
        // cards. Equip {4}. Equip Shaman, Warlock, or Wizard {1}."
        ("Robe of the Archmagi", |t, n| {
            cr!("702.6c");
            equipped_creature_only(n);
            let e = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Hill Giant");
            let wizard = t.battlefield(P0, "Prodigal Sorcerer");
            t.lands(P0, "Wastes", 1);
            assert!(t.activate(P0, e, 0, &[obj(c)]).is_err(), "{{4}}");
            t.clear_answers();
            t.activate(P0, e, 1, &[obj(wizard)])
                .expect("a Wizard for {1}");
            let o = target_choices(t, P0).pop().unwrap();
            assert_eq!(o, [obj(wizard)], "not the Giant");
            t.resolve_all();
            assert_eq!(t.obj(e).attached_to, Some(obj(wizard)));
            t.lands(P0, "Wastes", 4);
            t.activate(P0, e, 0, &[obj(c)])
                .expect("any creature for {4}");
            t.resolve_all();
            assert_eq!(t.obj(e).attached_to, Some(obj(c)));
            swing(t, &[c, wizard]);
            assert_eq!(t.life(P1), 16, "3 and 1 damage");
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (3, 0), "you draw 3");
        }),
        // "Whenever equipped creature deals combat damage to a player, you may draw two
        // cards. If you do, discard a card."
        ("Mask of Memory", |t, n| {
            cr!("603.5", "118.12");
            equipped_creature_only(n);
            let e = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Hill Giant");
            equip(t, e, 1, c);
            let lib = stack_library(t, P0, &["Memnite", "Forest", "Island"]);
            t.hand(P1, "Island");
            t.answer_yes(P0, true);
            t.answer_choose_moved(P0, &[obj(lib[0])]);
            swing(t, &[c]);
            only_you(t, 1);
            assert_eq!(offered_names(t, P0), ["Forest", "Memnite"]);
            assert_eq!(hand_names(t, P0), ["Forest"], "two drawn, one discarded");
            assert_eq!(t.zone(lib[0]), Zone::Graveyard(P0));
            // Declined: neither.
            let mut t = TestGame::new(2);
            let e = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Hill Giant");
            attach(&mut t, e, c);
            t.hand(P0, "Memnite");
            t.answer_yes(P0, false);
            swing(&mut t, &[c]);
            assert_eq!(yes_asked(&t, P0), 1);
            assert_eq!(
                hand_names(&t, P0),
                ["Memnite"],
                "nothing drawn or discarded"
            );
            assert_eq!(t.library_size(P0), 30);
        }),
    ]);
}

#[test]
fn equipped_creature_deals_damage_to_a_blocking_creature() {
    cr!("301.5a", "603.2", "120.3e", "508.5", "802.2a");
    cases(&[
        // "Equipped creature has '{2}: This creature gets +1/+0 until end of turn.' Whenever
        // equipped creature deals damage to a blocking creature, this Equipment deals that
        // much damage to each other creature defending player controls."
        ("Kusari-Gama", |t, n| {
            *t = TestGame::new(3);
            let e = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Hill Giant");
            equip(t, e, 3, c);
            let mine = t.battlefield(P0, "Ancient Brontodon");
            let idle = t.battlefield(P0, "Rotting Mastodon");
            let pw = t.battlefield(P2, "Ugin, the Spirit Dragon");
            let wall = t.battlefield(P2, "Wall of Stone");
            let others = [
                t.battlefield(P2, "Ancient Brontodon"),
                t.battlefield(P2, "Rotting Mastodon"),
            ];
            let p1s = t.battlefield(P1, "Ancient Brontodon");
            t.lands(P0, "Wastes", 2);
            act(t, P0, c, "+1/+0", &[]).expect("the granted ability");
            t.resolve_all();
            assert_eq!(t.pt(c), (4, 3));
            // The defending player is the one the equipped creature attacks.
            combat(t, &[(c, pl(P2)), (mine, pl(P1))], &[(wall, c)]);
            assert_eq!(damage(t, wall), 4, "only the combat damage");
            for o in others {
                assert_eq!(damage(t, o), 4, "each other creature P2 controls");
                assert_eq!(noncombat_by(t, e, obj(o)), 4, "dealt by the Equipment");
            }
            assert_eq!(
                [mine, idle, p1s].map(|x| damage(t, x)),
                [0; 3],
                "defending player's"
            );
            assert_eq!(lives(t), [20, 11, 20], "only creatures");
            assert_eq!(t.counters(pw, "loyalty"), 7, "not a planeswalker");
            next_turn(t);
            assert_eq!(t.pt(c), (3, 3), "+1/+0 until end of turn");
            // Any damage to a blocking creature, not only combat damage; not damage to a
            // creature that isn't blocking, or by another creature.
            for (what, k) in [("blocker", 1), ("other", 0), ("another's", 0)] {
                let mut t = TestGame::new(2);
                let e = t.battlefield(P0, n);
                let c = t.battlefield(P0, "Hill Giant");
                attach(&mut t, e, c);
                let elf = t.battlefield(P0, "Llanowar Elves");
                let wall = t.battlefield(P1, "Wall of Stone");
                let idle = t.battlefield(P1, "Ancient Brontodon");
                attack_to(&mut t, &[(c, pl(P1))], &[(wall, c)], Step::DeclareBlockers);
                let (src, to) = match what {
                    "blocker" => (c, wall),
                    "other" => (c, idle),
                    _ => (elf, wall),
                };
                assert_eq!(fires(&mut t, src, obj(to), 1, false), k, "{what}");
                t.resolve_all();
                assert_eq!(damage(&t, idle), 1 - (what == "another's") as i32);
            }
            // Nor is an equipped creature that the defending player controls dealt damage.
            interp!("other-than-damaged-and-equipped-creature");
            let mut t = TestGame::new(2);
            let e = t.battlefield(P0, n);
            let c = t.battlefield(P0, "Hill Giant");
            let [wall, idle, pinger] =
                ["Wall of Stone", "Ancient Brontodon", "Prodigal Pyromancer"]
                    .map(|x| t.battlefield(P1, x));
            attach(&mut t, e, pinger);
            attack_to(&mut t, &[(c, pl(P1))], &[(wall, c)], Step::DeclareBlockers);
            act(&mut t, P1, pinger, "1 damage", &[obj(wall)]).expect("{T}: 1 damage");
            t.resolve_all();
            assert_eq!([wall, idle].map(|x| damage(&t, x)), [1, 1]);
            assert!(t.on_battlefield(pinger), "a 1/1");
        }),
    ]);
}

#[test]
fn one_or_more_creatures_you_control_deal_damage_to_a_player() {
    cr!("603.2c", "510.2", "120.3a");
    cases(&[
        // "Flying. Francisco can't block. Whenever one or more Pirates you control deal
        // damage to a player, Francisco explores."
        ("Francisco, Fowl Marauder", |t, n| {
            cr!("701.44a");
            ruling!(
                "Francisco, Fowl Marauder",
                "If one or more Pirates you control deal damage to multiple players at once"
            );
            // How many abilities trigger for damage dealt at the same time.
            let count = |dmg: &[(&str, u8, bool)], combat: bool| {
                let mut t = TestGame::new(3);
                t.battlefield(P0, n);
                let wall = t.battlefield(P1, "Wall of Stone");
                let evs = dmg
                    .iter()
                    .map(|(name, to, mine)| {
                        let s = t.battlefield(if *mine { P0 } else { P1 }, name);
                        let e = if *to == 9 {
                            obj(wall)
                        } else {
                            pl(PlayerId(*to))
                        };
                        (s, e, 1)
                    })
                    .collect();
                t.g.deal_damage_batch(evs, combat);
                t.settle();
                t.stack_len()
            };
            const S: &str = "Swab Goblin";
            const M: &str = "Talas Merchant";
            assert_eq!(count(&[(S, 1, true), (M, 1, true)], true), 1, "one or more");
            assert_eq!(count(&[(S, 1, true), (M, 2, true)], true), 2, "two players");
            assert_eq!(count(&[(S, 1, true)], false), 1, "not only combat damage");
            assert_eq!(count(&[(S, 0, true)], false), 1, "a player: you too");
            assert_eq!(count(&[("Hill Giant", 1, true)], true), 0, "not a Pirate");
            assert_eq!(count(&[(S, 2, false)], true), 0, "an opponent's Pirate");
            assert_eq!(count(&[(S, 9, true)], true), 0, "damage to a creature");
            // A nonland card: a +1/+1 counter, and the card may go to the graveyard.
            let c = t.battlefield(P0, n);
            let goblin = t.battlefield(P0, "Swab Goblin");
            let lib = stack_library(t, P0, &["Memnite", "Forest", "Island"]);
            t.answer_yes(P0, true);
            swing(t, &[c, goblin]);
            assert_eq!(yes_asked(t, P0), 1);
            assert_eq!(t.life(P1), 18, "a 0/1 and a 2/2");
            assert_eq!(
                (t.counters(c, "+1/+1"), t.counters(goblin, "+1/+1")),
                (1, 0)
            );
            assert_eq!(t.zone(lib[0]), Zone::Graveyard(P0));
            // A land card: into the hand, no counter.
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::Upkeep);
            t.g.move_object(
                top(t, P0),
                Zone::Exile,
                mtg_engine::events::MoveCause::Effect,
                None,
            );
            at(t, P0, Step::PrecombatMain);
            let f = t.library_top(P0, "Forest");
            swing(t, &[c]);
            assert_eq!(t.life(P1), 17);
            assert_eq!(t.zone(f), Zone::Hand(P0));
            assert_eq!(t.counters(c, "+1/+1"), 1, "no counter for a land");
            assert_eq!(yes_asked(t, P0), 1);
            // Declined: the nonland card stays on top. And it can't block.
            my_next_main(t);
            let m = t.library_top(P0, "Memnite");
            t.answer_yes(P0, false);
            swing(t, &[c]);
            assert_eq!(yes_asked(t, P0), 2);
            assert_eq!((t.counters(c, "+1/+1"), top(t, P0)), (2, m));
            t.g.objects[c.0 as usize].tapped = false;
            jump(t, P1);
            let bears = t.battlefield(P1, "Grizzly Bears");
            t.attack(&[(bears, pl(P0))], &[(c, bears)]);
            assert_eq!(t.life(P0), 18, "Francisco can't block");
        }),
        // "Whenever one or more Villains you control deal combat damage to a player, gain
        // control of target noncreature, nonland permanent that player controls until the end
        // of your next turn. It gains 'This permanent can't be sacrificed' until the end of
        // your next turn."
        ("Stilt-Man, Towering Terror", |t, n| {
            cr!("611.2a", "701.21a", "115.1");
            // Conditions: a Villain, you control, combat damage, to a player.
            only_combat_damage(PLAYER, &|| {
                let mut t = TestGame::new(2);
                t.battlefield(P0, n);
                t.battlefield(P0, "Sol Ring");
                t.battlefield(P1, "Sol Ring");
                let v = t.battlefield(P0, "Ultron, Machine Overlord");
                (t, v)
            });
            let mut u = TestGame::new(3);
            u.battlefield(P0, n);
            u.battlefield(P2, "Sol Ring");
            let v = u.battlefield(P1, "Ultron, Machine Overlord");
            assert_eq!(
                fires(&mut u, v, pl(P2), 1, true),
                0,
                "an opponent's Villain"
            );

            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let v = t.battlefield(P0, "Ultron, Machine Overlord");
            let stone = t.battlefield(P1, "Mind Stone");
            let anthem = t.battlefield(P1, "Glorious Anthem");
            let no = [
                obj(t.battlefield(P1, "Bottle Gnomes")),
                obj(t.battlefield(P1, "Forest")),
                obj(t.battlefield(P0, "Sol Ring")),
                obj(t.battlefield(P2, "Sol Ring")),
            ];
            t.answer_targets(P0, &[obj(stone)]);
            assert_eq!(connect(t, &[c, v]), 1, "two Villains: once");
            offers(t, &[obj(stone), obj(anthem)], &no);
            t.resolve_all();
            assert_eq!(lives(t), [20, 12, 20]);
            let ring = t.battlefield(P0, "Sol Ring");
            assert!(
                t.g.sacrifice(ring, P0).is_some(),
                "only that permanent can't"
            );
            let held = |t: &mut TestGame, when: &str| {
                assert_eq!(t.obj_now(stone).controller, P0, "{when}");
                t.g.objects[stone.0 as usize].tapped = false;
                t.lands(P0, "Wastes", 1);
                assert!(
                    act(t, P0, stone, "draw a card", &[]).is_err(),
                    "it can't be sacrificed ({when})"
                );
                assert!(t.g.sacrifice(stone, P0).is_none(), "nor by an effect");
                assert!(t.on_battlefield(stone));
            };
            held(t, "this turn");
            at(t, P1, Step::PrecombatMain);
            held(t, "an opponent's turn");
            at(t, P0, Step::PrecombatMain);
            held(t, "your next turn");
            at(t, P0, Step::End);
            held(t, "until its end");
            at(t, P1, Step::Upkeep);
            assert_eq!(t.obj_now(stone).controller, P1, "it's over");
            t.g.objects[stone.0 as usize].tapped = false;
            t.lands(P1, "Wastes", 1);
            let h = t.hand_size(P1);
            act(t, P1, stone, "draw a card", &[]).expect("it can be sacrificed again");
            t.resolve_all();
            assert_eq!(
                (t.zone(stone), t.hand_size(P1)),
                (Zone::Graveyard(P1), h + 1)
            );
            let (mut t, c) = two_opponents(n);
            only_p2(&mut t, c);
        }),
        // "Whenever one or more colorless creatures you control deal combat damage to a
        // player, draw a card."
        ("Glitch Interpreter", |t, n| {
            only_combat_damage(PLAYER, &|| {
                let mut t = TestGame::new(2);
                t.battlefield(P0, n);
                let c = t.battlefield(P0, "Bronze Sable");
                (t, c)
            });
            let c = t.battlefield(P0, n);
            assert_eq!(fires(t, c, pl(P1), 1, true), 0, "it's blue itself");
            let theirs = t.battlefield(P1, "Bronze Sable");
            assert_eq!(fires(t, theirs, pl(P0), 1, true), 0, "an opponent's");
            let a = t.battlefield(P0, "Bronze Sable");
            let b = t.battlefield(P0, "Memnite");
            assert_eq!(connect(t, &[a, b, c]), 1, "one or more: once");
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.hand_size(P1)), (1, 0));
        }),
    ]);
}

#[test]
fn damage_when_you_cast_a_spell_or_activate_an_ability() {
    cr!("601.2i", "602.2b", "603.2", "115.4", "120.3");
    cases(&[
        // "Whenever you activate an ability of a Sarkhan planeswalker, this creature deals 1
        // damage to any target."
        ("Sarkhan's Whelp", |t, n| {
            cr!("606.2");
            let c = t.battlefield(P0, n);
            let b = board(t);
            // Creatures get +1/+1 and haste, so the Whelp's power (3) isn't the damage.
            let s = t.battlefield(P0, "Sarkhan Vol");
            t.answer_targets(P0, &[obj(b.theirs)]);
            act(t, P0, s, "creatures you control get", &[]).expect("+1");
            t.settle();
            assert_eq!(t.stack_len(), 2, "it triggered");
            b.any_target(t);
            t.resolve_all();
            assert_eq!(damage(t, b.theirs), 1);
            assert_eq!(noncombat_by(t, c, obj(b.theirs)), 1);
            // Another planeswalker's ability, and a creature's.
            let a = t.battlefield(P0, "Ajani Goldmane");
            act(t, P0, a, "you gain 2 life", &[]).expect("+1");
            t.settle();
            assert_eq!(t.stack_len(), 1, "not a Sarkhan");
            t.resolve_all();
            let g = t.battlefield(P0, "Bottle Gnomes");
            act(t, P0, g, "gain 3 life", &[]).expect("sacrifice");
            t.settle();
            assert_eq!(t.stack_len(), 1, "not a planeswalker");
            t.resolve_all();
            // An opponent activates a Sarkhan's ability.
            jump(t, P1);
            let s = t.battlefield(P1, "Sarkhan Vol");
            act(t, P1, s, "creatures you control get", &[]).expect("+1");
            t.settle();
            assert_eq!(t.stack_len(), 1, "you activate");
            assert_eq!(aims(t, P0), 1);
        }),
        // "Other creatures you control enter with an additional +1/+1 counter on them for
        // each opponent who lost life this turn. Whenever you cast a Lizard spell, Gev deals
        // 1 damage to target opponent."
        ("Gev, Scaled Scorch", |t, n| {
            cr!("614.1c");
            ruling!(
                "Gev, Scaled Scorch",
                "an opponent who gained 2 life and lost 1 life in the same turn still lost life"
            );
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            t.battlefield(P1, "Grizzly Bears");
            t.g.gain_life(P1, 2);
            t.answer_targets(P0, &[pl(P1)]);
            assert_eq!(casts(t, P0, "Lagac Lizard", &[]), 1);
            let o = target_choices(t, P0).pop().unwrap();
            assert_eq!(o, [pl(P1), pl(P2)], "target opponent");
            assert_eq!(target_bounds(t), (1, 1));
            t.resolve_all();
            assert_eq!(lives(t), [20, 21, 20]);
            assert_eq!(noncombat_by(t, c, pl(P1)), 1, "Gev is the source");
            let l = t.named_on_battlefield("Lagac Lizard")[0];
            // The ability resolved first, so one opponent had lost life.
            assert_eq!(t.pt(l), (4, 4), "one counter: P1 lost life this turn");
            // Not a Lizard; an opponent's Lizard.
            assert_eq!(casts(t, P0, "Trained Armodon", &[]), 0);
            t.resolve_all();
            jump(t, P1);
            assert_eq!(casts(t, P1, "Lagac Lizard", &[]), 0);
        }),
        // "Whenever you cast a Spirit or Arcane spell, this creature deals 2 damage to each
        // creature without flying."
        ("Earthshaker", |t, n| {
            let c = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Ancient Brontodon");
            let theirs = t.battlefield(P1, "Ancient Brontodon");
            let flyer = t.battlefield(P1, "Air Elemental");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            assert_eq!(casts(t, P0, "Reach Through Mists", &[]), 1, "Arcane");
            t.resolve_all();
            let marks = |t: &TestGame| [c, mine, theirs, flyer].map(|x| damage(t, x));
            assert_eq!(marks(t), [2, 2, 2, 0], "itself too, not the flyer");
            assert_eq!(t.counters(pw, "loyalty"), 4, "not a planeswalker");
            assert_eq!(lives(t), [20, 20]);
            assert_eq!(casts(t, P0, "Raging Poltergeist", &[]), 1, "a Spirit");
            t.resolve_all();
            assert_eq!(marks(t), [4, 4, 4, 0]);
            assert_eq!(
                count_named(t, P0, "Raging Poltergeist"),
                1,
                "cast, not yet there"
            );
            assert_eq!(casts(t, P0, "Grizzly Bears", &[]), 0, "neither");
            t.resolve_all();
            jump(t, P1);
            assert_eq!(casts(t, P1, "Raging Poltergeist", &[]), 0, "an opponent's");
        }),
        // "Whenever you cast a spell from anywhere other than your hand, this creature deals
        // damage equal to that spell's mana value to target opponent."
        ("Keeper of Secrets", |t, n| {
            cr!("202.3");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            // Deep Analysis: {3}{U}, flashback {1}{U} and 3 life.
            let flash = |t: &mut TestGame, p: PlayerId| {
                let s = t.graveyard(p, "Deep Analysis");
                t.lands(p, "Island", 2);
                t.answer_targets(p, &[pl(p)]);
                if p == P0 {
                    t.answer_targets(P0, &[pl(P2)]);
                }
                t.cast(p, s).method(CastMethod::Keyword(K::Flashback)).go();
                t.settle();
                t.stack_len() - 1
            };
            assert_eq!(flash(t, P0), 1);
            let o = target_choices(t, P0).pop().unwrap();
            assert_eq!(o, [pl(P1), pl(P2)], "target opponent");
            assert_eq!(target_bounds(t), (1, 1));
            t.resolve_all();
            assert_eq!(lives(t), [17, 20, 16], "its mana value, not what was paid");
            assert_eq!(noncombat_by(t, c, pl(P2)), 4);
            assert_eq!(casts(t, P0, "Deep Analysis", &[pl(P0)]), 0, "from hand");
            t.resolve_all();
            jump(t, P1);
            assert_eq!(flash(t, P1), 0, "an opponent casts");
        }),
        // "Heroic — Whenever you cast a spell that targets this creature, this creature deals
        // 2 damage to any target."
        ("Labyrinth Champion", |t, n| {
            cr!("608.1", "707.10");
            ruling!(
                "Labyrinth Champion",
                "Heroic abilities will resolve before the spell that caused them to trigger."
            );
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.answer_targets(P0, &[obj(c)]);
            t.answer_targets(P0, &[obj(b.theirs)]);
            assert_eq!(casts(t, P0, "Titanic Growth", &[]), 1);
            b.any_target(t);
            t.resolve();
            assert_eq!(damage(t, b.theirs), 2);
            assert_eq!(t.pt(c), (2, 2), "the spell hasn't resolved");
            t.resolve_all();
            assert_eq!(t.pt(c), (6, 6));
            assert_eq!(
                noncombat_by(t, c, obj(b.theirs)),
                2,
                "the Champion's damage"
            );
            assert_eq!(casts(t, P0, "Titanic Growth", &[obj(b.mine)]), 0, "another");
            t.resolve_all();
            assert_eq!(casts(t, P1, "Titanic Growth", &[obj(c)]), 0, "you cast");
            t.resolve_all();
            let s = t.battlefield(P0, "Prodigal Sorcerer");
            act(t, P0, s, "1 damage", &[obj(c)]).expect("the ability");
            t.settle();
            assert_eq!(t.stack_len(), 1, "an ability isn't a spell");
            t.resolve_all();
            ruling!(
                "Labyrinth Champion",
                "Heroic abilities will trigger only once per spell, even if that spell targets the creature with the heroic ability multiple times."
            );
            for _ in 0..3 {
                t.answer_targets(P0, &[obj(c)]);
            }
            t.answer_targets(P0, &[pl(P1)]);
            assert_eq!(casts(t, P0, "Seeds of Strength", &[]), 1);
            t.resolve_all();
            assert_eq!(t.life(P1), 18);
            ruling!(
                "Labyrinth Champion",
                "Heroic abilities won't trigger when a copy of a spell is created on the stack"
            );
            let gg = casts(t, P0, "Titanic Growth", &[obj(b.mine)]);
            assert_eq!(gg, 0);
            let spell = *t.g.stack.last().unwrap();
            t.answer_targets(P0, &[obj(spell)]);
            let tw = pay(t, P0, "Twincast");
            t.cast(P0, tw).go();
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(c)]);
            let before = t.pt(c);
            t.resolve();
            t.resolve();
            assert_eq!(t.pt(c).0, before.0 + 4, "the copy targeted the Champion");
            t.resolve_all();
            assert_eq!(t.life(P1), 18, "no heroic ability triggered");
            assert_eq!(damage(t, b.theirs), 2);
        }),
        // "Whenever you cast an artifact spell, you may pay {1}. If you do, this creature
        // deals 1 damage to any target."
        ("Embersmith", |t, n| {
            cr!("118.12", "603.5");
            let c = t.battlefield(P0, n);
            let b = board(t);
            t.answer_targets(P0, &[obj(b.theirs)]);
            assert_eq!(casts(t, P0, "Bonesplitter", &[]), 1);
            b.any_target(t);
            let w = t.lands(P0, "Wastes", 2);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!(damage(t, b.theirs), 1);
            assert_eq!(noncombat_by(t, c, obj(b.theirs)), 1);
            assert_eq!(w.iter().filter(|l| tapped(t, **l)).count(), 1, "{{1}} paid");
            // Declined though it could be paid.
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, false);
            assert_eq!(
                casts(t, P0, "Memnite", &[]),
                1,
                "an artifact creature spell"
            );
            t.resolve_all();
            assert_eq!(yes_asked(t, P0), 2);
            assert_eq!(t.life(P1), 20);
            assert_eq!(w.iter().filter(|l| tapped(t, **l)).count(), 1);
            // It can't be paid.
            for l in &w {
                t.g.tap(*l);
            }
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[pl(P1)]);
            assert_eq!(casts(t, P0, "Ornithopter", &[]), 1);
            t.resolve_all();
            t.clear_answers();
            assert_eq!(t.life(P1), 20, "not paid");
            assert_eq!(casts(t, P0, "Grizzly Bears", &[]), 0, "not an artifact");
            t.resolve_all();
            jump(t, P1);
            assert_eq!(casts(t, P1, "Memnite", &[]), 0, "an opponent's");
        }),
        // "Opus — Whenever you cast an instant or sorcery spell, this creature deals 1 damage
        // to each opponent. If five or more mana was spent to cast that spell, this creature
        // deals 3 damage to each opponent instead."
        ("Thunderdrum Soloist", |t, n| {
            cr!("608.2c", "601.2h");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P1, "Ancient Brontodon");
            // Blaze: {X}{R}.
            let blaze = |t: &mut TestGame, x: i64| {
                let s = pay(t, P0, "Blaze");
                t.lands(P0, "Wastes", x as usize);
                t.answer_targets(P0, &[obj(b)]);
                t.cast(P0, s).x(x).go();
                t.settle();
                assert_eq!(t.stack_len(), 2);
            };
            blaze(t, 3);
            t.resolve();
            assert_eq!(lives(t), [20, 19, 19], "four mana was spent");
            t.resolve_all();
            blaze(t, 4);
            t.resolve();
            assert_eq!(lives(t), [20, 16, 16], "five mana: 3 instead of 1");
            assert_eq!(noncombat_by(t, c, pl(P1)), 4, "the Soloist's damage");
            t.resolve_all();
            // An instant.
            assert_eq!(casts(t, P0, "Reach Through Mists", &[]), 1);
            t.resolve_all();
            assert_eq!(lives(t), [20, 15, 15]);
            // The mana spent, not the mana value: Tidings ({3}{U}{U}) for {2}{U}{U}, and
            // Firebolt ({R}) for its flashback cost {4}{R}.
            let g = t.battlefield(P0, "Goblin Electromancer");
            let s = t.hand(P0, "Tidings");
            t.lands(P0, "Island", 4);
            t.cast(P0, s).go();
            t.resolve_all();
            assert_eq!(lives(t), [20, 14, 14], "four mana was spent");
            exile_it(t, g);
            let s = t.graveyard(P0, "Firebolt");
            t.lands(P0, "Mountain", 5);
            t.answer_targets(P0, &[obj(b)]);
            t.cast(P0, s).method(CastMethod::Keyword(K::Flashback)).go();
            t.resolve_all();
            assert_eq!(lives(t), [20, 11, 11], "five mana was spent");
            assert_eq!(casts(t, P0, "Lathnu Sailback", &[]), 0, "a creature spell");
            t.resolve_all();
            // The spell is countered: the ability resolves (first) anyway.
            ruling!(
                "Thunderdrum Soloist",
                "It resolves even if that spell is countered or otherwise leaves the stack."
            );
            blaze(t, 5);
            let spell = t.g.stack[0];
            let k = pay(t, P1, "Counterspell");
            t.cast(P1, k).target(obj(spell)).go();
            t.settle();
            assert_eq!(t.stack_len(), 3, "an opponent's instant doesn't trigger it");
            t.resolve();
            assert_eq!(t.stack_len(), 1, "Blaze was countered");
            t.resolve_all();
            assert_eq!(lives(t), [20, 8, 8], "six mana was spent: five or more");
        }),
    ]);
}

#[test]
fn damage_when_you_draw_discard_gain_life_or_sacrifice() {
    cr!("603.2", "120.3", "115.1");
    cases(&[
        // "Whenever you discard a card, this enchantment deals 1 damage to any target and you
        // gain 1 life."
        ("Feast of Sanity", |t, n| {
            cr!("603.2c", "701.9a", "608.2b");
            let e = t.battlefield(P0, n);
            let b = board(t);
            let hand = [t.hand(P0, "Memnite"), t.hand(P0, "Forest")];
            t.answer_targets(P0, &[obj(b.theirs)]);
            t.g.discard(P0, hand[0], None);
            t.settle();
            b.any_target(t);
            t.resolve_all();
            assert_eq!(damage(t, b.theirs), 1);
            assert_eq!(noncombat_by(t, e, obj(b.theirs)), 1);
            assert_eq!(lives(t), [21, 20]);
            // An opponent discards; a card is put into the graveyard some other way.
            let theirs = t.hand(P1, "Memnite");
            t.g.discard(P1, theirs, None);
            t.g.mill(P0, 1);
            t.settle();
            assert_eq!(t.stack_len(), 0, "you; discard");
            // Two cards at once: once for each.
            let other = t.hand(P0, "Island");
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.g.discard_together(&[(P0, hand[1]), (P0, other)], None);
            t.settle();
            assert_eq!(t.stack_len(), 2);
            t.resolve_all();
            assert_eq!(lives(t), [23, 18]);
            // The target is gone: the ability doesn't resolve, so no life either.
            let last = t.hand(P0, "Swamp");
            t.answer_targets(P0, &[obj(b.walker)]);
            t.g.discard(P0, last, None);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            exile_it(t, b.walker);
            t.resolve_all();
            assert_eq!(lives(t), [23, 18]);
        }),
        // "Whenever you draw a card, if you control another Hero, Human Torch deals 1 damage
        // to target opponent."
        ("Human Torch, Johnny Storm", |t, n| {
            cr!("603.4", "121.2");
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Amateur Hero");
            t.g.draw_cards(P0, 1);
            t.settle();
            assert_eq!(
                t.stack_len(),
                0,
                "he's a Hero himself, the other isn't yours"
            );
            let h = t.battlefield(P0, "Amateur Hero");
            t.answer_targets(P0, &[pl(P2)]);
            t.answer_targets(P0, &[pl(P1)]);
            t.g.draw_cards(P0, 2);
            t.settle();
            assert_eq!(t.stack_len(), 2, "once for each card");
            for o in target_choices(t, P0) {
                assert_eq!(o, [pl(P1), pl(P2)], "target opponent");
            }
            assert_eq!(target_bounds(t), (1, 1));
            t.resolve_all();
            assert_eq!(lives(t), [20, 19, 19]);
            assert_eq!(noncombat_by(t, c, pl(P1)), 1);
            t.g.draw_cards(P1, 1);
            t.settle();
            assert_eq!(t.stack_len(), 0, "an opponent draws");
            // The other Hero is gone as it resolves.
            t.g.draw_cards(P0, 1);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            exile_it(t, h);
            t.resolve_all();
            assert_eq!(lives(t), [20, 19, 19]);
        }),
        // "Whenever you gain life, you may pay {2}. If you do, this enchantment deals 2
        // damage to any target."
        ("Searing Meditation", |t, n| {
            cr!("119.9", "118.12", "603.5");
            ruling!(
                "Searing Meditation",
                "It triggers just once for each life-gaining event"
            );
            let e = t.battlefield(P0, n);
            let b = board(t);
            let w = t.lands(P0, "Wastes", 5);
            let paid = |t: &TestGame| w.iter().filter(|l| tapped(t, **l)).count();
            t.answer_targets(P0, &[obj(b.theirs)]);
            t.g.gain_life(P0, 15);
            t.settle();
            assert_eq!(t.stack_len(), 1, "15 life, one event");
            b.any_target(t);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!((damage(t, b.theirs), paid(t)), (2, 2));
            assert_eq!(noncombat_by(t, e, obj(b.theirs)), 2);
            // Declined, with {3} available.
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, false);
            t.g.gain_life(P0, 1);
            t.resolve_all();
            assert_eq!((yes_asked(t, P0), paid(t), t.life(P1)), (2, 2, 20));
            // One mana isn't enough.
            t.g.tap(w[3]);
            t.g.tap(w[4]);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            t.g.gain_life(P0, 1);
            t.resolve_all();
            t.clear_answers();
            assert_eq!(t.life(P1), 20);
            t.g.gain_life(P1, 1);
            t.settle();
            assert_eq!(t.stack_len(), 0, "an opponent gains life");
        }),
        // "Cumulative upkeep—Flip a coin. Whenever you win a coin flip, this creature deals 1
        // damage to any target. Whenever you lose a coin flip, this creature deals 1 damage
        // to any target of an opponent's choice."
        ("Karplusan Minotaur", |t, n| {
            cr!("705.2", "702.24a", "603.3d");
            ruling!(
                "Karplusan Minotaur",
                "Each time you’re right, the Minotaur’s second ability triggers. Each time you’re wrong, the Minotaur’s third ability triggers."
            );
            let c = t.battlefield(P0, n);
            t.g.add_counters(obj(c), "age", 2, None);
            let b = board(t);
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::Upkeep);
            // Three age counters: P0 calls heads each time; heads, tails, tails.
            t.answer_yes(P0, true);
            for _ in 0..3 {
                t.answer(P0, DecisionKind::Option, Answer::Index(0));
            }
            t.g.dice.loaded_coins.extend([true, false, false]);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_targets(P1, &[obj(b.mine)]);
            t.answer_targets(P1, &[pl(P0)]);
            t.resolve();
            t.settle();
            assert_eq!(t.stack_len(), 3, "one win, two losses, after all the flips");
            assert_eq!((aims(t, P0), aims(t, P1)), (1, 2), "the opponent's choice");
            b.any_target_for(t, P1);
            assert!(
                t.g.stack.iter().all(|a| t.g.obj(*a).controller == P0),
                "your abilities all the same"
            );
            t.resolve_all();
            assert_eq!(lives(t), [19, 19]);
            assert_eq!(damage(t, b.mine), 1);
            assert_eq!(noncombat_by(t, c, obj(b.mine)), 1);
            assert!(t.on_battlefield(c));
            // An opponent loses a flip: they lost it, you didn't.
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            jump(&mut t, P1);
            let s = pay(&mut t, P1, "Stitch in Time");
            t.answer(P1, DecisionKind::Option, Answer::Index(0));
            t.g.dice.loaded_coins.push_back(false);
            t.cast(P1, s).go();
            t.resolve();
            let lost = t.g.turn_events.iter().chain(t.g.events.iter()).any(
                |e| matches!(e, Event::CoinFlipped { player, lost: true, .. } if *player == P1),
            );
            assert!(lost, "P1 lost the flip");
            assert_eq!(waiting(&t), 0);
        }),
        // "When this creature enters, create a Lander token. Whenever you sacrifice an
        // artifact, this creature deals 2 damage to target opponent."
        ("Biotech Specialist", |t, n| {
            cr!("701.21a", "603.10a");
            *t = TestGame::new(3);
            let c = etb(t, P0, n);
            let l = all_tokens(t, P0);
            assert_eq!(l.len(), 1);
            is_tok(t, P0, l[0], "Lander artifact +1");
            t.answer_targets(P0, &[pl(P2)]);
            lander(t, l[0]);
            let o = target_choices(t, P0).pop().unwrap();
            assert_eq!(o, [pl(P1), pl(P2)], "target opponent");
            assert_eq!(target_bounds(t), (1, 1));
            assert_eq!(lives(t), [20, 20, 18]);
            assert_eq!(noncombat_by(t, c, pl(P2)), 2);
            // Not an artifact; destroyed, not sacrificed; an opponent sacrifices.
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.g.sacrifice(bears, P0);
            let ring = t.battlefield(P0, "Sol Ring");
            t.g.destroy(ring, None);
            let theirs = t.battlefield(P1, "Sol Ring");
            t.g.sacrifice(theirs, P1);
            t.settle();
            assert_eq!(t.stack_len(), 0);
            assert!([bears, ring, theirs].iter().all(|x| !t.on_battlefield(*x)));
        }),
    ]);
}
