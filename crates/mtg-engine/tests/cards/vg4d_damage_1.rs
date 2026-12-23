//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger at the beginning
//! of a step (or phase) and are about damage, each alone keeping a round-trip card from
//! being verified. Each case checks the exact damage and every rider, the steps of the
//! players the ability isn't about, and a near miss for each condition and restriction.

use super::vg4d_common::*;

#[test]
fn damage_at_each_players_upkeep() {
    cr!("503.1a", "603.2b", "603.4", "120.3a", "205.4c", "305.6");
    cases(&[
        // "Delirium — At the beginning of each opponent's upkeep, if there are four or more
        // card types among cards in your graveyard, this creature deals 1 damage to that
        // player."
        ("Gibbering Fiend", |t, n| {
            ruling!(
                "Gibbering Fiend",
                "the types of its back face won't be counted for delirium"
            );
            ruling!("Gibbering Fiend", "The number of card types is checked again as the trigger resolves, and if it has become too low somehow, the ability does nothing.");
            ruling!(
                "Gibbering Fiend",
                "The number of card types matters, not the number of cards."
            );
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            // Three card types among four cards: a battle (its back face is a creature), two
            // instants and a sorcery. The opponents' cards don't count.
            t.graveyard(P0, "Invasion of Zendikar");
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P0, "Shock");
            t.graveyard(P0, "Volcanic Hammer");
            for c in ["Forest", "Memnite", "Glorious Anthem", "Ajani Goldmane"] {
                t.graveyard(P1, c);
            }
            trigger_at(t, P1, Step::Upkeep, 0);
            // An artifact creature card makes five types among five cards.
            let m = t.graveyard(P0, "Memnite");
            trigger_at(t, P2, Step::Upkeep, 1);
            t.resolve_all();
            assert_eq!(lives(t), [20, 20, 19], "that player only");
            trigger_at(t, P0, Step::Upkeep, 0);
            // It triggers, and there are only three card types when it resolves.
            trigger_at(t, P1, Step::Upkeep, 1);
            t.g.move_object(m, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(lives(t), [20, 20, 19], "delirium was lost");
            // Exactly four card types.
            t.graveyard(P0, "Glorious Anthem");
            at(t, P2, Step::Upkeep);
            assert_eq!(lives(t), [20, 20, 18]);
        }),
        // "Domain — At the beginning of each player's upkeep, that player gains 1 life for
        // each basic land type among lands they control. Then this enchantment deals 3
        // damage to that player."
        ("Collapsing Borders", |t, n| {
            ruling!(
                "Collapsing Borders",
                "not how many lands you control or how many of any type"
            );
            ruling!("Collapsing Borders", "Land types other than basic land types (such as Desert) don't contribute to domain abilities.");
            t.battlefield(P0, n);
            // Islands and a Forest: two basic land types among four lands.
            for l in ["Island", "Island", "Tropical Island", "Desert"] {
                t.battlefield(P1, l);
            }
            at(t, P1, Step::Upkeep);
            assert_eq!(lives(t), [20, 19], "gained 2, was dealt 3");
            let order = t.g.turn_events.iter().filter_map(|e| match e {
                Event::LifeGained { player, amount } => Some((pl(*player), *amount)),
                Event::Damage { target, amount, .. } => Some((*target, *amount)),
                _ => None,
            });
            assert_eq!(
                order.collect::<Vec<_>>(),
                [(pl(P1), 2), (pl(P1), 3)],
                "the life is gained first"
            );
            t.battlefield(P0, "Plains");
            at(t, P0, Step::Upkeep);
            assert_eq!(lives(t), [18, 19], "gained 1, was dealt 3");
        }),
        // "At the beginning of each player's upkeep, this enchantment deals damage to that
        // player equal to the number of artifacts they control."
        ("Ancient Runes", |t, n| {
            t.battlefield(P0, n);
            for a in ["Sol Ring", "Memnite", "Bonesplitter", "Grizzly Bears"] {
                t.battlefield(P1, a);
            }
            t.battlefield(P0, "Sol Ring");
            at(t, P1, Step::Upkeep);
            assert_eq!(lives(t), [20, 17], "their three artifacts");
            at(t, P0, Step::Upkeep);
            assert_eq!(lives(t), [19, 17], "your one artifact");
        }),
        // "At the beginning of each player's upkeep, this enchantment deals damage to that
        // player equal to the number of nonbasic lands they control."
        ("Primal Order", |t, n| {
            t.battlefield(P0, n);
            for l in [
                "Tropical Island",
                "Desert",
                "Forest",
                "Snow-Covered Forest",
                "Sol Ring",
            ] {
                t.battlefield(P1, l);
            }
            t.battlefield(P0, "Mutavault");
            at(t, P1, Step::Upkeep);
            assert_eq!(lives(t), [20, 18], "not the basic lands (one is snow)");
            at(t, P0, Step::Upkeep);
            assert_eq!(lives(t), [19, 18]);
        }),
        // "Cumulative upkeep {2}"
        // "At the beginning of each player's upkeep, this enchantment deals damage to that
        // player equal to the number of snow lands they control."
        ("Cold Snap", |t, n| {
            let cs = t.battlefield(P0, n);
            for l in [
                "Snow-Covered Island",
                "Snow-Covered Forest",
                "Forest",
                "Boreal Druid",
            ] {
                t.battlefield(P1, l);
            }
            t.battlefield(P0, "Snow-Covered Island");
            at(t, P1, Step::Upkeep);
            assert_eq!(
                lives(t),
                [20, 18],
                "snow lands: not Boreal Druid, not Forest"
            );
            t.lands(P0, "Wastes", 2);
            t.answer_yes(P0, true);
            at(t, P0, Step::Upkeep);
            assert_eq!(lives(t), [19, 18]);
            assert!(t.on_battlefield(cs), "the cumulative upkeep was paid");
            assert_eq!(t.counters(cs, "age"), 1);
        }),
        // "Enchant creature"
        // "At the beginning of the upkeep of enchanted creature's controller, that player may
        // pay {3}. If they don't, this Aura deals 2 damage to that player and you tap that
        // creature."
        ("Mind Whip", |t, n| {
            cr!("118.12");
            let b = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(b)]);
            t.lands(P1, "Wastes", 3);
            t.answer_yes(P1, true);
            at(t, P1, Step::Upkeep);
            assert_eq!(untapped(t, P1, "Wastes"), 0, "paid {{3}}");
            assert_eq!(lives(t), [20, 20]);
            assert!(!tapped(t, b));
            t.lands(P0, "Wastes", 3);
            trigger_at(t, P0, Step::Upkeep, 0);
            t.answer_yes(P1, false);
            at(t, P1, Step::Upkeep);
            assert_eq!(asked_yes(t, P1), 2, "that player chooses");
            assert_eq!(untapped(t, P1, "Wastes"), 3, "declined, able to pay");
            assert_eq!(lives(t), [20, 18]);
            assert!(tapped(t, b) && !tapped(t, other));
            // On your own creature: in your upkeep, and you're the one who may pay.
            next_main(t, P0);
            let mine = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(mine)]);
            let q = asked_yes(t, P0);
            t.answer_yes(P1, false);
            t.answer_yes(P0, false);
            at(t, P1, Step::Upkeep);
            at(t, P0, Step::Upkeep);
            assert_eq!((asked_yes(t, P0), asked_yes(t, P1)), (q + 1, 3));
            assert_eq!(lives(t), [18, 16]);
            assert!(tapped(t, mine));
        }),
    ]);
}

#[test]
fn damage_at_each_players_end_step() {
    cr!("513.1a", "603.2b", "603.4", "120.3a", "608.2h");
    cases(&[
        // "At the beginning of each player's end step, if that player has 5 or less life,
        // this artifact deals 2 damage to that player."
        ("Razor Pendulum", |t, n| {
            t.battlefield(P0, n);
            set_life(t, P0, 5);
            set_life(t, P1, 6);
            at(t, P0, Step::End);
            assert_eq!(lives(t), [3, 6]);
            trigger_at(t, P1, Step::End, 0);
            // It triggers at 5 life; it does nothing if that player has 6 as it resolves.
            set_life(t, P1, 5);
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            assert_eq!(lives(t), [1, 5], "that player only");
            trigger_at(t, P1, Step::End, 1);
            t.g.gain_life(P1, 1);
            t.resolve_all();
            assert_eq!(lives(t), [1, 6], "6 life as it resolves");
            // Less than 5 life: the damage is dealt to that player, not to you.
            set_life(t, P0, 9);
            set_life(t, P1, 4);
            next_main(t, P1);
            at(t, P1, Step::End);
            assert_eq!(lives(t), [9, 2]);
        }),
        // "At the beginning of each player's end step, tap all untapped Islands that player
        // controls and this enchantment deals X damage to the player, where X is the number
        // of Islands tapped this way."
        ("Monsoon", |t, n| {
            t.battlefield(P0, n);
            let i = t.battlefield(P1, "Island");
            let v = t.battlefield(P1, "Tropical Island");
            let was = t.battlefield(P1, "Island");
            let f = t.battlefield(P1, "Forest");
            let mine = t.lands(P0, "Island", 3);
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            assert!(mine.iter().all(|l| tapped(t, *l)));
            assert!(!tapped(t, i) && !tapped(t, was), "that player controls");
            assert_eq!(lives(t), [17, 20]);
            t.advance_to(P1, Step::PrecombatMain);
            t.g.tap(was);
            at(t, P1, Step::End);
            assert!(tapped(t, i) && tapped(t, v), "each Island, a nonbasic too");
            assert!(!tapped(t, f), "not an Island");
            assert_eq!(lives(t), [17, 18], "not the one already tapped");
            // All tapped already: X is 0. (P0's end step comes first.)
            t.advance_to(P1, Step::PrecombatMain);
            for l in [i, v, was] {
                t.g.tap(l);
            }
            trigger_at(t, P1, Step::End, 1);
            t.resolve_all();
            assert_eq!(lives(t), [14, 18], "no Island tapped this way");
        }),
        // "All creatures have haste."
        // "At the beginning of each player's end step, Kratos deals damage to that player
        // equal to the number of creatures that player controls that didn't attack this
        // turn."
        ("Kratos, God of War", |t, n| {
            let k = t.battlefield(P0, n);
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Llanowar Elves");
            let theirs: Vec<_> = (0..4).map(|_| t.battlefield(P1, "Grizzly Bears")).collect();
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Sol Ring");
            swing(t, P1, &[k]);
            assert_eq!(lives(t), [20, 16], "double strike");
            at(t, P0, Step::End);
            assert_eq!(lives(t), [18, 16], "your two creatures that didn't attack");
            // P1's turn: three attack, one that just entered (haste) among them.
            next_main(t, P1);
            let new = t.battlefield_sick(P1, "Grizzly Bears");
            swing(t, P0, &[theirs[0], theirs[1], new]);
            assert_eq!(lives(t), [12, 16]);
            at(t, P1, Step::End);
            assert_eq!(lives(t), [12, 14], "their two creatures that didn't attack");
            // Kratos attacked in an earlier turn, not this one.
            at(t, P0, Step::End);
            assert_eq!(lives(t), [9, 14]);
        }),
    ]);
}

#[test]
fn damage_at_your_draw_step_combat_and_second_main_phase() {
    cr!("603.2b", "120.3a", "120.3e", "603.5");
    cases(&[
        // "This artifact doesn't untap during your untap step."
        // "At the beginning of your upkeep, you may pay {4}. If you do, untap this artifact."
        // "At the beginning of your draw step, if this artifact is tapped, it deals 1 damage
        // to you."
        ("Mana Vault", |t, n| {
            cr!("603.4");
            let mv = t.battlefield(P0, n);
            t.g.tap(mv);
            trigger_at(t, P1, Step::Draw, 0);
            at(t, P0, Step::Draw);
            assert!(tapped(t, mv), "it didn't untap");
            assert_eq!(lives(t), [19, 20]);
            // Untapped in response: nothing.
            trigger_at(t, P1, Step::Draw, 0);
            trigger_at(t, P0, Step::Draw, 1);
            t.g.untap(mv);
            t.resolve_all();
            assert_eq!(lives(t), [19, 20], "untapped as it resolves");
            // Untapped with {4} in the upkeep: no trigger.
            t.g.tap(mv);
            t.lands(P0, "Wastes", 4);
            t.answer_yes(P0, true);
            at(t, P0, Step::Upkeep);
            assert!(!tapped(t, mv));
            assert_eq!(untapped(t, P0, "Wastes"), 0);
            trigger_at(t, P0, Step::Draw, 0);
            assert_eq!(lives(t), [19, 20]);
        }),
        // "At the beginning of your upkeep, sacrifice this creature unless you discard a
        // card."
        // "At the beginning of your draw step, you may have this creature deal 3 damage to
        // target creature."
        ("Razormane Masticore", |t, n| {
            let m = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Ancient Brontodon");
            let g = t.battlefield(P0, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            for _ in 0..5 {
                t.hand(P0, "Grizzly Bears");
            }
            trigger_at(t, P1, Step::Draw, 0);
            t.answer_yes(P0, true);
            at(t, P0, Step::Upkeep);
            assert!(t.on_battlefield(m), "discarded a card");
            assert_eq!(t.hand_size(P0), 4);
            t.answer_targets(P0, &[obj(w)]);
            t.answer_yes(P0, true);
            at(t, P0, Step::Draw);
            offers(
                t,
                &[obj(w), obj(g), obj(m)],
                &[obj(r), obj(pw), pl(P1), pl(P0)],
            );
            assert_eq!(damage(t, w), 3);
            // Declined.
            t.answer_yes(P0, true);
            at(t, P1, Step::Upkeep);
            at(t, P0, Step::Upkeep);
            let q = asked_yes(t, P0);
            t.answer_targets(P0, &[obj(w)]);
            t.answer_yes(P0, false);
            at(t, P0, Step::Draw);
            assert_eq!(asked_yes(t, P0), q + 1);
            assert_eq!(aimed(t), 2);
            assert_eq!(damage(t, w), 0, "declined");
        }),
        // "At the beginning of combat on your turn, you may discard a card. If you do, choose
        // a creature. Whenever that creature deals combat damage to a player this turn, you
        // draw two cards."
        ("Azra Oddsmaker", |t, n| {
            cr!("603.7a", "603.7b", "118.12", "608.2d");
            t.battlefield(P0, n);
            let ace = t.battlefield(P0, "Fencing Ace");
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P0, "Sol Ring");
            let dead = t.graveyard(P0, "Hill Giant");
            let c = t.hand(P0, "Forest");
            t.hand(P0, "Island");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(c)]);
            t.answer_choose(P0, &[obj(ace)]);
            at(t, P0, Step::BeginningOfCombat);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            assert_eq!(t.hand_size(P0), 1);
            among(
                t,
                &last_offered(t),
                &[obj(ace), obj(b), obj(w)],
                &[obj(r), obj(dead)],
            );
            let one = t.asked().into_iter().rev().find_map(|(_, d)| match d {
                Decision::ChooseEntities { min, max, .. } => Some((min, max)),
                _ => None,
            });
            assert_eq!(one, Some((1, 1)), "a creature");
            assert_eq!(aimed(t), 0, "chosen, not targeted");
            // The chosen double striker deals combat damage twice; the Bears' draws nothing.
            combat(t, &[(ace, pl(P1)), (b, pl(P1))], &[]);
            assert_eq!(lives(t), [20, 16]);
            assert_eq!(t.hand_size(P0), 5, "two cards, twice");
            assert_eq!(t.hand_size(P1), 0, "you draw");
            // Not in an opponent's combat; declined in the next one of yours.
            let q = asked_yes(t, P0);
            at(t, P1, Step::BeginningOfCombat);
            assert_eq!(asked_yes(t, P0), q, "combat on your turn");
            next_main(t, P0);
            let h = t.hand_size(P0);
            let chosen = entity_choices(t, P0).len();
            t.answer_yes(P0, false);
            combat(t, &[(ace, pl(P1))], &[]);
            assert_eq!(asked_yes(t, P0), q + 1);
            assert_eq!(entity_choices(t, P0).len(), chosen, "no creature is chosen");
            assert_eq!(lives(t), [20, 14]);
            assert_eq!(
                t.hand_size(P0),
                h,
                "declined; the first choice was for its turn"
            );
            // Combat damage to a creature, and noncombat damage, draw nothing.
            next_main(t, P0);
            let h = t.hand_size(P0);
            let d = hand_ids(t, P0)[0];
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(d)]);
            t.answer_choose(P0, &[obj(b)]);
            at(t, P0, Step::BeginningOfCombat);
            hits(t, b, pl(P1), 1);
            assert_eq!(t.hand_size(P0), h - 1, "noncombat damage");
            combat(t, &[(b, pl(P1))], &[(w, b)]);
            assert_eq!(t.hand_size(P0), h - 1, "blocked");
            combat_hits_you(t, b, 1);
            assert_eq!(t.hand_size(P0), h + 1, "a player: you too");
        }),
        // "At the beginning of your second main phase, you draw X cards and lose X life,
        // where X is the number of your opponents who were dealt combat damage by Estinien
        // Varlineau or a Dragon this turn."
        ("Estinien Varlineau", |t, n| {
            *t = TestGame::new(4);
            let e = t.battlefield(P0, n);
            let d = t.battlefield(P0, "Shivan Dragon");
            let b = t.battlefield(P0, "Grizzly Bears");
            // Estinien and a Dragon hit two opponents, the Bears a third; a Dragon's
            // noncombat damage doesn't count.
            combat(t, &[(e, pl(P1)), (d, pl(P2)), (b, pl(P3))], &[]);
            hits(t, d, pl(P3), 1);
            assert_eq!(lives(t), [20, 17, 15, 17]);
            at(t, P0, Step::PostcombatMain);
            assert_eq!(t.hand_size(P0), 2);
            assert_eq!(t.hand_size(P1), 0, "you draw");
            assert_eq!(lives(t), [18, 17, 15, 17]);
            // Not at another player's; not for an earlier turn's damage.
            trigger_at(t, P1, Step::PostcombatMain, 0);
            next_main(t, P0);
            let h = t.hand_size(P0);
            at(t, P0, Step::PostcombatMain);
            assert_eq!((t.hand_size(P0), t.life(P0)), (h, 18), "X is 0");
            // Both hit the same opponent: one opponent.
            next_main(t, P0);
            let h = t.hand_size(P0);
            swing(t, P1, &[e, d]);
            assert_eq!(t.life(P1), 9);
            at(t, P0, Step::PostcombatMain);
            assert_eq!((t.hand_size(P0), t.life(P0)), (h + 1, 17));
            // Combat damage to a creature, and to you: neither is an opponent.
            next_main(t, P0);
            let h = t.hand_size(P0);
            let s = t.battlefield(P2, "Giant Spider");
            combat(t, &[(e, pl(P1)), (d, pl(P2))], &[(s, d)]);
            combat_hits_you(t, d, 1);
            at(t, P0, Step::PostcombatMain);
            assert_eq!((t.hand_size(P0), t.life(P0)), (h + 1, 15));
            // A third main phase isn't your second one.
            cast_resolve(t, P0, "Relentless Assault", &[]);
            t.advance_to(P0, Step::BeginningOfCombat);
            trigger_at(t, P0, Step::PostcombatMain, 0);
        }),
    ]);
}

#[test]
fn damage_at_your_end_step() {
    cr!("513.1a", "603.2b", "120.3a");
    cases(&[
        // "At the beginning of your end step, if you control a creature with power 5 or
        // greater, you may have this creature deal 2 damage to target player or
        // planeswalker."
        ("Exuberant Firestoker", |t, n| {
            cr!("603.4", "603.5", "120.3c");
            ruling!("Exuberant Firestoker", "the ability will do nothing if you don’t control a creature with power 5 or greater by the time it resolves");
            ruling!("Exuberant Firestoker", "Power-boosting effects that last “until end of turn” will still be in effect when this kind of ability triggers and resolves.");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Air Elemental");
            // A 7/11 Vehicle that isn't crewed isn't a creature.
            t.battlefield(P0, "Consulate Dreadnought");
            t.battlefield(P1, "Craw Wurm");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            trigger_at(t, P0, Step::End, 0);
            trigger_at(t, P1, Step::End, 0);
            // A 5/5 until end of turn.
            next_main(t, P0);
            cast_resolve(t, P0, "Giant Growth", &[obj(b)]);
            t.answer_targets(P0, &[obj(pw)]);
            t.answer_yes(P0, true);
            at(t, P0, Step::End);
            offers(t, &[pl(P0), pl(P1), obj(pw)], &[obj(c), obj(b)]);
            assert_eq!(t.counters(pw, "loyalty"), 2);
            assert_eq!(lives(t), [20, 20]);
            // Not in an opponent's end step. (The Wurm's power is 6.)
            let d = t.battlefield(P0, "Craw Wurm");
            trigger_at(t, P1, Step::End, 0);
            // Declined.
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, false);
            let q = asked_yes(t, P0);
            at(t, P0, Step::End);
            assert_eq!(asked_yes(t, P0), q + 1);
            assert_eq!(lives(t), [20, 20], "declined");
            // The Wurm is gone as it resolves.
            at(t, P1, Step::Upkeep);
            t.answer_targets(P0, &[pl(P1)]);
            t.answer_yes(P0, true);
            trigger_at(t, P0, Step::End, 1);
            t.g.move_object(d, Zone::Exile, MoveCause::Effect, None);
            t.resolve_all();
            assert_eq!(lives(t), [20, 20], "no such creature as it resolves");
        }),
        // "At the beginning of your end step, if you've played a land or cast a spell this
        // turn from anywhere other than your hand, Spider-Man 2099 deals damage equal to his
        // power to any target."
        ("Spider-Man 2099", |t, n| {
            cr!("603.4", "115.4");
            const FLASHBACK: CastMethod = CastMethod::Keyword(K::Flashback);
            let s = t.battlefield(P0, n);
            let w = t.battlefield(P1, "Craw Wurm");
            let r = t.battlefield(P1, "Sol Ring");
            // A land and a spell from your hand.
            let f = t.hand(P0, "Forest");
            t.play_land(P0, f).expect("a land from hand");
            bolt(t, P0, pl(P1));
            trigger_at(t, P0, Step::End, 0);
            // An opponent casts a spell from their graveyard, in your turn.
            next_main(t, P0);
            let tt = t.graveyard(P1, "Think Twice");
            t.lands(P1, "Island", 3);
            t.cast(P1, tt).method(FLASHBACK).go();
            t.resolve_all();
            trigger_at(t, P0, Step::End, 0);
            // You cast one from yours, and he's 3/4.
            next_main(t, P0);
            let tt = t.graveyard(P0, "Think Twice");
            t.lands(P0, "Island", 3);
            t.cast(P0, tt).method(FLASHBACK).go();
            t.resolve_all();
            t.g.add_counters(obj(s), "+1/+1", 1, None);
            t.answer_targets(P0, &[obj(w)]);
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            offers(t, &[obj(w), obj(s), pl(P0), pl(P1)], &[obj(r)]);
            assert_eq!(damage(t, w), 3, "his power");
            // You cast one from yours in an opponent's turn: not at that turn's end step, and
            // it doesn't count any more in your next turn. A land from the graveyard does.
            next_main(t, P1);
            let tt = t.graveyard(P0, "Think Twice");
            t.lands(P0, "Island", 3);
            t.cast(P0, tt).method(FLASHBACK).go();
            t.resolve_all();
            trigger_at(t, P1, Step::End, 0);
            trigger_at(t, P0, Step::End, 0);
            next_main(t, P0);
            t.battlefield(P0, "Crucible of Worlds");
            let l = t.graveyard(P0, "Forest");
            t.play_land(P0, l).expect("a land from the graveyard");
            t.answer_targets(P0, &[pl(P1)]);
            at(t, P0, Step::End);
            assert_eq!(lives(t), [20, 14], "3 from the Bolt, then 3");
            // Both in one turn: once.
            next_main(t, P0);
            let l = t.graveyard(P0, "Forest");
            t.play_land(P0, l).expect("a land from the graveyard");
            let tt = t.graveyard(P0, "Think Twice");
            t.cast(P0, tt).method(FLASHBACK).go();
            t.resolve_all();
            t.answer_targets(P0, &[pl(P1)]);
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            assert_eq!(lives(t), [20, 11]);
        }),
        // "At the beginning of your end step, you may pay {1}. When you do, Go-Shintai of
        // Ancient Wars deals X damage to target player or planeswalker, where X is the
        // number of Shrines you control."
        ("Go-Shintai of Ancient Wars", |t, n| {
            cr!("603.12", "118.12");
            let c = t.battlefield(P0, n);
            t.battlefield(P0, "Honden of Seeing Winds");
            t.battlefield(P0, "Honden of Cleansing Fire");
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P1, "Honden of Seeing Winds");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            t.lands(P0, "Wastes", 1);
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[obj(pw)]);
            trigger_at(t, P0, Step::End, 1);
            assert_eq!(aimed(t), 0, "no target until {{1}} is paid");
            t.resolve();
            assert_eq!(untapped(t, P0, "Wastes"), 0);
            assert_eq!((aimed(t), t.stack_len()), (1, 1), "when you do");
            t.resolve_all();
            offers(t, &[obj(pw), pl(P0), pl(P1)], &[obj(c)]);
            assert_eq!(t.counters(pw, "loyalty"), 1, "three Shrines you control");
            trigger_at(t, P1, Step::End, 0);
            // Declined, able to pay.
            t.answer_yes(P0, false);
            at(t, P0, Step::End);
            assert_eq!(asked_yes(t, P0), 2);
            assert_eq!((aimed(t), untapped(t, P0, "Wastes")), (1, 1));
            assert_eq!(t.life(P1), 20);
        }),
        // "At the beginning of your end step, this Room deals 1 damage to each opponent."
        // (the right half; the left is "When you unlock this door, this Room deals 4 damage
        // to target creature an opponent controls.")
        ("Glassworks // Shattered Yard", |t, n| {
            cr!("709.5", "709.5d", "709.5e");
            ruling!("Glassworks // Shattered Yard", "If a Room enters from any zone other than the stack, it will enter with both halves locked.");
            ruling!(
                "Glassworks // Shattered Yard",
                "It doesn't use the stack and can't be responded to."
            );
            *t = TestGame::new(3);
            let room = etb(t, P0, n);
            assert!(t.obj_now(room).chars.name.is_empty(), "both doors locked");
            trigger_at(t, P0, Step::End, 0);
            next_main(t, P0);
            t.battlefield(P0, "Mountain");
            t.lands(P0, "Wastes", 4);
            t.g.turn.priority = Some(P0);
            let unlock = mtg_engine::rooms::unlock_actions(&t.g, P0)
                .into_iter()
                .find(|a| format!("{a:?}").contains("door:1"))
                .expect("the right door can be unlocked");
            t.g.perform_action(P0, unlock).expect("unlocking");
            assert_eq!(t.stack_len(), 0, "a special action; not the left door");
            assert_eq!(untapped(t, P0, "Wastes"), 0);
            assert_eq!(t.obj_now(room).chars.name.as_str(), "Shattered Yard");
            trigger_at(t, P0, Step::End, 1);
            t.resolve_all();
            assert_eq!(lives(t), [20, 19, 19]);
            trigger_at(t, P1, Step::End, 0);
            // Cast as Shattered Yard, it enters with that door unlocked.
            let mut t2 = TestGame::new(3);
            t2.battlefield(P0, "Mountain");
            t2.lands(P0, "Wastes", 4);
            let c = t2.hand(P0, n);
            t2.cast(P0, c).method(CastMethod::Half(1)).go();
            t2.resolve_all();
            at(&mut t2, P0, Step::End);
            assert_eq!(lives(&t2), [20, 19, 19]);
        }),
    ]);
}

#[test]
fn damage_at_your_upkeep() {
    cr!("503.1a", "603.2b", "120.3a");
    cases(&[
        // "At the beginning of your upkeep, for each player, this enchantment deals 1 damage
        // to that player unless they pay {B} or {3}."
        ("Lim-Dûl's Hex", |t, n| {
            cr!("118.12a", "118.3");
            *t = TestGame::new(4);
            t.battlefield(P0, n);
            t.battlefield(P0, "Swamp");
            t.battlefield(P1, "Swamp");
            t.lands(P2, "Wastes", 3);
            t.lands(P3, "Wastes", 2);
            trigger_at(t, P1, Step::Upkeep, 0);
            // P0 pays {B} and P2 {3}; P1 could pay {B} and won't; P3 has only {2}.
            t.answer_yes(P0, true);
            t.answer_yes(P1, false);
            t.answer_yes(P2, true);
            t.answer_yes(P3, true);
            at(t, P0, Step::Upkeep);
            assert_eq!(lives(t), [20, 19, 20, 19]);
            assert_eq!(untapped(t, P0, "Swamp"), 0, "paid {{B}}");
            assert_eq!(untapped(t, P1, "Swamp"), 1);
            assert_eq!(untapped(t, P2, "Wastes"), 0, "paid {{3}}");
            assert_eq!(untapped(t, P3, "Wastes"), 2);
            assert_eq!(asked_yes(t, P1), 1);
        }),
        // "When this enchantment enters, create a 2/2 black Zombie creature token."
        // "At the beginning of your upkeep, if there are no Zombies on the battlefield, this
        // enchantment deals 1 damage to you."
        ("Sarcomancy", |t, n| {
            cr!("603.4", "111.4");
            etb(t, P0, n);
            let z = assert_tokens(
                t,
                P0,
                1,
                "Zombie",
                Some((2, 2)),
                &[Color::Black],
                CardType::Creature,
            )[0];
            trigger_at(t, P0, Step::Upkeep, 0);
            kill(t, z);
            t.graveyard(P0, "Walking Corpse");
            trigger_at(t, P1, Step::Upkeep, 0);
            at(t, P0, Step::Upkeep);
            assert_eq!(
                lives(t),
                [19, 20],
                "a Zombie card isn't a Zombie on the battlefield"
            );
            // A Zombie enters in response.
            at(t, P1, Step::Upkeep);
            trigger_at(t, P0, Step::Upkeep, 1);
            t.battlefield(P1, "Walking Corpse");
            t.resolve_all();
            assert_eq!(lives(t), [19, 20], "a Zombie as it resolves");
            trigger_at(t, P1, Step::Upkeep, 0);
            trigger_at(t, P0, Step::Upkeep, 0);
        }),
        // "At the beginning of your upkeep, if your opponents control no creatures, this
        // creature deals 4 damage to you."
        ("Kezzerdrix", |t, n| {
            cr!("603.4");
            *t = TestGame::new(3);
            t.battlefield(P0, n);
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            trigger_at(t, P1, Step::Upkeep, 0);
            at(t, P0, Step::Upkeep);
            assert_eq!(lives(t), [16, 20, 20]);
            // One of the opponents gets a creature in response, and keeps it.
            at(t, P1, Step::Upkeep);
            trigger_at(t, P0, Step::Upkeep, 1);
            let b = t.battlefield(P2, "Grizzly Bears");
            t.resolve_all();
            assert_eq!(lives(t), [16, 20, 20]);
            at(t, P1, Step::Upkeep);
            trigger_at(t, P0, Step::Upkeep, 0);
            moves(t, b, Zone::Exile);
            t.battlefield(P1, "Grizzly Bears");
            at(t, P1, Step::Upkeep);
            trigger_at(t, P0, Step::Upkeep, 0);
        }),
        // "At the beginning of your upkeep, surveil 1. Then if there are seven or more cards
        // in your graveyard, sacrifice this artifact, it deals 2 damage to each opponent, and
        // you gain 2 life."
        ("Eye of Jace", |t, n| {
            cr!("701.25a", "701.21a", "608.2c");
            *t = TestGame::new(3);
            let eye = t.battlefield(P0, n);
            for _ in 0..6 {
                t.graveyard(P0, "Forest");
                t.graveyard(P1, "Forest");
                t.graveyard(P1, "Forest");
            }
            let c = t.library_top(P0, "Grizzly Bears");
            trigger_at(t, P1, Step::Upkeep, 0);
            // Six cards, and the card stays on top.
            t.answer(P0, DecisionKind::Surveil, Answer::Split(vec![c], vec![]));
            at(t, P0, Step::Upkeep);
            assert_eq!(surveils(t), [1]);
            let others = t.asked().into_iter().filter(|(p, _)| *p != P0);
            let asked = others.filter(|(_, d)| matches!(d, Decision::Surveil { .. }));
            assert_eq!(asked.count(), 0, "you surveil");
            assert!(t.on_battlefield(eye));
            assert_eq!(lives(t), [20, 20, 20]);
            assert_eq!(t.zone(c), Zone::Library(P0));
            // The surveiled card is the seventh.
            at(t, P1, Step::Upkeep);
            let c = t.library_top(P0, "Grizzly Bears");
            t.answer(P0, DecisionKind::Surveil, Answer::Split(vec![], vec![c]));
            at(t, P0, Step::Upkeep);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            assert_eq!(t.zone(eye), Zone::Graveyard(P0), "sacrificed");
            assert_eq!(lives(t), [22, 18, 18]);
            // More than seven.
            let eye = t.battlefield(P0, n);
            assert_eq!(t.graveyard_size(P0), 8);
            at(t, P1, Step::Upkeep);
            at(t, P0, Step::Upkeep);
            assert_eq!(t.zone(eye), Zone::Graveyard(P0));
            assert_eq!(lives(t), [24, 16, 16]);
        }),
        // "At the beginning of your upkeep, this creature deals 1 damage to each opponent.
        // You gain life equal to the damage dealt this way."
        ("Creeping Bloodsucker", |t, n| {
            cr!("119.3");
            *t = TestGame::new(4);
            t.battlefield(P0, n);
            trigger_at(t, P1, Step::Upkeep, 0);
            at(t, P0, Step::Upkeep);
            assert_eq!(lives(t), [23, 19, 19, 19]);
            // Prevented damage isn't dealt.
            at(t, P1, Step::Upkeep);
            trigger_at(t, P0, Step::Upkeep, 1);
            t.g.turn.priority = Some(P2);
            cast_resolve_top(t, P2, "Bandage", pl(P2));
            t.resolve_all();
            assert_eq!(lives(t), [25, 18, 19, 18], "2 damage was dealt this way");
        }),
        // "When this enchantment enters, your life total becomes 15."
        // "At the beginning of your upkeep, this enchantment deals 15 damage to target
        // creature an opponent controls and that creature deals damage equal to its power to
        // you."
        ("Form of the Dinosaur", |t, n| {
            cr!("119.5", "120.3e", "608.2b");
            ruling!("Form of the Dinosaur", "if your life total is 4 when Form of the Dinosaur’s first ability resolves, it will cause you to gain 11 life");
            ruling!(
                "Form of the Dinosaur",
                "if your life total is 40 when it resolves, it will cause you to lose 25 life"
            );
            ruling!("Form of the Dinosaur", "If that creature leaves the battlefield after it becomes the target of Form of the Dinosaur’s ability but before it resolves, you won’t be dealt damage.");
            *t = TestGame::new(3);
            set_life(t, P0, 4);
            let f = etb(t, P0, n);
            assert_eq!(lives(t), [15, 20, 20]);
            moves(t, f, Zone::Hand(P0));
            set_life(t, P0, 40);
            etb(t, P0, n);
            assert_eq!(lives(t), [15, 20, 20]);
            trigger_at(t, P0, Step::Upkeep, 0);
            // A 3/16 survives the 15 damage.
            let tree = t.battlefield(P1, "Tree of Redemption");
            t.g.add_counters(obj(tree), "+1/+1", 3, None);
            let g = t.battlefield(P2, "Hill Giant");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P1, "Sol Ring");
            trigger_at(t, P1, Step::Upkeep, 0);
            t.answer_targets(P0, &[obj(tree)]);
            at(t, P0, Step::Upkeep);
            offers(t, &[obj(tree), obj(g)], &[obj(mine), obj(r), pl(P1)]);
            assert_eq!(damage(t, tree), 15);
            assert_eq!(lives(t), [12, 20, 20], "its power, 3");
            // The target leaves first.
            at(t, P1, Step::Upkeep);
            t.answer_targets(P0, &[obj(g)]);
            trigger_at(t, P0, Step::Upkeep, 1);
            moves(t, g, Zone::Hand(P2));
            assert_eq!(lives(t), [12, 20, 20]);
            assert_eq!(damage(t, tree), 0);
        }),
        // "When this Aura enters, it deals 2 damage to enchanted creature."
        // "At the beginning of your upkeep, this Aura deals 4 damage to enchanted creature."
        ("Fatal Attraction", |t, n| {
            cr!("120.3e", "303.4");
            let w = t.battlefield(P1, "Ancient Brontodon");
            let other = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert_eq!(damage(t, w), 2);
            trigger_at(t, P1, Step::Upkeep, 0);
            assert_eq!(damage(t, w), 0);
            at(t, P0, Step::Upkeep);
            assert_eq!((damage(t, w), damage(t, other)), (4, 0));
            assert_eq!(lives(t), [20, 20]);
        }),
        // "At the beginning of your upkeep, this creature deals 8 damage to you unless you
        // pay {G}{G}{G}{G}."
        ("Force of Nature", |t, n| {
            cr!("118.12a", "118.3");
            t.battlefield(P0, n);
            t.lands(P0, "Forest", 3);
            t.lands(P0, "Wastes", 2);
            trigger_at(t, P1, Step::Upkeep, 0);
            t.answer_yes(P0, true);
            at(t, P0, Step::Upkeep);
            assert_eq!(
                lives(t),
                [12, 20],
                "three Forests can't pay {{G}}{{G}}{{G}}{{G}}"
            );
            assert_eq!(untapped(t, P0, "Forest"), 3);
            t.clear_answers();
            t.lands(P0, "Forest", 1);
            t.answer_yes(P0, true);
            at(t, P1, Step::Upkeep);
            at(t, P0, Step::Upkeep);
            assert_eq!(lives(t), [12, 20], "paid");
            assert_eq!(
                (untapped(t, P0, "Forest"), untapped(t, P0, "Wastes")),
                (0, 2)
            );
            t.answer_yes(P0, false);
            at(t, P1, Step::Upkeep);
            at(t, P0, Step::Upkeep);
            assert_eq!(lives(t), [4, 20], "able to pay, declined");
            assert_eq!(untapped(t, P0, "Forest"), 4);
        }),
        // "At the beginning of your upkeep, Honden of Infinite Rage deals damage to any target
        // equal to the number of Shrines you control."
        ("Honden of Infinite Rage", |t, n| {
            cr!("115.4", "120.3e", "120.3h");
            t.battlefield(P0, n);
            t.battlefield(P0, "Go-Shintai of Ancient Wars");
            t.battlefield(P0, "Go-Shintai of Lost Wisdom");
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Honden of Seeing Winds");
            let w = t.battlefield(P1, "Craw Wurm");
            let b = t.battlefield(P0, "Grizzly Bears");
            let pw = t.battlefield(P1, "Ajani Goldmane");
            let siege = t.battlefield(P0, "Invasion of Tarkir");
            trigger_at(t, P1, Step::Upkeep, 1); // P1's own Honden
            t.resolve_all();
            assert_eq!(aimed(t), 0);
            t.answer_targets(P0, &[obj(w)]);
            at(t, P0, Step::Upkeep);
            offers(
                t,
                &[obj(w), obj(b), obj(pw), obj(siege), pl(P0), pl(P1)],
                &[obj(theirs)],
            );
            assert_eq!(damage(t, w), 3, "three Shrines you control");
            t.answer_targets(P0, &[obj(siege)]);
            at(t, P1, Step::Upkeep);
            at(t, P0, Step::Upkeep);
            assert_eq!(t.counters(siege, "defense"), 2, "5 defense counters less 3");
        }),
    ]);
}

#[test]
fn damage_at_a_sagas_chapters() {
    cr!("715.2b", "715.3c", "120.3a", "702.15b");
    cases(&[
        // Joshua: "{3}{R}{W}, {T}: Exile Joshua, then return it to the battlefield transformed
        // under its owner's control. Activate only as a sorcery."
        // Phoenix: "I, II — Rising Flames — Phoenix deals 2 damage to each opponent.
        // III — Flames of Rebirth — Return any number of target creature cards with total
        // mana value 6 or less from your graveyard to the battlefield. Exile Phoenix, then
        // return it to the battlefield (front face up)." / "Flying, lifelink"
        (
            "Joshua, Phoenix's Dominant // Phoenix, Warden of Fire",
            |t, n| {
                *t = TestGame::new(3);
                let j = t.battlefield(P0, n);
                t.battlefield(P0, "Mountain");
                t.battlefield(P0, "Plains");
                t.lands(P0, "Wastes", 3);
                act(t, P0, j, "transformed", &[]).expect("Joshua's ability");
                t.resolve();
                let p = t.g.current(j);
                assert_eq!(t.obj(p).chars.name.as_str(), "Phoenix, Warden of Fire");
                assert_eq!(t.counters(p, "lore"), 1);
                assert_eq!(t.stack_len(), 1, "chapter I");
                t.resolve_all();
                assert_eq!(lives(t), [24, 18, 18], "2 to each opponent, with lifelink");
                // Nothing in the opponents' turns; chapter II in your next main phase.
                trigger_at(t, P1, Step::PrecombatMain, 0);
                trigger_at(t, P2, Step::PrecombatMain, 0);
                t.advance_to(P0, Step::PrecombatMain);
                t.settle();
                assert_eq!((t.counters(p, "lore"), t.stack_len()), (2, 1), "chapter II");
                t.resolve_all();
                assert_eq!(lives(t), [28, 16, 16]);
                // Chapter III deals no damage; Joshua is back.
                next_main(t, P0);
                assert_eq!(lives(t), [28, 16, 16]);
                assert_eq!(count_named(t, P0, "Joshua, Phoenix's Dominant"), 1);
            },
        ),
    ]);
}
