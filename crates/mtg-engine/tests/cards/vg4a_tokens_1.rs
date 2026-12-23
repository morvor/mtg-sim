//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that create tokens at
//! the beginning of a phase or step — combat, end steps, upkeeps, main phases. Each case
//! provokes its trigger, checks the tokens exactly (`vg4a_common::is_tok`) and uses their
//! abilities, and provokes a near miss for every qualifier of the trigger.

use super::vg4a_common::*;
use mtg_engine::*;

const COMBAT: Step = Step::BeginningOfCombat;

/// Moves to the end of the current turn's combat without declaring any attack: only creatures
/// that must attack do.
fn no_declared_attack(t: &mut TestGame) {
    let ap = t.g.turn.active;
    t.advance_to(ap, Step::EndOfCombat);
    t.resolve_all();
}

#[test]
fn tokens_at_the_beginning_of_combat() {
    cr!("603.2b", "111.1", "111.3", "111.4");
    cases(&[
        // "At the beginning of combat on your turn, create a 1/1 colorless Thopter artifact
        // creature token with flying. It gains haste until end of turn. Sacrifice it at the
        // beginning of your next end step."
        ("Harried Dronesmith", |t, n| {
            t.battlefield(P0, n);
            at(t, P1, COMBAT);
            // P0's own first combat came before: that Thopter is gone, sacrificed at the
            // beginning of that turn's end step.
            no_tokens(
                t,
                "not on an opponent's turn, and the first one was sacrificed",
            );
            at(t, P0, COMBAT);
            let x = made1(t, P0, "1/1 Thopter artifact creature with flying, haste");
            attack_p1(t, &[x]);
            assert_eq!(t.life(P1), 19, "it has haste");
            p0_end(t);
            assert_eq!(left_to(t, x), Some(Zone::Graveyard(P0)), "sacrificed");
            no_tokens(t, "your next end step");
            // An opponent who has gained control of it keeps it (CR 701.21a).
            cr!("701.21a");
            at(t, P0, COMBAT);
            let x = made1(t, P0, "1/1 Thopter artifact creature with flying, haste");
            let c = t.battlefield(P1, "Control Magic");
            assert!(t.g.attach(c, obj(x)));
            at(t, P0, Step::End);
            assert_eq!((t.on_battlefield(x), t.obj_now(x).controller), (true, P1));
            // The turn ends during combat (no end step): the haste is over next turn, and
            // the token stays through the opponent's end step, until P0's next one.
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            let s = t.battlefield(P0, "Sundial of the Infinite");
            t.lands(P0, "Wastes", 1);
            at(&mut t, P0, COMBAT);
            let x = made1(&t, P0, "1/1 Thopter artifact creature with flying, haste");
            act(&mut t, P0, s, "end the turn", &[]).expect("end the turn");
            t.resolve_all();
            at(&mut t, P1, Step::End);
            made1(&t, P0, "1/1 Thopter artifact creature with flying");
            at(&mut t, P0, Step::Upkeep);
            assert!(t.on_battlefield(x));
            at(&mut t, P0, Step::PostcombatMain);
            assert_eq!((t.on_battlefield(x), ntok(&t, P0)), (true, 2));
            at(&mut t, P0, Step::End);
            assert!(!t.on_battlefield(x), "P0's next end step");
        }),
        // "Creatures you control get +X/+X, where X is the number of creatures that entered
        // the battlefield under your control this turn. At the beginning of combat on your
        // turn, create a 1/1 green and white Kithkin creature token."
        ("Kinbinding", |t, n| {
            t.battlefield(P0, n);
            at(t, P0, COMBAT);
            made1(t, P0, "2/2 green and white Kithkin creature");
            at(t, P1, COMBAT);
            made1(t, P0, "1/1 green and white Kithkin creature");
            assert_eq!(ntok(t, P1), 0);
            at(t, P0, COMBAT);
            made(t, P0, 2, "2/2 green and white Kithkin creature");
        }),
        // "At the beginning of combat on your turn, create a 1/1 red Alien creature token
        // with haste and 'This token attacks each combat if able.' Put a +1/+1 counter on it
        // for each invasion counter on this enchantment, then put an invasion counter on this
        // enchantment."
        ("Alien Invasion", |t, n| {
            cr!("508.1d", "608.2c");
            let e = t.battlefield(P0, n);
            t.battlefield(P0, "Grizzly Bears");
            at(t, P0, COMBAT);
            let a = made1(t, P0, "1/1 red Alien creature with haste +1");
            assert_eq!(t.counters(a, "+1/+1"), 0, "no invasion counter yet");
            assert_eq!(t.counters(e, "invasion"), 1);
            no_declared_attack(t);
            assert_eq!(t.life(P1), 19, "it attacks if able, and has haste");
            at(t, P1, COMBAT);
            assert_eq!(ntok(t, P0), 1, "not on an opponent's turn");
            assert_eq!(t.counters(e, "invasion"), 1);
            at(t, P0, COMBAT);
            let b = all_tokens(t, P0)[1];
            is_tok(t, P0, b, "2/2 red Alien creature with haste +1");
            assert_eq!((t.counters(a, "+1/+1"), t.counters(b, "+1/+1")), (0, 1));
            no_declared_attack(t);
            assert_eq!(t.life(P1), 19 - 3);
            at(t, P0, Step::End);
            next_turn(t);
            at(t, P0, COMBAT);
            let c = all_tokens(t, P0)[2];
            is_tok(t, P0, c, "3/3 red Alien creature with haste +1");
            assert_eq!(t.counters(c, "+1/+1"), 2, "two invasion counters");
            assert_eq!(t.counters(e, "invasion"), 3);
            no_declared_attack(t);
            assert_eq!(t.life(P1), 16 - 6);
        }),
        // "Other Goblin creatures you control attack each combat if able. At the beginning of
        // combat on your turn, create a 1/1 red Goblin creature token with haste. Whenever
        // this creature attacks, it gets +1/+0 until end of turn for each other attacking
        // Goblin."
        ("Goblin Rabblemaster", |t, n| {
            cr!("508.1d");
            let c = t.battlefield(P0, n);
            at(t, P0, COMBAT);
            made1(t, P0, "1/1 red Goblin creature with haste");
            no_declared_attack(t);
            assert_eq!(t.life(P1), 19, "the other Goblin attacks, not itself");
            assert!(!tapped(t, c));
            at(t, P1, COMBAT);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 1, "not on an opponent's turn");
            ruling!(
                "Goblin Rabblemaster",
                "if you control two of them, they'll force each other to attack if able"
            );
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            t.battlefield(P0, n);
            at(&mut t, P0, COMBAT);
            made(&t, P0, 2, "1/1 red Goblin creature with haste");
            no_declared_attack(&mut t);
            // Each Rabblemaster gets +1/+0 for each of three other attacking Goblins.
            assert_eq!(t.life(P1), 20 - (5 + 5 + 1 + 1));
        }),
        // "At the beginning of combat on your turn, create a 1/1 red Pirate creature token
        // with menace and haste. Exile it at the beginning of the next end step."
        ("Daring Piracy", |t, n| {
            t.battlefield(P0, n);
            let b = t.battlefield(P1, "Grizzly Bears");
            at(t, P0, COMBAT);
            let x = made1(t, P0, "1/1 red Pirate creature with menace, haste");
            assert!(!blocks(t, x, b), "menace: one creature can't block it");
            assert_eq!(t.life(P1), 19, "it has haste");
            p0_end(t);
            assert_eq!(left_to(t, x), Some(Zone::Exile), "exiled");
            at(t, P1, COMBAT);
            no_tokens(t, "not on an opponent's turn");
            // The turn ends during combat: the next end step is the opponent's.
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            let s = t.battlefield(P0, "Sundial of the Infinite");
            t.lands(P0, "Wastes", 1);
            at(&mut t, P0, COMBAT);
            act(&mut t, P0, s, "end the turn", &[]).expect("end the turn");
            t.resolve_all();
            at(&mut t, P1, Step::PostcombatMain);
            assert_eq!(ntok(&t, P0), 1, "no end step yet");
            at(&mut t, P1, Step::End);
            assert_eq!(ntok(&t, P0), 0, "the next end step is P1's");
        }),
        // "At the beginning of combat on your turn, create a Food token. Activated abilities
        // of Foods you control cost {1} less to activate."
        ("Sam, Loyal Attendant", |t, n| {
            cr!("111.10b");
            t.battlefield(P0, n);
            at(t, P0, COMBAT);
            let f = made_unused(t, P0, 1, "Food artifact +1")[0];
            at(t, P1, COMBAT);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 1, "not on an opponent's turn");
            let mut now = fork(t);
            now.lands(P0, "Wastes", 2);
            now.g.tap(f);
            assert!(act(&mut now, P0, f, "gain 3 life", &[]).is_err(), "{{T}}");
            food_for(t, f, 1);
            ruling!("Sam, Loyal Attendant", "If an effect refers to a Food, it means any Food artifact, not just a Food artifact token.");
            let cookie = t.battlefield(P0, "Tough Cookie");
            food_for(t, cookie, 1);
        }),
        // "At the beginning of combat on your turn, if you've cast a noncreature spell this
        // turn, create a Treasure token."
        ("Alicia Masters, Skilled Sculptor", |t, n| {
            cr!("603.4", "111.10a");
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Grizzly Bears", &[]);
            cast_resolve(t, P1, "Lightning Bolt", &[pl(P0)]);
            quiet_at(
                t,
                P0,
                COMBAT,
                "your creature spell, an opponent's noncreature spell",
            );
            my_next_main(t);
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            at(t, P0, COMBAT);
            let x = made1(t, P0, "Treasure artifact +1");
            at(t, P1, Step::PrecombatMain);
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            at(t, P1, COMBAT);
            assert_eq!(ntok(t, P0), 1, "not on an opponent's turn");
            quiet_at(t, P0, COMBAT, "cast in an earlier turn");
            treasure(t, x);
            my_next_main(t);
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            cast_resolve(t, P0, "Lightning Bolt", &[pl(P1)]);
            at(t, P0, COMBAT);
            assert_eq!(ntok(t, P0), 1, "one Treasure for two spells");
        }),
    ]);
}

#[test]
fn tokens_at_the_beginning_of_each_step() {
    cr!("603.2b", "111.1");
    cases(&[
        // "At the beginning of each end step, if you created a token this turn, draw a card."
        ("Bennie Bracks, Zoologist", |t, n| {
            cr!("603.4", "111.2");
            t.battlefield(P0, n);
            cast_resolve(t, P1, "Raise the Alarm", &[]);
            t.advance_to(P0, Step::End);
            t.settle();
            assert_eq!(t.stack_len(), 0, "an opponent created tokens");
            assert_eq!(t.hand_size(P0), 0);
            // On an opponent's turn, too: two tokens, one card.
            t.advance_to(P1, Step::PrecombatMain);
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            assert_eq!(ntok(t, P0), 2);
            at(t, P1, Step::PostcombatMain);
            assert_eq!(t.hand_size(P0), 0, "not before the end step");
            at(t, P1, Step::End);
            assert_eq!(t.hand_size(P0), 1);
            assert_eq!(t.hand_size(P1), 1, "P1's draw step only");
            // P0's next turn: it draws for the turn; the tokens are last turn's.
            at(t, P0, Step::PrecombatMain);
            quiet_end(t, "no token created this turn");
            // One token, on your own turn.
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            cast_resolve(t, P0, "Sprout", &[]);
            assert_eq!(ntok(t, P0), 3);
            let h = t.hand_size(P0);
            p0_end(t);
            assert_eq!(t.hand_size(P0), h + 1, "your own end step");
        }),
        // "At the beginning of each upkeep, create a 1/1 green Elf Warrior creature token.
        // Whenever another Elf you control enters, you gain life equal to its toughness."
        ("Wolverine Riders", |t, n| {
            t.battlefield(P0, n);
            at(t, P0, Step::End);
            no_tokens(t, "only upkeeps");
            at(t, P1, Step::Upkeep);
            made1(t, P0, "1/1 green Elf Warrior creature");
            assert_eq!((ntok(t, P1), t.life(P0)), (0, 21));
            at(t, P1, Step::End);
            assert_eq!(ntok(t, P0), 1, "only upkeeps");
            at(t, P0, Step::Upkeep);
            made(t, P0, 2, "1/1 green Elf Warrior creature");
            assert_eq!(t.life(P0), 22);
        }),
    ]);
}

#[test]
fn tokens_at_the_beginning_of_your_end_step() {
    cr!("603.2b", "111.1", "111.3", "111.4");
    cases(&[
        // "At the beginning of your end step, choose one that hasn't been chosen — • AV Bead
        // — Draw a card. • Communication Bead — Create two 1/1 white Soldier creature tokens.
        // • Prime Bead — You gain 3 life. Exile this artifact, then return it to the
        // battlefield under its owner's control."
        ("Kimoyo Beads", |t, n| {
            cr!("700.2b", "400.7");
            let c = t.battlefield(P0, n);
            modes(t, &[1]);
            p0_end(t);
            assert_eq!(last_modes(t), (vec![0, 1, 2], 1, 1));
            made(t, P0, 2, "1/1 white Soldier creature");
            assert_eq!((t.hand_size(P0), t.life(P0)), (0, 20), "one mode");
            at(t, P1, Step::End);
            assert_eq!(modes_asked(t), 1, "not on an opponent's end step");
            t.advance_to(P0, Step::End);
            let h = t.hand_size(P0);
            modes(t, &[0]);
            t.resolve_all();
            assert_eq!(last_modes(t).0, vec![0, 2], "one that hasn't been chosen");
            assert_eq!((t.hand_size(P0), t.life(P0)), (h + 1, 20));
            assert_eq!(t.hand_size(P1), 1, "only its draw step");
            assert_eq!(ntok(t, P0), 2);
            next_turn(t);
            t.advance_to(P0, Step::End);
            modes(t, &[2]);
            t.resolve_all();
            assert_eq!(last_modes(t).0, vec![2]);
            assert_eq!(t.life(P0), 23);
            assert!(t.on_battlefield(c) && t.g.current(c) != c, "a new object");
            assert!(!tapped(t, c) && !t.obj_now(c).face_down);
            // The new object hasn't had a mode chosen.
            next_turn(t);
            t.advance_to(P0, Step::End);
            modes(t, &[1]);
            t.resolve_all();
            assert_eq!(last_modes(t).0, vec![0, 1, 2]);
            assert_eq!(ntok(t, P0), 4);
            // An opponent's Beads you control return under their owner's control.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P1, n);
            let s = t.battlefield(P0, "Steal Artifact");
            assert!(t.g.attach(s, obj(c)));
            t.g.recompute();
            modes(&mut t, &[2]);
            p0_end(&mut t);
            assert_eq!((t.life(P0), t.life(P1)), (23, 20));
            assert!(t.on_battlefield(c));
            assert_eq!(t.obj_now(c).controller, P1, "its owner's control");
        }),
        // "At the beginning of your end step, choose one — • Put a +1/+1 counter on target
        // creature you control. • Create a 3/3 green Raccoon creature token if you control a
        // creature with power 4 or greater."
        ("Sylvan Scavenging", |t, n| {
            cr!("700.2b", "115.1");
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let w = t.battlefield(P0, "Fugitive Wizard");
            let theirs = t.battlefield(P1, "Air Elemental");
            let ring = t.battlefield(P0, "Sol Ring");
            modes(t, &[0]);
            t.answer_targets(P0, &[obj(b)]);
            p0_end(t);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            offered_targets(t, &[obj(b), obj(w)], &[obj(theirs), obj(ring)]);
            assert_eq!(t.counters(b, "+1/+1"), 1);
            no_tokens(t, "the other mode");
            at(t, P1, Step::End);
            assert_eq!(modes_asked(t), 1, "not on an opponent's end step");
            // Mode 2 with power 3 (the opponent's creature has power 4; your 4/4 Vehicle isn't
            // a creature, CR 208.3): no token.
            let v = t.battlefield(P0, "Heart of Kiran");
            assert!(!t.obj_now(v).is_creature());
            modes(t, &[1]);
            p0_end(t);
            assert_eq!(modes_asked(t), 2);
            no_tokens(t, "power 3");
            t.g.add_counters(obj(b), "+1/+1", 1, None);
            next_turn(t);
            modes(t, &[1]);
            p0_end(t);
            made1(t, P0, "3/3 green Raccoon creature");
            assert_eq!(t.counters(b, "+1/+1"), 2, "one mode");
            t.g.add_counters(obj(b), "+1/+1", 1, None);
            next_turn(t);
            modes(t, &[1]);
            p0_end(t);
            made(t, P0, 2, "3/3 green Raccoon creature");
        }),
        // "At the beginning of your end step, create X 1/1 white Spirit creature tokens with
        // flying, where X is the number of opponents who control more lands than you."
        ("Priest of the Blessed Graf", |t, n| {
            *t = TestGame::new(5);
            t.battlefield(P0, n);
            t.lands(P0, "Plains", 3);
            t.lands(P1, "Plains", 3);
            t.lands(P1, "Sol Ring", 2);
            t.lands(P2, "Plains", 4);
            t.lands(P3, "Plains", 4);
            t.lands(PlayerId(4), "Plains", 7);
            p0_end(t);
            made(t, P0, 3, "1/1 white Spirit creature with flying");
            at(t, P1, Step::End);
            assert_eq!(ntok(t, P0), 3, "not on an opponent's end step");
            t.lands(P0, "Plains", 4);
            p0_end(t);
            assert_eq!(ntok(t, P0), 3, "none has more lands");
        }),
        // "Players can't gain life. Celebration — At the beginning of your end step, create a
        // Food token. If two or more nonland permanents entered the battlefield under your
        // control this turn, instead conjure a card named Food Fight onto the battlefield."
        ("Overcooked", |t, n| {
            let fights = |t: &TestGame| t.named_on_battlefield("Food Fight");
            old_perm(t, n);
            etb(t, P0, "Grizzly Bears");
            etb(t, P0, "Forest");
            etb(t, P1, "Grizzly Bears");
            p0_end(t);
            let f = made_unused(t, P0, 1, "Food artifact +1")[0];
            assert!(fights(t).is_empty(), "one nonland permanent of yours");
            let mut without = fork(t);
            let over = without.named_on_battlefield(n)[0];
            exile_it(&mut without, over);
            use_predefined(&without, f);
            t.lands(P0, "Wastes", 2);
            act(t, P0, f, "gain 3 life", &[]).unwrap();
            t.resolve_all();
            assert!(!t.on_battlefield(f));
            assert_eq!(t.life(P0), 20, "players can't gain life");
            at(t, P1, Step::End);
            no_tokens(t, "not on an opponent's end step");
            t.advance_to(P0, Step::PrecombatMain);
            etb(t, P0, "Grizzly Bears");
            etb(t, P0, "Sol Ring");
            p0_end(t);
            assert_eq!(fights(t).len(), 1);
            let ff = t.obj_now(fights(t)[0]);
            assert!(!ff.is_token(), "a card, not a token");
            assert_eq!((ff.controller, ff.owner), (P0, P0));
            no_tokens(t, "instead of the Food");
            // A turn later, no permanent has entered: a Food again (with the ability Food
            // Fight gives artifacts).
            next_turn(t);
            p0_end(t);
            assert_eq!(fights(t).len(), 1, "those entered in an earlier turn");
            made_unused(t, P0, 1, "Food artifact +2");
            // Three of them: "two or more".
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            for _ in 0..3 {
                etb(t, P0, "Grizzly Bears");
            }
            p0_end(t);
            assert_eq!((fights(t).len(), ntok(t, P0)), (2, 1));
        }),
        // "At the beginning of your end step, create a number of 1/1 white Soldier creature
        // tokens equal to the number of opponents who control more creatures than you."
        ("Heidegger, Shinra Executive", |t, n| {
            *t = TestGame::new(5);
            t.battlefield(P0, n);
            t.lands(P0, "Grizzly Bears", 2);
            t.lands(P0, "Forest", 4);
            t.lands(P1, "Forest", 3);
            for (p, k) in [(P1, 3), (P2, 4), (P3, 4), (PlayerId(4), 9)] {
                for _ in 0..k {
                    t.battlefield(p, "Grizzly Bears");
                }
            }
            t.set_step(P0, Step::PostcombatMain);
            p0_end(t);
            made(t, P0, 3, "1/1 white Soldier creature");
            at(t, P1, Step::End);
            assert_eq!(ntok(t, P0), 3, "not on an opponent's end step");
        }),
        // "At the beginning of your end step, create a tapped 0/1 black Wizard creature token
        // with 'Whenever you cast a noncreature spell, this token deals 1 damage to each
        // opponent.' Then if you control four or more Wizards, transform Kuja."
        (
            "Kuja, Genome Sorcerer // Trance Kuja, Fate Defied",
            |t, _| {
                cr!("701.27a", "603.3b");
                *t = TestGame::new(3);
                let k = t.battlefield(P0, "Kuja, Genome Sorcerer // Trance Kuja, Fate Defied");
                t.battlefield(P1, "Fugitive Wizard");
                t.battlefield(P1, "Fugitive Wizard");
                let front = |t: &TestGame| t.obj_now(k).chars.name == "Kuja, Genome Sorcerer";
                p0_end(t);
                made1(t, P0, "tapped 0/1 black Wizard creature +1");
                assert!(front(t), "two Wizards of yours");
                at(t, P1, Step::End);
                assert_eq!(ntok(t, P0), 1, "not on an opponent's end step");
                t.advance_to(P0, Step::PrecombatMain);
                cast_resolve(t, P0, "Grizzly Bears", &[]);
                assert_eq!((t.life(P1), t.life(P2)), (20, 20), "a creature spell");
                cast_resolve(t, P1, "Lightning Bolt", &[pl(P0)]);
                assert_eq!((t.life(P0), t.life(P1)), (17, 20), "an opponent's spell");
                ruling!(
                "Kuja, Genome Sorcerer // Trance Kuja, Fate Defied",
                "The Wizard token's ability resolves before the spell that caused it to trigger."
            );
                let b = pay(t, P0, "Lightning Bolt");
                t.cast(P0, b).target(P1).go();
                t.resolve();
                assert_eq!((t.life(P0), t.life(P1), t.life(P2)), (17, 19, 19));
                t.resolve_all();
                assert_eq!((t.life(P1), t.life(P2)), (16, 19));
                p0_end(t);
                assert!(front(t), "three Wizards");
                next_turn(t);
                p0_end(t);
                assert_eq!(ntok(t, P0), 3);
                assert!(!front(t), "four Wizards");
                assert_eq!(t.obj_now(k).chars.name, "Trance Kuja, Fate Defied");
                assert_eq!(t.pt(k), (4, 6));
                // Five Wizards.
                let mut t = TestGame::new(2);
                let k = t.battlefield(P0, "Kuja, Genome Sorcerer // Trance Kuja, Fate Defied");
                for _ in 0..3 {
                    t.battlefield(P0, "Fugitive Wizard");
                }
                p0_end(&mut t);
                made1(&t, P0, "tapped 0/1 black Wizard creature +1");
                assert_eq!(t.obj_now(k).chars.name, "Trance Kuja, Fate Defied");
            },
        ),
        // "At the beginning of your end step, create a tapped Powerstone token. {6}: Draw a
        // card and put a +1/+1 counter on this creature."
        ("Geology Enthusiast", |t, n| {
            cr!("111.10h");
            ruling!(
                "Geology Enthusiast",
                "You can use the {C} added by a Powerstone token on anything that isn't a nonartifact spell. This includes paying costs to activate abilities"
            );
            let c = t.battlefield(P0, n);
            p0_end(t);
            let x = made1(t, P0, "tapped Powerstone artifact +1");
            at(t, P1, Step::End);
            assert_eq!(ntok(t, P0), 1, "not on an opponent's end step");
            t.advance_to(P0, Step::PrecombatMain);
            powerstone(t, x);
            t.g.objects[x.0 as usize].tapped = false;
            t.lands(P0, "Wastes", 5);
            let h = t.hand_size(P0);
            act(t, P0, c, "draw a card", &[]).expect("five lands and the Powerstone");
            t.resolve_all();
            assert_eq!((t.hand_size(P0), t.counters(c, "+1/+1")), (h + 1, 1));
            assert!(tapped(t, x));
        }),
        // "This enchantment enters with a growth counter on it. At the beginning of your end
        // step, double the number of growth counters on this enchantment. Then create a 0/0
        // green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the
        // number of growth counters on this enchantment."
        ("Paradox Zone", |t, n| {
            cr!("608.2c", "704.3");
            let e = etb(t, P0, n);
            assert_eq!(t.counters(e, "growth"), 1);
            t.g.add_counters(obj(e), "charge", 3, None);
            p0_end(t);
            assert_eq!(t.counters(e, "growth"), 2, "doubled first");
            assert_eq!(t.counters(e, "charge"), 3, "only the growth counters");
            let a = made1(t, P0, "2/2 green and blue Fractal creature");
            assert_eq!(t.counters(a, "+1/+1"), 2);
            at(t, P1, Step::End);
            assert_eq!((t.counters(e, "growth"), ntok(t, P0)), (2, 1));
            p0_end(t);
            assert_eq!(t.counters(e, "growth"), 4);
            let ts = all_tokens(t, P0);
            assert_eq!(ts.len(), 2);
            is_tok(t, P0, ts[1], "4/4 green and blue Fractal creature");
            assert_eq!(t.counters(ts[1], "+1/+1"), 4);
            assert_eq!(t.counters(a, "+1/+1"), 2, "only the new token");
            // No growth counter: the 0/0 token dies.
            cr!("704.5f");
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            p0_end(&mut t);
            no_tokens(&t, "0 toughness");
            assert_eq!(created(&t), 1);
        }),
        // "Skyswarm — At the beginning of your end step, if a creature entered the battlefield
        // under your control this turn, create a 1/1 blue Tyranid Gargoyle creature token
        // with flying."
        ("Gargoyle Flock", |t, n| {
            cr!("603.4");
            old_perm(t, n);
            etb(t, P1, "Grizzly Bears");
            etb(t, P0, "Sol Ring");
            quiet_end(t, "an opponent's creature, a noncreature");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            etb(t, P0, "Grizzly Bears");
            p0_end(t);
            made1(t, P0, "1/1 blue Tyranid Gargoyle creature with flying");
            t.advance_to(P1, Step::PrecombatMain);
            etb(t, P0, "Grizzly Bears");
            at(t, P1, Step::End);
            assert_eq!(ntok(t, P0), 1, "not on an opponent's end step");
            quiet_end(t, "entered in an earlier turn");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            etb(t, P0, "Grizzly Bears");
            etb(t, P0, "Grizzly Bears");
            p0_end(t);
            assert_eq!(ntok(t, P0), 2, "one Gargoyle for two creatures");
        }),
        // "At the beginning of your end step, if you control no creatures with decayed, create
        // a 2/2 black Zombie creature token with decayed."
        ("Jadar, Ghoulcaller of Nephalia", |t, n| {
            cr!("603.4", "702.147a");
            t.battlefield(P0, n);
            etb(t, P1, "Falcon Abomination");
            assert_eq!(ntok(t, P1), 1, "an opponent's creature with decayed");
            p0_end(t);
            let z = made_by(t, P0, 1, "2/2 black Zombie creature with decayed")[0];
            assert!(!t.g.can_block_at_all(z), "decayed");
            assert_eq!(ntok(t, P1), 1, "only you");
            at(t, P1, Step::End);
            assert_eq!(ntok(t, P0), 1);
            quiet_end(t, "you control one with decayed");
            ruling!(
                "Jadar, Ghoulcaller of Nephalia",
                "Once a creature with decayed attacks, it will be sacrificed at end of combat"
            );
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[z]);
            assert_eq!(t.life(P1), 18);
            assert_eq!(left_to(t, z), Some(Zone::Graveyard(P0)));
            t.advance_to(P0, Step::End);
            t.settle();
            assert_eq!(t.stack_len(), 1, "none with decayed as the end step begins");
            // One enters before the ability resolves: it does nothing.
            etb(t, P0, "Falcon Abomination");
            assert_eq!(ntok(t, P0), 1, "only the Falcon Abomination's token");
            // A permanent with decayed that isn't a creature.
            let z = all_tokens(t, P0)[0];
            let stars = t.battlefield(P0, "One with the Stars");
            assert!(t.g.attach(stars, obj(z)));
            t.g.recompute();
            assert!(kw(t, z, K::Decayed) && !t.obj_now(z).is_creature());
            p0_end(t);
            assert_eq!(ntok(t, P0), 2);
        }),
        // "At the beginning of your end step, if you control two or more tapped creatures,
        // create a tapped 2/2 colorless Robot artifact creature token."
        ("Sami, Ship's Engineer", |t, n| {
            cr!("603.4");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            for x in [c, ring, theirs] {
                t.g.tap(x);
            }
            quiet_end(t, "one tapped creature of yours");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            t.g.tap(c);
            t.g.tap(b);
            p0_end(t);
            made1(t, P0, "tapped 2/2 Robot artifact creature");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            for x in all_creatures(t, P0) {
                t.g.tap(x);
            }
            p0_end(t);
            assert_eq!(ntok(t, P0), 2, "three tapped creatures");
            // One dies before the ability resolves: the condition is checked again.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.g.tap(c);
            t.g.tap(b);
            t.advance_to(P0, Step::End);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            kill(&mut t, b);
            no_tokens(&t, "one tapped creature as it resolves");
            t.battlefield(P0, "Grizzly Bears");
            let xs = all_creatures(&t, P0);
            t.advance_to(P1, Step::PostcombatMain);
            for x in xs {
                t.g.tap(x);
            }
            at(&mut t, P1, Step::End);
            no_tokens(&t, "not on an opponent's end step");
        }),
        // "At the beginning of your end step, if you descended this turn, create a 1/1 black
        // Fungus creature token with 'This token can't block.'" (You descended if a permanent
        // card was put into your graveyard from anywhere.)
        ("Broodrage Mycoid", |t, n| {
            cr!("603.4", "700.11");
            ruling!(
                "Broodrage Mycoid",
                "Tokens are not cards, and while tokens are put into the graveyard before ceasing to exist, that action doesn't count as a player having descended."
            );
            t.battlefield(P0, n);
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            for x in all_tokens(t, P0) {
                kill(t, x);
            }
            let theirs = t.battlefield(P1, "Grizzly Bears");
            kill(t, theirs);
            assert_eq!(gy(t, P0).len(), 1, "an instant card");
            quiet_end(t, "an instant card, tokens, an opponent's card");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            ruling!(
                "Broodrage Mycoid",
                "In either case, it doesn't matter if those cards are still in that player's graveyard."
            );
            ruling!(
                "Broodrage Mycoid",
                "will trigger only once during your end step, no matter how many times you descended this turn"
            );
            for x in ["Forest", "Grizzly Bears"] {
                let c = t.hand(P0, x);
                t.g.discard(P0, c, None);
                exile_it(t, c);
            }
            p0_end(t);
            let f = made1(t, P0, "1/1 black Fungus creature +1");
            assert!(!t.g.can_block_at_all(f), "it can't block");
            let me = t.named_on_battlefield(n)[0];
            assert!(t.g.can_block_at_all(me), "only the token can't");
            next_turn(t);
            let c = t.hand(P0, "Forest");
            t.g.discard(P0, c, None);
            at(t, P1, Step::End);
            assert_eq!(ntok(t, P0), 1, "not on an opponent's end step");
            quiet_end(t, "descended in an earlier turn");
        }),
        // "At the beginning of your end step, if you discarded a card this turn, create a 3/3
        // blue Illusion Villain creature token."
        ("Mysterio's Mirage", |t, n| {
            cr!("603.4");
            t.battlefield(P0, n);
            let theirs = t.hand(P1, "Grizzly Bears");
            t.g.discard(P1, theirs, None);
            t.g.mill(P0, 1);
            quiet_end(t, "an opponent discarded; you milled");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            let c = t.hand(P0, "Grizzly Bears");
            t.g.discard(P0, c, None);
            p0_end(t);
            made1(t, P0, "3/3 blue Illusion Villain creature");
            t.advance_to(P1, Step::PrecombatMain);
            let c = t.hand(P0, "Grizzly Bears");
            t.g.discard(P0, c, None);
            at(t, P1, Step::End);
            assert_eq!(ntok(t, P0), 1, "not on an opponent's end step");
            quiet_end(t, "discarded in an earlier turn");
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            for _ in 0..2 {
                let c = t.hand(P0, "Grizzly Bears");
                t.g.discard(P0, c, None);
            }
            p0_end(t);
            assert_eq!(ntok(t, P0), 2, "one Illusion for two cards");
        }),
        // "At the beginning of your end step, sacrifice a non-Demon creature. If you do,
        // create a token that's a copy of this creature."
        ("Dreadfeast Demon", |t, n| {
            cr!("707.2", "608.2c");
            let d = t.battlefield(P0, n);
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            p0_end(t);
            no_tokens(t, "nothing to sacrifice");
            assert!(t.on_battlefield(d) && t.on_battlefield(theirs));
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            at(t, P1, Step::End);
            assert!(t.on_battlefield(b) && t.on_battlefield(g), "your end step");
            t.answer_choose(P0, &[obj(g)]);
            p0_end(t);
            offered_choice(t, &[obj(b), obj(g)], &[obj(d), obj(ring), obj(theirs)]);
            assert_eq!(left_to(t, g), Some(Zone::Graveyard(P0)));
            assert!(t.on_battlefield(b), "one creature");
            made1(
                t,
                P0,
                "6/6 black Demon creature with flying +1 named Dreadfeast Demon",
            );
            // Both Demons trigger; only one creature is left to sacrifice.
            next_turn(t);
            p0_end(t);
            assert!(!t.on_battlefield(b));
            assert_eq!(ntok(t, P0), 2);
        }),
        // "Max speed — At the beginning of your end step, create a 2/2 black Zombie creature
        // token."
        ("Risen Necroregent", |t, n| {
            cr!("702.178a");
            ruling!("Risen Necroregent", "if their speed is 4.");
            t.battlefield(P0, n);
            t.g.players[0].speed = Some(3);
            t.g.players[1].speed = Some(4);
            p0_end(t);
            no_tokens(t, "speed 3 (an opponent has max speed)");
            t.g.players[0].speed = Some(4);
            at(t, P1, Step::End);
            no_tokens(t, "not on an opponent's end step");
            p0_end(t);
            made1(t, P0, "2/2 black Zombie creature");
        }),
    ]);
}

/// The creatures `p` controls.
fn all_creatures(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.battlefield
        .iter()
        .copied()
        .filter(|id| t.obj_now(*id).controller == p && t.obj_now(*id).is_creature())
        .collect()
}

#[test]
fn tokens_at_the_beginning_of_main_phases() {
    cr!("603.2b", "111.1", "505.1");
    cases(&[
        // "At the beginning of your first main phase, choose one or more — • Sell Contraband —
        // Create a Treasure token. You lose 1 life. • Buy Information — Draw a card. You lose
        // 2 life. • Hire a Mercenary — Create a 3/2 colorless Shapeshifter creature token with
        // changeling. You lose 3 life."
        ("Black Market Connections", |t, n| {
            cr!("700.2b", "700.2d", "702.73a");
            t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            at(t, P1, Step::PostcombatMain);
            assert_eq!(modes_asked(t), 0, "P1's main phases; P0's second one");
            t.advance_to(P0, Step::PrecombatMain);
            let h = t.hand_size(P0);
            modes(t, &[0, 1, 2]);
            t.resolve_all();
            assert_eq!(last_modes(t), (vec![0, 1, 2], 1, 3));
            assert_eq!((t.life(P0), t.hand_size(P0)), (14, h + 1));
            assert_eq!(ntok(t, P0), 2);
            let tr = tokens(t, P0, "Treasure")[0];
            is_tok(t, P0, tr, "Treasure artifact +1");
            let s = tokens(t, P0, "Shapeshifter")[0];
            is_tok(t, P0, s, "3/2 Shapeshifter creature with changeling");
            assert!(t.obj_now(s).chars.has_subtype("Goblin"), "changeling");
            assert!(!t.obj_now(bears).chars.has_subtype("Goblin"), "only itself");
            use_predefined(t, tr);
            treasure(t, tr);
            at(t, P0, Step::PostcombatMain);
            assert_eq!(
                (modes_asked(t), t.life(P0)),
                (1, 14),
                "the first main phase"
            );
            // Each mode alone.
            for (m, life, tokens, cards) in [(0, 19, 1, 0), (1, 18, 0, 1), (2, 17, 1, 0)] {
                let mut t = TestGame::new(2);
                t.battlefield(P0, n);
                next_turn(&mut t);
                t.advance_to(P0, Step::PrecombatMain);
                let h = t.hand_size(P0);
                let theirs = (t.life(P1), ntok(&t, P1), t.hand_size(P1));
                modes(&mut t, &[m]);
                t.resolve_all();
                assert_eq!(
                    (t.life(P0), ntok(&t, P0), t.hand_size(P0) - h),
                    (life, tokens, cards),
                    "mode {m}"
                );
                assert_eq!((t.life(P1), ntok(&t, P1), t.hand_size(P1)), theirs);
            }
        }),
        // "At the beginning of your first main phase, you may blight 1. If you do, create a
        // Treasure token."
        ("Scuzzback Scrounger", |t, n| {
            cr!("701.68a", "603.5");
            let c = t.battlefield(P0, n);
            let w = t.battlefield(P0, "Fugitive Wizard");
            let theirs = t.battlefield(P1, "Hill Giant");
            at(t, P1, Step::PostcombatMain);
            assert_eq!(yes_asked(t, P0), 0, "P1's main phases; P0's second one");
            t.advance_to(P0, Step::PrecombatMain);
            t.answer_yes(P0, false);
            t.resolve_all();
            assert_eq!(yes_asked(t, P0), 1);
            no_tokens(t, "declined");
            assert_eq!(t.counters(c, "-1/-1") + t.counters(w, "-1/-1"), 0);
            ruling!(
                "Scuzzback Scrounger",
                "The creature you choose to put -1/-1 counters on doesn't have to have enough toughness to survive the process."
            );
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(w)]);
            t.resolve_all();
            offered_choice(t, &[obj(c), obj(w)], &[obj(theirs)]);
            assert_eq!(left_to(t, w), Some(Zone::Graveyard(P0)), "0 toughness");
            assert_eq!((yes_asked(t, P1), t.counters(theirs, "-1/-1")), (0, 0));
            let x = made1(t, P0, "Treasure artifact +1");
            treasure(t, x);
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            t.answer_yes(P0, true);
            t.resolve_all();
            assert_eq!(t.counters(c, "-1/-1"), 1);
            assert_eq!(t.pt(c), (2, 1));
            assert_eq!(ntok(t, P0), 1);
            ruling!("Scuzzback Scrounger", "you can't choose to blight.");
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            next_turn(&mut t);
            t.advance_to(P0, Step::PrecombatMain);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            t.answer_yes(P0, true);
            kill(&mut t, c);
            t.clear_answers();
            assert_eq!(yes_asked(&t, P0), 0, "you can't choose to blight");
            no_tokens(&t, "no creature to put the counter on");
        }),
        // "Raid (the Fridge) — At the beginning of your second main phase, if you attacked this
        // turn, put a +1/+1 counter on target creature and create a Food token."
        ("Michelangelo, the Heart", |t, n| {
            cr!("603.4", "608.2b", "505.1b");
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            at(t, P0, Step::PostcombatMain);
            no_tokens(t, "didn't attack");
            assert!(target_choices(t, P0).is_empty());
            // An opponent attacked, in its turn.
            t.advance_to(P1, Step::PrecombatMain);
            t.attack(&[(theirs, pl(P0))], &[]);
            at(t, P1, Step::PostcombatMain);
            no_tokens(t, "an opponent's turn");
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[c]);
            t.answer_targets(P0, &[obj(theirs)]);
            at(t, P0, Step::PostcombatMain);
            offered_targets(t, &[obj(c), obj(theirs)], &[obj(ring), pl(P1)]);
            assert_eq!(t.counters(theirs, "+1/+1"), 1);
            let f = made1(t, P0, "Food artifact +1");
            food(t, f);
            // The target becomes illegal: no Food.
            ruling!(
                "Michelangelo, the Heart",
                "If each target chosen is an illegal target as that spell or ability tries to resolve, it won't resolve. You won't create any Food tokens."
            );
            next_turn(t);
            t.advance_to(P0, Step::PrecombatMain);
            attack_p1(t, &[c]);
            t.answer_targets(P0, &[obj(theirs)]);
            t.advance_to(P0, Step::PostcombatMain);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            exile_it(t, theirs);
            t.resolve_all();
            no_tokens(t, "it didn't resolve");
            next_turn(t);
            quiet_at(
                t,
                P0,
                Step::PostcombatMain,
                "you attacked in an earlier turn",
            );
            // With an additional combat phase and an additional main phase, before or after the
            // turn's own: only in the second main phase, not in the third.
            for first in [true, false] {
                let mut t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                next_turn(&mut t);
                t.advance_to(P0, Step::PrecombatMain);
                if first {
                    cast_resolve(&mut t, P0, "Relentless Assault", &[]);
                }
                attack_p1(&mut t, &[c]);
                t.answer_targets(P0, &[obj(c)]);
                at(&mut t, P0, Step::PostcombatMain);
                made1(&t, P0, "Food artifact +1");
                if !first {
                    cast_resolve(&mut t, P0, "Relentless Assault", &[]);
                }
                t.advance_to_step(Step::EndOfCombat);
                at(&mut t, P0, Step::PostcombatMain);
                assert_eq!(t.g.turn.main_phases, 3);
                assert_eq!(ntok(&t, P0), 1, "the third main phase");
            }
        }),
    ]);
}

#[test]
fn tokens_at_the_beginning_of_your_upkeep() {
    cr!("603.2b", "503.1a", "111.1");
    cases(&[
        // "At the beginning of your upkeep, create a 1/1 colorless Spirit creature token for
        // each Shrine you control."
        ("Honden of Life's Web", |t, n| {
            t.battlefield(P0, n);
            t.battlefield(P0, "Honden of Cleansing Fire");
            t.battlefield(P0, "Honden of Seeing Winds");
            t.battlefield(P0, "Rule of Law");
            t.battlefield(P1, "Honden of Infinite Rage");
            t.answer_targets(P1, &[pl(P0)]);
            at(t, P1, Step::Upkeep);
            no_tokens(t, "an opponent's upkeep");
            at(t, P0, Step::Upkeep);
            made(t, P0, 3, "1/1 Spirit creature");
        }),
        // "At the beginning of your upkeep, create a 1/1 red Goblin creature token with
        // haste. Goblin creatures attack each combat if able."
        ("Goblin Assault", |t, n| {
            cr!("508.1d");
            ruling!(
                "Goblin Assault",
                "second ability affects all Goblin creatures controlled by all players."
            );
            t.battlefield(P0, n);
            t.battlefield(P1, "Goblin Piker");
            at(t, P1, Step::Upkeep);
            no_tokens(t, "an opponent's upkeep");
            t.advance_to(P1, Step::EndOfCombat);
            assert_eq!(t.life(P0), 18, "the opponent's Goblin attacks");
            at(t, P0, Step::Upkeep);
            made1(t, P0, "1/1 red Goblin creature with haste");
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 19, "the token attacks (it has haste)");
        }),
        // "When this enchantment enters, you become the monarch. At the beginning of your
        // upkeep, create a 3/1 red Knight creature token. Then if you're the monarch, this
        // enchantment deals X damage to each opponent, where X is the number of creatures you
        // control."
        ("Court of Embereth", |t, n| {
            cr!("608.2c", "608.2h");
            *t = TestGame::new(3);
            etb(t, P0, n);
            assert_eq!(t.g.monarch, Some(P0));
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            for _ in 0..4 {
                t.battlefield(P1, "Grizzly Bears");
            }
            at(t, P1, Step::Upkeep);
            no_tokens(t, "an opponent's upkeep");
            at(t, P0, Step::Upkeep);
            made1(t, P0, "3/1 red Knight creature");
            assert_eq!(
                (t.life(P0), t.life(P1), t.life(P2)),
                (20, 17, 17),
                "the Bears, the Giant and the Knight"
            );
            next_turn(t);
            t.g.monarch = Some(P1);
            at(t, P0, Step::Upkeep);
            assert_eq!(ntok(t, P0), 2, "a Knight either way");
            assert_eq!((t.life(P1), t.life(P2)), (17, 17), "not the monarch");
        }),
        // "At the beginning of your upkeep, create a token that's a copy of another target
        // nonland permanent you control."
        ("Extravagant Replication", |t, n| {
            cr!("707.2", "115.1");
            let e = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            let l = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Hill Giant");
            at(t, P1, Step::Upkeep);
            no_tokens(t, "an opponent's upkeep");
            t.g.add_counters(obj(b), "+1/+1", 1, None);
            t.answer_targets(P0, &[obj(b)]);
            at(t, P0, Step::Upkeep);
            offered_targets(t, &[obj(b), obj(r)], &[obj(e), obj(l), obj(theirs)]);
            made1(t, P0, "2/2 green Bear creature named Grizzly Bears");
        }),
        // Mirrorhall Mimic's back face: "Enchant creature. At the beginning of your upkeep,
        // create a token that's a copy of enchanted creature, except it's a Spirit in addition
        // to its other types."
        ("Mirrorhall Mimic // Ghastly Mimicry", |t, n| {
            cr!("707.2", "707.9b", "702.146b");
            let g = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Grizzly Bears");
            let c = t.graveyard(P0, n);
            t.lands(P0, "Island", 5);
            t.answer_targets(P0, &[obj(g)]);
            t.cast(P0, c).method(CastMethod::Keyword(K::Disturb)).go();
            t.resolve_all();
            let aura = t.named_on_battlefield("Ghastly Mimicry")[0];
            assert_eq!(t.obj(aura).attached_to, Some(obj(g)));
            at(t, P1, Step::Upkeep);
            no_tokens(t, "the enchanted creature's controller's upkeep");
            at(t, P0, Step::Upkeep);
            made1(t, P0, "3/3 red Giant Spirit creature named Hill Giant");
            assert_eq!(ntok(t, P1), 0);
            assert!(!t.obj_now(g).chars.has_subtype("Spirit"));
        }),
        // "At the beginning of your upkeep, if you control six or more lands, create a 5/5 red
        // Dragon creature token with flying."
        ("Dragonmaster Outcast", |t, n| {
            cr!("603.4");
            t.battlefield(P0, n);
            t.lands(P0, "Mountain", 5);
            t.lands(P1, "Mountain", 6);
            at(t, P1, Step::Upkeep);
            quiet_at(t, P0, Step::Upkeep, "five lands (an opponent has six)");
            let l = t.battlefield(P0, "Mountain");
            at(t, P1, Step::Upkeep);
            no_tokens(t, "an opponent's upkeep");
            at(t, P0, Step::Upkeep);
            made1(t, P0, "5/5 red Dragon creature with flying");
            // "Six or more": eight.
            let more = t.lands(P0, "Mountain", 2);
            next_turn(t);
            at(t, P0, Step::Upkeep);
            made(t, P0, 2, "5/5 red Dragon creature with flying");
            for l in more {
                exile_it(t, l);
            }
            next_turn(t);
            t.advance_to(P0, Step::Upkeep);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            kill(t, l);
            assert_eq!(ntok(t, P0), 2, "five lands as it resolves");
        }),
    ]);
}
