//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that change power
//! and toughness until end of turn whenever a permanent enters or is turned face up, a Room
//! is fully unlocked, or you attack, each alone keeping a round-trip card from being
//! verified. Each case counts what triggers for the event and for near misses differing in
//! one quality, checks who is affected or offered, and the end of the effect.

use super::vg4h_common::*;

#[test]
fn pumps_whenever_a_land_enters() {
    cr!("603.2", "603.6a", "611.2a", "514.2");
    cases(&[
        // "Landfall — Whenever a land you control enters, choose one — • Target creature gets
        // +2/+0 until end of turn. • Target creature can't block this turn."
        ("Retreat to Valakut", |t, n| {
            cr!("700.2b", "115.1d", "509.1b");
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let ox = t.battlefield(P1, "Yoked Ox");
            let g = t.battlefield(P1, "Hill Giant");
            enters(t, P1, "Forest", 0);
            enters(t, P0, "Sol Ring", 0);
            assert!(mode_choices(t).is_empty());
            mode(t, 0);
            aim(t, b);
            enters(t, P0, "Forest", 1);
            assert_eq!(mode_choices(t), [[0, 1]]);
            only_targets(t, &[b, ox, g]);
            assert_eq!(pts(t, [ox, g]), [(0, 4), (3, 3)]);
            wears_off(t, b, (4, 2), (2, 2), &[]);
            next_main(t, P0);
            mode(t, 1);
            aim(t, ox);
            enters(t, P0, "Forest", 1);
            only_targets(t, &[b, ox, g]);
            assert_eq!(pts(t, [b, ox]), [(2, 2), (0, 4)]);
            let life = t.life(P1);
            assert!(!could_block(t, b, ox), "it can't block");
            assert_eq!(t.life(P1), life - 2);
            next_main(t, P0);
            assert!(could_block(t, b, ox), "this turn only");
            // Only the target: the other creature can block.
            next_main(t, P0);
            mode(t, 1);
            aim(t, ox);
            enters(t, P0, "Forest", 1);
            assert!(could_block(t, b, g));
        }),
        // "Landfall — Whenever a land you control enters, other creatures you control get +1/+0
        // until end of turn. If that land is a Swamp, those creatures get +2/+0 until end of
        // turn instead."
        ("Guul Draz Overseer", |t, n| {
            cr!("608.2c", "611.2c", "205.3i");
            let o = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P0, "Mishra's Factory");
            enters(t, P1, "Swamp", 0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Forest", 1);
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pts(t, [o, theirs, late]), [(3, 4), (2, 2), (2, 2)]);
            wakes_unchanged(t, land);
            wear_off(t, &[(b, (3, 2), (2, 2), &[]), (g, (4, 3), (3, 3), &[])]);
            next_main(t, P0);
            // A nonbasic Swamp.
            enters(t, P0, "Bayou", 1);
            assert_eq!(pts(t, [o, theirs, b]), [(3, 4), (2, 2), (4, 2)]);
            wakes_unchanged(t, land);
            enters(t, P0, "Swamp", 1);
            wear_off(t, &[(b, (6, 2), (2, 2), &[]), (g, (7, 3), (3, 3), &[])]);
        }),
        // "Landfall — Whenever a land you control enters, target creature gets +1/+1 until end
        // of turn. Then if that creature has power 4 or greater, it gains first strike until
        // end of turn."
        ("Strider, Ranger of the North", |t, n| {
            cr!("115.1d", "608.2c", "702.7b");
            let s = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Horned Turtle");
            let giant = t.battlefield(P1, "Hill Giant");
            enters(t, P1, "Forest", 0);
            enters(t, P0, "Sol Ring", 0);
            aim(t, b);
            enters(t, P0, "Forest", 1);
            only_targets(t, &[s, b, theirs, giant]);
            assert_eq!(pts(t, [s, b, theirs]), [(4, 4), (3, 3), (1, 4)]);
            assert!(!kw(t, b, K::FirstStrike), "power 3");
            aim(t, b);
            enters(t, P0, "Forest", 1);
            assert_eq!(t.pt(b), (4, 4));
            assert!(kw(t, b, K::FirstStrike), "power 4");
            assert!(!kw(t, s, K::FirstStrike), "that creature");
            combat(t, &[(b, pl(P1))], &[(giant, b)]);
            assert_eq!((damage(t, b), t.on_battlefield(giant)), (0, false));
            wears_off(t, b, (4, 4), (2, 2), &[K::FirstStrike]);
        }),
        // "Landfall — Whenever a land you control enters, this creature gets +4/+4 and gains
        // trample until end of turn."
        ("Baloth Woodcrasher", |t, n| {
            cr!("702.19b", "116.2a");
            ruling!("Baloth Woodcrasher", "It triggers whenever you play a land, as well as whenever a spell or ability puts a land onto the battlefield under your control.");
            let c = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let ox = t.battlefield(P1, "Pillarfield Ox");
            enters(t, P1, "Forest", 0);
            enters(t, P0, "Sol Ring", 0);
            let l = t.hand(P0, "Forest");
            t.play_land(P0, l).expect("playing a land");
            stacked(t, 1, "played");
            t.resolve_all();
            assert_eq!(pts(t, [c, b]), [(8, 8), (2, 2)]);
            assert!(!kw(t, b, K::Trample));
            enters(t, P0, "Forest", 1);
            assert_eq!(t.pt(c), (12, 12));
            combat(t, &[(c, pl(P1))], &[(ox, c)]);
            assert_eq!(lives(t), [20, 12], "12 damage to a 2/4 with trample");
            wears_off(t, c, (12, 12), (4, 4), &[K::Trample]);
        }),
    ]);
}

#[test]
fn pumps_whenever_a_permanent_is_turned_face_up() {
    cr!("603.2", "708.8", "702.37e", "611.2a", "514.2");
    cases(&[
        // "Whenever a face-down creature you control enters, you may search your library for a
        // basic land card, reveal it, put it into your hand, then shuffle."
        // "Whenever a permanent you control is turned face up, if it's a creature, it gets
        // +2/+2 until end of turn."
        ("Trail of Mystery", |t, n| {
            cr!("603.4");
            t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            t.answer_yes(P0, false);
            let f = face_down(t, "Scornful Egotist", K::Morph, 1);
            turn_up(t, P0, f, &["Island"], 1);
            t.resolve_all();
            assert_eq!(t.pt(b), (2, 2));
            wears_off(t, f, (3, 3), (1, 1), &[]);
            next_main(t, P0);
            // "If it's a creature" is checked again as the ability resolves: in response, it
            // "becomes an enchantment and loses all abilities until a player casts a creature
            // spell".
            let s = t.battlefield(P1, "Soul Sculptor");
            t.lands(P1, "Plains", 2);
            t.answer_yes(P0, false);
            let g = face_down(t, "Scornful Egotist", K::Morph, 1);
            turn_up(t, P0, g, &["Island"], 1);
            act(t, P1, s, "becomes an enchantment", &[obj(g)]).expect("in response");
            t.resolve();
            assert!(!t.obj_now(g).is_creature());
            t.resolve_all();
            casts(t, P0, "Memnite", &[], 0);
            assert_eq!(t.pt(g), (1, 1));
            // A land with morph: not a creature once it's face up.
            t.answer_yes(P0, false);
            let c = face_down(t, "Zoetic Cavern", K::Morph, 1);
            turn_up(t, P0, c, &["Wastes", "Wastes"], 0);
            assert!(!t.obj(c).is_creature());
            // An opponent's.
            let theirs = t.battlefield(P1, "Scornful Egotist");
            assert!(mtg_engine::facedown::turn_face_down(&mut t.g, theirs));
            t.g.recompute();
            turn_up(t, P1, theirs, &["Island"], 0);
            assert_eq!(t.pt(theirs), (1, 1));
            // Entering face up.
            enters(t, P0, "Scornful Egotist", 0);
        }),
        // "Whenever another Detective you control enters and whenever a Detective you control is
        // turned face up, this creature gets +1/+1 until end of turn."
        ("Perimeter Enforcer", |t, n| {
            cr!("603.6a", "702.168d");
            let e = enters(t, P0, n, 0);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Misty Knight, Hero for Hire", 0);
            let d = enters(t, P0, "Misty Knight, Hero for Hire", 1);
            assert_eq!(t.pt(d), (3, 1));
            wears_off(t, e, (2, 2), (1, 1), &[]);
            next_main(t, P0);
            // A face-down permanent isn't a Detective as it enters.
            let f = face_down(t, "Undercover Crocodelf", K::Disguise, 0);
            let up = ["Wastes", "Wastes", "Wastes", "Forest", "Forest"];
            turn_up(t, P0, f, &up, 1);
            t.resolve_all();
            assert_eq!(pts(t, [f, d]), [(5, 5), (3, 1)]);
            let o = face_down(t, "Scornful Egotist", K::Morph, 0);
            turn_up(t, P0, o, &["Island"], 0);
            let theirs = t.battlefield(P1, "Undercover Crocodelf");
            assert!(mtg_engine::facedown::turn_face_down(&mut t.g, theirs));
            t.g.recompute();
            turn_up(t, P1, theirs, &up, 0);
            wears_off(t, e, (2, 2), (1, 1), &[]);
        }),
    ]);
}

/// "Eerie — Whenever an enchantment you control enters and whenever you fully unlock a Room,
/// this creature gets [+/+] until end of turn": counts what triggers for the qualifying
/// events and their near misses, and checks the creature after each. Leaves four of them
/// having triggered, in P0's main phase.
fn eerie(t: &mut TestGame, n: &str, base: (i32, i32), plus: (i32, i32)) -> ObjectId {
    let at = |k: i32| (base.0 + k * plus.0, base.1 + k * plus.1);
    let e = enters(t, P0, n, 0);
    enters(t, P0, "Sol Ring", 0);
    enters(t, P1, "Retreat to Valakut", 0);
    assert_eq!(t.pt(e), at(0));
    enters(t, P0, "Retreat to Valakut", 1);
    assert_eq!(t.pt(e), at(1), "an enchantment");
    // A Room put onto the battlefield is an enchantment with both doors locked.
    let r = enters(t, P0, "Dazzling Theater // Prop Room", 1);
    assert_eq!(t.pt(e), at(2), "a Room");
    unlock_n(t, P0, r, 1, "Plains", 0);
    unlock_n(t, P0, r, 0, "Plains", 1);
    assert_eq!(t.pt(e), at(3), "fully unlocked");
    jump(t, P1);
    let theirs = enters(t, P1, "Dazzling Theater // Prop Room", 0);
    unlock_n(t, P1, theirs, 0, "Plains", 0);
    unlock_n(t, P1, theirs, 1, "Plains", 0);
    jump(t, P0);
    let b = t.battlefield(P0, "Grizzly Bears");
    enters(t, P0, "Intangible Virtue", 1);
    assert_eq!((t.pt(e), t.pt(b)), (at(4), (2, 2)));
    e
}

/// With an eerie creature entering together with two enchantments: its ability triggers for
/// each of them.
fn eerie_together(n: &str) -> (TestGame, ObjectId) {
    let mut t = TestGame::new(2);
    enter_together(&mut t, &["Retreat to Valakut", n, "Intangible Virtue"]);
    let e = t.named_on_battlefield(n)[0];
    (t, e)
}

#[test]
fn pumps_whenever_an_enchantment_enters_or_a_room_is_unlocked() {
    cr!("603.2", "603.2c", "603.6a", "709.5i", "611.2a", "514.2");
    cases(&[
        // "Eerie — Whenever an enchantment you control enters and whenever you fully unlock a
        // Room, this creature gets +1/+1 until end of turn."
        ("Erratic Apparition", |t, n| {
            ruling!("Erratic Apparition", "An ability that triggers \"whenever you fully unlock a Room\" triggers when a door becomes unlocked and the other door of that Room is already unlocked");
            ruling!("Erratic Apparition", "If a permanent with an eerie ability enters at the same time as one or more enchantments, its ability will trigger for each of those enchantments.");
            let e = eerie(t, n, (1, 3), (1, 1));
            wears_off(t, e, (5, 7), (1, 3), &[]);
            let (t, e) = eerie_together(n);
            assert_eq!(t.pt(e), (3, 5));
        }),
        // "Eerie — Whenever an enchantment you control enters and whenever you fully unlock a
        // Room, this creature gets +2/+0 and gains lifelink until end of turn."
        ("Dashing Bloodsucker", |t, n| {
            cr!("702.15b", "702.15f");
            ruling!("Dashing Bloodsucker", "An ability that triggers \"whenever you fully unlock a Room\" triggers when a door becomes unlocked and the other door of that Room is already unlocked");
            ruling!("Dashing Bloodsucker", "If a permanent with an eerie ability enters at the same time as one or more enchantments, its ability will trigger for each of those enchantments.");
            ruling!(
                "Dashing Bloodsucker",
                "Multiple instances of lifelink on the same creature are redundant."
            );
            let e = eerie(t, n, (2, 5), (2, 0));
            wears_off(t, e, (10, 5), (2, 5), &[K::Lifelink]);
            next_main(t, P0);
            enters(t, P0, "Intangible Virtue", 1);
            enters(t, P0, "Intangible Virtue", 1);
            swing(t, P1, &[e]);
            assert_eq!(lives(t), [26, 14], "6 damage, 6 life");
            let (t, e) = eerie_together(n);
            assert_eq!(t.pt(e), (6, 5));
        }),
        // "Eerie — Whenever an enchantment you control enters and whenever you fully unlock a
        // Room, this creature gets +2/+0 until end of turn."
        // "When this creature dies, it deals damage equal to its power to any target."
        ("Infernal Phantom", |t, n| {
            cr!("608.2h");
            ruling!("Infernal Phantom", "An ability that triggers \"whenever you fully unlock a Room\" triggers when a door becomes unlocked and the other door of that Room is already unlocked");
            ruling!("Infernal Phantom", "If a permanent with an eerie ability enters at the same time as one or more enchantments, its ability will trigger for each of those enchantments.");
            ruling!("Infernal Phantom", "Use Infernal Phantom's power as it last existed on the battlefield to determine how much damage it deals due to its last ability.");
            let e = eerie(t, n, (2, 3), (2, 0));
            wears_off(t, e, (10, 3), (2, 3), &[]);
            let (mut t, e) = eerie_together(n);
            assert_eq!(t.pt(e), (6, 3));
            t.answer_targets(P0, &[pl(P1)]);
            dying(&mut t, e, 1);
            assert_eq!(lives(&t), [20, 14]);
        }),
    ]);
}

#[test]
fn pumps_whenever_another_permanent_enters() {
    cr!("603.2", "603.6a", "611.2a", "514.2");
    cases(&[
        // "When this creature enters, you may search your library for a Vampire card, reveal
        // it, then shuffle and put that card on top."
        // "Whenever another Vampire you control enters, target creature gets +1/+1 until end
        // of turn."
        ("Forerunner of the Legion", |t, n| {
            cr!("115.1d");
            // Its own entering triggers only the search.
            t.answer_yes(P0, false);
            let f = enters(t, P0, n, 1);
            assert_eq!(aimed(t), 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = enters(t, P0, "Sol Ring", 0);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Falkenrath Reaver", 0);
            aim(t, theirs);
            let v = enters(t, P0, "Falkenrath Reaver", 1);
            offers(
                t,
                &[obj(b), obj(theirs), obj(f), obj(v)],
                &[obj(ring), pl(P0), pl(P1)],
            );
            assert_eq!(pts(t, [b, f, v]), [(2, 2), (2, 2), (2, 2)]);
            wears_off(t, theirs, (3, 3), (2, 2), &[]);
        }),
        // "Flying"
        // "Whenever another Villain you control enters, Yellowjacket gets +1/+0 and gains
        // lifelink until end of turn."
        ("Yellowjacket, Heartless Marauder", |t, n| {
            cr!("702.15b");
            let y = enters(t, P0, n, 0);
            enters(t, P0, "Grizzly Bears", 0);
            enters(t, P1, "Kingpin's Enforcers", 0);
            next_main(t, P0);
            let v = enters(t, P0, "Kingpin's Enforcers", 1);
            assert_eq!(t.pt(v), (2, 3));
            swing(t, P1, &[y]);
            assert_eq!(lives(t), [22, 18]);
            wears_off(t, y, (2, 2), (1, 2), &[K::Lifelink]);
        }),
        // "Modular 3"
        // "Whenever another artifact you control enters, target creature an opponent controls
        // gets -1/-1 until end of turn."
        ("Arcbound Condor", |t, n| {
            cr!("115.1d", "702.43a");
            let g = t.battlefield(P1, "Hill Giant");
            let ox = t.battlefield(P1, "Pillarfield Ox");
            t.battlefield(P0, "Grizzly Bears");
            let c = enters(t, P0, n, 0);
            assert_eq!(t.pt(c), (3, 3), "three +1/+1 counters");
            enters(t, P0, "Hill Giant", 0);
            enters(t, P1, "Sol Ring", 0);
            assert_eq!(aimed(t), 0);
            aim(t, g);
            enters(t, P0, "Sol Ring", 1);
            only_targets(t, &[g, ox]);
            assert_eq!(pts(t, [c, ox]), [(3, 3), (2, 4)]);
            aim(t, ox);
            enters(t, P0, "Memnite", 1);
            wear_off(t, &[(g, (2, 2), (3, 3), &[]), (ox, (1, 3), (2, 4), &[])]);
        }),
        // "Whenever another creature you control enters, this creature gets +1/+0 and gains
        // trample until end of turn."
        ("Kruin Striker", |t, n| {
            cr!("702.19b");
            let s = enters(t, P0, n, 0);
            let o = t.battlefield(P1, "Ornithopter");
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Grizzly Bears", 0);
            next_main(t, P0);
            let b = enters(t, P0, "Grizzly Bears", 1);
            assert_eq!(t.pt(b), (2, 2));
            assert!(!kw(t, b, K::Trample));
            combat(t, &[(s, pl(P1))], &[(o, s)]);
            assert_eq!(lives(t), [20, 19], "3 damage to a 0/2 with trample");
            wears_off(t, s, (3, 1), (2, 1), &[K::Trample]);
        }),
        // "Whenever another creature you control enters, Arni gets +X/+0 until end of turn,
        // where X is that creature's power."
        ("Arni, Renowned Champion", |t, n| {
            cr!("608.2h");
            let a = enters(t, P0, n, 0);
            enters(t, P0, "Sol Ring", 0);
            enters(t, P1, "Craw Wurm", 0);
            assert_eq!(t.pt(a), (1, 5));
            let b = enters(t, P0, "Pillarfield Ox", 1);
            assert_eq!(pts(t, [a, b]), [(3, 5), (2, 4)]);
            // A 0/8: X is 0.
            enters(t, P0, "Wall of Stone", 1);
            assert_eq!(t.pt(a), (3, 5));
            // Its power as the ability resolves; determined once.
            let g = t.enter(P0, "Hill Giant");
            stacked(t, 1, "a creature entered");
            with_p1p1_on(t, g, 1);
            t.resolve_all();
            assert_eq!(t.pt(a), (7, 5));
            with_p1p1_on(t, g, 1);
            // Its power as it last existed on the battlefield.
            let g = t.enter(P0, "Hill Giant");
            stacked(t, 1, "a creature entered");
            moves(t, g, Zone::Exile);
            wears_off(t, a, (10, 5), (1, 5), &[]);
        }),
    ]);
}

#[test]
fn pumps_whenever_you_attack() {
    cr!("508.3d", "603.2", "611.2a", "514.2");
    cases(&[
        // "Whenever you attack with five or more Soldiers, creatures you control get +1/+1 and
        // gain flying until end of turn."
        ("Harbin, Vanguard Aviator", |t, n| {
            cr!("611.2c", "702.9b");
            set_life(t, P1, 100);
            let h = t.battlefield(P0, n);
            let s = t.lands(P0, "Glory Seeker", 5);
            let b = t.battlefield(P0, "Grizzly Bears");
            let home = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let theirs = t.lands(P1, "Glory Seeker", 5);
            let ox = t.battlefield(P1, "Yoked Ox");
            // Five creatures, four of them Soldiers.
            attacks(t, &[s[0], s[1], s[2], s[3], b], 0);
            next_main(t, P0);
            attacks(t, &[s[0], s[1], s[2], s[3], h], 1);
            let late = t.battlefield(P0, "Glory Seeker");
            assert_eq!(pts(t, [theirs[0], ox, late]), [(2, 2), (0, 4), (2, 2)]);
            for x in [late, theirs[0], ring] {
                assert!(!kw(t, x, K::Flying));
            }
            wear_off(
                t,
                &[
                    (s[0], (3, 3), (2, 2), &[K::Flying]),
                    (s[4], (3, 3), (2, 2), &[K::Flying]),
                    (home, (4, 4), (3, 3), &[K::Flying]),
                ],
            );
            assert_eq!(t.pt(h), (3, 2));
            t.advance_to(P1, Step::PrecombatMain);
            attacks(t, &theirs, 0);
            assert_eq!(pts(t, [theirs[0], h]), [(2, 2), (3, 2)]);
            // Six Soldiers, once; a creature without flying can't block one.
            let mut t = TestGame::new(2);
            t.battlefield(P0, n);
            let s = t.lands(P0, "Glory Seeker", 6);
            let ox = t.battlefield(P1, "Yoked Ox");
            attack_n(&mut t, &s, 1);
            t.resolve_all();
            block(&mut t, P1, &[(ox, s[0])]);
            t.advance_to(P0, Step::DeclareBlockers);
            assert!(!t.g.is_blocking(ox), "flying");
            end_combat(&mut t);
            assert_eq!(lives(&t), [20, 2]);
        }),
        // Defaced Gallery: "Whenever you attack, attacking creatures you control get +1/+0
        // until end of turn."
        ("Painter's Studio // Defaced Gallery", |t, n| {
            cr!("709.5f", "611.2c");
            let r = enters(t, P0, n, 0);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let home = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            attacks(t, &[b], 0);
            assert_eq!(t.pt(b), (2, 2), "both doors are locked");
            next_main(t, P0);
            unlock_n(t, P0, r, 1, "Mountain", 0);
            attacks(t, &[b, g], 1);
            assert_eq!(pts(t, [home, theirs]), [(3, 3), (2, 2)]);
            // They keep it when they don't attack any more.
            end_combat(t);
            assert_eq!(lives(t), [20, 18 - 3 - 4]);
            wear_off(t, &[(b, (3, 2), (2, 2), &[]), (g, (4, 3), (3, 3), &[])]);
            t.advance_to(P1, Step::PrecombatMain);
            attacks(t, &[theirs], 0);
            assert_eq!(t.pt(theirs), (2, 2));
        }),
        // "Ward {2}"
        // "Whenever you attack, creatures you control get +1/+1 until end of turn."
        ("Lionheart Glimmer", |t, n| {
            cr!("611.2c");
            let l = t.battlefield(P0, n);
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P0, "Mishra's Factory");
            attacks(t, &[b, g], 1);
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!(pts(t, [theirs, late]), [(2, 2), (2, 2)]);
            wakes_unchanged(t, land);
            wear_off(
                t,
                &[
                    (l, (3, 6), (2, 5), &[]),
                    (b, (3, 3), (2, 2), &[]),
                    (g, (4, 4), (3, 3), &[]),
                ],
            );
            t.advance_to(P1, Step::PrecombatMain);
            attacks(t, &[theirs], 0);
            assert_eq!(pts(t, [l, theirs]), [(2, 5), (2, 2)]);
        }),
        // "When this enchantment enters, create a 2/2 red and white Spirit creature token."
        // "Whenever you attack, if a card left your graveyard this turn, target attacking
        // creature gets +2/+0 until end of turn."
        ("Living History", |t, n| {
            cr!("603.4", "608.2i", "115.1d");
            enters(t, P0, n, 1);
            assert_tokens(
                t,
                P0,
                1,
                "Spirit",
                Some((2, 2)),
                &[Color::White, Color::Red],
                CardType::Creature,
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let c = t.graveyard(P1, "Craw Wurm");
            goes(t, c, Zone::Exile, 0);
            attacks(t, &[b, g], 0);
            assert_eq!(aimed(t), 0, "a card left an opponent's graveyard");
            next_main(t, P0);
            let c = t.graveyard(P0, "Craw Wurm");
            goes(t, c, Zone::Hand(P0), 0);
            aim(t, b);
            attacks(t, &[b, g], 1);
            only_targets(t, &[b, g]);
            assert_eq!(t.pt(g), (3, 3));
            wears_off(t, b, (4, 2), (2, 2), &[]);
            // The opponent's attack, after a card left your graveyard in that turn.
            t.advance_to(P1, Step::PrecombatMain);
            let c = t.graveyard(P0, "Craw Wurm");
            goes(t, c, Zone::Exile, 0);
            attacks(t, &[theirs], 0);
            assert_eq!(aimed(t), 1);
            // The turn after a card left it.
            next_main(t, P0);
            attacks(t, &[b, g], 0);
            assert_eq!(aimed(t), 1);
        }),
    ]);
}
