//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that create
//! tokens when permanents enter, die or leave the battlefield, each alone keeping a
//! round-trip card from being verified. Each case provokes its trigger, checks exactly
//! what is created (count, types, colors, power and toughness, keywords, abilities), and
//! provokes a near miss for every qualifier of the trigger.

use super::vg4b_common::*;

#[test]
fn tokens_when_a_land_enters() {
    cr!("111.1", "603.2", "603.5", "603.6a", "603.7");
    cases(&[
        // "Landfall — Whenever a land you control enters, create a 2/2 green Bird creature
        // token with 'Whenever a land you control enters, this token gets +1/+0 until end
        // of turn.'"
        ("Chocobo Racetrack", |t, n| {
            ruling!("Chocobo Racetrack", "It triggers whenever you play a land, as well as whenever a spell or ability puts a land onto the battlefield under your control.");
            t.battlefield(P0, n);
            etb(t, P1, "Forest");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(ntok(t, P0), 0, "an opponent's land; not a land");
            let f = t.hand(P0, "Forest");
            t.play_land(P0, f).unwrap();
            t.resolve_all();
            let first = only(t, P0, 1, "2/2 green Bird creature +1", &[])[0];
            etb(t, P1, "Forest");
            assert_eq!(t.pt(first), (2, 2), "a land you control");
            etb(t, P0, "Forest");
            let both = all_tokens(t, P0);
            assert_eq!(both.len(), 2, "put onto the battlefield by an effect");
            let second = *both.iter().find(|x| **x != first).unwrap();
            assert_eq!(t.pt(first), (3, 2), "the Bird's own landfall");
            assert_eq!(t.pt(second), (2, 2), "it entered after the land");
            next_turn(t);
            only(t, P0, 2, "2/2 green Bird creature +1", &[]);
        }),
        // "Landfall — Whenever a land you control enters, you may pay {2}{R}. If you do,
        // create a 3/1 red Elemental creature token with trample and haste. Exile that
        // token at the beginning of the next end step."
        ("Akoum Stonewaker", |t, n| {
            cr!("513.2", "603.7a", "603.7b");
            ruling!("Akoum Stonewaker", "A landfall ability doesn't trigger if a permanent already on the battlefield becomes a land.");
            t.battlefield(P0, n);
            t.lands(P0, "Mountain", 3);
            t.lands(P1, "Mountain", 3);
            etb(t, P1, "Forest");
            let b = etb(t, P0, "Grizzly Bears");
            let song = t.battlefield(P0, "Song of the Dryads");
            attach(t, song, b);
            t.resolve_all();
            assert!(t.obj_now(b).is(CardType::Land), "the Bears are a Forest");
            assert_eq!(yn(t), 0, "an opponent's land; a creature; becoming a land");
            t.answer_yes(P0, false);
            etb(t, P0, "Plains");
            assert_eq!((yn(t), ntok(t, P0)), (1, 0), "declined");
            assert_eq!(untapped(t, P0, "Mountain"), 3);
            t.answer_yes(P0, true);
            etb(t, P0, "Plains");
            assert_eq!(
                (untapped(t, P0, "Mountain"), untapped(t, P0, "Plains")),
                (0, 2),
                "paid {{2}}{{R}}"
            );
            assert!(!tapped(t, b), "no more than that");
            only_asked(t, P0);
            let e = only(
                t,
                P0,
                1,
                "3/1 red Elemental creature",
                &[K::Trample, K::Haste],
            )[0];
            swing(t, &[(e, pl(P1))]);
            assert_eq!(t.life(P1), 17, "haste");
            assert!(t.on_battlefield(e));
            p0_end(t);
            assert_eq!(ntok(t, P0), 0);
            assert_eq!(went_to(t, e), Some(Zone::Exile), "exiled");
            t.advance_to(P1, Step::End);
            t.settle();
            assert_eq!(t.stack_len(), 0, "only at the next end step");
            // Created during an opponent's turn: the next end step is that turn's.
            let mut t2 = TestGame::new(2);
            t2.battlefield(P0, n);
            t2.lands(P0, "Mountain", 3);
            next_main(&mut t2, P1);
            t2.answer_yes(P0, true);
            etb(&mut t2, P0, "Plains");
            assert_eq!(ntok(&t2, P0), 1);
            t2.advance_to(P1, Step::End);
            t2.resolve_all();
            assert_eq!(ntok(&t2, P0), 0, "the next end step");
            // Created during an end step: the next turn's (CR 513.2).
            let mut t3 = TestGame::new(2);
            t3.battlefield(P0, n);
            t3.lands(P0, "Mountain", 3);
            t3.advance_to(P1, Step::End);
            t3.answer_yes(P0, true);
            etb(&mut t3, P0, "Plains");
            t3.advance_to(P0, Step::PrecombatMain);
            assert_eq!(ntok(&t3, P0), 1);
            t3.advance_to(P0, Step::End);
            t3.resolve_all();
            assert_eq!(ntok(&t3, P0), 0);
        }),
    ]);
}

#[test]
fn tokens_when_an_artifact_or_enchantment_enters() {
    cr!("111.1", "111.4", "115.4", "603.2", "603.5", "603.6a", "707.2", "709.5i");
    cases(&[
        // "Whenever a nontoken artifact you control enters, create a colorless artifact
        // token named Munitions with 'When this token leaves the battlefield, it deals 2
        // damage to any target.'"
        ("Weapons Manufacturing", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Grizzly Bears");
            p0_casts(t, "Strike It Rich", &[]);
            assert_eq!(tokens(t, P0, "Treasure").len(), 1);
            assert_eq!(
                ntok(t, P0),
                1,
                "an opponent's; a creature; a token artifact"
            );
            let ring = etb(t, P0, "Sol Ring");
            let ms = t.named_on_battlefield("Munitions");
            assert_eq!((ms.len(), ntok(t, P0)), (1, 2), "one Munitions");
            check_token(t, ms[0], "colorless artifact +1 named Munitions", &[]);
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            let other = t.battlefield(P0, "Sol Ring");
            bounce(t, other);
            assert!(target_choices(t, P0).is_empty(), "another permanent left");
            t.answer_targets(P0, &[obj(theirs)]);
            bounce(t, ms[0]);
            let o = last_targets(t);
            for e in [pl(P0), pl(P1), obj(mine), obj(theirs)] {
                assert!(o.contains(&e), "any target");
            }
            assert!(!o.contains(&obj(ring)), "not a noncreature artifact");
            assert_eq!(damage(t, theirs), 2);
            assert_eq!((damage(t, mine), t.life(P1)), (0, 20));
        }),
        // "Whenever a nontoken artifact you control enters, you may pay {1}{U}. If you do,
        // create a token that's a copy of that artifact."
        ("Replication Specialist", |t, n| {
            t.battlefield(P0, n);
            t.lands(P0, "Island", 4);
            t.lands(P1, "Island", 2);
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(yn(t), 0, "an opponent's artifact; a creature");
            t.answer_yes(P0, true);
            let ring = etb(t, P0, "Sol Ring");
            assert_eq!(yn(t), 1, "the token copy entering doesn't trigger it");
            assert_eq!(untapped(t, P0, "Island"), 2, "paid {{1}}{{U}}");
            let copy = only(t, P0, 1, "colorless artifact +1 named Sol Ring", &[])[0];
            assert_ne!(copy, ring);
            assert_eq!(t.obj_now(copy).chars.mana_value(), 1);
            t.activate(P0, copy, 0, &[]).expect("{T}: Add {C}{C}");
            assert_eq!(t.g.player(P0).mana_pool.count(ManaType::C), 2);
            next_main(t, P0);
            t.answer_yes(P0, false);
            etb(t, P0, "Memnite");
            assert_eq!((yn(t), ntok(t, P0)), (2, 1), "declined");
            assert_eq!(untapped(t, P0, "Island"), 4);
            only_asked(t, P0);
        }),
        // "Whenever another artifact you control enters, create a 2/2 colorless Robot
        // artifact creature token. This ability triggers only once each turn."
        ("Mechan Assembler", |t, n| {
            etb(t, P0, n);
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Glorious Anthem");
            assert_eq!(ntok(t, P0), 0, "itself; an opponent's; not an artifact");
            let a = t.named_on_battlefield("Glorious Anthem")[0];
            t.g.exile_object(a, None);
            etb(t, P0, "Sol Ring");
            only(t, P0, 1, "2/2 colorless Robot artifact creature", &[]);
            etb(t, P0, "Sol Ring");
            assert_eq!(ntok(t, P0), 1, "only once each turn (nor for the Robot)");
            next_turn(t);
            etb(t, P0, "Sol Ring");
            only(t, P0, 2, "2/2 colorless Robot artifact creature", &[]);
        }),
        // "Whenever one or more artifacts you control enter, create a 1/1 white Soldier
        // creature token with lifelink. This ability triggers only once each turn."
        ("Merry, Warden of Isengard", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Sol Ring");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(ntok(t, P0), 0, "an opponent's artifact; a creature");
            etb(t, P0, "Sol Ring");
            let s = only(t, P0, 1, "1/1 white Soldier creature", &[K::Lifelink])[0];
            etb(t, P0, "Sol Ring");
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            next_main(t, P0);
            swing(t, &[(s, pl(P1))]);
            assert_eq!((t.life(P0), t.life(P1)), (21, 19), "lifelink");
            // A later turn, and an artifact token.
            jump(t, P0);
            p0_casts(t, "Strike It Rich", &[]);
            assert_eq!(tokens(t, P0, "Soldier").len(), 2, "a new turn");
            assert_eq!(ntok(t, P0), 3);
        }),
        // "Eerie — Whenever an enchantment you control enters and whenever you fully unlock
        // a Room, create a 1/1 red Gremlin creature token."
        ("Gremlin Tamer", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Glorious Anthem");
            etb(t, P0, "Sol Ring");
            assert_eq!(ntok(t, P0), 0, "an opponent's enchantment; an artifact");
            etb(t, P0, "Crusade");
            only(t, P0, 1, "1/1 red Gremlin creature", &[]);
            // A Room with both doors locked: unlocking one of them isn't enough.
            ruling!("Gremlin Tamer", "triggers when a door becomes unlocked and the other door of that Room is already unlocked");
            let room = t.battlefield(P0, "Dazzling Theater // Prop Room");
            unlock(t, P0, room, 0);
            assert_eq!(ntok(t, P0), 1, "not fully unlocked");
            unlock(t, P0, room, 1);
            only(t, P0, 2, "1/1 red Gremlin creature", &[]);
            jump(t, P1);
            let theirs = t.battlefield(P1, "Dazzling Theater // Prop Room");
            unlock(t, P1, theirs, 0);
            unlock(t, P1, theirs, 1);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 2, "an opponent's Room");
            // It and two enchantments enter at the same time.
            ruling!("Gremlin Tamer", "If a permanent with an eerie ability enters at the same time as one or more enchantments, its ability will trigger for each of those enchantments.");
            let mut t2 = TestGame::new(2);
            enter_together(&mut t2, &[n, "Glorious Anthem", "Crusade"]);
            assert_eq!(ntok(&t2, P0), 2, "one for each enchantment");
        }),
        // "Eerie — Whenever an enchantment you control enters and whenever you fully unlock
        // a Room, create a 3/1 white Spirit creature token with flying."
        ("Ghostly Dancers", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Glorious Anthem");
            etb(t, P0, "Sol Ring");
            assert_eq!(ntok(t, P0), 0, "an opponent's enchantment; an artifact");
            // A Room cast as one half enters (an enchantment), its other door locked.
            let c = t.hand(P0, "Dazzling Theater // Prop Room");
            t.lands(P0, "Plains", 4);
            t.cast(P0, c).method(CastMethod::Half(0)).go();
            t.resolve_all();
            let room = t.g.current(c);
            assert!(t.on_battlefield(room));
            only(t, P0, 1, "3/1 white Spirit creature", &[K::Flying]);
            unlock(t, P0, room, 1);
            only(t, P0, 2, "3/1 white Spirit creature", &[K::Flying]);
            jump(t, P1);
            let theirs = t.battlefield(P1, "Dazzling Theater // Prop Room");
            unlock(t, P1, theirs, 0);
            unlock(t, P1, theirs, 1);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 2, "an opponent's Room");
        }),
    ]);
}

#[test]
fn tokens_when_a_creature_enters() {
    cr!("111.1", "603.2", "603.6a", "700.2b");
    cases(&[
        // "Whenever a nontoken creature you control enters, create a 2/2 white Unicorn
        // creature token."
        ("Blessed Sanctuary", |t, n| {
            t.battlefield(P0, n);
            etb(t, P1, "Grizzly Bears");
            etb(t, P0, "Sol Ring");
            p0_casts(t, "Raise the Alarm", &[]);
            assert_eq!(tokens(t, P0, "Soldier").len(), 2);
            assert_eq!(
                (ntok(t, P0), ntok(t, P1)),
                (2, 0),
                "an opponent's creature; an artifact; creature tokens"
            );
            etb(t, P0, "Grizzly Bears");
            let u = tokens(t, P0, "Unicorn");
            assert_eq!((u.len(), ntok(t, P0)), (1, 3), "nor for the Unicorn");
            assert_eq!(ntok(t, P1), 0);
            check_token(t, u[0], "2/2 white Unicorn creature", &[]);
        }),
        // "Whenever another nontoken Dragon you control enters, create a 5/5 red Dragon
        // creature token with flying."
        ("Lathliss, Dragon Queen", |t, n| {
            etb(t, P0, n);
            etb(t, P1, "Shivan Dragon");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(
                ntok(t, P0) + ntok(t, P1),
                0,
                "itself; an opponent's; a Bear"
            );
            etb(t, P0, "Shivan Dragon");
            // One: the token is a Dragon too, but not a nontoken one.
            only(t, P0, 1, "5/5 red Dragon creature", &[K::Flying]);
            ruling!("Lathliss, Dragon Queen", "If Lathliss enters at the same time as one or more other nontoken Dragons you control, its second ability will trigger once for each of those other Dragons.");
            let mut t2 = TestGame::new(2);
            enter_together(&mut t2, &[n, "Shivan Dragon", "Furnace Whelp"]);
            only(&t2, P0, 2, "5/5 red Dragon creature", &[K::Flying]);
        }),
        // "Whenever another nontoken Hero you control enters, choose one — • Create a 1/1
        // white Soldier creature token. • Creatures you control get +1/+1 until end of
        // turn."
        ("Black Panther, Vanguard", |t, n| {
            // Iron Man: "Whenever you cast a red spell, create a 2/1 colorless Robot Hero
            // artifact creature token with flying."
            t.battlefield(P0, "Iron Man, Tony Stark");
            etb(t, P0, n);
            etb(t, P1, "Ant-Man, Scott Lang");
            let b = etb(t, P0, "Grizzly Bears");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            p0_casts(t, "Lightning Bolt", &[pl(P1)]);
            assert_eq!(tokens(t, P0, "Hero").len(), 1);
            assert!(
                mode_choices(t).is_empty(),
                "itself; an opponent's Hero; a Bear; a token Hero"
            );
            mode(t, 0);
            let h = etb(t, P0, "Ant-Man, Scott Lang");
            let s = tokens(t, P0, "Soldier");
            assert_eq!((s.len(), ntok(t, P0), ntok(t, P1)), (1, 2, 0));
            check_token(t, s[0], "1/1 white Soldier creature", &[]);
            assert_eq!(t.pt(b), (2, 2), "one mode");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            mode(t, 1);
            let w = etb(t, P0, "Winter Soldier, Bucky Barnes");
            assert_eq!(mode_choices(t), vec![vec![0, 1], vec![0, 1]]);
            assert_eq!(ntok(t, P0), 2, "no other Soldier");
            for (c, pt) in [(b, (3, 3)), (h, (3, 3)), (w, (3, 3)), (s[0], (2, 2))] {
                assert_eq!(t.pt(c), pt);
            }
            assert_eq!(t.pt(theirs), (2, 2), "creatures you control");
            crew(t, copter, &[b]);
            assert_eq!(t.pt(copter), (3, 3), "it wasn't a creature");
            next_turn(t);
            assert_eq!((t.pt(b), t.pt(s[0])), ((2, 2), (1, 1)), "until end of turn");
        }),
    ]);
}

#[test]
fn tokens_when_a_creature_dies() {
    cr!("111.1", "603.2", "603.2c", "603.6c", "603.10a", "700.4");
    cases(&[
        // "Whenever a nontoken creature dies, you lose 1 life and create a Treasure token."
        ("Life Insurance", |t, n| {
            p0_casts(t, "Raise the Alarm", &[]);
            let ts = all_tokens(t, P0);
            t.battlefield(P0, n);
            let r = t.battlefield(P0, "Sol Ring");
            kill(t, ts[0]);
            kill(t, r);
            exile(t, ts[1]);
            let b = t.battlefield(P0, "Grizzly Bears");
            exile(t, b);
            assert_eq!(
                (t.life(P0), ntok(t, P0)),
                (20, 0),
                "a token; an artifact; exiled"
            );
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P1, "Grizzly Bears");
            wrath(t, &[a, b]);
            assert_eq!(
                (t.life(P0), t.life(P1)),
                (18, 20),
                "you lose 1 life for each"
            );
            let ts = treasures(t, P0, 2);
            assert_eq!(ntok(t, P1), 0);
            spend_treasure(t, ts[0]);
        }),
        // "Whenever a nontoken creature you control dies, create a 1/1 white Spirit
        // creature token with flying."
        ("Abzan Ascendancy", |t, n| {
            t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            wrath(t, &[theirs, r]);
            let ex = t.battlefield(P0, "Grizzly Bears");
            exile(t, ex);
            assert_eq!(
                ntok(t, P0),
                0,
                "an opponent's creature; an artifact; exiled"
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            let s = only(t, P0, 1, "1/1 white Spirit creature", &[K::Flying])[0];
            kill(t, s);
            assert_eq!(ntok(t, P0), 0, "a token");
        }),
        // "Whenever a nontoken creature you control with a +1/+1 counter on it dies, create
        // a 1/1 white Human Soldier creature token."
        ("Rayblade Trooper", |t, n| {
            let c = with_p1p1(t, P0, n, 1);
            let theirs = with_p1p1(t, P1, "Grizzly Bears", 1);
            let plain = t.battlefield(P0, "Grizzly Bears");
            let stunned = t.battlefield(P0, "Hill Giant");
            t.g.add_counters(obj(stunned), "stun", 1, None);
            let ring = with_p1p1(t, P0, "Sol Ring", 1);
            p0_casts(t, "Raise the Alarm", &[]);
            let ts = all_tokens(t, P0);
            t.g.add_counters(obj(ts[0]), "+1/+1", 1, None);
            wrath(t, &[theirs, plain, stunned, ring, ts[0], ts[1]]);
            assert_eq!(departures(t), 6);
            let ex = with_p1p1(t, P0, "Grizzly Bears", 1);
            exile(t, ex);
            assert_eq!(
                ntok(t, P0),
                0,
                "an opponent's; without a counter; another counter; an artifact; a token; exiled"
            );
            let a = with_p1p1(t, P0, "Grizzly Bears", 1);
            let plain = t.battlefield(P0, "Grizzly Bears");
            ruling!("Rayblade Trooper", "This includes Rayblade Trooper itself if it had a +1/+1 counter on it when it died.");
            wrath(t, &[a, plain, c]);
            only(t, P0, 2, "1/1 white Human Soldier creature", &[]);
        }),
        // "Whenever an attacking creature you control or a blocking creature an opponent
        // controls dies, create a 2/2 black Zombie creature token."
        ("Death Tyrant", |t, n| {
            t.battlefield(P0, n);
            let zombie = "2/2 black Zombie creature";
            let att = t.battlefield(P0, "Hill Giant");
            let home = t.battlefield(P0, "Hill Giant");
            let bl = t.battlefield(P1, "Hill Giant");
            let idle = t.battlefield(P1, "Hill Giant");
            let (att2, bl2) = (
                t.battlefield(P0, "Hill Giant"),
                t.battlefield(P1, "Hill Giant"),
            );
            declare(t, &[(att, pl(P1)), (att2, pl(P1))]);
            block(t, P1, &[(bl, att), (bl2, att2)]);
            go_to(t, Step::DeclareBlockers);
            assert!(t.g.is_blocking(bl));
            wrath(t, &[home, idle]);
            assert_eq!(ntok(t, P0), 0, "neither attacking nor blocking");
            exile(t, bl2);
            exile(t, att2);
            assert_eq!(ntok(t, P0), 0, "exiled");
            kill(t, bl);
            only(t, P0, 1, zombie, &[]);
            kill(t, att);
            only(t, P0, 2, zombie, &[]);
            // An opponent's attacker and your blocker don't count.
            next_main(t, P1);
            let att = t.battlefield(P1, "Hill Giant");
            let bl = t.battlefield(P0, "Hill Giant");
            declare(t, &[(att, pl(P0))]);
            block(t, P0, &[(bl, att)]);
            go_to(t, Step::DeclareBlockers);
            assert!(t.g.is_blocking(bl));
            wrath(t, &[att, bl]);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 2);
            // Itself, attacking.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            declare(&mut t2, &[(c, pl(P1))]);
            go_to(&mut t2, Step::DeclareAttackers);
            kill(&mut t2, c);
            only(&t2, P0, 1, zombie, &[]);
        }),
        // "Whenever another nontoken creature you control dies, create a 1/1 colorless
        // Eldrazi Scion creature token. It has 'Sacrifice this token: Add {C}.'"
        ("Sifter of Skulls", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let r = t.battlefield(P0, "Sol Ring");
            wrath(t, &[theirs, r]);
            let ex = t.battlefield(P0, "Grizzly Bears");
            exile(t, ex);
            assert_eq!(
                ntok(t, P0),
                0,
                "an opponent's creature; an artifact; exiled"
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            let s = only(t, P0, 1, "1/1 colorless Eldrazi Scion creature +1", &[])[0];
            sac_for_c(t, s);
            t.resolve_all();
            assert_eq!(ntok(t, P0), 0, "a token");
            kill(t, c);
            assert_eq!(ntok(t, P0), 0, "itself");
        }),
        // "Whenever one or more nontoken creatures die, create a 2/2 black Zombie creature
        // token with decayed. This ability triggers only once each turn."
        ("Ghoulish Procession", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Raise the Alarm", &[]);
            let mut dead = all_tokens(t, P0);
            dead.push(t.battlefield(P0, "Sol Ring"));
            wrath(t, &dead);
            let ex = t.battlefield(P0, "Grizzly Bears");
            exile(t, ex);
            assert_eq!(ntok(t, P0), 0, "tokens; an artifact; exiled");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            kill(t, theirs);
            let z = only(t, P0, 1, "2/2 black Zombie creature", &[K::Decayed])[0];
            assert!(!t.g.can_block_at_all(z), "decayed: it can't block");
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            next_main(t, P0);
            ruling!(
                "Ghoulish Procession",
                "Once a creature with decayed attacks, it will be sacrificed at end of combat"
            );
            swing(t, &[(z, pl(P1))]);
            assert_eq!(t.life(P1), 18);
            assert!(!t.on_battlefield(z), "sacrificed at end of combat");
            assert_eq!(ntok(t, P0), 0, "a token");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            wrath(t, &[a, b]);
            assert_eq!(ntok(t, P0), 1, "a new turn: one for both");
        }),
        // "Creature tokens you control get +1/+1. Whenever one or more nontoken creatures
        // you control die, create a 2/1 white and black Inkling creature token with flying.
        // This ability triggers only once each turn."
        ("Dramatic Finale", |t, n| {
            t.battlefield(P0, n);
            p0_casts(t, "Raise the Alarm", &[]);
            let mut dead = all_tokens(t, P0);
            dead.push(t.battlefield(P1, "Grizzly Bears"));
            dead.push(t.battlefield(P0, "Sol Ring"));
            wrath(t, &dead);
            let ex = t.battlefield(P0, "Grizzly Bears");
            exile(t, ex);
            assert_eq!(
                ntok(t, P0),
                0,
                "tokens; an opponent's creature; an artifact; exiled"
            );
            let a = t.battlefield(P0, "Grizzly Bears");
            kill(t, a);
            // A 2/1, with +1/+1 as a creature token you control.
            only(
                t,
                P0,
                1,
                "3/2 white and black Inkling creature",
                &[K::Flying],
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(t.pt(b), (2, 2), "not a token");
            kill(t, b);
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            next_turn(t);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            wrath(t, &[a, b]);
            assert_eq!(ntok(t, P0), 2, "a new turn: one for both");
        }),
    ]);
}

#[test]
fn tokens_when_a_permanent_leaves() {
    cr!("111.1", "603.2", "603.6c", "603.10a");
    cases(&[
        // "Whenever another nontoken creature you control leaves the battlefield, put a
        // +1/+1 counter on Tokka & Rahzar and create a Treasure token. This ability
        // triggers only once each turn."
        ("Tokka & Rahzar, Unsupervised", |t, n| {
            p0_casts(t, "Raise the Alarm", &[]);
            let ts = all_tokens(t, P0);
            let c = t.battlefield(P0, n);
            bounce(t, ts[0]);
            kill(t, ts[1]);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            bounce(t, theirs);
            let r = t.battlefield(P0, "Sol Ring");
            bounce(t, r);
            assert_eq!(
                (ntok(t, P0), t.pt(c)),
                (0, (3, 3)),
                "tokens; an opponent's creature; an artifact"
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            bounce(t, b);
            let ts = treasures(t, P0, 1);
            assert_eq!(t.counters(c, "+1/+1"), 1);
            assert_eq!(t.pt(c), (4, 4));
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            assert_eq!((ntok(t, P0), t.pt(c)), (1, (4, 4)), "only once each turn");
            spend_treasure(t, ts[0]);
            next_turn(t);
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            assert_eq!((ntok(t, P0), t.pt(c)), (1, (5, 5)), "a new turn");
            next_turn_of(t, P0);
            bounce(t, c);
            assert_eq!(ntok(t, P0), 1, "itself");
        }),
        // "Other creatures you control get +1/+0. Whenever another permanent you control
        // leaves the battlefield during your turn, create a 1/1 white Ally creature token.
        // This ability triggers only once each turn."
        ("Suki, Courageous Rescuer", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Sol Ring");
            bounce(t, theirs);
            assert_eq!(ntok(t, P0), 0, "an opponent's permanent");
            let r = t.battlefield(P0, "Sol Ring");
            bounce(t, r);
            // A 1/1, with +1/+0 as another creature you control.
            let a = only(t, P0, 1, "2/1 white Ally creature", &[])[0];
            let r = t.battlefield(P0, "Sol Ring");
            bounce(t, r);
            assert_eq!(ntok(t, P0), 1, "only once each turn");
            next_turn(t);
            let r = t.battlefield(P0, "Sol Ring");
            bounce(t, r);
            assert_eq!(ntok(t, P0), 1, "an opponent's turn");
            next_main(t, P0);
            kill(t, a);
            assert_eq!(ntok(t, P0), 1, "a new turn: a token is a permanent too");
            next_main(t, P0);
            kill(t, c);
            only(t, P0, 1, "1/1 white Ally creature", &[]);
        }),
    ]);
}

#[test]
fn tokens_when_it_or_another_enters() {
    cr!("111.1", "118.12", "603.2", "603.5", "603.6a");
    cases(&[
        // "Rally — Whenever this creature or another Ally you control enters, you may pay {1}.
        // If you do, create a 1/1 green Plant creature token."
        ("Grovetender Druids", |t, n| {
            t.lands(P0, "Wastes", 3);
            t.lands(P1, "Wastes", 1);
            t.answer_yes(P0, true);
            etb(t, P0, n);
            only(t, P0, 1, "1/1 green Plant creature", &[]);
            etb(t, P1, "Expedition Envoy");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(yn(t), 1, "an opponent's Ally; not an Ally");
            t.answer_yes(P0, true);
            etb(t, P0, "Expedition Envoy");
            only(t, P0, 2, "1/1 green Plant creature", &[]);
            assert_eq!(untapped(t, P0, "Wastes"), 1);
            t.answer_yes(P0, false);
            etb(t, P0, "Expedition Envoy");
            assert_eq!((yn(t), ntok(t, P0)), (3, 2), "declined");
            only_asked(t, P0);
            assert_eq!(untapped(t, P0, "Wastes"), 1);
            ruling!("Grovetender Druids", "that ability will trigger once for each of those creatures and once for the creature with the ability itself.");
            let mut t2 = TestGame::new(2);
            t2.lands(P0, "Wastes", 4);
            for _ in 0..3 {
                t2.answer_yes(P0, true);
            }
            enter_together(&mut t2, &[n, "Expedition Envoy", "Kyoshi Warrior Guard"]);
            assert_eq!((yn(&t2), ntok(&t2, P0)), (3, 3));
        }),
        // "Whenever Jedit Ojanen or another legendary creature you control enters, you may pay
        // {G}. If you do, create a 2/2 green Cat Warrior creature token with forestwalk."
        ("Jedit Ojanen, Mercenary", |t, n| {
            cr!("702.14c");
            t.lands(P0, "Forest", 3);
            t.battlefield(P1, "Tranquil Thicket");
            t.answer_yes(P0, true);
            etb(t, P0, n);
            let c = only(t, P0, 1, "2/2 green Cat Warrior creature", &[K::Landwalk])[0];
            etb(t, P1, "Yargle, Goliath of Otaria");
            etb(t, P0, "Grizzly Bears");
            let r = etb(t, P0, "Mox Amber");
            assert!(t.obj_now(r).chars.is_legendary());
            assert_eq!(yn(t), 1, "an opponent's; not legendary; not a creature");
            t.answer_yes(P0, true);
            etb(t, P0, "Yargle, Goliath of Otaria");
            only(t, P0, 2, "2/2 green Cat Warrior creature", &[K::Landwalk]);
            assert_eq!(untapped(t, P0, "Forest"), 1);
            t.answer_yes(P0, false);
            etb(t, P0, "Sivitri Scarzam");
            assert_eq!((yn(t), ntok(t, P0)), (3, 2), "declined");
            assert_eq!(untapped(t, P0, "Forest"), 1);
            only_asked(t, P0);
            // Forestwalk: it can't be blocked once P1 controls a Forest (not another land).
            let bl = t.battlefield(P1, "Grizzly Bears");
            declare(t, &[(c, pl(P1))]);
            t.g.objects[c.0 as usize].summoning_sick = false;
            go_to(t, Step::DeclareAttackers);
            assert!(t.g.can_block(bl, c));
            t.battlefield(P1, "Forest");
            assert!(!t.g.can_block(bl, c));
        }),
        // "Whenever this creature or another nontoken Phyrexian you control enters, create X
        // 3/3 colorless Phyrexian Golem artifact creature tokens, where X is the number of
        // opponents you have. Golems you control have indestructible."
        ("Darksteel Splicer", |t, n| {
            *t = TestGame::new(4);
            let golem = "3/3 colorless Phyrexian Golem artifact creature";
            etb(t, P0, n);
            // The tokens are Phyrexians too, but tokens.
            only(t, P0, 3, golem, &[K::Indestructible]);
            etb(t, P1, "Phyrexian Walker");
            etb(t, P0, "Grizzly Bears");
            assert_eq!(ntok(t, P0) + ntok(t, P1), 3, "an opponent's; a Bear");
            etb(t, P0, "Phyrexian Walker");
            only(t, P0, 6, golem, &[K::Indestructible]);
        }),
    ]);
}

#[test]
fn tokens_when_it_or_another_dies() {
    cr!("111.1", "603.2", "603.6c", "603.10a", "700.4");
    cases(&[
        // "Whenever this creature or another creature you control with mana value 4 or greater
        // dies, create two 1/1 green and white Citizen creature tokens."
        ("Caldaia Guardian", |t, n| {
            cr!("202.3");
            let c = t.battlefield(P0, n);
            let citizen = "1/1 green and white Citizen creature";
            let a = t.battlefield(P0, "Gnarled Mass");
            let b = t.battlefield(P1, "Hill Giant");
            let r = t.battlefield(P0, "Hedron Archive");
            wrath(t, &[a, b, r]);
            let ex = t.battlefield(P0, "Hill Giant");
            exile(t, ex);
            assert_eq!(
                ntok(t, P0) + ntok(t, P1),
                0,
                "mana value 3; an opponent's; a noncreature with mana value 4; exiled"
            );
            let b = t.battlefield(P0, "Hill Giant");
            kill(t, b);
            only(t, P0, 2, citizen, &[]);
            let b = t.battlefield(P0, "Craw Wurm");
            kill(t, b);
            only(t, P0, 4, citizen, &[]);
            // Itself.
            kill(t, c);
            only(t, P0, 6, citizen, &[]);
            // Itself, whatever its mana value: 3, with a Sea-Dasher Octopus on top of it.
            let mut t2 = TestGame::new(2);
            let c = t2.battlefield(P0, n);
            let ch = t2.battlefield(P0, "Amoeboid Changeling");
            act(&mut t2, P0, ch, "loses all creature types", &[obj(c)]).unwrap();
            t2.resolve_all();
            mutate(&mut t2, "Sea-Dasher Octopus", "Island", 2, c, true);
            assert_eq!(t2.obj_now(c).chars.mana_value(), 3);
            kill(&mut t2, c);
            only(&t2, P0, 2, citizen, &[]);
        }),
        // "Flying. Whenever Millicent or another nontoken Spirit you control dies or deals
        // combat damage to a player, create a 1/1 white Spirit creature token with flying."
        ("Millicent, Restless Revenant", |t, n| {
            cr!("510.2");
            let spirit = "1/1 white Spirit creature";
            let c = t.battlefield(P0, n);
            let g = t.battlefield(P0, "Gnarled Mass");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let pw = t.battlefield(P1, "Chandra Nalaar");
            let theirs = t.battlefield(P1, "Gnarled Mass");
            for x in [c, g] {
                assert_eq!(damage_triggers(t, x, pl(P0), true), 1, "a player");
            }
            swing(t, &[(bear, pl(P1)), (c, obj(pw))]);
            assert_eq!(t.life(P1), 18);
            t.g.deal_damage(c, obj(theirs), 1, true);
            t.g.deal_damage(c, pl(P1), 1, false);
            t.resolve_all();
            assert_eq!((damage(t, theirs), t.life(P1)), (1, 17));
            wrath(t, &[bear, theirs]);
            let ex = t.battlefield(P0, "Gnarled Mass");
            exile(t, ex);
            assert_eq!(
                ntok(t, P0) + ntok(t, P1),
                0,
                "a Bear; damage to a planeswalker or a creature; noncombat damage; an \
                 opponent's Spirit; exiled"
            );
            next_main(t, P1);
            let theirs = t.battlefield(P1, "Gnarled Mass");
            swing(t, &[(theirs, pl(P0))]);
            assert_eq!(t.life(P0), 17);
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "an opponent's Spirit");
            next_main(t, P0);
            swing(t, &[(c, pl(P1)), (g, pl(P1))]);
            let ts = only(t, P0, 2, spirit, &[K::Flying]);
            next_main(t, P0);
            let life = t.life(P1);
            swing(t, &[(ts[0], pl(P1))]);
            assert_eq!((t.life(P1), ntok(t, P0)), (life - 1, 2), "a token's damage");
            wrath(t, &ts);
            assert_eq!(ntok(t, P0), 0, "tokens dying");
            kill(t, g);
            only(t, P0, 1, spirit, &[K::Flying]);
            kill(t, c);
            only(t, P0, 2, spirit, &[K::Flying]);
        }),
        // "Whenever this creature or another nontoken Vampire you control dies, create a
        // Treasure token."
        ("Scion of Opulence", |t, n| {
            let c = t.battlefield(P0, n);
            p0_casts(t, "Queen's Commission", &[]);
            let mut dead = tokens(t, P0, "Vampire");
            assert_eq!(dead.len(), 2);
            dead.push(t.battlefield(P1, "Highborn Vampire"));
            dead.push(t.battlefield(P0, "Grizzly Bears"));
            wrath(t, &dead);
            let ex = t.battlefield(P0, "Highborn Vampire");
            exile(t, ex);
            assert_eq!(
                ntok(t, P0),
                0,
                "tokens; an opponent's Vampire; a Bear; exiled"
            );
            let v = t.battlefield(P0, "Highborn Vampire");
            kill(t, v);
            let ts = treasures(t, P0, 1);
            spend_treasure(t, ts[0]);
            kill(t, c);
            treasures(t, P0, 1);
        }),
        // "Whenever The Ghoul or another nontoken Zombie or Mutant you control dies, target
        // player gets two rad counters. If that player is you, create a Treasure token."
        ("The Ghoul, Gunslinger", |t, n| {
            cr!("115.1");
            *t = TestGame::new(3);
            let rad =
                |t: &TestGame, p: PlayerId| t.g.player(p).counters.get("rad").copied().unwrap_or(0);
            let c = t.battlefield(P0, n);
            p0_casts(t, "Stir the Sands", &[]);
            let mut dead = tokens(t, P0, "Zombie");
            assert_eq!(dead.len(), 3);
            dead.push(t.battlefield(P1, "Warpath Ghoul"));
            dead.push(t.battlefield(P0, "Grizzly Bears"));
            wrath(t, &dead);
            let ex = t.battlefield(P0, "Warpath Ghoul");
            exile(t, ex);
            assert!(
                target_choices(t, P0).is_empty(),
                "tokens; an opponent's; a Bear; exiled"
            );
            t.answer_targets(P0, &[pl(P1)]);
            let z = t.battlefield(P0, "Warpath Ghoul");
            kill(t, z);
            assert!(exactly(&last_targets(t), &[pl(P0), pl(P1), pl(P2)]));
            assert_eq!((rad(t, P0), rad(t, P1), rad(t, P2)), (0, 2, 0));
            assert_eq!(ntok(t, P0) + ntok(t, P1), 0, "that player isn't you");
            t.answer_targets(P0, &[pl(P0)]);
            let m = t.battlefield(P0, "Incurable Ogre");
            kill(t, m);
            assert_eq!((rad(t, P0), rad(t, P1), rad(t, P2)), (2, 2, 0));
            let ts = treasures(t, P0, 1);
            spend_treasure(t, ts[0]);
            t.answer_targets(P0, &[pl(P0)]);
            kill(t, c);
            assert_eq!(rad(t, P0), 4);
            treasures(t, P0, 1);
        }),
        // "Whenever this creature or another nontoken Zombie you control dies, create a 2/2
        // black Zombie creature token."
        ("Headless Rider", |t, n| {
            let c = t.battlefield(P0, n);
            let theirs = t.battlefield(P1, "Warpath Ghoul");
            let b = t.battlefield(P0, "Grizzly Bears");
            wrath(t, &[theirs, b]);
            let ex = t.battlefield(P0, "Warpath Ghoul");
            exile(t, ex);
            assert_eq!(ntok(t, P0), 0, "an opponent's Zombie; a Bear; exiled");
            let z = t.battlefield(P0, "Warpath Ghoul");
            kill(t, z);
            let z = only(t, P0, 1, "2/2 black Zombie creature", &[])[0];
            kill(t, z);
            assert_eq!(ntok(t, P0), 0, "a token");
            kill(t, c);
            only(t, P0, 1, "2/2 black Zombie creature", &[]);
        }),
        // "Whenever Splinter or another nontoken creature you control leaves the battlefield,
        // create a Mutagen token."
        ("Splinter, the Mentor", |t, n| {
            p0_casts(t, "Raise the Alarm", &[]);
            let ts = all_tokens(t, P0);
            let c = t.battlefield(P0, n);
            bounce(t, ts[0]);
            kill(t, ts[1]);
            let theirs = t.battlefield(P1, "Grizzly Bears");
            bounce(t, theirs);
            let r = t.battlefield(P0, "Sol Ring");
            bounce(t, r);
            assert_eq!(ntok(t, P0), 0, "tokens; an opponent's; an artifact");
            let b = t.battlefield(P0, "Grizzly Bears");
            bounce(t, b);
            let m = only(t, P0, 1, MUTAGEN, &[])[0];
            use_mutagen(t, m, c);
            let b = t.battlefield(P0, "Grizzly Bears");
            kill(t, b);
            only(t, P0, 1, MUTAGEN, &[]);
            bounce(t, c);
            only(t, P0, 2, MUTAGEN, &[]);
        }),
    ]);
}
