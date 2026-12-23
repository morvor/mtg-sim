//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger when a permanent
//! enters and grant keywords, control or protection, each alone keeping a round-trip card
//! from being verified. Each case checks that another permanent's entering doesn't trigger
//! the ability, exactly which targets were offered, what the keyword does in play, and that
//! it's gone the next turn.

use super::vg4j_common::*;

/// The usual candidates: P0's Grizzly Bears and Hill Giant, P1's Runeclaw Bear, and P0's Sol
/// Ring (never a creature).
struct Board {
    b: ObjectId,
    g: ObjectId,
    theirs: ObjectId,
    ring: ObjectId,
}

fn board(t: &mut TestGame) -> Board {
    Board {
        b: t.battlefield(P0, "Grizzly Bears"),
        g: t.battlefield(P0, "Hill Giant"),
        theirs: t.battlefield(P1, "Runeclaw Bear"),
        ring: t.battlefield(P0, "Sol Ring"),
    }
}

/// `n` enters for P0, its ability (the only one that triggers) targeting `at`; then another
/// permanent of its kinds enters (a Memnite) and nothing triggers.
fn enters_at(t: &mut TestGame, n: &str, at: ObjectId) -> ObjectId {
    aim(t, at);
    let c = enters(t, P0, n, 1);
    let m = enters(t, P0, "Memnite", 0);
    vanish(t, m);
    c
}

#[test]
fn it_enters_and_another_target_creature_gains_a_keyword() {
    cr!("603.6a", "603.3d", "115.1d", "611.2a", "514.2");
    cases(&[
        // "Flying. When Starling enters, another target creature you control gains flying
        // until end of turn."
        ("Starling, Aerial Ally", |t, n| {
            cr!("702.9b");
            let x = board(t);
            let giant = t.battlefield(P1, "Hill Giant");
            enters_at(t, n, x.b);
            only_targets(t, &[x.b, x.g]);
            assert!(!kw(t, x.g, K::Flying));
            assert!(!could_block(t, x.b, giant));
            wears_off(t, x.b, (2, 2), (2, 2), &[K::Flying]);
            next_main(t, P0);
            assert!(could_block(t, x.b, giant), "it's over");
        }),
        // "When this creature enters, another target creature you control gains hexproof until
        // end of turn." (Flash)
        ("Void Grafter", |t, n| {
            cr!("702.11b", "608.2b", "702.8a");
            let x = board(t);
            // In response to P1's Murder.
            cast_n(t, P1, "Murder", &[obj(x.b)], 0);
            aim(t, x.b);
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve();
            stacked(t, 2, "it entered, above the Murder");
            only_targets(t, &[x.b, x.g]);
            t.resolve_all();
            assert!(t.on_battlefield(x.b) && t.in_graveyard(P1, "Murder"));
            is_hexproof(t, x.b, P1);
            let c = t.g.current(c);
            assert!(can_aim(t, P1, x.g) && can_aim(t, P1, c));
            enters(t, P0, "Memnite", 0);
            wears_off(t, x.b, (2, 2), (2, 2), &[K::Hexproof]);
            assert!(can_aim(t, P1, x.b));
        }),
        // "Lifelink. When this creature enters, another target creature you control gains
        // lifelink until end of turn."
        ("Scourge of the Undercity", |t, n| {
            cr!("702.15b");
            let x = board(t);
            enters_at(t, n, x.b);
            only_targets(t, &[x.b, x.g]);
            swing(t, P1, &[x.b, x.g]);
            assert_eq!(lives(t), [22, 15]);
            wears_off(t, x.b, (2, 2), (2, 2), &[K::Lifelink]);
        }),
    ]);
}

#[test]
fn an_equipment_or_aura_enters_and_its_creature_gains_a_keyword() {
    cr!("603.6a", "701.3a", "301.5", "611.2a", "514.2");
    cases(&[
        // "When this Equipment enters, attach it to target creature you control. If that
        // creature is an Assassin, it gains deathtouch until end of turn. Equipped creature
        // gets +1/+0 and has first strike."
        ("Hidden Blade", |t, n| {
            cr!("608.2c", "702.2b");
            let x = board(t);
            let a = t.battlefield(P0, "Royal Assassin");
            let wurm = t.battlefield(P1, "Craw Wurm");
            let e = enters_at(t, n, a);
            only_targets(t, &[x.b, x.g, a]);
            assert!(attached(t, e, a));
            assert!(kw(t, a, K::Deathtouch) && t.pt(a) == (2, 1));
            assert_eq!(clash(t, a, wurm), (true, false));
            wears_off(t, a, (2, 1), (2, 1), &[K::Deathtouch]);
            assert!(attached(t, e, a) && kw(t, a, K::FirstStrike));
            // Not an Assassin.
            next_main(t, P0);
            let e = enters_at(t, n, x.b);
            assert!(attached(t, e, x.b) && !kw(t, x.b, K::Deathtouch));
            assert_eq!(t.pt(x.b), (3, 2));
            // Its target gone, it stays unattached.
            aim(t, x.g);
            let e = t.enter(P0, n);
            stacked(t, 1, "it entered");
            moves(t, x.g, Zone::Exile);
            assert!(t.on_battlefield(e) && t.obj(e).attached_to.is_none());
        }),
        // "When this Equipment enters, attach it to target creature you control. That creature
        // gains double strike until end of turn. Equipped creature gets +1/+1."
        ("Twin Blades", |t, n| {
            cr!("702.4b");
            let x = board(t);
            let e = enters_at(t, n, x.b);
            only_targets(t, &[x.b, x.g]);
            assert!(attached(t, e, x.b) && !kw(t, x.g, K::DoubleStrike));
            swing(t, P1, &[x.b]);
            assert_eq!(lives(t), [20, 14]);
            wears_off(t, x.b, (3, 3), (3, 3), &[K::DoubleStrike]);
            // The creature gained it, not whatever the Equipment is attached to.
            next_main(t, P0);
            let e = enters_at(t, n, x.b);
            attach(t, e, x.g);
            assert_eq!([x.b, x.g].map(|c| kw(t, c, K::DoubleStrike)), [true, false]);
        }),
        // "When this Equipment enters, attach it to target creature you control. That creature
        // gains hexproof until end of turn. Equipped creature gets +1/+2."
        ("Illvoi Light Jammer", |t, n| {
            cr!("702.11b");
            let x = board(t);
            let e = enters_at(t, n, x.b);
            only_targets(t, &[x.b, x.g]);
            assert!(attached(t, e, x.b));
            is_hexproof(t, x.b, P1);
            assert!(can_aim(t, P1, x.g));
            wears_off(t, x.b, (3, 4), (3, 4), &[K::Hexproof]);
            assert!(can_aim(t, P1, x.b));
        }),
        // "When this Aura enters, enchanted creature gains trample and indestructible until end
        // of turn. Enchanted creature gets +2/+0."
        ("Gilt-Leaf's Embrace", |t, n| {
            cr!("702.19b", "702.12b", "303.4");
            let x = board(t);
            cast_n(t, P0, n, &[obj(x.b)], 0);
            t.resolve();
            stacked(t, 1, "it entered");
            assert!(!kw(t, x.b, K::Trample));
            t.resolve_all();
            for k in [K::Trample, K::Indestructible] {
                assert_eq!(
                    [x.b, x.g, x.theirs].map(|c| kw(t, c, k)),
                    [true, false, false]
                );
            }
            // Another Aura.
            cast_n(t, P0, "Holy Strength", &[obj(x.g)], 0);
            t.resolve();
            stacked(t, 0, "another Aura entered");
            assert!(!kw(t, x.g, K::Trample));
            assert_eq!(tramples(t, x.b, x.theirs, 2), 2, "trample");
            assert!(!t.on_battlefield(x.theirs) && t.on_battlefield(x.b));
            cant_be_destroyed(t, x.b);
            // The creature keeps them without the Aura.
            let e = t.named_on_battlefield(n)[0];
            vanish(t, e);
            wears_off(t, x.b, (2, 2), (2, 2), &[K::Trample, K::Indestructible]);
        }),
        // "When this Aura enters, if enchanted creature has toxic, that creature gains hexproof
        // until end of turn. Enchanted creature gets +2/+2."
        ("Maze's Mantle", |t, n| {
            cr!("603.4", "702.11b", "303.4");
            let x = board(t);
            let s = t.battlefield(P0, "Branchblight Stalker");
            cast_n(t, P0, n, &[obj(x.b)], 0);
            t.resolve();
            stacked(t, 0, "the Bears have no toxic");
            cast_n(t, P0, n, &[obj(s)], 0);
            t.resolve();
            stacked(t, 1, "it has toxic");
            t.resolve_all();
            is_hexproof(t, s, P1);
            assert!(can_aim(t, P1, x.b));
            wears_off(t, s, (5, 3), (5, 3), &[K::Hexproof]);
            assert!(can_aim(t, P1, s));
            // It loses toxic before the ability resolves.
            let c = pay(t, P0, n);
            t.cast(P0, c).target(s).go();
            t.resolve();
            stacked(t, 1, "it has toxic");
            cast_resolve_top(t, P1, "Turn to Frog", obj(s));
            t.resolve_all();
            assert!(!kw(t, s, K::Hexproof) && can_aim(t, P1, s));
        }),
        // "A Test of Your Reflexes! — When this Equipment enters, you may attach it to target
        // creature you control. If you do, that creature gains first strike until end of turn
        // and must be blocked this turn if able. Equipped creature gets +2/+1."
        ("Magitek Scythe", |t, n| {
            cr!("603.5", "702.7b", "509.1c");
            let x = board(t);
            aim(t, x.b);
            t.answer_yes(P0, false);
            let e = enters(t, P0, n, 1);
            only_targets(t, &[x.b, x.g]);
            assert_eq!(asked_yes(t, P0), 1);
            assert!(t.obj(e).attached_to.is_none() && !kw(t, x.b, K::FirstStrike));
            attack_as(t, &[(x.b, pl(P1))], 0);
            assert!(legal_block(t, &[]), "declined: it need not be blocked");
            end_combat(t);
            next_main(t, P0);
            aim(t, x.b);
            t.answer_yes(P0, true);
            let e = enters(t, P0, n, 1);
            assert!(attached(t, e, x.b) && kw(t, x.b, K::FirstStrike));
            assert_eq!(t.pt(x.b), (4, 3));
            enters(t, P0, "Bonesplitter", 0);
            let giant = t.battlefield(P1, "Hill Giant");
            attack_as(t, &[(x.b, pl(P1)), (x.g, pl(P1))], 0);
            assert!(!legal_block(t, &[]), "it must be blocked");
            assert!(!legal_block(t, &[(x.theirs, x.g)]));
            assert!(legal_block(t, &[(x.theirs, x.b)]));
            assert!(legal_block(t, &[(x.theirs, x.b), (giant, x.g)]));
            block_n(t, &[(giant, x.b)], 0);
            end_combat(t);
            assert!(!t.on_battlefield(giant) && damage(t, x.b) == 0);
            wears_off(t, x.b, (4, 3), (4, 3), &[K::FirstStrike]);
            next_main(t, P0);
            attack_as(t, &[(x.b, pl(P1))], 0);
            assert!(legal_block(t, &[]), "only that turn");
        }),
    ]);
}

#[test]
fn it_enters_and_control_of_a_creature_changes() {
    cr!("603.6a", "603.3d", "115.1d", "613.1b");
    cases(&[
        // "When this Vehicle enters, gain control of target creature an opponent controls for
        // as long as you control this Vehicle. That creature can't attack or block for as long
        // as you control this Vehicle."
        ("Possession Engine", |t, n| {
            cr!("611.2b", "508.1c", "509.1b");
            let x = board(t);
            let theirs = t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Sol Ring");
            let e = enters_at(t, n, theirs);
            only_targets(t, &[x.theirs, theirs]);
            assert_eq!([theirs, x.theirs].map(|c| whose(t, c)), [P0, P1]);
            // P1's turn: the Giant can't block; P0's next: it can't attack.
            next_main(t, P1);
            assert_eq!(whose(t, theirs), P0);
            combat(t, &[(x.theirs, pl(P0))], &[(x.b, x.theirs)]);
            assert!(block_offered(t, x.b, x.theirs) && !block_offered(t, theirs, x.theirs));
            next_main(t, P0);
            assert!(!legal_attack(t, &[(theirs, pl(P1))]));
            assert!(legal_attack(t, &[(x.g, pl(P1))]));
            // P0 loses control of the Vehicle; regaining it doesn't start it again.
            give(t, e, P1);
            assert_eq!(whose(t, theirs), P1);
            give(t, e, P0);
            assert_eq!(whose(t, theirs), P1);
            next_main(t, P1);
            assert!(legal_attack(t, &[(theirs, pl(P0))]));
            // The Vehicle leaves; it's gone before the ability resolves: nothing.
            let e = enters_at(t, n, theirs);
            assert_eq!(whose(t, theirs), P0);
            vanish(t, e);
            assert_eq!(whose(t, theirs), P1);
            aim(t, theirs);
            let e = t.enter(P0, n);
            stacked(t, 1, "it entered");
            moves(t, e, Zone::Graveyard(P0));
            assert_eq!(whose(t, theirs), P1);
        }),
        // "When Loki's Scepter enters, gain control of target creature until end of turn. Untap
        // that creature. Until end of turn, it becomes a Villain in addition to its other types
        // and gains haste."
        ("Loki's Scepter", |t, n| {
            cr!("205.1b", "613.1d", "702.10b", "514.2");
            let x = board(t);
            let theirs = t.battlefield(P1, "Hill Giant");
            tap(t, theirs);
            tap(t, x.theirs);
            enters_at(t, n, theirs);
            only_targets(t, &[x.b, x.g, x.theirs, theirs]);
            assert_eq!([theirs, x.theirs].map(|c| whose(t, c)), [P0, P1]);
            assert_eq!([theirs, x.theirs].map(|c| tapped(t, c)), [false, true]);
            let is = |t: &TestGame, s| t.obj_now(theirs).chars.has_subtype(s);
            assert!(is(t, "Giant") && is(t, "Villain"));
            swing(t, P1, &[theirs]);
            assert_eq!(lives(t), [20, 17]);
            wears_off(t, theirs, (3, 3), (3, 3), &[K::Haste]);
            assert!(whose(t, theirs) == P1 && is(t, "Giant") && !is(t, "Villain"));
        }),
        // "Tribute 3. When this creature enters, if tribute wasn't paid, gain control of target
        // creature."
        ("Siren of the Fanged Coast", |t, n| {
            cr!("702.104a", "702.104b", "603.4", "611.2a");
            let x = board(t);
            t.answer_yes(P1, true);
            let c = enters(t, P0, n, 0);
            ruling!(
                "Siren of the Fanged Coast",
                "the creature will enter the battlefield with the specified number of +1/+1 counters on it."
            );
            assert_eq!((n1(t, c), t.pt(c)), (3, (4, 4)), "tribute was paid");
            t.answer_yes(P1, false);
            aim(t, x.theirs);
            let s = t.enter(P0, n);
            stacked(t, 1, "tribute wasn't paid");
            only_targets(t, &[x.b, x.g, x.theirs, c, s]);
            assert_eq!(asked_yes(t, P1), 2);
            ruling!(
                "Siren of the Fanged Coast",
                "The triggered ability will resolve even if the creature with tribute isn’t on the battlefield at that time."
            );
            moves(t, s, Zone::Graveyard(P0));
            assert_eq!(whose(t, x.theirs), P0);
            enters(t, P0, "Memnite", 0);
            next_main(t, P1);
            next_main(t, P0);
            assert_eq!(whose(t, x.theirs), P0, "it has no duration");
            swing(t, P1, &[x.theirs]);
            assert_eq!(lives(t), [20, 18]);
            // Another creature enters while a Siren whose tribute wasn't paid is there.
            t.answer_yes(P1, false);
            aim(t, x.b);
            enters(t, P0, n, 1);
            enters(t, P0, "Memnite", 0);
        }),
        // "When this creature enters, if you control two or more Gates, gain control of target
        // creature an opponent controls until end of turn. Untap that creature. It gains haste
        // until end of turn."
        ("Smelt-Ward Gatekeepers", |t, n| {
            cr!("603.4", "702.10b", "514.2");
            let x = board(t);
            let wurm = t.battlefield(P1, "Craw Wurm");
            tap(t, wurm);
            t.battlefield(P0, "Golgari Guildgate");
            t.battlefield(P0, "Forest");
            t.lands(P1, "Golgari Guildgate", 2);
            enters(t, P0, n, 0);
            let gate = t.battlefield(P0, "Boros Guildgate");
            aim(t, wurm);
            t.enter(P0, n);
            stacked(t, 1, "two Gates");
            only_targets(t, &[x.theirs, wurm]);
            moves(t, gate, Zone::Graveyard(P0));
            assert_eq!((whose(t, wurm), tapped(t, wurm)), (P1, true), "one Gate");
            t.battlefield(P0, "Boros Guildgate");
            enters_at(t, n, wurm);
            assert_eq!((whose(t, wurm), tapped(t, wurm)), (P0, false));
            assert_eq!(whose(t, x.theirs), P1);
            swing(t, P1, &[wurm]);
            assert_eq!(lives(t), [20, 14], "haste");
            wears_off(t, wurm, (6, 4), (6, 4), &[K::Haste]);
            assert_eq!(whose(t, wurm), P1);
        }),
        // "When this creature enters from a graveyard, target opponent gains control of it.
        // Undying"
        ("Treacherous Pit-Dweller", |_, n| {
            cr!("702.93a", "611.2a", "110.2");
            let mut t = TestGame::new(3);
            let c = enters(&mut t, P0, n, 0);
            // It dies and returns with a +1/+1 counter: from a graveyard.
            t.g.destroy(c, None);
            stacked(&mut t, 1, "undying");
            t.answer_targets(P0, &[pl(P2)]);
            t.resolve();
            stacked(&mut t, 1, "it entered from a graveyard");
            assert!(exactly(&last_targets(&t), &[pl(P1), pl(P2)]));
            assert_eq!((whose(&t, c), n1(&t, c)), (P0, 1));
            t.resolve_all();
            assert_eq!((whose(&t, c), t.pt(c)), (P2, (5, 4)));
            // Another creature from a graveyard.
            let b = t.graveyard(P0, "Grizzly Bears");
            casts(&mut t, P0, "Zombify", &[obj(b)], 0);
            assert_eq!(whose(&t, b), P0);
            next_main(&mut t, P2);
            next_main(&mut t, P0);
            assert_eq!(whose(&t, c), P2, "it has no duration");
            // With a counter it doesn't return; it goes to its owner's graveyard.
            dying(&mut t, c, 0);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
            let c = t.g.current(c);
            let z = pay(&mut t, P0, "Zombify");
            t.cast(P0, z).target(c).go();
            t.answer_targets(P0, &[pl(P1)]);
            t.resolve();
            stacked(&mut t, 1, "Zombify returned it");
            t.resolve_all();
            assert_eq!((whose(&t, c), t.pt(c)), (P1, (4, 3)));
        }),
    ]);
}

#[test]
fn it_enters_and_if_its_casting_was_special_it_gains_haste() {
    cr!("603.6a", "603.4", "400.7d", "702.10b", "302.6", "514.2");
    cases(&[
        // "Kicker {1}{R}. When this creature enters, if it was kicked, it gains haste until end
        // of turn."
        ("Scorch Rider", |t, n| {
            cr!("702.33d", "702.33e", "707.2");
            ruling!(
                "Scorch Rider",
                "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it."
            );
            enters(t, P0, n, 0);
            let cast = |t: &mut TestGame, kick: bool| {
                let c = pay(t, P0, "Scorch Rider");
                t.lands(P0, "Mountain", 2);
                t.cast(P0, c).kicked(kick).go();
                t.resolve();
                t.g.current(c)
            };
            let a = cast(t, false);
            stacked(t, 0, "not kicked");
            let c = cast(t, true);
            stacked(t, 1, "kicked");
            assert!(!legal_attack(t, &[(c, pl(P1))]));
            t.resolve_all();
            assert!(!kw(t, a, K::Haste) && !legal_attack(t, &[(a, pl(P1))]));
            ruling!(
                "Scorch Rider",
                "If a card or token enters as a copy of a permanent, the new permanent isn't kicked, even if the original was."
            );
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(c)]);
            let copy = enters(t, P0, "Clone", 0);
            assert_eq!(t.obj(copy).chars.name.as_str(), n);
            assert!(!kw(t, copy, K::Haste), "gaining haste isn't copied");
            swing(t, P1, &[c]);
            assert_eq!(lives(t), [20, 16]);
            wears_off(t, c, (4, 3), (4, 3), &[K::Haste]);
        }),
        // "When this creature enters, if mana from a Treasure was spent to cast it, it gains
        // first strike and haste until end of turn."
        ("Jaded Sell-Sword", |t, n| {
            cr!("702.7b", "106.3");
            enters(t, P0, n, 0);
            cast_resolve(t, P0, "Strike It Rich", &[]);
            let treasure = all_tokens(t, P0)[0];
            // A Sol Ring's mana, with the Treasure there.
            let ring = t.battlefield(P0, "Sol Ring");
            t.activate(P0, ring, 0, &[]).expect("{C}{C}");
            t.lands(P0, "Mountain", 2);
            let c = t.hand(P0, n);
            t.cast(P0, c).go();
            t.resolve();
            stacked(t, 0, "no mana from a Treasure");
            assert!(t.on_battlefield(c) && t.on_battlefield(treasure));
            spend_a_treasure(t, treasure);
            t.lands(P0, "Mountain", 3);
            let s = t.hand(P0, n);
            t.cast(P0, s).go();
            t.resolve();
            stacked(t, 1, "mana from a Treasure");
            let s = t.g.current(s);
            assert_eq!(t.g.player(P0).mana_pool.total(), 0);
            assert!(!legal_attack(t, &[(s, pl(P1))]));
            t.resolve_all();
            assert!(!kw(t, c, K::Haste) && !kw(t, c, K::FirstStrike));
            // Another creature cast with mana from a Treasure.
            cast_resolve(t, P0, "Strike It Rich", &[]);
            let treasure = all_tokens(t, P0)[0];
            spend_a_treasure(t, treasure);
            t.lands(P0, "Mountain", 1);
            let piker = t.hand(P0, "Goblin Piker");
            t.cast(P0, piker).go();
            t.resolve();
            stacked(t, 0, "another creature entered");
            let giant = t.battlefield(P1, "Hill Giant");
            assert_eq!(
                clash(t, s, giant),
                (true, false),
                "first strike, with haste"
            );
            assert_eq!(damage(t, s), 0);
            wears_off(t, s, (4, 3), (4, 3), &[K::FirstStrike, K::Haste]);
        }),
        // "Trample. Tribute 3. When this creature enters, if tribute wasn't paid, it gains haste
        // until end of turn."
        ("Thunder Brute", |_, n| {
            cr!("702.104a", "702.104b");
            let mut t = TestGame::new(3);
            // P0 chooses P2, who pays.
            t.answer_choose(P0, &[pl(P2)]);
            t.answer_yes(P2, true);
            let paid = enters(&mut t, P0, n, 0);
            assert!(exactly(&last_offered(&t), &[pl(P1), pl(P2)]));
            assert_eq!((asked_yes(&t, P1), asked_yes(&t, P2)), (0, 1));
            assert_eq!((t.pt(paid), n1(&t, paid)), ((8, 8), 3));
            t.answer_choose(P0, &[pl(P1)]);
            t.answer_yes(P1, false);
            let c = t.enter(P0, n);
            ruling!(
                "Thunder Brute",
                "if the opponent doesn’t pay tribute, the triggered ability will trigger before any player has a chance to remove the creature."
            );
            stacked(&mut t, 1, "tribute wasn't paid");
            assert!(!legal_attack(&mut t, &[(c, pl(P1))]));
            t.resolve_all();
            enters(&mut t, P0, "Grizzly Bears", 0);
            assert!(legal_attack(&mut t, &[(c, pl(P1))]));
            assert!(!legal_attack(&mut t, &[(paid, pl(P1))]));
            swing(&mut t, P1, &[c]);
            assert_eq!(lives(&t), [20, 15, 20]);
            wears_off(&mut t, c, (5, 5), (5, 5), &[K::Haste]);
        }),
        // "When this creature enters, if {R} was spent to cast it, it gains haste until end of
        // turn." ({3}{G})
        ("Gruul Scrapper", |t, n| {
            enters(t, P0, n, 0);
            let a = pay(t, P0, n);
            t.cast(P0, a).go();
            t.resolve();
            stacked(t, 0, "{G} and colorless mana");
            t.lands(P0, "Wastes", 2);
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Mountain");
            let c = t.hand(P0, n);
            t.cast(P0, c).go();
            t.resolve();
            stacked(t, 1, "{R} for a generic mana");
            let c = t.g.current(c);
            assert!(!legal_attack(t, &[(c, pl(P1))]));
            t.resolve_all();
            assert!(!legal_attack(t, &[(a, pl(P1))]));
            cast_n(t, P0, "Goblin Piker", &[], 0);
            t.resolve();
            stacked(t, 0, "another creature, {R} spent to cast it");
            swing(t, P1, &[c]);
            assert_eq!(lives(t), [20, 17]);
            wears_off(t, c, (3, 2), (3, 2), &[K::Haste]);
        }),
    ]);
}

/// P0 sacrifices the Treasure `id` for {R}, which stays in P0's mana pool.
fn spend_a_treasure(t: &mut TestGame, id: ObjectId) {
    pick(t, 3);
    act(t, P0, id, "add one mana of any color", &[]).expect("a Treasure's ability");
    assert!(!t.on_battlefield(id));
    assert_eq!(t.g.player(P0).mana_pool.count(ManaType::R), 1);
}

#[test]
fn it_enters_and_a_target_gains_a_keyword() {
    cr!("603.6a", "603.3d", "115.1d", "611.2a", "514.2");
    cases(&[
        // "When this creature enters, target Merfolk you control gains hexproof until end of
        // turn."
        ("Swift Warden", |t, n| {
            cr!("702.11b");
            let x = board(t);
            let m = t.battlefield(P0, "Coral Merfolk");
            t.battlefield(P1, "Coral Merfolk");
            aim(t, m);
            let c = enters(t, P0, n, 1);
            only_targets(t, &[m, c]);
            is_hexproof(t, m, P1);
            assert!(can_aim(t, P1, c) && can_aim(t, P1, x.b));
            // Another Merfolk entering.
            enters(t, P0, "Maritime Guard", 0);
            wears_off(t, m, (2, 1), (2, 1), &[K::Hexproof]);
            assert!(can_aim(t, P1, m));
        }),
        // "When this creature enters, target creature gains first strike until end of turn."
        // (Flash)
        ("Viashino Bladescout", |t, n| {
            cr!("702.7b", "702.8a");
            let x = board(t);
            // Cast as P0's Bears are blocked.
            attack_as(t, &[(x.b, pl(P1))], 0);
            block_n(t, &[(x.theirs, x.b)], 0);
            aim(t, x.b);
            let c = casts(t, P0, n, &[], 0);
            only_targets(t, &[x.b, x.g, x.theirs, c]);
            assert!(!kw(t, x.g, K::FirstStrike));
            end_combat(t);
            assert_eq!([x.b, x.theirs].map(|c| t.on_battlefield(c)), [true, false]);
            enters(t, P0, "Memnite", 0);
            wears_off(t, x.b, (2, 2), (2, 2), &[K::FirstStrike]);
        }),
        // "When this artifact enters, target creature gains indestructible until end of turn."
        // (Flash)
        ("Manhole Cover", |t, n| {
            cr!("702.12b", "702.8a");
            let x = board(t);
            cast_n(t, P1, "Murder", &[obj(x.b)], 0);
            aim(t, x.b);
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve();
            stacked(t, 2, "it entered");
            only_targets(t, &[x.b, x.g, x.theirs]);
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Murder"));
            cant_be_destroyed(t, x.b);
            assert!(!kw(t, x.g, K::Indestructible));
            enters(t, P0, "Mind Stone", 0);
            wears_off(t, x.b, (2, 2), (2, 2), &[K::Indestructible]);
            dying(t, x.b, 0);
        }),
        // "When this creature enters, target creature or Vehicle gains lifelink and
        // indestructible until end of turn."
        ("Lotusguard Disciple", |t, n| {
            cr!("702.15b", "702.12b");
            let x = board(t);
            let v = t.battlefield(P0, "Sky Skiff");
            let tv = t.battlefield(P1, "Sky Skiff");
            aim(t, v);
            let c = enters(t, P0, n, 1);
            only_targets(t, &[x.b, x.g, x.theirs, v, tv, c]);
            assert!(!t.obj(v).is_creature());
            t.g.destroy(v, None);
            t.settle();
            assert!(t.on_battlefield(v), "indestructible");
            crew(t, v, &[x.g]);
            swing(t, P1, &[v, x.b]);
            assert_eq!(lives(t), [22, 16], "lifelink of the Vehicle");
            t.advance_to(P1, Step::Upkeep);
            assert!(!kw(t, v, K::Lifelink) && !kw(t, v, K::Indestructible));
            enters(t, P0, "Memnite", 0);
            next_main(t, P0);
            enters_at(t, n, x.b);
            swing(t, P1, &[x.b]);
            assert_eq!(lives(t), [24, 14], "a creature");
            cant_be_destroyed(t, x.b);
            wears_off(t, x.b, (2, 2), (2, 2), &[K::Lifelink, K::Indestructible]);
        }),
        // "Ninjutsu {1}{B}. When this creature enters, target creature you control gains
        // deathtouch and lifelink until end of turn."
        ("Nezumi Prowler", |t, n| {
            cr!("702.49a", "702.49c", "702.2b", "702.15b");
            let x = board(t);
            let wurm = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P0, "Swamp");
            t.battlefield(P0, "Wastes");
            let c = t.hand(P0, n);
            attack_as(t, &[(x.b, pl(P1)), (x.g, pl(P1))], 0);
            block_n(t, &[(wurm, x.g)], 0);
            t.answer_choose(P0, &[obj(x.b)]);
            act(t, P0, c, "ninjutsu", &[]).expect("ninjutsu");
            ruling!(
                "Nezumi Prowler",
                "Although the Ninja is attacking, it was never declared as an attacking creature"
            );
            aim(t, x.g);
            t.resolve();
            stacked(t, 1, "it entered");
            only_targets(t, &[x.g, t.g.current(c)]);
            t.resolve_all();
            assert!(t.in_hand(P0, "Grizzly Bears"));
            assert!(t.g.is_attacking(t.g.current(c)) && tapped(t, c));
            assert!(!kw(t, c, K::Lifelink) && !kw(t, c, K::Deathtouch));
            end_combat(t);
            assert!(!t.on_battlefield(wurm), "3 deathtouch damage");
            assert_eq!(lives(t), [23, 17], "lifelink; the Ninja hit P1");
            let m = t.battlefield(P0, "Forest Bear");
            enters_at(t, n, m);
            wears_off(t, m, (2, 2), (2, 2), &[K::Deathtouch, K::Lifelink]);
        }),
        // "Flying. When this creature enters, target creature you control gains flying until end
        // of turn." (Offspring {3})
        ("Finch Formation", |t, n| {
            cr!("702.9b", "702.175a");
            let x = board(t);
            let c = pay(t, P0, n);
            t.lands(P0, "Wastes", 3);
            t.cast(P0, c).kicked(true).go();
            aim(t, x.b);
            aim(t, x.g);
            t.resolve();
            stacked(t, 2, "its two abilities");
            only_targets(t, &[x.b, x.g, t.g.current(c)]);
            ruling!(
                "Finch Formation",
                "Any “enters” abilities of the copied creature will trigger when the token enters."
            );
            t.resolve_all();
            assert_eq!((all_tokens(t, P0).len(), aimed(t)), (1, 2));
            let token = all_tokens(t, P0)[0];
            only_targets(t, &[x.b, x.g, t.g.current(c), token]);
            assert_eq!(t.pt(token), (1, 1));
            attack_as(t, &[(x.b, pl(P1)), (x.g, pl(P1))], 0);
            assert!(legal_block(t, &[]));
            assert!(!legal_block(t, &[(x.theirs, x.b)]) && !legal_block(t, &[(x.theirs, x.g)]));
            end_combat(t);
            enters(t, P0, "Memnite", 0);
            wear_off(
                t,
                &[
                    (x.b, (2, 2), (2, 2), &[K::Flying]),
                    (x.g, (3, 3), (3, 3), &[K::Flying]),
                ],
            );
            next_main(t, P0);
            aim(t, x.b);
            casts_without_offspring(t, n);
            assert!(kw(t, x.b, K::Flying) && !kw(t, x.g, K::Flying));
            assert_eq!(all_tokens(t, P0).len(), 1, "no offspring");
        }),
        // "Flash. Flying. When this creature enters, target creature you control gains hexproof
        // until end of turn."
        ("Plumecreed Escort", |t, n| {
            cr!("702.11b", "608.2b", "702.8a");
            let x = board(t);
            cast_n(t, P1, "Murder", &[obj(x.b)], 0);
            aim(t, x.b);
            let c = pay(t, P0, n);
            t.cast(P0, c).go();
            t.resolve();
            stacked(t, 2, "it entered");
            only_targets(t, &[x.b, x.g, t.g.current(c)]);
            t.resolve_all();
            assert!(t.on_battlefield(x.b) && t.in_graveyard(P1, "Murder"));
            is_hexproof(t, x.b, P1);
            assert!(can_aim(t, P1, x.g));
            enters(t, P0, "Memnite", 0);
            wears_off(t, x.b, (2, 2), (2, 2), &[K::Hexproof]);
            assert!(can_aim(t, P1, x.b));
        }),
        // "Menace. When this creature enters, target creature you control gains menace until end
        // of turn."
        ("Dinotomaton", |t, n| {
            cr!("702.111b");
            let x = board(t);
            let giant = t.battlefield(P1, "Hill Giant");
            aim(t, x.b);
            let c = enters(t, P0, n, 1);
            only_targets(t, &[x.b, x.g, c]);
            assert!(!kw(t, x.g, K::Menace));
            enters(t, P0, "Memnite", 0);
            attack_as(t, &[(x.b, pl(P1)), (x.g, pl(P1))], 0);
            assert!(!legal_block(t, &[(giant, x.b)]));
            assert!(legal_block(t, &[(giant, x.b), (x.theirs, x.b)]));
            assert!(legal_block(t, &[(giant, x.g)]));
            wears_off(t, x.b, (2, 2), (2, 2), &[K::Menace]);
            next_main(t, P0);
            attack_as(t, &[(x.b, pl(P1))], 0);
            assert!(legal_block(t, &[(giant, x.b)]), "it's over");
        }),
        // "Multikicker {U}. Flying. When this creature enters, up to X target creatures gain
        // flying until end of turn, where X is the number of times this creature was kicked."
        ("Voyager Drake", |t, n| {
            cr!("702.33c", "702.33e", "115.6", "702.9b");
            let x = board(t);
            let giant = t.battlefield(P1, "Hill Giant");
            let cast = |t: &mut TestGame, k: i64| {
                let c = pay(t, P0, "Voyager Drake");
                t.lands(P0, "Island", 3);
                t.answer(P0, DecisionKind::OptionalCost, Answer::Number(k));
                t.cast(P0, c).go();
                t.clear_answers();
                t.g.current(c)
            };
            let first = cast(t, 0);
            t.answer_targets(P0, &[obj(x.b)]);
            t.resolve_all();
            t.clear_answers();
            assert!(!kw(t, x.b, K::Flying), "not kicked: no target");
            let c = cast(t, 2);
            t.answer_targets(P0, &[obj(x.b), obj(giant)]);
            t.resolve();
            stacked(t, 1, "it entered");
            let [first, c] = [first, c].map(|i| t.g.current(i));
            only_targets_of(t, (0, 2), &[x.b, x.g, x.theirs, giant, first, c]);
            t.resolve_all();
            assert_eq!(
                [x.b, x.g, x.theirs, giant].map(|i| kw(t, i, K::Flying)),
                [true, false, false, true]
            );
            assert!(t.on_battlefield(c));
            combat(t, &[(x.b, pl(P1))], &[]);
            assert!(!block_offered(t, x.theirs, x.b) && block_offered(t, giant, x.b));
            enters(t, P0, "Memnite", 0);
            wears_off(t, x.b, (2, 2), (2, 2), &[K::Flying]);
            assert!(!kw(t, giant, K::Flying));
            // Fewer targets than X.
            next_main(t, P0);
            cast(t, 3);
            t.answer_targets(P0, &[obj(x.g)]);
            t.resolve_all();
            assert_eq!(bounds(t), (0, 3));
            assert_eq!([x.b, x.g].map(|i| kw(t, i, K::Flying)), [false, true]);
            // Not cast, not kicked.
            ruling!(
                "Voyager Drake",
                "If you put a permanent with a kicker ability onto the battlefield without casting it, you can't kick it."
            );
            t.answer_targets(P0, &[obj(x.b)]);
            t.enter(P0, n);
            t.resolve_all();
            assert!(!kw(t, x.b, K::Flying));
        }),
        // "Flying. Kicker {1}{W}. When this creature enters, if it was kicked, target creature
        // gains flying until end of turn."
        ("Kor Aeronaut", |t, n| {
            cr!("603.4", "702.33d", "702.33e", "702.9b", "707.10");
            let x = board(t);
            enters(t, P0, n, 0);
            let kick = |t: &mut TestGame, yes: bool| {
                let c = pay(t, P0, "Kor Aeronaut");
                t.lands(P0, "Plains", 2);
                t.cast(P0, c).kicked(yes).go()
            };
            kick(t, false);
            t.resolve();
            stacked(t, 0, "not kicked");
            let c = kick(t, true);
            ruling!(
                "Kor Aeronaut",
                "the token the copy of that spell becomes when it enters is also kicked."
            );
            cast_n(t, P0, "Double Major", &[obj(c)], 0);
            t.resolve();
            assert_eq!(t.stack_len(), 2, "the spell and its copy");
            aim(t, x.b);
            t.resolve();
            stacked(t, 2, "the kicked copy became a token");
            assert_eq!(all_tokens(t, P0).len(), 1);
            let mut all = t.named_on_battlefield(n);
            all.extend([x.b, x.g, x.theirs]);
            only_targets(t, &all);
            t.resolve();
            assert!(kw(t, x.b, K::Flying) && !kw(t, x.g, K::Flying));
            aim(t, x.g);
            t.resolve();
            stacked(t, 1, "the kicked spell");
            t.resolve_all();
            attack_as(t, &[(x.b, pl(P1)), (x.g, pl(P1))], 0);
            assert!(legal_block(t, &[]));
            assert!(!legal_block(t, &[(x.theirs, x.b)]) && !legal_block(t, &[(x.theirs, x.g)]));
            end_combat(t);
            wears_off(t, x.b, (2, 2), (2, 2), &[K::Flying]);
        }),
    ]);
}

/// P0 casts a new `n` without paying for its offspring; everything resolves.
fn casts_without_offspring(t: &mut TestGame, n: &str) {
    let c = pay(t, P0, n);
    t.lands(P0, "Wastes", 3);
    t.cast(P0, c).kicked(false).go();
    t.resolve_all();
}

#[test]
fn it_enters_or_is_turned_face_up_or_something_dies() {
    cr!("603.6a", "611.2a", "514.2");
    cases(&[
        // "Deathtouch. When this creature enters or is turned face up, target creature gains
        // indestructible until end of turn." (Disguise {4}{B/G}{B/G})
        ("Rakish Scoundrel", |t, n| {
            cr!("702.12b", "702.168d", "708.8", "603.3d");
            let x = board(t);
            aim(t, x.b);
            let c = enters(t, P0, n, 1);
            only_targets(t, &[x.b, x.g, x.theirs, c]);
            cant_be_destroyed(t, x.b);
            assert!(!kw(t, x.g, K::Indestructible));
            enters(t, P0, "Memnite", 0);
            wears_off(t, x.b, (2, 2), (2, 2), &[K::Indestructible]);
            next_main(t, P0);
            let other = face_down(t, "Scornful Egotist", K::Morph, 0);
            turn_up(t, P0, other, &["Island"], 0);
            let f = face_down(t, n, K::Disguise, 0);
            aim(t, x.theirs);
            ruling!(
                "Rakish Scoundrel",
                "turning a permanent face up doesn't cause any enters-the-battlefield abilities to trigger."
            );
            turn_up(
                t,
                P0,
                f,
                &["Wastes", "Wastes", "Wastes", "Wastes", "Swamp", "Forest"],
                1,
            );
            t.resolve_all();
            assert_eq!(t.pt(f), (3, 3));
            assert_eq!(
                [x.b, x.theirs, f].map(|i| kw(t, i, K::Indestructible)),
                [false, true, false]
            );
            wears_off(t, x.theirs, (2, 2), (2, 2), &[K::Indestructible]);
        }),
        // "Flying. Haunt. When this creature enters or the creature it haunts dies, each other
        // creature has base power and toughness 1/1 until end of turn."
        ("Graven Dominator", |t, n| {
            cr!("702.55a", "702.55b", "702.55c", "613.4b", "613.4c", "611.2c");
            let x = board(t);
            with_p1p1_on(t, x.b, 2);
            let skiff = t.battlefield(P0, "Sky Skiff");
            let c = enters(t, P0, n, 1);
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!(
                pts(t, [c, x.b, x.g, x.theirs, late]),
                [(4, 4), (3, 3), (1, 1), (1, 1), (3, 3)]
            );
            // (Crew 1. The Vehicle wasn't a creature as the ability resolved.)
            crew(t, skiff, &[late]);
            assert_eq!(t.pt(skiff), (2, 3));
            ruling!(
                "Graven Dominator",
                "nor will it overwrite effects that set power and toughness which come into existence after the ability resolves."
            );
            cast_resolve(t, P1, "Humble", &[obj(x.g)]);
            assert_eq!(t.pt(x.g), (0, 1));
            enters(t, P0, "Memnite", 0);
            wear_off(
                t,
                &[
                    (x.b, (3, 3), (4, 4), &[]),
                    (x.theirs, (1, 1), (2, 2), &[]),
                    (x.g, (0, 1), (3, 3), &[]),
                ],
            );
            // It dies, haunting P1's creature; another creature's death does nothing.
            next_main(t, P0);
            aim(t, x.theirs);
            t.g.destroy(c, None);
            stacked(t, 1, "haunt");
            t.resolve_all();
            assert_eq!(t.zone(c), Zone::Exile);
            dying(t, late, 0);
            assert_eq!(t.pt(x.g), (3, 3));
            dying(t, x.theirs, 1);
            crew(t, skiff, &[x.g]);
            assert_eq!(pts(t, [x.b, x.g, skiff]), [(3, 3), (1, 1), (2, 3)]);
            wear_off(t, &[(x.b, (3, 3), (4, 4), &[]), (x.g, (1, 1), (3, 3), &[])]);
            // "All creatures get -1/-1."
            ruling!(
                "Graven Dominator",
                "If Night of Souls' Betrayal is on the battlefield when Graven Dominator's ability resolves, all other creatures will become 0/0 and die."
            );
            t.battlefield(P1, "Night of Souls' Betrayal");
            t.settle();
            assert!(t.on_battlefield(x.g));
            let c = enters(t, P0, n, 1);
            assert!(!t.on_battlefield(x.g));
            assert_eq!(pts(t, [c, x.b]), [(3, 3), (2, 2)], "it has two counters");
        }),
    ]);
}

#[test]
fn it_enters_and_you_may_or_you_choose() {
    cr!("603.6a", "611.2a", "514.2");
    cases(&[
        // "Tribute 6. When this creature enters, if tribute wasn't paid, you may have this
        // creature fight another target creature."
        ("Nessian Wilds Ravager", |t, n| {
            cr!("702.104b", "603.4", "603.5", "701.14a");
            let x = board(t);
            let ox = t.battlefield(P1, "Pillarfield Ox");
            with_p1p1_on(t, ox, 3);
            t.answer_yes(P1, true);
            let c = enters(t, P0, n, 0);
            assert_eq!((t.pt(c), aimed(t)), ((12, 12), 0));
            vanish(t, c);
            t.answer_yes(P1, false);
            t.answer_yes(P0, false);
            aim(t, ox);
            let c = enters(t, P0, n, 1);
            only_targets(t, &[x.b, x.g, x.theirs, ox]);
            assert_eq!((asked_yes(t, P0), asked_yes(t, P1)), (1, 2));
            assert_eq!([c, ox].map(|i| damage(t, i)), [0, 0], "declined");
            vanish(t, c);
            t.answer_yes(P1, false);
            t.answer_yes(P0, true);
            aim(t, ox);
            let c = enters(t, P0, n, 1);
            assert_eq!([c, ox].map(|i| damage(t, i)), [5, 6], "they fought");
            enters(t, P0, "Memnite", 0);
        }),
        // "When this creature enters, you gain protection from the color of your choice until
        // end of turn." (Flash)
        ("Seht's Tiger", |t, n| {
            cr!("702.16b", "702.16c", "702.16e", "608.2d", "702.8a");
            let red = t.battlefield(P1, "Hill Giant");
            let green = t.battlefield(P1, "Grizzly Bears");
            let curse = t.battlefield(P1, "Curse of the Pierced Heart");
            assert!(t.g.attach(curse, pl(P0)));
            next_main(t, P1);
            pick_color(t, "red");
            let c = casts(t, P0, n, &[], 0);
            five_colors(t);
            assert!(!t.on_battlefield(curse), "a red Aura");
            assert!(!can_aim_at(t, P1, pl(P0)) && can_aim_at(t, P1, pl(P1)));
            assert!(can_aim(t, P1, c), "only the player has it");
            combat(t, &[(red, pl(P0)), (green, pl(P0))], &[]);
            assert_eq!(lives(t), [18, 20], "the red creature's damage is prevented");
            enters(t, P0, "Memnite", 0);
            assert_eq!(options_asked(t), 1);
            next_main(t, P0);
            assert!(can_aim_at(t, P1, pl(P0)), "until end of turn");
            next_main(t, P1);
            combat(t, &[(red, pl(P0))], &[]);
            assert_eq!(lives(t), [15, 20]);
        }),
        // "When this creature enters, you may have target opponent sacrifice a creature of
        // their choice."
        ("Predatory Nightstalker", |_, n| {
            cr!("603.5", "701.21a", "115.1d");
            let mut t = TestGame::new(3);
            let mine = t.battlefield(P0, "Grizzly Bears");
            let ones = t.battlefield(P1, "Grizzly Bears");
            let b = t.battlefield(P2, "Grizzly Bears");
            let g = t.battlefield(P2, "Hill Giant");
            let ring = t.battlefield(P2, "Sol Ring");
            t.answer_targets(P0, &[pl(P2)]);
            t.answer_yes(P0, false);
            let c = enters(&mut t, P0, n, 1);
            assert!(exactly(&last_targets(&t), &[pl(P1), pl(P2)]));
            assert_eq!(asked_yes(&t, P0), 1);
            assert!(t.on_battlefield(b) && t.on_battlefield(g), "declined");
            t.answer_targets(P0, &[pl(P2)]);
            t.answer_yes(P0, true);
            t.answer_choose(P2, &[obj(g)]);
            enters(&mut t, P0, n, 1);
            assert!(exactly(&last_offered(&t), &[obj(b), obj(g)]), "P2's choice");
            assert_eq!(
                [mine, c, ones, b, ring, g].map(|i| t.on_battlefield(i)),
                [true, true, true, true, true, false]
            );
            enters(&mut t, P0, "Memnite", 0);
        }),
        // "Flash. Reach, vigilance. No One Dies! — When Spider-Man enters, you may tap him. When
        // you do, another target nonattacking creature you control gains indestructible until
        // end of turn."
        ("Spider-Man, To the Rescue", |t, n| {
            cr!("603.5", "603.12", "702.12b", "701.26a");
            let x = board(t);
            attack_as(t, &[(x.b, pl(P1))], 0);
            // Declined.
            t.answer_yes(P0, false);
            let c = casts(t, P0, n, &[], 0);
            assert_eq!((asked_yes(t, P0), aimed(t)), (1, 0));
            assert!(!tapped(t, c));
            vanish(t, c);
            t.answer_yes(P0, true);
            let c = t.enter(P0, n);
            stacked(t, 1, "he entered");
            assert_eq!(aimed(t), 0, "no target yet");
            let m = t.battlefield(P0, "Memnite");
            aim(t, x.g);
            t.resolve();
            assert_eq!((tapped(t, c), t.stack_len()), (true, 1), "when you do");
            only_targets(t, &[x.g, m]);
            t.resolve_all();
            assert_eq!(
                [x.b, x.g, x.theirs, m, c].map(|i| kw(t, i, K::Indestructible)),
                [false, true, false, false, false]
            );
            cant_be_destroyed(t, x.g);
            enters(t, P0, "Grizzly Bears", 0);
            wears_off(t, x.g, (3, 3), (3, 3), &[K::Indestructible]);
            // Already tapped, he can't be tapped.
            next_main(t, P0);
            vanish(t, c);
            t.answer_yes(P0, true);
            let c = t.enter(P0, n);
            stacked(t, 1, "he entered");
            tap(t, c);
            t.resolve_all();
            assert!(!kw(t, x.g, K::Indestructible) && aimed(t) == 1);
        }),
        // "When this creature has flying, flip it." Flipped: "Creatures you control have
        // flying."
        ("Student of Elements // Tobita, Master of Winds", |t, n| {
            cr!("603.8", "710.2", "710.4", "702.9b");
            let x = board(t);
            let s = t.battlefield(P0, n);
            casts(t, P0, "Jump", &[obj(x.b)], 0);
            stacked(t, 0, "another creature has flying");
            assert_eq!(t.pt(s), (1, 1));
            cast_n(t, P0, "Jump", &[obj(s)], 0);
            t.resolve();
            stacked(t, 1, "it has flying");
            stacked(t, 1, "it doesn't trigger again while that's on the stack");
            assert!(!kw(t, x.g, K::Flying));
            t.resolve_all();
            let o = t.obj(s);
            assert_eq!(o.chars.name.as_str(), "Tobita, Master of Winds");
            assert!(o.chars.is_legendary() && t.pt(s) == (3, 3));
            next_main(t, P1);
            next_main(t, P0);
            stacked(t, 0, "it has another text now");
            let late = t.battlefield(P0, "Memnite");
            assert_eq!(
                [s, x.b, x.g, late, x.theirs].map(|i| kw(t, i, K::Flying)),
                [true, true, true, true, false]
            );
            assert!(!could_block(t, x.g, x.theirs), "flying");
            // It has flying only as the ability triggers, not as it resolves.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, n);
            let f = t.battlefield(P0, "Flight");
            attach(&mut t, f, s);
            stacked(&mut t, 1, "it has flying");
            vanish(&mut t, f);
            assert!(!kw(&t, s, K::Flying));
            t.resolve_all();
            assert_eq!(t.pt(s), (3, 3), "flipped");
            let s2 = t.g.current(s);
            moves(&mut t, s2, Zone::Hand(P0));
            assert!(t.in_hand(P0, "Student of Elements"));
        }),
    ]);
}
