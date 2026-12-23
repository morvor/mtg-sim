//! Structure-coverage tests (item `verified-gap-4`): triggered abilities that change power
//! and toughness until end of turn when the card is cycled or plotted, or when a permanent
//! enters (itself), each alone keeping a round-trip card from being verified. Each case
//! checks exactly which targets were offered or which creatures were affected, the use of
//! what is granted, and the end of the effect.

use super::vg4h_common::*;

#[test]
fn pumps_when_you_cycle_or_plot_the_card() {
    cr!("603.2", "611.2a", "514.2");
    cases(&[
        // "When you cycle this card, all creatures get -2/-2 until end of turn."
        ("Decree of Pain", |t, n| {
            cr!("702.29c", "611.2c", "704.5f");
            ruling!("Decree of Pain", "The triggered ability will resolve before you draw a card from the cycling ability.");
            let g = t.battlefield(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let land = t.battlefield(P1, "Mishra's Factory");
            discards_plainly(t, n);
            cycle(t, n, &["Wastes", "Wastes", "Wastes", "Swamp", "Swamp"]);
            assert_eq!(t.stack_len(), 2);
            t.resolve();
            assert_eq!((t.stack_len(), t.hand_size(P0)), (1, 0));
            assert_eq!(pts(t, [g, theirs]), [(1, 1), (4, 2)]);
            assert!(!t.on_battlefield(b), "a 0/0");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1, "drew a card");
            let late = t.battlefield(P0, "Hill Giant");
            assert_eq!(t.pt(late), (3, 3), "it wasn't there");
            wakes_unchanged(t, land);
            wear_off(
                t,
                &[(g, (1, 1), (3, 3), &[]), (theirs, (4, 2), (6, 4), &[])],
            );
        }),
        // "When you cycle this card, target creature gets +6/+6 until end of turn."
        ("Resounding Roar", |t, n| {
            cr!("702.29c", "115.1d", "603.3d", "608.2b");
            let mana = [
                "Wastes", "Wastes", "Wastes", "Wastes", "Wastes", "Mountain", "Forest", "Plains",
            ];
            ruling!(
                "Resounding Roar",
                "You can cycle this card even if there are no legal targets for the triggered ability."
            );
            t.battlefield(P0, "Sol Ring");
            cycle(t, n, &mana);
            assert_eq!(t.stack_len(), 1, "only the cycling ability");
            t.resolve_all();
            assert_eq!(t.hand_size(P0), 1);
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            discards_plainly(t, n);
            aim(t, theirs);
            cycle(t, n, &mana);
            only_targets(t, &[b, theirs]);
            assert_eq!(t.stack_len(), 2);
            t.resolve_all();
            assert_eq!((t.pt(b), t.hand_size(P0)), ((2, 2), 2));
            wears_off(t, theirs, (8, 8), (2, 2), &[]);
            next_main(t, P0);
            ruling!(
                "Resounding Roar",
                "the cycling ability will still resolve, and you'll draw a card."
            );
            let h = t.hand_size(P0);
            aim(t, b);
            // Its lands have untapped.
            cycle(t, n, &[]);
            assert_eq!(t.stack_len(), 2);
            moves(t, b, Zone::Exile);
            assert_eq!((t.hand_size(P0), t.pt(theirs)), (h + 1, (2, 2)));
        }),
        // "When you cycle this card, target creature or Vehicle an opponent controls gets
        // -3/-0 until end of turn."
        ("Howler's Heavy", |t, n| {
            cr!("702.29c", "115.1d", "301.7", "702.122a");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sleek Schooner");
            t.battlefield(P1, "Sol Ring");
            let wurm = t.battlefield(P1, "Craw Wurm");
            let ship = t.battlefield(P1, "Sleek Schooner");
            discards_plainly(t, n);
            aim(t, wurm);
            cycle(t, n, &["Wastes", "Island"]);
            assert_eq!(t.stack_len(), 2);
            only_targets(t, &[wurm, ship]);
            t.resolve_all();
            assert_eq!(t.pt(wurm), (3, 4));
            assert_eq!(t.hand_size(P0), 1);
            // A Vehicle that isn't a creature: it is a 1/3 when P1 crews it.
            aim(t, ship);
            cycle(t, n, &["Wastes", "Island"]);
            t.resolve_all();
            assert!(!t.obj_now(ship).is_creature());
            tap_for(t, P1, ship, "Crew", &[wurm]).expect("crewing");
            assert!(t.obj_now(ship).is_creature());
            assert_eq!(t.pt(ship), (1, 3));
            wears_off(t, wurm, (3, 4), (6, 4), &[]);
            tap_for(t, P1, ship, "Crew", &[wurm]).expect("crewing");
            assert_eq!(t.pt(ship), (4, 3), "until end of turn");
        }),
        // "When this card becomes plotted, target creature gets +3/+2 and gains trample until
        // end of turn."
        ("Aloe Alchemist", |t, n| {
            cr!("702.170a", "115.1d", "702.19b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            // Neither casting it nor plotting another card.
            let a = casts(t, P0, n, &[], 0);
            assert!(t.on_battlefield(a));
            let c = t.hand(P0, n);
            let coyote = pay(t, P0, "Cunning Coyote");
            special_n(t, P0, SpecialAction::Plot { card: coyote }, 0);
            assert_eq!(t.zone(coyote), Zone::Exile);
            let ls = t.lands(P0, "Forest", 2);
            aim(t, b);
            special_n(t, P0, SpecialAction::Plot { card: c }, 1);
            assert_eq!(t.zone(c), Zone::Exile);
            assert!(ls.iter().all(|l| tapped(t, *l)));
            only_targets(t, &[a, b, theirs]);
            t.resolve_all();
            assert_eq!(pts(t, [a, theirs]), [(3, 2), (3, 3)]);
            combat(t, &[(b, pl(P1))], &[(theirs, b)]);
            assert_eq!(lives(t), [20, 18], "trample");
            assert!(!t.on_battlefield(theirs) && t.on_battlefield(b));
            wears_off(t, b, (5, 4), (2, 2), &[K::Trample]);
            // Another card becomes plotted while this one is.
            next_main(t, P0);
            let coyote = pay(t, P0, "Cunning Coyote");
            special_n(t, P0, SpecialAction::Plot { card: coyote }, 0);
        }),
    ]);
}

#[test]
fn pumps_a_target_when_it_enters() {
    cr!("603.2", "603.6a", "603.3d", "115.1d", "611.2a", "514.2");
    cases(&[
        // "When this creature enters or is turned face up, another target creature you control
        // gets +3/+0 until end of turn."
        ("Efreet Weaponmaster", |t, n| {
            cr!("708.8", "702.37e");
            ruling!("Efreet Weaponmaster", "turning a permanent face up doesn't cause any enters-the-battlefield abilities to trigger.");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            aim(t, b);
            let e = enters(t, P0, n, 1);
            only_targets(t, &[b]);
            assert_eq!(t.pt(e), (4, 3));
            wears_off(t, b, (5, 2), (2, 2), &[]);
            next_main(t, P0);
            let f = face_down(t, n, K::Morph, 0);
            aim(t, b);
            turn_up(
                t,
                P0,
                f,
                &["Wastes", "Wastes", "Island", "Mountain", "Plains"],
                1,
            );
            only_targets(t, &[b, e]);
            t.resolve_all();
            assert_eq!(pts(t, [e, f]), [(4, 3), (4, 3)]);
            wears_off(t, b, (5, 2), (2, 2), &[]);
            // Another permanent turned face up.
            next_main(t, P0);
            let o = face_down(t, "Scornful Egotist", K::Morph, 0);
            turn_up(t, P0, o, &["Island"], 0);
        }),
        // "When this creature enters or is turned face up, up to one target creature gets
        // +2/+0 until end of turn."
        ("Offender at Large", |t, n| {
            cr!("115.6", "708.8", "702.168d");
            ruling!(
                "Offender at Large",
                "turning a permanent face up doesn't cause any enters-the-battlefield abilities to trigger."
            );
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.answer_targets(P0, &[]);
            let e = enters(t, P0, n, 1);
            only_targets_of(t, (0, 1), &[b, theirs, e]);
            assert_eq!(pts(t, [b, theirs, e]), [(2, 2), (2, 2), (5, 4)]);
            aim(t, theirs);
            enters(t, P0, n, 1);
            wears_off(t, theirs, (4, 2), (2, 2), &[]);
            next_main(t, P0);
            let f = face_down(t, n, K::Disguise, 0);
            aim(t, f);
            turn_up(
                t,
                P0,
                f,
                &["Wastes", "Wastes", "Wastes", "Wastes", "Mountain"],
                1,
            );
            t.resolve_all();
            assert_eq!(pts(t, [b, e]), [(2, 2), (5, 4)]);
            wears_off(t, f, (7, 4), (5, 4), &[]);
        }),
        // "When this creature enters, another target creature you control gets +1/+1 and gains
        // haste until end of turn."
        ("Cunning Coyote", |t, n| {
            cr!("702.10b", "302.6");
            let b = t.battlefield_sick(P0, "Grizzly Bears");
            let sick = t.battlefield_sick(P0, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Grizzly Bears");
            assert!(!legal_attack(t, &[(b, pl(P1))]));
            aim(t, b);
            let c = enters(t, P0, n, 1);
            only_targets(t, &[b, sick]);
            assert_eq!(t.pt(c), (2, 2));
            assert!(legal_attack(t, &[(b, pl(P1))]) && !legal_attack(t, &[(sick, pl(P1))]));
            swing(t, P1, &[b]);
            assert_eq!(lives(t), [20, 17]);
            enters(t, P0, "Grizzly Bears", 0);
            wears_off(t, b, (3, 3), (2, 2), &[K::Haste]);
        }),
        // "When this creature enters, another target creature you control with toxic gets +1/+1
        // and gains flying until end of turn."
        ("Flensing Raptor", |t, n| {
            cr!("702.9b");
            let s = t.battlefield(P0, "Branchblight Stalker");
            let s2 = t.battlefield(P0, "Branchblight Stalker");
            // A creature without toxic, and a Vehicle with it.
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Ribskiff");
            t.battlefield(P1, "Branchblight Stalker");
            let giant = t.battlefield(P1, "Hill Giant");
            aim(t, s);
            let r = enters(t, P0, n, 1);
            only_targets(t, &[s, s2]);
            assert_eq!(pts(t, [r, s2]), [(2, 2), (3, 1)]);
            assert!(!could_block(t, s, giant), "flying");
            assert_eq!((lives(t), poison(t, P1)), (vec![20, 16], 2));
            enters(t, P0, "Grizzly Bears", 0);
            wears_off(t, s, (4, 2), (3, 1), &[K::Flying]);
        }),
        // "When this creature enters, choose one — • Target creature gets +2/+2 and gains
        // vigilance until end of turn. • Proliferate."
        ("Adaptive Sporesinger", |t, n| {
            cr!("700.2b", "702.20b", "701.34a");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            mode(t, 0);
            aim(t, b);
            let s = enters(t, P0, n, 1);
            assert_eq!(mode_choices(t), [[0, 1]]);
            only_targets(t, &[b, theirs, s]);
            assert_eq!(pts(t, [s, theirs]), [(2, 2), (2, 2)]);
            swing(t, P1, &[b]);
            assert_eq!((lives(t), tapped(t, b)), (vec![20, 16], false));
            wears_off(t, b, (4, 4), (2, 2), &[K::Vigilance]);
            next_main(t, P0);
            with_p1p1_on(t, b, 1);
            with_p1p1_on(t, theirs, 1);
            t.g.add_counters(pl(P1), "poison", 1, None);
            t.g.add_counters(pl(P0), "energy", 1, None);
            ruling!("Adaptive Sporesinger", "You don't have to choose every permanent or player that has a counter, only the ones you want to add another counter to.");
            mode(t, 1);
            t.answer_choose(P0, &[obj(b), pl(P1)]);
            enters(t, P0, n, 1);
            assert!(exactly(
                &last_offered(t),
                &[obj(b), obj(theirs), pl(P0), pl(P1)]
            ));
            assert_eq!(ns(t, [b, theirs, s]), [2, 1, 0]);
            assert_eq!((poison(t, P1), energy(t, P0)), (2, 1));
            assert_eq!(aimed(t), 1);
        }),
        // "When this creature enters, target creature gets +1/+0 and gains indestructible until
        // end of turn."
        ("Reigning Victor", |t, n| {
            cr!("702.12b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            aim(t, theirs);
            let v = enters(t, P0, n, 1);
            only_targets(t, &[b, theirs, v]);
            assert_eq!(pts(t, [b, v]), [(2, 2), (3, 3)]);
            t.g.destroy(theirs, None);
            t.settle();
            assert!(t.on_battlefield(theirs), "indestructible");
            enters(t, P0, "Grizzly Bears", 0);
            wears_off(t, theirs, (3, 2), (2, 2), &[K::Indestructible]);
            dying(t, theirs, 0);
        }),
        // "This land enters tapped."
        // "When this land enters, target creature gets +1/+1 and gains first strike until end
        // of turn."
        ("Looming Spires", |t, n| {
            cr!("702.7b", "116.2a");
            let b = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            let l = t.hand(P0, n);
            aim(t, b);
            t.play_land(P0, l).expect("playing the land");
            stacked(t, 1, "it entered");
            assert!(tapped(t, l), "it enters tapped");
            only_targets(t, &[b, giant]);
            t.resolve_all();
            assert_eq!(t.pt(giant), (3, 3));
            combat(t, &[(b, pl(P1))], &[(giant, b)]);
            assert!(
                !t.on_battlefield(giant) && t.on_battlefield(b),
                "first strike"
            );
            enters(t, P0, "Forest", 0);
            wears_off(t, b, (3, 3), (2, 2), &[K::FirstStrike]);
        }),
        // "When this creature enters, target creature gets +2/+0 and gains first strike until
        // end of turn."
        ("Cavalry Drillmaster", |t, n| {
            cr!("702.7b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            aim(t, b);
            let c = enters(t, P0, n, 1);
            only_targets(t, &[b, giant, c]);
            assert_eq!(pts(t, [c, giant]), [(2, 1), (3, 3)]);
            combat(t, &[(b, pl(P1))], &[(giant, b)]);
            assert!(
                !t.on_battlefield(giant) && t.on_battlefield(b),
                "first strike"
            );
            enters(t, P0, "Grizzly Bears", 0);
            wears_off(t, b, (4, 2), (2, 2), &[K::FirstStrike]);
        }),
        // "When this Vehicle enters, target creature or Vehicle gets +2/+0 until end of turn."
        ("Captain America's Motorcycle", |t, n| {
            cr!("301.7", "702.122a");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ship = t.battlefield(P1, "Sleek Schooner");
            t.battlefield(P0, "Sol Ring");
            // Itself, a Vehicle that isn't a creature until it is crewed.
            let m = t.enter(P0, n);
            aim(t, m);
            stacked(t, 1, "it entered");
            only_targets(t, &[b, theirs, ship, m]);
            t.resolve_all();
            assert_eq!(pts(t, [b, theirs]), [(2, 2), (2, 2)]);
            assert!(!t.obj(m).is_creature());
            crew(t, m, &[b]);
            assert_eq!(t.pt(m), (5, 1));
            next_main(t, P0);
            crew(t, m, &[b]);
            assert_eq!(t.pt(m), (3, 1), "until end of turn");
            aim(t, theirs);
            enters(t, P0, n, 1);
            wears_off(t, theirs, (4, 2), (2, 2), &[]);
        }),
        // "When this creature enters, target creature you control gets +2/+0 until end of
        // turn."
        ("Toucan-Puffin", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            aim(t, b);
            let p = enters(t, P0, n, 1);
            only_targets(t, &[b, p]);
            assert_eq!(t.pt(p), (2, 2));
            enters(t, P0, "Grizzly Bears", 0);
            wears_off(t, b, (4, 2), (2, 2), &[]);
        }),
        // "When this creature enters, up to two target creatures each get +1/+0 and gain
        // indestructible until end of turn."
        ("Karfell Kennel-Master", |t, n| {
            cr!("115.6", "702.12b");
            let b = t.battlefield(P0, "Grizzly Bears");
            let g = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Sol Ring");
            t.answer_targets(P0, &[obj(b), obj(theirs)]);
            let k = enters(t, P0, n, 1);
            only_targets_of(t, (0, 2), &[b, g, theirs, k]);
            assert_eq!(pts(t, [g, k]), [(3, 3), (4, 4)]);
            assert!(!kw(t, g, K::Indestructible));
            wrath(t, &[b, g, theirs]);
            assert!(t.on_battlefield(b) && t.on_battlefield(theirs));
            assert!(!t.on_battlefield(g));
            wear_off(
                t,
                &[
                    (b, (3, 2), (2, 2), &[K::Indestructible]),
                    (theirs, (4, 3), (3, 3), &[K::Indestructible]),
                ],
            );
            // One, and none.
            next_main(t, P0);
            aim(t, b);
            enters(t, P0, n, 1);
            assert_eq!(pts(t, [b, theirs, k]), [(3, 2), (3, 3), (4, 4)]);
            t.answer_targets(P0, &[]);
            let k2 = enters(t, P0, n, 1);
            assert_eq!(pts(t, [b, theirs, k, k2]), [(3, 2), (3, 3), (4, 4), (4, 4)]);
        }),
    ]);
}

#[test]
fn pumps_an_attacker_when_it_enters_with_flash() {
    cr!("603.2", "603.6a", "603.3d", "115.1d", "611.2a", "514.2");
    cases(&[
        // "When this creature enters, target attacking Pirate you control gets +1/+1 and gains
        // deathtouch until end of turn."
        ("Dire Fleet Poisoner", |t, n| {
            cr!("702.2b");
            let p = t.battlefield(P0, "Swab Goblin");
            let p2 = t.battlefield(P0, "Swab Goblin");
            t.battlefield(P0, "Talas Merchant");
            let b = t.battlefield(P0, "Grizzly Bears");
            let ox = t.battlefield(P1, "Yoked Ox");
            let theirs = t.battlefield(P1, "Swab Goblin");
            enters(t, P0, n, 0);
            assert_eq!(aimed(t), 0, "no Pirate is attacking");
            attack_as(t, &[(p, pl(P1)), (p2, pl(P1)), (b, pl(P1))], 0);
            aim(t, p);
            enters(t, P0, n, 1);
            only_targets(t, &[p, p2]);
            assert_eq!(pts(t, [p2, b]), [(2, 2), (2, 2)]);
            block_n(t, &[(ox, p)], 0);
            end_combat(t);
            assert!(!t.on_battlefield(ox), "3 damage with deathtouch to a 0/4");
            assert_eq!(lives(t), [20, 16]);
            wears_off(t, p, (3, 3), (2, 2), &[K::Deathtouch]);
            // An attacking Pirate an opponent controls.
            next_main(t, P1);
            attack_as(t, &[(theirs, pl(P0))], 0);
            enters(t, P0, n, 0);
            assert_eq!((aimed(t), t.pt(theirs)), (1, (2, 2)));
        }),
        // "When this creature enters, target attacking creature gets -4/-0 until end of turn."
        ("Nivix Barrier", |t, n| {
            t.battlefield(P0, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            t.battlefield(P1, "Grizzly Bears");
            enters(t, P0, n, 0);
            assert_eq!(aimed(t), 0, "nothing is attacking");
            next_main(t, P1);
            attack_as(t, &[(w, pl(P0)), (g, pl(P0))], 0);
            aim(t, w);
            enters(t, P0, n, 1);
            only_targets(t, &[w, g]);
            end_combat(t);
            assert_eq!(
                (lives(t), t.pt(g)),
                (vec![15, 20], (3, 3)),
                "2 and 3 damage"
            );
            wears_off(t, w, (2, 4), (6, 4), &[]);
        }),
    ]);
}

#[test]
fn weakens_an_opponents_creature_when_it_enters() {
    cr!("603.2", "603.6a", "603.3d", "115.1d", "611.2a", "514.2");
    cases(&[
        // "Revolt — When this creature enters, if a permanent left the battlefield under your
        // control this turn, target creature an opponent controls gets -3/-3 until end of
        // turn."
        ("Vengeful Rebel", |t, n| {
            cr!("603.4", "608.2i");
            ruling!("Vengeful Rebel", "there's no way to have the ability trigger if no permanent you controlled has left the battlefield that turn, even if you intend to have one do so in response to the triggered ability.");
            ruling!(
                "Vengeful Rebel",
                "Tokens that leave the battlefield will satisfy a revolt ability."
            );
            let mine = t.battlefield(P0, "Craw Wurm");
            let w = t.battlefield(P1, "Craw Wurm");
            let o = t.battlefield(P1, "Pillarfield Ox");
            t.battlefield(P1, "Sol Ring");
            enters(t, P0, n, 0);
            let m = t.battlefield(P1, "Memnite");
            goes(t, m, Zone::Graveyard(P1), 0);
            let c = t.hand(P0, "Memnite");
            t.g.discard(P0, c, None);
            enters(t, P0, n, 0);
            assert_eq!(aimed(t), 0, "an opponent's permanent, a card");
            let tok = soldiers(t, P0)[0];
            sacs(t, P0, tok, 0);
            aim(t, w);
            enters(t, P0, n, 1);
            only_targets(t, &[w, o]);
            assert_eq!(t.pt(mine), (6, 4));
            wears_off(t, w, (3, 1), (6, 4), &[]);
            next_main(t, P0);
            enters(t, P0, n, 0);
            assert_eq!(aimed(t), 1, "it left in an earlier turn");
        }),
        // "Morbid — When this creature enters, target creature an opponent controls gets -1/-1
        // until end of turn. If a creature died this turn, that creature gets -13/-13 until end
        // of turn instead."
        ("Tragic Banshee", |t, n| {
            cr!("608.2c", "608.2i", "700.4");
            let mine = t.battlefield(P0, "Craw Wurm");
            let b = t.battlefield(P1, "Grizzly Bears");
            let b2 = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Sol Ring");
            // A 21/19.
            let w = t.battlefield(P1, "Craw Wurm");
            with_p1p1_on(t, w, 15);
            // A creature died, but in the turn before.
            dying(t, b, 0);
            next_main(t, P0);
            dying(t, ring, 0);
            moves(t, mine, Zone::Exile);
            let mine = t.battlefield(P0, "Craw Wurm");
            aim(t, w);
            let first = enters(t, P0, n, 1);
            only_targets(t, &[w, b2]);
            assert_eq!(pts(t, [w, mine, first]), [(20, 18), (6, 4), (5, 3)]);
            // One dies in response, an opponent's.
            aim(t, w);
            t.enter(P0, n);
            stacked(t, 1, "it entered");
            dying(t, b2, 1);
            wears_off(t, w, (7, 5), (21, 19), &[]);
        }),
        // "When this creature enters, target creature an opponent controls gets -2/-2 until end
        // of turn and target creature you control gets +2/+2 until end of turn."
        ("Gurmag Rakshasa", |t, n| {
            cr!("608.2b");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Sol Ring");
            t.battlefield(P1, "Sol Ring");
            ruling!("Gurmag Rakshasa", "If you can’t target a creature an opponent controls and a creature you control when Gurmag Rakshasa’s last ability triggers, the ability won’t be put onto the stack.");
            let r = enters(t, P0, n, 0);
            assert_eq!(pts(t, [r, b]), [(5, 5), (2, 2)]);
            let w = t.battlefield(P1, "Craw Wurm");
            let g = t.battlefield(P1, "Hill Giant");
            aim(t, w);
            aim(t, b);
            let q = aimed(t);
            let r2 = enters(t, P0, n, 1);
            let c = target_choices(t, P0);
            assert_eq!(c.len(), q + 2);
            assert!(exactly(&c[q], &[obj(w), obj(g)]), "an opponent controls");
            assert!(
                exactly(&c[q + 1], &[obj(b), obj(r), obj(r2)]),
                "you control"
            );
            assert_eq!(super::vg4d_common::bounds(t)[q..], [(1, 1), (1, 1)]);
            assert_eq!(pts(t, [r, r2, g]), [(5, 5), (5, 5), (3, 3)]);
            wear_off(t, &[(w, (4, 2), (6, 4), &[]), (b, (4, 4), (2, 2), &[])]);
            // One target is gone: the other is still affected.
            next_main(t, P0);
            aim(t, w);
            aim(t, b);
            t.enter(P0, n);
            stacked(t, 1, "it entered");
            moves(t, w, Zone::Exile);
            assert_eq!(pts(t, [b, g]), [(4, 4), (3, 3)]);
        }),
    ]);
}

#[test]
fn pumps_your_creatures_when_it_enters() {
    cr!("603.2", "603.6a", "611.2a", "611.2c", "514.2");
    cases(&[
        // "When this creature enters, creatures you control gain trample and get +X/+0 until
        // end of turn, where X is the number of artifacts you control."
        ("Craterclaw Colossus", |t, n| {
            cr!("608.2h", "702.19b");
            // Sol Ring, Memnite and itself.
            let ring = t.battlefield(P0, "Sol Ring");
            let m = t.battlefield(P0, "Memnite");
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Sol Ring");
            let theirs = t.battlefield(P1, "Hill Giant");
            let c = enters(t, P0, n, 1);
            let axe = t.battlefield(P0, "Bonesplitter");
            let late = enters(t, P0, "Grizzly Bears", 0);
            assert_eq!(pts(t, [late, theirs]), [(2, 2), (3, 3)]);
            for x in [late, theirs, ring] {
                assert!(!kw(t, x, K::Trample));
            }
            combat(t, &[(c, pl(P1))], &[(theirs, c)]);
            assert_eq!(lives(t), [20, 15], "8 damage to a 3/3 with trample");
            wear_off(
                t,
                &[
                    (c, (8, 5), (5, 5), &[K::Trample]),
                    (m, (4, 1), (1, 1), &[K::Trample]),
                    (b, (5, 2), (2, 2), &[K::Trample]),
                ],
            );
            // No artifact is left as the ability resolves: X is 0.
            next_main(t, P0);
            let c2 = t.enter(P0, n);
            stacked(t, 1, "another Colossus");
            for x in [ring, m, c, axe, c2] {
                vanish(t, x);
            }
            t.resolve_all();
            assert_eq!(t.pt(b), (2, 2));
            assert!(kw(t, b, K::Trample));
        }),
        // "When this creature enters, creatures you control get +1/+0 until end of turn.
        // Kithkin creatures you control also gain first strike until end of turn."
        ("Gallant Fowlknight", |t, n| {
            cr!("702.7b");
            let k = t.battlefield(P0, "Kithkin Shielddare");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Ballyrush Banneret");
            // Noncreature permanents, one of them a Kithkin too.
            let land = t.battlefield(P0, "Mishra's Factory");
            let core = t.battlefield(P0, "Firdoch Core");
            let f = enters(t, P0, n, 1);
            assert_eq!(t.pt(theirs), (2, 1));
            assert!(!kw(t, b, K::FirstStrike) && !kw(t, theirs, K::FirstStrike));
            let late = enters(t, P0, "Kithkin Shielddare", 0);
            assert_eq!(t.pt(late), (1, 1));
            assert!(!kw(t, late, K::FirstStrike));
            wakes_unchanged(t, land);
            wakes_unchanged(t, core);
            combat(t, &[(k, pl(P1))], &[(theirs, k)]);
            assert!(
                t.on_battlefield(k) && !t.on_battlefield(theirs),
                "first strike"
            );
            wear_off(
                t,
                &[
                    (f, (4, 4), (3, 4), &[K::FirstStrike]),
                    (k, (2, 1), (1, 1), &[K::FirstStrike]),
                    (b, (3, 2), (2, 2), &[]),
                ],
            );
        }),
        // "Flash. Lifelink."
        // "When this creature enters, other Humans you control get +1/+1 and gain lifelink
        // until end of turn."
        ("Heron's Grace Champion", |t, n| {
            cr!("702.15b");
            let h = t.battlefield(P0, "Elite Vanguard");
            let h2 = t.battlefield(P0, "Femeref Scouts");
            let b = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Elite Vanguard");
            let c = enters(t, P0, n, 1);
            let late = enters(t, P0, "Elite Vanguard", 0);
            assert_eq!(
                pts(t, [c, b, theirs, late]),
                [(3, 3), (2, 2), (2, 1), (2, 1)]
            );
            for x in [b, theirs, late] {
                assert!(!kw(t, x, K::Lifelink));
            }
            swing(t, P1, &[h]);
            assert_eq!(lives(t), [23, 17]);
            wear_off(
                t,
                &[
                    (h, (3, 2), (2, 1), &[K::Lifelink]),
                    (h2, (2, 5), (1, 4), &[K::Lifelink]),
                ],
            );
            assert!(kw(t, c, K::Lifelink), "its own");
        }),
    ]);
}
