//! Structure-coverage tests (item `verified-gap-4`): abilities that trigger when a creature,
//! an Ally, a Human or an enchantment enters, or when their own creature enters or attacks,
//! and grant keywords. Each case gives the qualifiers of what enters near misses, checks
//! exactly which targets were offered or which creatures were affected, what the keyword
//! does in play, and that it's gone the next turn.

use super::vg4k_common::*;
use mtg_engine::kwa::bending::AIRBEND_METHOD;

#[test]
fn another_creature_of_yours_enters() {
    cr!("207.2c", "603.6a", "603.2", "611.2a", "514.2");
    cases(&[
        // "Alliance — Whenever another creature you control enters, target creature an opponent
        // controls can't block this turn. If this is the second time this ability has resolved
        // this turn, that creature attacks during its controller's next combat phase if able."
        ("Sizzling Soloist", |t, n| {
            cr!("603.3d", "509.1b", "508.1d");
            let b = board(t);
            let ox = t.battlefield(P1, "Pillarfield Ox");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            enters(t, P0, n, 0);
            enters(t, P0, "Sol Ring", 0);
            let p1s = enters(t, P1, "Memnite", 0);
            t.battlefield(P1, "Sol Ring");
            aim(t, b.theirs);
            enters(t, P0, "Memnite", 1);
            only_targets(t, &[b.theirs, ox, hawk, p1s]);
            attack_n(t, &[b.mine], 0);
            assert!(!legal_block(t, &[(b.theirs, b.mine)]), "can't block");
            assert!(legal_block(t, &[(ox, b.mine)]));
            end_combat(t);
            next_main(t, P1);
            t.advance_to(P1, COMBAT);
            assert!(
                legal_attack(t, &[]),
                "only the first time: it needn't attack"
            );
            // The next turn's first and second times.
            next_main(t, P0);
            for x in [b.theirs, ox, hawk] {
                aim(t, x);
                enters(t, P0, "Memnite", 1);
            }
            attack_n(t, &[b.mine], 0);
            for x in [b.theirs, ox, hawk] {
                assert!(!legal_block(t, &[(x, b.mine)]), "none of the three can");
            }
            assert!(legal_block(t, &[(p1s, b.mine)]));
            end_combat(t);
            // The second one's creature has to attack; the first's and the third's don't.
            next_main(t, P1);
            t.advance_to(P1, COMBAT);
            assert!(!legal_attack(t, &[]));
            assert!(!legal_attack(t, &[(b.theirs, pl(P0)), (hawk, pl(P0))]));
            assert!(legal_attack(t, &[(ox, pl(P0))]));
            attack_n(t, &[ox], 0);
            end_combat(t);
            next_main(t, P0);
            untap(t, ox);
            attack_n(t, &[b.mine], 0);
            for x in [b.theirs, ox, hawk] {
                assert!(legal_block(t, &[(x, b.mine)]), "only that turn");
            }
            end_combat(t);
            next_main(t, P1);
            t.advance_to(P1, COMBAT);
            assert!(legal_attack(t, &[]), "only the next combat phase");
        }),
        // "Alliance — Whenever another creature you control enters, this creature gains
        // deathtouch until end of turn. If this is the second time this ability has resolved
        // this turn, all creatures you control gain deathtouch until end of turn."
        ("Venom Connoisseur", |t, n| {
            cr!("702.2b", "611.2c");
            let b = board(t);
            let wurm = t.battlefield(P1, "Craw Wurm");
            let c = enters(t, P0, n, 0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Memnite", 0);
            is(t, c, (2, 2), &[]);
            let m = enters(t, P0, "Memnite", 1);
            is(t, c, (2, 2), &[K::Deathtouch]);
            are(t, &[(b.mine, (2, 2)), (m, (1, 1))]);
            let m2 = enters(t, P0, "Memnite", 1);
            let m3 = enters(t, P0, "Memnite", 1);
            is(t, b.mine, (2, 2), &[K::Deathtouch]);
            for x in [m, m2] {
                is(t, x, (1, 1), &[K::Deathtouch]);
            }
            is(t, m3, (1, 1), &[]);
            is(t, b.theirs, (3, 3), &[]);
            assert!(!kw(t, b.ring, K::Deathtouch), "it isn't a creature");
            assert_eq!(clash(t, b.mine, wurm), (false, false), "2 damage to a 6/4");
            over(t, c, (2, 2), &[]);
            are(t, &[(m, (1, 1)), (m2, (1, 1))]);
            // The count starts again each turn.
            my_next(t);
            let m4 = enters(t, P0, "Memnite", 1);
            is(t, c, (2, 2), &[K::Deathtouch]);
            are(t, &[(m, (1, 1)), (m4, (1, 1))]);
        }),
        // "Alliance — Whenever another creature you control enters, Wingnut gains your choice of
        // flying, menace, or haste until end of turn. Whenever Wingnut attacks, each other
        // attacking creature gets +1/+0 until end of turn."
        ("Wingnut, Bat on the Belfry", |t, n| {
            cr!("608.2d", "702.10b", "302.6", "702.111b", "702.9b");
            let b = board(t);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            let c = enters(t, P0, n, 0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Memnite", 0);
            assert!(!legal_attack(t, &[(c, pl(P1))]), "summoning sick");
            pick(t, 2);
            enters(t, P0, "Memnite", 1);
            assert_eq!(options(t), ["flying", "menace", "haste"]);
            is(t, c, (1, 2), &[K::Haste]);
            assert!(legal_attack(t, &[(c, pl(P1))]));
            attacks(t, &[c, b.mine], 1);
            are(t, &[(b.mine, (3, 2)), (b.theirs, (3, 3))]);
            is(t, c, (1, 2), &[K::Haste]);
            end_combat(t);
            assert_eq!(lives(t), [20, 16]);
            over(t, c, (1, 2), &[]);
            my_next(t);
            pick(t, 1);
            enters(t, P0, "Memnite", 1);
            is(t, c, (1, 2), &[K::Menace]);
            attacks(t, &[c], 1);
            menacing(t, c, b.theirs, hawk);
            over(t, c, (1, 2), &[]);
            my_next(t);
            pick(t, 0);
            let m = enters(t, P0, "Memnite", 1);
            is(t, c, (1, 2), &[K::Flying]);
            is(t, m, (1, 1), &[]);
            attacks(t, &[c], 1);
            airborne(t, c, b.theirs, hawk);
            over(t, c, (1, 2), &[]);
        }),
    ]);
}

/// "Rally — Whenever this creature or another Ally you control enters, creatures you control
/// gain [k] until end of turn": it triggers when it enters and affects P0's creatures (not
/// P1's, nor those that come later) that turn; on P0's next turn a non-Ally or an opponent's
/// Ally doesn't trigger it, another Ally of P0's does. Returns the creature, the board and
/// P1's Ally, with the keyword granted.
fn rally(t: &mut TestGame, n: &str, pt: (i32, i32), k: K) -> (ObjectId, Board, ObjectId) {
    let b = board(t);
    let c = enters(t, P0, n, 1);
    let late = t.battlefield(P0, "Savannah Lions");
    is(t, c, pt, &[k]);
    is(t, b.mine, (2, 2), &[k]);
    are(t, &[(b.theirs, (3, 3)), (late, (2, 1))]);
    assert!(!kw(t, b.ring, k), "it isn't a creature");
    over(t, c, pt, &[]);
    is(t, b.mine, (2, 2), &[]);
    my_next(t);
    enters(t, P0, "Memnite", 0);
    let ally = enters(t, P1, "Stonework Puma", 0);
    is(t, c, pt, &[]);
    enters(t, P0, "Stonework Puma", 1);
    is(t, c, pt, &[k]);
    is(t, b.mine, (2, 2), &[k]);
    is(t, ally, (2, 2), &[]);
    (c, b, ally)
}

/// In P0's next turn, a new `n` enters at the same time as another Ally, while the first `n`
/// is on the battlefield: the new one's ability triggers for both, and so does the old one's.
fn rally_together(t: &mut TestGame, n: &str) {
    my_next(t);
    together(t, &[n, "Expedition Envoy"], 4);
}

#[test]
fn it_or_another_ally_of_yours_enters() {
    cr!("207.2c", "603.6a", "603.2c", "611.2a", "611.2c", "514.2");
    cases(&[
        // "Rally — Whenever this creature or another Ally you control enters, creatures you
        // control gain double strike until end of turn."
        ("Resolute Blademaster", |t, n| {
            cr!("702.4b");
            let (c, b, _) = rally(t, n, (2, 2), K::DoubleStrike);
            swing(t, P1, &[c, b.mine]);
            assert_eq!(lives(t), [20, 12], "2 twice, twice");
            over(t, c, (2, 2), &[]);
            my_next(t);
            swing(t, P1, &[c, b.mine]);
            assert_eq!(lives(t), [20, 8]);
            ruling!("Resolute Blademaster", "that ability will trigger once for each of those creatures and once for the creature with the ability itself.");
            ruling!(
                "Resolute Blademaster",
                "each rally ability of the permanents you control will trigger."
            );
            rally_together(t, n);
            is(t, b.mine, (2, 2), &[K::DoubleStrike]);
        }),
        // "... creatures you control gain indestructible until end of turn."
        ("Hero of Goma Fada", |t, n| {
            cr!("702.12b");
            let (c, b, ally) = rally(t, n, (4, 3), K::Indestructible);
            cant_be_destroyed(t, b.mine);
            t.g.destroy(ally, None);
            assert!(!t.on_battlefield(ally));
            over(t, c, (4, 3), &[]);
            ruling!("Hero of Goma Fada", "that ability will trigger once for each of those creatures and once for the creature with the ability itself.");
            ruling!(
                "Hero of Goma Fada",
                "each rally ability of the permanents you control will trigger."
            );
            rally_together(t, n);
            over(t, b.mine, (2, 2), &[]);
            t.g.destroy(b.mine, None);
            assert!(!t.on_battlefield(b.mine), "until end of turn");
        }),
        // "... creatures you control gain menace until end of turn."
        ("Firemantle Mage", |t, n| {
            cr!("702.111b", "702.111c");
            let (c, b, ally) = rally(t, n, (2, 2), K::Menace);
            enters(t, P0, "Expedition Envoy", 1);
            attack_n(t, &[c, b.mine], 0);
            ruling!(
                "Firemantle Mage",
                "Multiple instances of menace on the same creature are redundant."
            );
            menacing(t, b.mine, b.theirs, ally);
            menacing(t, c, b.theirs, ally);
            over(t, c, (2, 2), &[]);
            my_next(t);
            attack_n(t, &[b.mine], 0);
            assert!(legal_block(t, &[(b.theirs, b.mine)]));
            ruling!("Firemantle Mage", "that ability will trigger once for each of those creatures and once for the creature with the ability itself.");
            ruling!(
                "Firemantle Mage",
                "each rally ability of the permanents you control will trigger."
            );
            rally_together(t, n);
            is(t, b.mine, (2, 2), &[K::Menace]);
        }),
        // "... creatures you control gain trample until end of turn."
        ("Ondu Champion", |t, n| {
            cr!("702.19b");
            let (c, b, _) = rally(t, n, (4, 3), K::Trample);
            let m = t.battlefield(P1, "Memnite");
            assert_eq!(tramples(t, b.mine, m, 1), 1);
            over(t, c, (4, 3), &[]);
            my_next(t);
            let m = t.battlefield(P1, "Memnite");
            assert_eq!(tramples(t, b.mine, m, 1), 0, "no trample any more");
            ruling!("Ondu Champion", "that ability will trigger once for each of those creatures and once for the creature with the ability itself.");
            ruling!(
                "Ondu Champion",
                "each rally ability of the permanents you control will trigger."
            );
            rally_together(t, n);
            is(t, b.mine, (2, 2), &[K::Trample]);
        }),
    ]);
}

/// "Whenever this creature or another Ally you control enters, you may have Ally creatures you
/// control gain [k] until end of turn": as `rally`, for the Allies P0 controls as the ability
/// resolves, and declined once. Returns the creature, P0's and P1's Expedition Envoys and
/// P0's Grizzly Bears, with the keyword granted.
fn allies(t: &mut TestGame, n: &str, pt: (i32, i32), k: K) -> [ObjectId; 4] {
    let b = board(t);
    let ally = t.battlefield(P0, "Expedition Envoy");
    let p1s = t.battlefield(P1, "Expedition Envoy");
    // (An Ally, but not a creature.)
    let core = t.battlefield(P0, "Firdoch Core");
    may(t, true);
    let c = t.enter(P0, n);
    stacked(t, 1, "it entered");
    let before = t.battlefield(P0, "Stonework Puma");
    t.resolve_all();
    let after = t.battlefield(P0, "Stonework Puma");
    assert_eq!(asked_yes(t, P0), 1);
    is(t, c, pt, &[k]);
    is(t, ally, (2, 1), &[k]);
    is(t, before, (2, 2), &[k]);
    are(t, &[(after, (2, 2)), (b.mine, (2, 2)), (p1s, (2, 1))]);
    assert!(!kw(t, core, k), "it isn't a creature");
    over(t, c, pt, &[]);
    are(t, &[(ally, (2, 1)), (before, (2, 2))]);
    my_next(t);
    enters(t, P0, "Memnite", 0);
    enters(t, P1, "Stonework Puma", 0);
    may(t, false);
    enters(t, P0, "Kyoshi Warrior Guard", 1);
    assert_eq!(asked_yes(t, P0), 2);
    is(t, c, pt, &[]);
    is(t, ally, (2, 1), &[]);
    may(t, true);
    enters(t, P0, "Kyoshi Warrior Guard", 1);
    is(t, c, pt, &[k]);
    is(t, ally, (2, 1), &[k]);
    [c, ally, p1s, b.mine]
}

#[test]
fn it_or_another_ally_of_yours_enters_and_you_may() {
    cr!("603.6a", "603.2", "608.2d", "611.2a", "611.2c", "514.2");
    cases(&[
        // "Whenever this creature or another Ally you control enters, you may have Ally
        // creatures you control gain first strike until end of turn."
        ("Highland Berserker", |t, n| {
            cr!("702.7b");
            ruling!(
                "Highland Berserker",
                "The ability affects only Allies you control at the time the ability resolves."
            );
            let [c, ally, p1s, _] = allies(t, n, (2, 1), K::FirstStrike);
            assert_eq!(clash(t, ally, p1s), (true, false), "2/1 against 2/1");
            over(t, c, (2, 1), &[]);
            my_next(t);
            let e = t.battlefield(P1, "Expedition Envoy");
            assert_eq!(clash(t, ally, e), (false, false));
        }),
        // "Whenever this creature or another Ally you control enters, you may have Ally
        // creatures you control gain vigilance until end of turn."
        ("Joraga Bard", |t, n| {
            cr!("702.20b");
            ruling!(
                "Joraga Bard",
                "The ability affects only Allies you control at the time the ability resolves."
            );
            let [c, ally, _, bears] = allies(t, n, (1, 4), K::Vigilance);
            attack_n(t, &[c, ally, bears], 0);
            assert_eq!([c, ally, bears].map(|x| tapped(t, x)), [false, false, true]);
            over(t, c, (1, 4), &[]);
            my_next(t);
            attack_n(t, &[c], 0);
            assert!(tapped(t, c));
        }),
    ]);
}

#[test]
fn it_or_another_human_or_enchantment_of_yours_enters() {
    cr!("603.6a", "603.2", "611.2a", "514.2");
    cases(&[
        // "Whenever Théoden or another Human you control enters, target creature gains double
        // strike until end of turn."
        ("Théoden, King of Rohan", |t, n| {
            cr!("603.3d", "115.1d", "702.4b");
            let b = board(t);
            aim(t, b.mine);
            let c = enters(t, P0, n, 1);
            only_targets(t, &[c, b.mine, b.theirs]);
            assert_eq!(bounds(t), (1, 1));
            is(t, b.mine, (2, 2), &[K::DoubleStrike]);
            are(t, &[(c, (2, 3)), (b.theirs, (3, 3))]);
            swing(t, P1, &[b.mine]);
            assert_eq!(lives(t), [20, 16]);
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            enters(t, P0, "Memnite", 0);
            enters(t, P1, "Elite Vanguard", 0);
            aim(t, b.theirs);
            enters(t, P0, "Elite Vanguard", 1);
            is(t, b.theirs, (3, 3), &[K::DoubleStrike]);
            are(t, &[(c, (2, 3)), (b.mine, (2, 2))]);
            over(t, b.theirs, (3, 3), &[]);
        }),
        // "Constellation — Whenever this creature or another enchantment you control enters,
        // creatures you control gain trample until end of turn."
        ("Humbler of Mortals", |t, n| {
            cr!("207.2c", "611.2c", "702.19b", "608.2b");
            let b = board(t);
            let c = enters(t, P0, n, 1);
            let late = t.battlefield(P0, "Savannah Lions");
            is(t, c, (5, 5), &[K::Trample]);
            is(t, b.mine, (2, 2), &[K::Trample]);
            are(t, &[(b.theirs, (3, 3)), (late, (2, 1))]);
            assert!(!kw(t, b.ring, K::Trample), "it isn't a creature");
            over(t, c, (5, 5), &[]);
            is(t, b.mine, (2, 2), &[]);
            my_next(t);
            enters(t, P0, "Memnite", 0);
            enters(t, P1, "Nyxborn Courser", 0);
            is(t, c, (5, 5), &[]);
            ruling!("Humbler of Mortals", "Enchantments with other card types, such as enchantment creatures, will also cause constellation abilities to trigger.");
            enters(t, P0, "Nyxborn Courser", 1);
            is(t, late, (2, 1), &[K::Trample]);
            let m = t.battlefield(P1, "Memnite");
            assert_eq!(tramples(t, b.mine, m, 1), 1);
            // An Aura that resolves, and one that doesn't.
            my_next(t);
            cast_n(t, P0, "Holy Strength", &[obj(late)], 0);
            t.resolve();
            stacked(t, 1, "an Aura entered");
            t.resolve_all();
            is(t, late, (3, 3), &[K::Trample]);
            is(t, c, (5, 5), &[K::Trample]);
            my_next(t);
            cast_n(t, P0, "Holy Strength", &[obj(b.mine)], 0);
            vanish(t, b.mine);
            t.resolve();
            ruling!("Humbler of Mortals", "An Aura spell without bestow that has an illegal target when it tries to resolve won't resolve and will be put into its owner's graveyard.");
            stacked(t, 0, "the Aura didn't enter");
            assert!(t.in_graveyard(P0, "Holy Strength"));
            is(t, c, (5, 5), &[]);
            ruling!(
                "Humbler of Mortals",
                "each constellation ability of permanents you control will trigger."
            );
            t.battlefield(P0, n);
            enters(t, P0, "Glorious Anthem", 2);
            is(t, c, (6, 6), &[K::Trample]);
        }),
        // "Constellation — Whenever this creature or another enchantment you control enters,
        // target creature gains intimidate until end of turn."
        ("Dreadbringer Lampads", |t, n| {
            cr!("207.2c", "603.3d", "702.13b", "608.2b");
            let b = board(t);
            let green = t.battlefield(P1, "Grizzly Bears");
            let art = t.battlefield(P1, "Memnite");
            aim(t, b.mine);
            let c = enters(t, P0, n, 1);
            only_targets(t, &[c, b.mine, b.theirs, green, art]);
            assert!(kw(t, b.mine, K::Intimidate) && !kw(t, c, K::Intimidate));
            let other = t.battlefield(P0, "Grizzly Bears");
            attack_n(t, &[b.mine, other], 0);
            let can =
                |t: &mut TestGame, a| [b.theirs, green, art].map(|x| legal_block(t, &[(x, a)]));
            assert_eq!(
                can(t, b.mine),
                [false, true, true],
                "red, green, an artifact"
            );
            assert_eq!(can(t, other), [true; 3]);
            wears_off(t, b.mine, (2, 2), (2, 2), &[K::Intimidate]);
            my_next(t);
            enters(t, P0, "Memnite", 0);
            enters(t, P1, "Glorious Anthem", 0);
            ruling!("Dreadbringer Lampads", "Enchantments with other card types, such as enchantment creatures, will also cause constellation abilities to trigger.");
            aim(t, b.theirs);
            enters(t, P0, "Nyxborn Courser", 1);
            assert!(kw(t, b.theirs, K::Intimidate) && !kw(t, b.mine, K::Intimidate));
            my_next(t);
            let s = cast_n(t, P0, "Holy Strength", &[obj(other)], 0);
            vanish(t, other);
            t.resolve();
            ruling!(
                "Dreadbringer Lampads",
                "It won't enter the battlefield and constellation abilities won't trigger."
            );
            stacked(t, 0, "the Aura didn't enter");
            assert_eq!(t.zone(s), Zone::Graveyard(P0));
            ruling!(
                "Dreadbringer Lampads",
                "each constellation ability of permanents you control will trigger."
            );
            t.battlefield(P0, n);
            aim(t, b.mine);
            aim(t, c);
            enters(t, P0, "Glorious Anthem", 2);
            assert!(kw(t, b.mine, K::Intimidate) && kw(t, c, K::Intimidate));
        }),
    ]);
}

#[test]
fn it_enters_or_attacks() {
    cr!("603.6a", "508.3a", "603.3d", "611.2a", "514.2");
    cases(&[
        // "Double strike. Whenever this creature enters or attacks, another target Warrior
        // creature you control gains double strike until end of turn."
        ("Arashin Foremost", |t, n| {
            cr!("702.4b");
            let b = board(t);
            let w = t.battlefield(P0, "Goblin Piker");
            t.battlefield(P1, "Goblin Piker");
            aim(t, w);
            let c = enters(t, P0, n, 1);
            only_targets(t, &[w]);
            is(t, w, (2, 1), &[K::DoubleStrike]);
            is(t, b.mine, (2, 2), &[]);
            swing(t, P1, &[w]);
            assert_eq!(lives(t), [20, 16]);
            over(t, w, (2, 1), &[]);
            my_next(t);
            let w2 = enters(t, P0, "Oreskos Swiftclaw", 0);
            // "Kindred Artifact — Warrior Equipment": no creature.
            t.battlefield(P0, "Obsidian Battle-Axe");
            attack_n(t, &[w], 0);
            end_combat(t);
            my_next(t);
            aim(t, w2);
            attack_n(t, &[c], 1);
            only_targets(t, &[w, w2]);
            t.resolve_all();
            is(t, w2, (3, 1), &[K::DoubleStrike]);
            is(t, w, (2, 1), &[]);
            over(t, w2, (3, 1), &[]);
            // No other Warrior creature.
            vanish(t, w);
            vanish(t, w2);
            my_next(t);
            attack_n(t, &[c], 0);
        }),
        // "Sneak {3}{B}. Deathtouch. Whenever Shredder enters or attacks, another target
        // creature you control gains deathtouch until end of turn."
        ("Shredder, Unrelenting", |t, n| {
            cr!("702.2b", "702.190a", "702.190b");
            let b = board(t);
            let lion = t.battlefield(P0, "Savannah Lions");
            let wurm = t.battlefield(P1, "Craw Wurm");
            aim(t, b.mine);
            let c = enters(t, P0, n, 1);
            only_targets(t, &[b.mine, lion]);
            is(t, b.mine, (2, 2), &[K::Deathtouch]);
            is(t, lion, (2, 1), &[]);
            assert_eq!(clash(t, b.mine, wurm), (false, false), "2 damage to a 6/4");
            my_next(t);
            let ox = t.battlefield(P0, "Pillarfield Ox");
            attack_n(t, &[ox], 0);
            end_combat(t);
            my_next(t);
            aim(t, lion);
            attack_n(t, &[c], 1);
            only_targets(t, &[lion, ox]);
            t.resolve_all();
            is(t, lion, (2, 1), &[K::Deathtouch]);
            is(t, ox, (2, 4), &[]);
            over(t, lion, (2, 1), &[]);
            // Entering attacking for its sneak cost: it triggers once.
            vanish(t, c);
            my_next(t);
            t.lands(P0, "Swamp", 4);
            let s = t.hand(P0, n);
            attack_n(t, &[lion], 0);
            t.advance_to(P0, Step::DeclareBlockers);
            t.settle();
            cast_card_as(t, P0, s, CastMethod::Keyword(K::Sneak), &[], 0);
            assert!(t.in_hand(P0, "Savannah Lions"));
            aim(t, ox);
            t.resolve();
            let s = t.g.current(s);
            assert!(t.g.is_attacking(s) && tapped(t, s));
            ruling!("Shredder, Unrelenting", "Abilities that trigger whenever a creature attacks won't trigger when that creature enters attacking.");
            stacked(t, 1, "it entered, and wasn't declared as an attacker");
            t.resolve_all();
            is(t, ox, (2, 4), &[K::Deathtouch]);
            enters(t, P0, "Memnite", 0);
        }),
        // "Flying. Whenever Appa enters or attacks, choose one — • Target creature you control
        // gains flying until end of turn. • Airbend another target nonland permanent you
        // control. (Exile it. While it's exiled, its owner may cast it for {2} rather than its
        // mana cost.)"
        ("Appa, Loyal Sky Bison", |t, n| {
            cr!("700.2b", "702.9b", "701.65a");
            let b = board(t);
            t.battlefield(P0, "Forest");
            let hawk = t.battlefield(P1, "Suntail Hawk");
            mode(t, 0);
            aim(t, b.mine);
            let c = enters(t, P0, n, 1);
            assert_eq!(mode_choices(t).last(), Some(&vec![0, 1]));
            only_targets(t, &[c, b.mine]);
            is(t, b.mine, (2, 2), &[K::Flying]);
            attack_n(t, &[b.mine], 0);
            airborne(t, b.mine, b.theirs, hawk);
            end_combat(t);
            over(t, b.mine, (2, 2), &[]);
            my_next(t);
            // Airbend a creature P0 controls and P1 owns.
            let giant = t.battlefield(P1, "Hill Giant");
            give(t, giant, P0);
            mode(t, 1);
            aim(t, giant);
            attack_n(t, &[c], 1);
            only_targets(t, &[b.mine, b.ring, giant]);
            t.resolve_all();
            assert!(!kw(t, b.mine, K::Flying), "one mode");
            let g = t.g.current(giant);
            assert_eq!(t.zone(g), Zone::Exile);
            ruling!("Appa, Loyal Sky Bison", "For each card exiled this way, for as long as it's exiled, its owner may cast it from exile by paying {2} rather than paying its mana cost.");
            next_main(t, P1);
            let two = t.lands(P1, "Wastes", 2);
            cast_card_as(t, P1, g, CastMethod::Alternative(AIRBEND_METHOD), &[], 0);
            assert!(two.iter().all(|l| tapped(t, *l)));
            t.resolve_all();
            assert!(t.on_battlefield(g));
            assert_eq!(whose(t, g), P1);
            // A token.
            let s = soldiers(t, P0)[0];
            my_next(t);
            mode(t, 1);
            aim(t, s);
            attacks(t, &[c], 1);
            assert_eq!(all_tokens(t, P0).len(), 1);
            ruling!(
                "Appa, Loyal Sky Bison",
                "Tokens exiled this way will cease to exist and cannot be cast."
            );
            assert!(!t.g.exile.contains(&t.g.current(s)));
            // No other nonland permanent: only the first mode.
            let others: Vec<ObjectId> = t.g.battlefield.clone();
            for x in others {
                if x != c && whose(t, x) == P0 && !t.obj(x).is(CardType::Land) {
                    vanish(t, x);
                }
            }
            my_next(t);
            aim(t, c);
            attack_n(t, &[c], 1);
            assert_eq!(mode_choices(t).last(), Some(&vec![0]));
            only_targets(t, &[c]);
            t.resolve_all();
            enters(t, P0, "Memnite", 0);
        }),
    ]);
}
