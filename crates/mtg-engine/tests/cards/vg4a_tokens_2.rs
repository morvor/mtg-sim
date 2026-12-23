//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that create tokens
//! when a Saga reaches a chapter, an Attraction is visited, a card is cast, cycled or
//! discarded, a door is unlocked, or a permanent dies, leaves the battlefield, is turned face
//! up or transforms. Each case checks the tokens exactly (`vg4a_common::is_tok`), uses their
//! abilities, and provokes a near miss for every qualifier of the trigger.

use super::vg4a_common::*;
use mtg_engine::*;

/// `p` rolls to visit their Attractions with the given result.
fn roll_to_visit(t: &mut TestGame, p: PlayerId, result: u32) {
    t.g.dice.loaded.push_back(result);
    mtg_engine::variants::roll_to_visit(&mut t.g, p);
    t.g.flush_events();
    t.resolve_all();
}

/// Unlocks the door `half` of P0's Room (paying with lands) and resolves its triggers.
fn unlock(t: &mut TestGame, room: ObjectId, half: usize) {
    let name = format!("{}{half}", mtg_engine::rooms::UNLOCK_ACTION);
    let obj = Some(room);
    special(t, SpecialAction::Other { name, obj });
}

#[test]
fn tokens_from_saga_chapters() {
    cr!("715.2b", "715.4", "505.4", "111.1");
    cases(&[
        // "I — Create a 4/4 white Angel Warrior creature token with flying and vigilance."
        ("Firja's Retribution", |t, n| {
            cast_resolve(t, P0, n, &[]);
            let a = made1(
                t,
                P0,
                "4/4 white Angel Warrior creature with flying, vigilance",
            );
            assert_eq!(ntok(t, P1), 0);
            my_next_main(t);
            // Chapter II: "Until end of turn, Angels you control gain '{T}: Destroy target
            // creature with power less than this creature's power.'"
            is_tok(
                t,
                P0,
                a,
                "4/4 white Angel Warrior creature with flying, vigilance +1",
            );
            my_next_main(t);
            assert!(kw(t, a, K::DoubleStrike), "chapter III");
            assert_eq!(ntok(t, P0), 1, "chapter I only");
            assert!(t.named_on_battlefield(n).is_empty(), "sacrificed after III");
        }),
        // "I, II — Create a Treasure token."
        ("Korvold and the Noble Thief", |t, n| {
            cr!("715.2c");
            cast_resolve(t, P0, n, &[]);
            made1(t, P0, "Treasure artifact +1");
            my_next_main(t);
            let ts = made(t, P0, 2, "Treasure artifact +1");
            t.answer_targets(P0, &[pl(P1)]);
            my_next_main(t);
            assert_eq!(ntok(t, P0), 2, "not in chapter III");
            assert_eq!(t.g.exile.len(), 3, "chapter III");
            treasure(t, ts[0]);
        }),
        // "I, II, III — Create a 1/1 black and green Insect creature token." (IV — Sacrifice
        // any number of creatures. Search ...)
        ("The Hunger Tide Rises", |t, n| {
            cr!("715.2c");
            cast_resolve(t, P0, n, &[]);
            for k in 1..=3 {
                made(t, P0, k, "1/1 black and green Insect creature");
                t.answer_choose(P0, &[]);
                my_next_main(t);
            }
            assert_eq!(ntok(t, P0), 3, "not in chapter IV");
            assert!(t.named_on_battlefield(n).is_empty(), "sacrificed after IV");
        }),
        // "I, II, III, IV — Create a Treasure token. Then if you control four or more
        // Treasures, sacrifice this Saga. If you do, create a 6/6 red Dragon creature token
        // with flying."
        ("The Misty Mountains Cold", |t, n| {
            cr!("715.2c", "608.2c");
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P1, "Strike It Rich", &[]);
            t.set_step(P0, Step::PrecombatMain);
            let s = cast_resolve(t, P0, n, &[]);
            for k in 1..=3 {
                made_by(t, P0, k, "Treasure artifact +1");
                assert!(t.on_battlefield(s), "{k} Treasures (an opponent has one)");
                my_next_main(t);
            }
            assert!(!t.on_battlefield(s));
            assert_eq!(tokens(t, P0, "Treasure").len(), 4);
            let d = tokens(t, P0, "Dragon");
            assert_eq!((d.len(), ntok(t, P0), ntok(t, P1)), (1, 5, 1));
            is_tok(t, P0, d[0], "6/6 red Dragon creature with flying");
            // With another Treasure, chapter III finds four.
            let mut t = TestGame::new(2);
            cast_resolve(&mut t, P0, "Strike It Rich", &[]);
            let s = cast_resolve(&mut t, P0, n, &[]);
            my_next_main(&mut t);
            assert!(t.on_battlefield(s), "three Treasures");
            my_next_main(&mut t);
            assert!(!t.on_battlefield(s), "sacrificed in chapter III");
            assert_eq!(ntok(&t, P0), 5);
            my_next_main(&mut t);
            assert_eq!(ntok(&t, P0), 5, "no chapter IV");
            // "Four or more": chapter I finds five.
            let mut t = TestGame::new(2);
            for _ in 0..4 {
                cast_resolve(&mut t, P0, "Strike It Rich", &[]);
            }
            let s = cast_resolve(&mut t, P0, n, &[]);
            assert!(!t.on_battlefield(s), "sacrificed in chapter I");
            assert_eq!((ntok(&t, P0), tokens(&t, P0, "Dragon").len()), (6, 1));
            // The Saga is gone when chapter III resolves: it can't be sacrificed, no Dragon.
            let mut t = TestGame::new(2);
            cast_resolve(&mut t, P0, "Strike It Rich", &[]);
            let s = cast_resolve(&mut t, P0, n, &[]);
            my_next_main(&mut t);
            next_turn(&mut t);
            t.advance_to(P0, Step::PrecombatMain);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            kill(&mut t, s);
            made(&t, P0, 4, "Treasure artifact +1");
        }),
        // "III — Create Avacyn, a legendary 8/8 white Angel creature token with flying,
        // vigilance, and indestructible."
        ("Battle at the Helvault", |t, n| {
            cr!("702.12b");
            cast_resolve(t, P0, n, &[]);
            my_next_main(t);
            no_tokens(t, "chapters I and II");
            my_next_main(t);
            let a = made1(
                t,
                P0,
                "legendary 8/8 white Angel creature with flying, vigilance, indestructible named Avacyn",
            );
            assert_eq!(created(t), 1);
            kill(t, a);
            assert!(t.on_battlefield(a), "indestructible");
        }),
        // "Read ahead. III — Destroy all creatures. For each creature destroyed this way, its
        // controller creates a 2/2 black Phyrexian creature token."
        ("The Phasing of Zhalfir", |t, n| {
            cr!("702.155a", "608.2c");
            ruling!(
                "The Phasing of Zhalfir",
                "its controller chooses a number from one to that Saga's greatest chapter number. The Saga enters the battlefield with the chosen number of lore counters."
            );
            *t = TestGame::new(3);
            let b = t.battlefield(P0, "Grizzly Bears");
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Hill Giant");
            let m = t.battlefield(P2, "Darksteel Myr");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer(P0, DecisionKind::Number, Answer::Number(3));
            cast_resolve(t, P0, n, &[]);
            assert!([b, x, y].iter().all(|c| !t.on_battlefield(*c)));
            assert!(t.on_battlefield(m) && t.on_battlefield(r));
            made_by(t, P0, 1, "2/2 black Phyrexian creature");
            made_by(t, P1, 2, "2/2 black Phyrexian creature");
            assert_eq!(ntok(t, P2), 0, "indestructible: not destroyed this way");
            // From chapter I: chapter III comes two turns later. A creature phased out by
            // chapter II isn't destroyed.
            ruling!(
                "The Phasing of Zhalfir",
                "Phased-out permanents are treated as though they don't exist."
            );
            let mut t = TestGame::new(2);
            let x = t.battlefield(P1, "Grizzly Bears");
            let y = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P1, "Sol Ring");
            t.answer(P0, DecisionKind::Number, Answer::Number(1));
            t.answer_targets(P0, &[obj(r)]);
            cast_resolve(&mut t, P0, n, &[]);
            assert!(t.obj_now(r).phased_out, "chapter I");
            t.answer_targets(P0, &[obj(y)]);
            my_next_main(&mut t);
            assert!(t.obj_now(y).phased_out, "chapter II");
            no_tokens(&t, "chapters I and II");
            my_next_main(&mut t);
            assert!(!t.on_battlefield(x), "chapter III");
            made1(&t, P1, "2/2 black Phyrexian creature");
            assert_eq!(ntok(&t, P0), 0);
            t.advance_to(P1, Step::Upkeep);
            assert!(t.on_battlefield(y) && !t.obj_now(y).phased_out);
        }),
    ]);
}

#[test]
fn tokens_from_visiting_attractions() {
    cr!("702.159a", "701.52a", "111.1");
    cases(&[
        // "Visit — Create a 1/1 white Clown Robot artifact creature token." (2 and 6 lit up)
        ("Clown Extruder", |t, n| {
            t.battlefield(P0, n);
            roll_to_visit(t, P0, 3);
            roll_to_visit(t, P1, 6);
            no_tokens(t, "3 isn't lit up; an opponent's roll");
            roll_to_visit(t, P0, 6);
            made1(t, P0, "1/1 white Clown Robot artifact creature");
        }),
        // "Visit — Create a Food token." (2 and 6 lit up)
        ("Concession Stand", |t, n| {
            t.battlefield(P0, n);
            roll_to_visit(t, P0, 5);
            roll_to_visit(t, P1, 2);
            no_tokens(t, "5 isn't lit up; an opponent's roll");
            roll_to_visit(t, P0, 2);
            let f = made1(t, P0, "Food artifact +1");
            food(t, f);
        }),
    ]);
}

#[test]
fn tokens_from_casting_cycling_discarding_and_unlocking() {
    cr!("603.2", "111.1");
    cases(&[
        // "When you cast this spell, create a number of 1/1 black Fungus Zombie creature
        // tokens named Cordyceps Infected equal to the amount of mana spent to cast it. Abby
        // enters under the control of an opponent of your choice."
        ("Abby, Merciless Soldier", |t, n| {
            cr!("601.2i", "601.2f");
            // Sphere of Resistance: four mana are spent, one more than Abby's mana value.
            t.battlefield(P1, "Sphere of Resistance");
            t.lands(P0, "Wastes", 1);
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve();
            assert!(
                !t.on_battlefield(c),
                "the trigger resolves before the spell"
            );
            made(
                t,
                P0,
                4,
                "1/1 black Fungus Zombie creature named Cordyceps Infected",
            );
            t.resolve_all();
            assert!(t.on_battlefield(c));
            assert_eq!(t.obj_now(c).controller, P1);
            assert_eq!((ntok(t, P0), ntok(t, P1)), (4, 0), "you create them");
            let mut t = TestGame::new(2);
            etb(&mut t, P0, n);
            no_tokens(&t, "it wasn't cast");
            // Another spell, cast with Abby in hand and with Abby on the stack.
            let c = pay(&mut t, P0, n);
            cast_resolve(&mut t, P0, "Lightning Bolt", &[pl(P1)]);
            no_tokens(&t, "another spell");
            t.cast(P0, c).go();
            t.settle();
            assert_eq!(t.stack_len(), 2, "Abby and its trigger");
            let b = pay(&mut t, P0, "Lightning Bolt");
            t.cast(P0, b).target(P1).go();
            t.settle();
            assert_eq!(t.stack_len(), 3, "another spell");
        }),
        // "Cycling {2}{W}. When you cycle this card, you may pay {X}. If you do, create X 1/1
        // white Soldier creature tokens."
        ("Decree of Justice", |t, n| {
            cr!("702.29c", "118.12", "107.3f");
            ruling!(
                "Decree of Justice",
                "The triggered ability will resolve before you draw a card from the cycling ability."
            );
            let c = t.hand(P0, n);
            t.lands(P0, "Plains", 7);
            t.lands(P1, "Plains", 7);
            act(t, P0, c, "cycling", &[]).expect("cycling");
            t.answer_yes(P0, true);
            t.answer(P0, DecisionKind::X, Answer::Number(3));
            t.answer(P0, DecisionKind::Number, Answer::Number(3));
            t.resolve();
            t.clear_answers();
            made(t, P0, 3, "1/1 white Soldier creature");
            assert_eq!(t.hand_size(P0), 0, "before the draw");
            let paid = t.g.battlefield.iter().filter(|l| tapped(t, **l)).count();
            assert_eq!(paid, 6, "{{2}}{{W}} and {{X}}");
            only_asked(t, P0);
            t.resolve_all();
            assert_eq!((t.hand_size(P0), ntok(t, P0)), (1, 3));
            // Another card cycled, with this one in hand and in the graveyard.
            t.hand(P0, n);
            let other = t.hand(P0, "Tranquil Thicket");
            t.lands(P0, "Forest", 1);
            act(t, P0, other, "cycling", &[]).expect("cycling");
            t.settle();
            assert_eq!(t.stack_len(), 1, "another card's cycling ability only");
            // Declined with the mana to pay.
            let mut t = TestGame::new(2);
            let c = t.hand(P0, n);
            t.lands(P0, "Plains", 6);
            act(&mut t, P0, c, "cycling", &[]).expect("cycling");
            t.answer_yes(P0, false);
            t.answer(P0, DecisionKind::X, Answer::Number(0));
            t.answer(P0, DecisionKind::Number, Answer::Number(0));
            let asked = t.asked().len();
            t.resolve();
            t.clear_answers();
            assert!(t.asked().len() > asked, "the choice was offered");
            no_tokens(&t, "declined");
            let paid = t.g.battlefield.iter().filter(|l| tapped(&t, **l)).count();
            assert_eq!(paid, 3, "only the cycling cost");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            // Discarded without cycling: no trigger.
            let c = t.hand(P0, n);
            t.g.discard(P0, c, None);
            t.settle();
            assert_eq!(t.stack_len(), 0, "discarded, not cycled");
        }),
        // "When a spell or ability an opponent controls causes you to discard this card, create
        // four 1/1 colorless Gnome artifact creature tokens."
        ("Metrognome", |t, n| {
            cr!("701.9a");
            t.hand(P0, n);
            t.hand(P0, "Grizzly Bears");
            cast_resolve(t, P0, "Mind Rot", &[pl(P0)]);
            assert!(t.in_graveyard(P0, n));
            no_tokens(t, "your own spell");
            t.hand(P0, n);
            t.hand(P0, "Grizzly Bears");
            t.set_step(P1, Step::PrecombatMain);
            cast_resolve(t, P1, "Mind Rot", &[pl(P0)]);
            assert_eq!(t.hand_size(P0), 0);
            made(t, P0, 4, "1/1 Gnome artifact creature");
            assert_eq!(ntok(t, P1), 0);
            // An opponent's ability; another card discarded.
            let mut t = TestGame::new(2);
            t.hand(P0, "Grizzly Bears");
            t.battlefield(P0, n);
            etb(&mut t, P1, "Liliana's Specter");
            assert_eq!(t.hand_size(P0), 0);
            no_tokens(&t, "another card");
            t.hand(P0, n);
            etb(&mut t, P1, "Liliana's Specter");
            assert_eq!(ntok(&t, P0), 4, "an ability");
        }),
        // "When you unlock this door, create three 1/1 red Devil creature tokens with 'When
        // this token dies, it deals 1 damage to any target.'" // "If a source you control would
        // deal noncombat damage to an opponent, it deals that much damage plus 2 instead."
        ("Spiked Corridor // Torture Pit", |t, n| {
            cr!("709.5e", "709.5h", "116.2m", "115.4");
            ruling!(
                "Spiked Corridor // Torture Pit",
                "the door becomes unlocked as the Room enters the battlefield because you cast the corresponding half."
            );
            t.lands(P0, "Mountain", 4);
            let theirs = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            let c = t.hand(P0, n);
            t.cast(P0, c).method(CastMethod::Half(0)).go();
            t.resolve_all();
            let ts = made(t, P0, 3, "1/1 red Devil creature +1");
            t.answer_targets(P0, &[obj(theirs)]);
            kill(t, ts[0]);
            offered_targets(
                t,
                &[obj(theirs), obj(mine), obj(ts[1]), pl(P0), pl(P1)],
                &[obj(ring)],
            );
            assert_eq!((damage(t, theirs), t.life(P1)), (1, 20));
            // Casting the other half doesn't unlock this door; paying its cost later does.
            let mut t = TestGame::new(2);
            t.lands(P0, "Mountain", 4);
            let c = t.hand(P0, n);
            t.cast(P0, c).method(CastMethod::Half(1)).go();
            t.resolve_all();
            no_tokens(&t, "the other door");
            let room = t.named_on_battlefield("Torture Pit")[0];
            t.lands(P0, "Mountain", 4);
            unlock(&mut t, room, 0);
            let ts = made(&t, P0, 3, "1/1 red Devil creature +1");
            t.answer_targets(P0, &[pl(P1)]);
            kill(&mut t, ts[0]);
            assert_eq!(t.life(P1), 17, "1 plus Torture Pit's 2");
        }),
        // "When this enchantment enters and whenever you cast a spell from your graveyard,
        // create a 1/1 blue Bird creature token with flying and 'This token can block only
        // creatures with flying.'"
        ("Ominous Roost", |t, n| {
            cr!("601.2i", "702.34a", "509.1b");
            cast_resolve(t, P0, n, &[]);
            let b = made1(t, P0, "1/1 blue Bird creature with flying +1");
            let ground = t.battlefield(P1, "Grizzly Bears");
            let flier = t.battlefield(P1, "Air Elemental");
            cast_resolve(t, P0, "Think Twice", &[]);
            assert_eq!(ntok(t, P0), 1, "cast from hand");
            let flash = |t: &mut TestGame, p: PlayerId| {
                t.lands(p, "Island", 3);
                let c = t.graveyard(p, "Think Twice");
                t.cast(p, c).method(CastMethod::Keyword(K::Flashback)).go();
                t.resolve_all();
            };
            flash(t, P1);
            assert_eq!(ntok(t, P0), 1, "an opponent's graveyard");
            flash(t, P0);
            made(t, P0, 2, "1/1 blue Bird creature with flying +1");
            assert_eq!(ntok(t, P1), 0);
            // Memory Plunder: "You may cast target instant or sorcery card from an opponent's
            // graveyard without paying its mana cost."
            let plunder = |t: &mut TestGame, p: PlayerId, from: PlayerId| {
                let bolt = t.graveyard(from, "Lightning Bolt");
                let c = pay(t, p, "Memory Plunder");
                t.answer_targets(p, &[obj(bolt)]);
                t.cast(p, c).go();
                t.answer_yes(p, true);
                t.answer_targets(p, &[pl(P1)]);
                let life = t.life(P1);
                t.resolve_all();
                assert_eq!(t.life(P1), life - 3, "it was cast");
            };
            plunder(t, P0, P1);
            assert_eq!(ntok(t, P0), 2, "from an opponent's graveyard");
            plunder(t, P1, P0);
            assert_eq!(ntok(t, P0), 2, "an opponent, from your graveyard");
            // The Bird tries to block each attacker in turn.
            t.set_step(P1, Step::PrecombatMain);
            t.attack(&[(ground, pl(P0))], &[(b, ground)]);
            assert_eq!(t.life(P0), 18, "it can't block a creature without flying");
            t.clear_answers();
            t.set_step(P1, Step::PrecombatMain);
            t.attack(&[(flier, pl(P0))], &[(b, flier)]);
            assert_eq!(t.life(P0), 18, "it blocked the flier");
            t.clear_answers();
            let giant = t.battlefield(P0, "Hill Giant");
            let ground = t.battlefield(P1, "Grizzly Bears");
            t.set_step(P1, Step::PrecombatMain);
            t.attack(&[(ground, pl(P0))], &[(giant, ground)]);
            assert_eq!(t.life(P0), 18, "only the token is restricted");
        }),
    ]);
}

#[test]
fn tokens_when_enchanted_haunted_or_caged_creatures_move() {
    cr!("603.2", "603.6e", "603.10a", "111.1");
    cases(&[
        // "When a creature enters, sacrifice this artifact and create X 2/2 green Monkey
        // creature tokens, where X is that creature's mana value."
        ("Monkey Cage", |t, n| {
            cr!("603.6a", "202.3");
            let c = t.battlefield(P0, n);
            etb(t, P0, "Sol Ring");
            no_tokens(t, "not a creature");
            assert!(t.on_battlefield(c));
            // Any player's creature: Hill Giant has mana value 4.
            etb(t, P1, "Hill Giant");
            assert_eq!(left_to(t, c), Some(Zone::Graveyard(P0)));
            made(t, P0, 4, "2/2 green Monkey creature");
            assert_eq!(ntok(t, P1), 0);
            etb(t, P1, "Hill Giant");
            assert_eq!(ntok(t, P0), 4, "it's gone");
            // Yours counts as well.
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            etb(&mut t, P0, "Grizzly Bears");
            made(&t, P0, 2, "2/2 green Monkey creature");
            // Mana value 0.
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, n);
            etb(&mut t, P0, "Memnite");
            assert_eq!(left_to(&t, c), Some(Zone::Graveyard(P0)));
            no_tokens(&t, "X is 0");
        }),
        // "Enchant creature an opponent controls. When enchanted creature dies, return this
        // card to its owner's hand and you create a 1/3 black Demon creature token named
        // Plaguebearer of Nurgle."
        ("Nurgle's Rot", |t, n| {
            cr!("700.4");
            let x = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P1, "Grizzly Bears");
            let mine = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(x)]);
            offered_targets(t, &[obj(x), obj(other)], &[obj(mine)]);
            kill(t, other);
            no_tokens(t, "another creature died");
            bounce(t, x);
            no_tokens(t, "it left without dying");
            assert!(t.in_graveyard(P0, n));
            let x = t.battlefield(P1, "Grizzly Bears");
            let r = cast_resolve(t, P0, n, &[obj(x)]);
            kill(t, x);
            made1(
                t,
                P0,
                "1/3 black Demon creature named Plaguebearer of Nurgle",
            );
            assert_eq!(ntok(t, P1), 0);
            assert!(is_in(t, r, Zone::Hand(P0)), "its owner's hand");
        }),
        // "Enchanted creature gets +1/+1. When enchanted creature leaves the battlefield,
        // create a 1/1 white Spirit creature token with flying."
        ("Valor of the Worthy", |t, n| {
            let x = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P1, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(x)]);
            assert_eq!(t.pt(x), (3, 3));
            bounce(t, other);
            no_tokens(t, "another creature");
            bounce(t, x);
            made1(t, P0, "1/1 white Spirit creature with flying");
            assert_eq!(ntok(t, P1), 0, "you create it");
            let y = t.battlefield(P0, "Grizzly Bears");
            cast_resolve(t, P0, n, &[obj(y)]);
            kill(t, y);
            assert_eq!(ntok(t, P0), 2, "dying is leaving");
            let z = t.battlefield(P0, "Grizzly Bears");
            let v = cast_resolve(t, P0, n, &[obj(z)]);
            bounce(t, v);
            assert!(t.on_battlefield(z) && t.pt(z) == (2, 2));
            assert_eq!(ntok(t, P0), 2, "only the Aura left");
        }),
        // "Destroy target nonwhite, nonblack creature. Create a 1/1 white Spirit creature token
        // with flying. Haunt. When the creature this card haunts dies, destroy target nonwhite,
        // nonblack creature. Create a 1/1 white Spirit creature token with flying."
        ("Seize the Soul", |t, n| {
            cr!("702.55a", "702.55c", "608.2b");
            ruling!(
                "Seize the Soul",
                "It can be any other color or combination of colors, or it can be colorless."
            );
            ruling!(
                "Seize the Soul",
                "or if the target becomes illegal, you don't get a token."
            );
            let green = t.battlefield(P1, "Grizzly Bears");
            let colorless = t.battlefield(P1, "Memnite");
            let red = t.battlefield(P0, "Hill Giant");
            let white = t.battlefield(P1, "Savannah Lions");
            let black = t.battlefield(P1, "Scathe Zombies");
            let ring = t.battlefield(P1, "Sol Ring");
            let c = pay(t, P0, n);
            t.cast(P0, c).target(green).go();
            offered_targets(
                t,
                &[obj(green), obj(colorless), obj(red)],
                &[obj(white), obj(black), obj(ring)],
            );
            // The card haunts the Zombies.
            t.answer_targets(P0, &[obj(black)]);
            t.resolve_all();
            assert!(!t.on_battlefield(green));
            made1(t, P0, "1/1 white Spirit creature with flying");
            assert_eq!(t.zone(c), Zone::Exile, "haunting");
            kill(t, white);
            assert_eq!(ntok(t, P0), 1, "not the haunted creature");
            let white = t.battlefield(P1, "Savannah Lions");
            let b2 = t.battlefield(P1, "Scathe Zombies");
            let theirs = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(theirs)]);
            kill(t, black);
            offered_targets(
                t,
                &[obj(theirs), obj(red), obj(colorless)],
                &[obj(white), obj(b2), obj(ring)],
            );
            assert_eq!(left_to(t, theirs), Some(Zone::Graveyard(P1)));
            made(t, P0, 2, "1/1 white Spirit creature with flying");
            // Again, with the target gone as the ability resolves.
            let mut t = TestGame::new(2);
            let green = t.battlefield(P1, "Grizzly Bears");
            let black = t.battlefield(P1, "Scathe Zombies");
            let theirs = t.battlefield(P1, "Hill Giant");
            let c = pay(&mut t, P0, n);
            t.cast(P0, c).target(green).go();
            t.answer_targets(P0, &[obj(black)]);
            t.resolve_all();
            t.answer_targets(P0, &[obj(theirs)]);
            t.g.destroy(black, None);
            t.settle();
            assert_eq!(t.stack_len(), 1);
            exile_it(&mut t, theirs);
            t.resolve_all();
            assert_eq!(ntok(&t, P0), 1, "only the spell's token");
        }),
    ]);
}

#[test]
fn tokens_on_dying() {
    cr!("603.6c", "603.10a", "700.4", "111.1");
    cases(&[
        // "When Atsushi dies, choose one — • Exile the top two cards of your library. Until the
        // end of your next turn, you may play those cards. • Create three Treasure tokens."
        ("Atsushi, the Blazing Sky", |t, n| {
            cr!("700.2b");
            let c = t.battlefield(P0, n);
            bounce(t, c);
            assert_eq!(modes_asked(t), 0, "it didn't die");
            modes(t, &[1]);
            dies(t, n);
            assert_eq!(last_modes(t), (vec![0, 1], 1, 1));
            let ts = made(t, P0, 3, "Treasure artifact +1");
            assert!(t.g.exile.is_empty(), "one mode");
            treasure(t, ts[0]);
            let mut t = TestGame::new(2);
            let third = t.library_top(P0, "Memnite");
            let a = t.library_top(P0, "Memnite");
            let b = t.library_top(P0, "Forest");
            modes(&mut t, &[0]);
            dies(&mut t, n);
            no_tokens(&t, "the other mode");
            assert_eq!((t.zone(a), t.zone(b)), (Zone::Exile, Zone::Exile));
            assert!(!t.obj_now(a).face_down && !t.obj_now(b).face_down);
            assert_eq!(t.zone(third), Zone::Library(P0), "the top two");
            assert_eq!(t.g.exile.len(), 2, "only yours");
            assert!(castable(&mut t, P0, a, CastMethod::Normal));
            let f = t.g.current(b);
            t.play_land(P0, f).expect("you may play those cards");
            t.advance_to(P1, Step::PrecombatMain);
            assert!(!castable(&mut t, P1, a, CastMethod::Normal), "only you");
            at(&mut t, P0, Step::PrecombatMain);
            assert!(
                castable(&mut t, P0, a, CastMethod::Normal),
                "until the end of your next turn"
            );
            my_next_main(&mut t);
            assert!(!castable(&mut t, P0, a, CastMethod::Normal), "over");
        }),
        // "When this creature dies, create a 1/1 white Bird creature token with flying for each
        // age counter on it."
        ("Jötun Owl Keeper", |t, n| {
            cr!("603.10a", "122.2");
            dies(t, n);
            no_tokens(t, "no age counter");
            let c = t.battlefield(P0, n);
            t.g.add_counters(obj(c), "age", 2, None);
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            bounce(t, c);
            no_tokens(t, "it didn't die");
            let c = t.battlefield(P0, n);
            t.g.add_counters(obj(c), "age", 2, None);
            t.g.add_counters(obj(c), "+1/+1", 1, None);
            kill(t, c);
            made(t, P0, 2, "1/1 white Bird creature with flying");
        }),
        // "When this creature dies, create a 2/2 red Dragon creature token with flying and
        // '{R}: This token gets +1/+0 until end of turn.'"
        ("Dragon Egg", |t, n| {
            let c = t.battlefield(P0, n);
            bounce(t, c);
            no_tokens(t, "it didn't die");
            dies(t, n);
            let d = made1(t, P0, "2/2 red Dragon creature with flying +1");
            t.lands(P0, "Mountain", 2);
            for _ in 0..2 {
                act(t, P0, d, "gets +1/+0", &[]).expect("{R}");
            }
            assert!(act(t, P0, d, "gets +1/+0", &[]).is_err(), "{{R}} each time");
            t.resolve_all();
            assert_eq!(t.pt(d), (4, 2));
            next_turn(t);
            assert_eq!(t.pt(d), (2, 2), "until end of turn");
        }),
        // "When this creature dies, if it was enchanted, create a Junk token. When this creature
        // dies, if it was equipped, create a Junk token."
        ("Gunner Conscript", |t, n| {
            cr!("603.4", "608.2h", "111.10t");
            let c = t.battlefield(P0, n);
            t.g.destroy(c, None);
            t.settle();
            assert_eq!(t.stack_len(), 0, "neither enchanted nor equipped");
            let c = t.battlefield(P0, n);
            let a = t.battlefield(P0, "Holy Strength");
            assert!(t.g.attach(a, obj(c)));
            let other = t.battlefield(P0, "Grizzly Bears");
            t.g.destroy(other, None);
            t.settle();
            assert_eq!(t.stack_len(), 0, "another creature died");
            exile_it(t, c);
            let with = |t: &mut TestGame, atts: &[(PlayerId, &str)], bounced: bool| {
                let c = t.battlefield(P0, n);
                for (p, a) in atts {
                    let a = t.battlefield(*p, a);
                    assert!(t.g.attach(a, obj(c)));
                }
                t.g.recompute();
                if bounced {
                    bounce(t, c);
                } else {
                    kill(t, c);
                }
                let k = ntok(t, P0);
                assert_eq!(ntok(t, P1), 0);
                k
            };
            assert_eq!(with(t, &[(P0, "Holy Strength")], true), 0, "didn't die");
            // An opponent's Aura enchants it as well.
            assert_eq!(with(t, &[(P1, "Holy Strength")], false), 1);
            let j = made1(t, P0, "Junk artifact +1");
            junk(t, j);
            assert_eq!(with(t, &[(P0, "Bonesplitter")], false), 1, "equipped");
            let both = [(P0, "Holy Strength"), (P0, "Bonesplitter")];
            assert_eq!(with(t, &both, false), 1 + 2, "both abilities");
        }),
        // "Equipped creature gets +2/+0. When this Equipment is put into a graveyard from the
        // battlefield, you may pay {1}{W}. If you do, create two 1/1 white Dog creature
        // tokens."
        ("Krovod Haunch", |t, n| {
            cr!("118.12", "603.5");
            let h = t.battlefield(P0, n);
            let l = t.lands(P0, "Plains", 2);
            t.lands(P1, "Plains", 2);
            bounce(t, h);
            assert_eq!(yes_asked(t, P0), 0, "not put into a graveyard");
            let h = t.hand(P0, n);
            t.g.discard(P0, h, None);
            t.resolve_all();
            assert_eq!(yes_asked(t, P0), 0, "not from the battlefield");
            t.answer_yes(P0, false);
            dies(t, n);
            assert_eq!(yes_asked(t, P0), 1);
            no_tokens(t, "declined");
            assert!(!tapped(t, l[0]) && !tapped(t, l[1]));
            t.answer_yes(P0, true);
            dies(t, n);
            made(t, P0, 2, "1/1 white Dog creature");
            assert!(tapped(t, l[0]) && tapped(t, l[1]), "paid {{1}}{{W}}");
            only_asked(t, P0);
        }),
    ]);
}

#[test]
fn tokens_on_leaving_turning_face_up_or_transforming() {
    cr!("603.2", "111.1");
    cases(&[
        // "When this creature enters or is turned face up, create a 1/1 colorless Thopter
        // artifact creature token with flying. Disguise {U/R}{U/R}"
        ("Gadget Technician", |t, n| {
            cr!("702.168d", "708.8", "603.6a");
            ruling!(
                "Gadget Technician",
                "turning a permanent face up doesn't cause any enters-the-battlefield abilities to trigger."
            );
            etb(t, P0, n);
            made1(t, P0, "1/1 Thopter artifact creature with flying");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(ntok(t, P0), 1, "another creature");
            let mut t = TestGame::new(2);
            face_down_then_up(&mut t, n, K::Disguise, &["Island", "Mountain"]);
            made1(&t, P0, "1/1 Thopter artifact creature with flying");
        }),
        // "When this creature enters or is turned face up, create three 1/1 red Goblin creature
        // tokens. Morph {2}{R}{W}{B}"
        ("Ponyback Brigade", |t, n| {
            cr!("702.37e", "708.8", "603.6a");
            ruling!(
                "Ponyback Brigade",
                "turning a permanent face up doesn't cause any enters-the-battlefield abilities to trigger."
            );
            etb(t, P0, n);
            made(t, P0, 3, "1/1 red Goblin creature");
            let mut t = TestGame::new(2);
            let up = ["Wastes", "Wastes", "Mountain", "Plains", "Swamp"];
            face_down_then_up(&mut t, n, K::Morph, &up);
            made(&t, P0, 3, "1/1 red Goblin creature");
        }),
        // "All Saprolings get +1/+1. Morph {3}{G}{G}. When this creature is turned face up,
        // create four 1/1 green Saproling creature tokens."
        ("Thelonite Hermit", |t, n| {
            cr!("702.37e", "708.8");
            etb(t, P0, n);
            no_tokens(t, "entering face up");
            let mut t = TestGame::new(2);
            let up = ["Wastes", "Wastes", "Wastes", "Forest", "Forest"];
            let h = face_down_then_up(&mut t, n, K::Morph, &up);
            made(&t, P0, 4, "2/2 green Saproling creature");
            bounce(&mut t, h);
            made(&t, P0, 4, "1/1 green Saproling creature");
        }),
        // "Disguise {R/W}{R/W}. When this creature is turned face up, create two tapped 1/1
        // white Dog creature tokens."
        ("Dog Walker", |t, n| {
            cr!("702.168d", "708.8");
            cast_resolve(t, P0, n, &[]);
            assert!(t.on_battlefield(t.named_on_battlefield(n)[0]));
            no_tokens(t, "cast and entering face up");
            let mut t = TestGame::new(2);
            face_down_then_up(&mut t, n, K::Disguise, &["Plains", "Mountain"]);
            made(&t, P0, 2, "tapped 1/1 white Dog creature");
        }),
        // "When this artifact enters or leaves the battlefield, create a 1/1 colorless Robot
        // artifact creature token."
        ("Mouser Foundry", |t, n| {
            cr!("603.6a", "603.6c", "603.10a");
            let c = etb(t, P0, n);
            made1(t, P0, "1/1 Robot artifact creature");
            let r = etb(t, P0, "Sol Ring");
            bounce(t, r);
            assert_eq!(ntok(t, P0), 1, "another artifact");
            bounce(t, c);
            made(t, P0, 2, "1/1 Robot artifact creature");
            dies(t, n);
            assert_eq!(ntok(t, P0), 3, "into a graveyard");
        }),
        // "When Momo leaves the battlefield, choose one — • Create a Food token. • Put a +1/+1
        // counter on target creature you control. • Scry 2."
        ("Momo, Playful Pet", |t, n| {
            cr!("603.6c", "700.2b", "115.1");
            let c = t.battlefield(P0, n);
            modes(t, &[0]);
            bounce(t, c);
            // Mode 2 has no target (Momo is gone): it can't be chosen.
            assert_eq!(last_modes(t), (vec![0, 2], 1, 1));
            let f = made1(t, P0, "Food artifact +1");
            assert!(scries(t).is_empty());
            food(t, f);
            let mut t = TestGame::new(2);
            let b = t.battlefield(P0, "Grizzly Bears");
            let b2 = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            modes(&mut t, &[1]);
            t.answer_targets(P0, &[obj(b)]);
            dies(&mut t, n);
            assert_eq!(last_modes(&t).0, vec![0, 1, 2]);
            offered_targets(&t, &[obj(b), obj(b2)], &[obj(theirs), obj(ring)]);
            assert_eq!(t.counters(b, "+1/+1"), 1);
            no_tokens(&t, "the second mode");
            assert!(scries(&t).is_empty());
            let mut t = TestGame::new(2);
            let (x, y) = (t.library_top(P0, "Forest"), t.library_top(P0, "Swamp"));
            modes(&mut t, &[2]);
            t.answer(P0, DecisionKind::Scry, Answer::Split(vec![x], vec![y]));
            dies(&mut t, n);
            assert_eq!(scries(&t), vec![2]);
            only_asked(&t, P0);
            assert_eq!(top(&t, P0), x);
            assert_eq!(t.g.player(P0).library[0], y, "on the bottom");
            no_tokens(&t, "the third mode");
        }),
        // "Fading 7. Remove a fade counter from this enchantment: Create a green Saproling
        // creature token. It has 'This token's power and toughness are each equal to the number
        // of fade counters on Saproling Burst.' When this enchantment leaves the battlefield,
        // destroy all tokens created with this enchantment. They can't be regenerated."
        ("Saproling Burst", |t, n| {
            cr!("603.6c", "701.19c", "701.8a", "702.32a");
            ruling!(
                "Saproling Burst",
                "Each token knows which Saproling Burst it came from."
            );
            // The tokens stay 1/1 or larger when the Bursts have no counters.
            t.battlefield(P0, "Glorious Anthem");
            let a = etb(t, P0, n);
            let b = etb(t, P0, n);
            assert_eq!((t.counters(a, "fade"), t.counters(b, "fade")), (7, 7));
            for e in [a, a, b] {
                act(t, P0, e, "remove a fade counter", &[]).expect("a fade counter");
                t.resolve_all();
            }
            let ts = all_tokens(t, P0);
            assert_eq!(ts.len(), 3);
            // Five fade counters on the first Burst, six on the second, and the Anthem.
            is_tok(t, P0, ts[0], "6/6 green Saproling creature +1");
            is_tok(t, P0, ts[1], "6/6 green Saproling creature +1");
            is_tok(t, P0, ts[2], "7/7 green Saproling creature +1");
            cast_resolve(t, P0, "Raise the Alarm", &[]);
            // A regeneration shield doesn't save a token.
            cast_resolve(t, P0, "Refresh", &[obj(ts[0])]);
            bounce(t, a);
            assert!(!t.on_battlefield(ts[0]) && !t.on_battlefield(ts[1]));
            assert_eq!(left_to(t, ts[0]), Some(Zone::Graveyard(P0)), "destroyed");
            assert!(t.on_battlefield(ts[2]), "the other Burst's token");
            assert_eq!(tokens(t, P0, "Soldier").len(), 2, "other tokens");
            // The shield would have worked against another destruction.
            cast_resolve(t, P0, "Refresh", &[obj(ts[2])]);
            kill(t, ts[2]);
            assert!(t.on_battlefield(ts[2]), "regenerated");
        }),
        // "{3}{G/P}: Transform this creature. Activate only as a sorcery." // "When this
        // creature transforms into Blightsower Thallid or dies, create a 1/1 green Phyrexian
        // Saproling creature token."
        ("Blightreaper Thallid // Blightsower Thallid", |t, n| {
            cr!("701.27a", "603.2e", "700.4");
            dies(t, n);
            no_tokens(t, "the front face dies");
            let c = t.battlefield(P0, n);
            t.lands(P0, "Forest", 4);
            act(t, P0, c, "transform", &[]).expect("transform");
            t.resolve_all();
            assert_eq!(t.obj_now(c).chars.name, "Blightsower Thallid");
            assert_eq!(t.pt(c), (3, 3));
            made1(t, P0, "1/1 green Phyrexian Saproling creature");
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            assert_eq!(ntok(t, P0), 1, "another creature died");
            // Another one transforms: only its own ability triggers.
            let d = t.battlefield(P0, n);
            t.lands(P0, "Forest", 4);
            act(t, P0, d, "transform", &[]).expect("transform");
            t.resolve_all();
            assert_eq!(ntok(t, P0), 2);
            t.g.exile_object(d, None);
            kill(t, c);
            made(t, P0, 3, "1/1 green Phyrexian Saproling creature");
            // Leaving without dying: nothing.
            let c = t.battlefield(P0, n);
            t.lands(P0, "Forest", 4);
            act(t, P0, c, "transform", &[]).expect("transform");
            t.resolve_all();
            assert_eq!(ntok(t, P0), 4);
            bounce(t, c);
            assert_eq!(ntok(t, P0), 4, "it didn't die");
        }),
    ]);
}

/// The X of a "When you cycle this card" ability is the cycling cost's X if that cost has one
/// (CR 107.3e), and X is asked for only once.
#[test]
fn a_cycle_trigger_uses_the_x_of_the_cycling_cost() {
    cr!("107.3e", "107.3f", "702.29c");
    // "Cycling {X}{1}{U}. When you cycle this card, create an X/X blue Shark creature token with
    // flying."
    let mut t = TestGame::new(2);
    let c = t.hand(P0, "Shark Typhoon");
    t.lands(P0, "Island", 5);
    t.answer(P0, DecisionKind::X, Answer::Number(3));
    act(&mut t, P0, c, "cycling", &[]).expect("cycling");
    t.resolve_all();
    made1(&t, P0, "3/3 blue Shark creature with flying");
    let asked = t.asked();
    let xs = asked
        .iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseX { .. }))
        .count();
    assert_eq!(xs, 1, "X is chosen as cycling is activated");
    // X = 0: a 0/0 Shark, which dies.
    ruling!(
        "Shark Typhoon",
        "You can choose 0 as the value of X in Shark Typhoon's cycling cost"
    );
    let mut t = TestGame::new(2);
    let c = t.hand(P0, "Shark Typhoon");
    t.lands(P0, "Island", 5);
    t.answer(P0, DecisionKind::X, Answer::Number(0));
    act(&mut t, P0, c, "cycling", &[]).expect("cycling");
    t.resolve_all();
    assert_eq!((created(&t), ntok(&t, P0), t.hand_size(P0)), (1, 0, 1));
    // "You may pay {0} rather than pay the cycling cost of the first card you cycle each
    // turn": the X of a cycling cost that has one is 0 then ...
    ruling!(
        "Gavi, Nest Warden",
        "If a cycling cost includes {X} and you pay an alternative activation cost of {0} instead, X is 0."
    );
    let gavi = |name: &str, x: i64| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Gavi, Nest Warden");
        let ring = t.battlefield(P1, "Sol Ring");
        let thopter = t.battlefield(P1, "Ornithopter");
        let c = t.hand(P0, name);
        let ls = t.lands(P0, "Plains", 5);
        t.answer(P0, DecisionKind::Option, Answer::Index(1));
        act(&mut t, P0, c, "cycling", &[]).expect("cycling");
        assert!(ls.iter().all(|l| !tapped(&t, *l)), "for {{0}}");
        // The X to choose if the trigger asks for one.
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::X, Answer::Number(x));
        t.answer(P0, DecisionKind::Number, Answer::Number(x));
        (t, ring, thopter)
    };
    let (mut t, ..) = gavi("Shark Typhoon", 3);
    t.resolve_all();
    assert_eq!((created(&t), ntok(&t, P0)), (1, 0), "a 0/0 Shark");
    let (mut t, ..) = gavi("Valor's Flagship", 3);
    t.resolve_all();
    assert_eq!((created(&t), t.hand_size(P0)), (0, 1), "no Pilots");
    // "Destroy up to X target artifacts."
    let (mut t, ring, thopter) = gavi("Rampaging War Mammoth", 2);
    t.answer_targets(P0, &[obj(ring), obj(thopter)]);
    t.resolve_all();
    assert!(t.on_battlefield(ring) && t.on_battlefield(thopter));
    // "Destroy up to one target artifact or enchantment with mana value X."
    let (mut t, ring, thopter) = gavi("Webstrike Elite", 1);
    t.answer_targets(P0, &[obj(thopter)]);
    t.resolve_all();
    offered_up_to(&t, (0, 1), &[obj(thopter)], &[obj(ring)]);
    assert!(t.on_battlefield(ring) && !t.on_battlefield(thopter));
    // ... and a card whose cycling cost has none has its trigger's own X.
    let (mut t, ..) = gavi("Decree of Justice", 3);
    t.resolve_all();
    made(&t, P0, 3, "1/1 white Soldier creature");
}
