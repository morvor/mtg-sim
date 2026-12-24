//! verified-gap-2 (chunk E): activated abilities that put a card or permanent on top of, on
//! the bottom of, or third from the top of its owner's library, shuffle a permanent into its
//! owner's library, make a player shuffle, or reveal the top card of a library. Each row
//! checks the card is in the right library (its owner's, CR 400.3) at the right position (a
//! new object, CR 400.7), the decoys of each target restriction (another kind of card, a card
//! in another player's graveyard for "your graveyard") not offered and left where they were,
//! who shuffled, and each cost and activation restriction.

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// Asserts the card `id` (followed through its zone change) is the `n`th card from the top
/// of `owner`'s library (0 = the top).
fn nth_from_top(t: &TestGame, id: ObjectId, owner: PlayerId, n: usize) {
    assert_eq!(t.zone(id), Zone::Library(owner), "in its owner's library");
    assert_ne!(t.g.current(id), id, "a new object");
    assert_eq!(
        top_n(t, owner, n + 1)[n],
        t.g.current(id),
        "position {n} from the top"
    );
}

/// Asserts the card `id` (followed through its zone change) is the bottom card of `owner`'s
/// library.
fn at_bottom(t: &TestGame, id: ObjectId, owner: PlayerId) {
    assert_eq!(t.zone(id), Zone::Library(owner), "in its owner's library");
    assert_ne!(t.g.current(id), id, "a new object");
    assert_eq!(bottom_n(t, owner, 1)[0], t.g.current(id), "on the bottom");
}

/// `p` activates `src`'s ability containing `text` targeting `target`; the choice offered it
/// and `also`, none of `decoys`; it resolves, and the decoys stayed where they were.
fn moves(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    target: ObjectId,
    also: &[ObjectId],
    decoys: &[ObjectId],
) {
    let before = zones(t, decoys);
    act(t, p, src, text, &[ob(target)]).expect("activating");
    let mut yes = vec![target];
    yes.extend_from_slice(also);
    offers(t, p, &yes, decoys);
    t.resolve_all();
    stayed(t, &before);
}

#[test]
fn vg2e_graveyard_card_to_top_of_library() {
    cr!("602.2", "115.1c", "400.7", "506.8a", "506.8g");
    let rows: &[Row] = &[
        ("Haunted Crossroads", || {
            // "{B}: Put target creature card from your graveyard on top of your library." A
            // noncreature card and P1's creature card aren't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Haunted Crossroads");
            pay(&mut t, P0, "B");
            let c = t.graveyard(P0, "Hill Giant");
            let other = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            moves(
                &mut t,
                P0,
                s,
                "on top of your library",
                c,
                &[],
                &[other, theirs],
            );
            nth_from_top(&t, c, P0, 0);
        }),
        ("Unholy Grotto", || {
            // "{B}, {T}: Put target Zombie card from your graveyard on top of your library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Unholy Grotto");
            pay(&mut t, P0, "B");
            let c = t.graveyard(P0, "Gravedigger");
            let other = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Walking Corpse");
            moves(&mut t, P0, s, "zombie card", c, &[], &[other, theirs]);
            nth_from_top(&t, c, P0, 0);
        }),
        ("Academy Ruins", || {
            // "{1}{U}, {T}: Put target artifact card from your graveyard on top of your
            // library." An artifact creature card is one; a nonartifact card isn't.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Academy Ruins");
            pay(&mut t, P0, "1U");
            let c = t.graveyard(P0, "Mind Stone");
            let also = t.graveyard(P0, "Memnite");
            let other = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Mind Stone");
            moves(&mut t, P0, s, "artifact card", c, &[also], &[other, theirs]);
            nth_from_top(&t, c, P0, 0);
        }),
        ("Volrath's Stronghold", || {
            // "{1}{B}, {T}: Put target creature card from your graveyard on top of your
            // library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Volrath's Stronghold");
            pay(&mut t, P0, "1B");
            let c = t.graveyard(P0, "Hill Giant");
            let other = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            moves(&mut t, P0, s, "creature card", c, &[], &[other, theirs]);
            nth_from_top(&t, c, P0, 0);
        }),
        ("Hall of Heliod's Generosity", || {
            // "{1}{W}, {T}: Put target enchantment card from your graveyard on top of your
            // library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hall of Heliod's Generosity");
            pay(&mut t, P0, "1W");
            let c = t.graveyard(P0, "Glorious Anthem");
            let other = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Pacifism");
            moves(&mut t, P0, s, "enchantment card", c, &[], &[other, theirs]);
            nth_from_top(&t, c, P0, 0);
        }),
        ("Hua Tuo, Honored Physician", || {
            // "{T}: Put target creature card from your graveyard on top of your library.
            // Activate only during your turn, before attackers are declared." Refused on P1's
            // turn and once attackers are declared.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hua Tuo, Honored Physician");
            let c = t.graveyard(P0, "Hill Giant");
            let other = t.graveyard(P0, "Shock");
            let theirs = t.graveyard(P1, "Grizzly Bears");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "creature card", &[ob(c)]),
                "P1's turn"
            );
            t.set_step(P0, Step::BeginningOfCombat);
            moves(&mut t, P0, s, "creature card", c, &[], &[other, theirs]);
            nth_from_top(&t, c, P0, 0);
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Hua Tuo, Honored Physician");
            let c = t.graveyard(P0, "Hill Giant");
            let b = t.battlefield(P0, "Grizzly Bears");
            attacking(&mut t, &[b]);
            assert!(
                refused(&mut t, P0, s, "creature card", &[ob(c)]),
                "attackers declared"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_card_to_bottom_of_library() {
    cr!("602.2", "115.1c", "400.7", "107.4e");
    let rows: &[Row] = &[
        ("Lin Sivvi, Defiant Hero", || {
            // "{3}: Put target Rebel card from your graveyard on the bottom of your library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Lin Sivvi, Defiant Hero");
            pay(&mut t, P0, "3");
            let c = t.graveyard(P0, "Ramosian Sergeant");
            let other = t.graveyard(P0, "Hill Giant");
            let theirs = t.graveyard(P1, "Ramosian Lieutenant");
            moves(
                &mut t,
                P0,
                s,
                "rebel card from your graveyard",
                c,
                &[],
                &[other, theirs],
            );
            at_bottom(&t, c, P0);
        }),
        ("Keeper of the Cadence", || {
            // "{3}: Put target artifact, instant, or sorcery card from a graveyard on the
            // bottom of its owner's library." P1's card to P1's library; each kind offered; a
            // creature card isn't.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Keeper of the Cadence");
            pay(&mut t, P0, "3");
            let c = t.graveyard(P1, "Shock");
            let art = t.graveyard(P0, "Mind Stone");
            let sorc = t.graveyard(P1, "Divination");
            let other = t.graveyard(P1, "Hill Giant");
            moves(
                &mut t,
                P0,
                s,
                "artifact, instant, or sorcery",
                c,
                &[art, sorc],
                &[other],
            );
            at_bottom(&t, c, P1);
        }),
        ("Grazing Kelpie", || {
            // "{G/U}, Sacrifice this creature: Put target card from a graveyard on the bottom
            // of its owner's library." (Persist returns the Kelpie.) A card in hand isn't
            // offered. Blue or green pays.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grazing Kelpie");
            pay(&mut t, P0, "U");
            let c = t.graveyard(P1, "Hill Giant");
            let mine = t.graveyard(P0, "Shock");
            let hand = t.hand(P1, "Shock");
            moves(
                &mut t,
                P0,
                s,
                "target card from a graveyard",
                c,
                &[mine],
                &[hand],
            );
            at_bottom(&t, c, P1);
            let k = t.named_on_battlefield("Grazing Kelpie");
            assert_eq!(k.len(), 1, "persist returned it");
            assert_eq!(t.counters(k[0], "-1/-1"), 1);
            // Green pays the hybrid too; red can't.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Grazing Kelpie");
            let r = pay(&mut t, P0, "R");
            let c = t.graveyard(P1, "Hill Giant");
            assert!(
                refused(&mut t, P0, s, "target card from a graveyard", &[ob(c)]),
                "red"
            );
            let g = pay(&mut t, P0, "G");
            run(&mut t, P0, s, "target card from a graveyard", &[ob(c)]);
            assert!(all_tapped(&t, &g) && !all_tapped(&t, &r), "green paid");
            at_bottom(&t, c, P1);
        }),
        ("Junktroller", || {
            // "{T}: Put target card from a graveyard on the bottom of its owner's library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Junktroller");
            let c = t.graveyard(P1, "Hill Giant");
            let mine = t.graveyard(P0, "Shock");
            let hand = t.hand(P1, "Shock");
            moves(
                &mut t,
                P0,
                s,
                "target card from a graveyard",
                c,
                &[mine],
                &[hand],
            );
            at_bottom(&t, c, P1);
        }),
        ("Malevolent Chandelier", || {
            // "{2}: Put target card from a graveyard on the bottom of its owner's library.
            // Activate only as a sorcery." Refused on P1's turn.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Malevolent Chandelier");
            pay(&mut t, P0, "2");
            let c = t.graveyard(P1, "Hill Giant");
            let mine = t.graveyard(P0, "Shock");
            let hand = t.hand(P1, "Shock");
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "target card", &[ob(c)]),
                "only as a sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            moves(
                &mut t,
                P0,
                s,
                "target card from a graveyard",
                c,
                &[mine],
                &[hand],
            );
            at_bottom(&t, c, P1);
        }),
        ("Mercenary Informer", || {
            // "{2}{W}: Put target nontoken Mercenary on the bottom of its owner's library."
            // (Rebel Informer: the same structure.) A Mercenary token and a non-Mercenary
            // aren't offered; P1's card goes to P1's library.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Mercenary Informer");
            pay(&mut t, P0, "2W");
            let c = t.battlefield(P1, "Cateran Brute");
            let tok = token(&mut t, P1, "Cateran Brute");
            let other = t.battlefield(P1, "Hill Giant");
            moves(&mut t, P0, s, "nontoken mercenary", c, &[s], &[tok, other]);
            at_bottom(&t, c, P1);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_permanent_into_library() {
    cr!("602.2", "115.1c", "400.7", "606.4");
    let rows: &[Row] = &[
        ("King Crab", || {
            // "{1}{U}, {T}: Put target green creature on top of its owner's library." A
            // nongreen creature and a green noncreature aren't offered; P1's creature goes
            // on P1's library.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "King Crab");
            pay(&mut t, P0, "1U");
            let c = t.battlefield(P1, "Grizzly Bears");
            let red = t.battlefield(P1, "Hill Giant");
            let ench = t.battlefield(P1, "Sylvan Library");
            moves(&mut t, P0, s, "green creature", c, &[], &[red, ench]);
            nth_from_top(&t, c, P1, 0);
        }),
        ("Teferi, Timeless Voyager", || {
            // "−3: Put target creature on top of its owner's library." Loyalty 4 → 1.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Teferi, Timeless Voyager");
            let c = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            moves(
                &mut t,
                P0,
                s,
                "on top of its owner's library",
                c,
                &[],
                &[stone],
            );
            nth_from_top(&t, c, P1, 0);
            assert_eq!(t.counters(s, "loyalty"), 1, "−3");
        }),
        ("Teferi, Hero of Dominaria", || {
            // "−3: Put target nonland permanent into its owner's library third from the
            // top." A land isn't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Teferi, Hero of Dominaria");
            let c = t.battlefield(P1, "Glorious Anthem");
            let b = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P1, "Forest");
            let top = top_n(&t, P1, 2);
            moves(&mut t, P0, s, "third from the top", c, &[b], &[land]);
            nth_from_top(&t, c, P1, 2);
            assert_eq!(top_n(&t, P1, 2), top, "the two cards above it");
            assert_eq!(t.counters(s, "loyalty"), 1, "−3");
        }),
        ("Rootrunner", || {
            // "{G}{G}, Sacrifice this creature: Put target land on top of its owner's
            // library." A nonland isn't offered.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Rootrunner");
            pay(&mut t, P0, "GG");
            let c = t.battlefield(P1, "Island");
            let b = t.battlefield(P1, "Grizzly Bears");
            moves(&mut t, P0, s, "target land", c, &[], &[b]);
            nth_from_top(&t, c, P1, 0);
            assert!(t.in_graveyard(P0, "Rootrunner"), "sacrificed");
        }),
        ("Cerulean Sphinx", || {
            // "{U}: This creature's owner shuffles it into their library." P0's Sphinx
            // controlled by P1: P1 activates it, and it goes into P0's library, P0 shuffling.
            let mut t = TestGame::new(2);
            let s = owned_by(&mut t, P0, P1, "Cerulean Sphinx");
            pay(&mut t, P1, "U");
            run(&mut t, P1, s, "shuffles it", &[]);
            assert_eq!(t.zone(s), Zone::Library(P0), "into its owner's library");
            assert!(shuffled(&t, P0), "P0 shuffled");
            assert!(!shuffled(&t, P1));
            libs(&t, &[31, 30]);
        }),
        ("Living Library", || {
            // "{6}, Sacrifice this creature: Choose target creature or planeswalker an
            // opponent controls. Its owner shuffles it into their library." Each half; P0's
            // own creature and an opponent's noncreature aren't offered; the owner (P0, of a
            // creature P1 controls) shuffles.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Living Library");
            pay(&mut t, P0, "6");
            let c = owned_by(&mut t, P0, P1, "Hill Giant");
            let pw = t.battlefield(P1, "Karn Liberated");
            let mine = t.battlefield(P0, "Grizzly Bears");
            let stone = t.battlefield(P1, "Mind Stone");
            moves(
                &mut t,
                P0,
                s,
                "creature or planeswalker",
                c,
                &[pw],
                &[mine, stone],
            );
            assert_eq!(t.zone(c), Zone::Library(P0), "into its owner's library");
            assert!(shuffled(&t, P0) && !shuffled(&t, P1));
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Living Library");
            pay(&mut t, P0, "6");
            let pw = t.battlefield(P1, "Karn Liberated");
            run(&mut t, P0, s, "creature or planeswalker", &[ob(pw)]);
            assert_eq!(t.zone(pw), Zone::Library(P1));
            assert!(shuffled(&t, P1));
        }),
        ("Stay Hidden, Stay Silent", || {
            // "{4}{U}{U}: Shuffle enchanted creature into its owner's library, then manifest
            // dread. Activate only as a sorcery." P1's creature into P1's library (P0 shuffling
            // it); P0 manifests one of its top two cards and puts the other into its graveyard. Only
            // the Aura's controller can activate it.
            ruling!(
                "Stay Hidden, Stay Silent",
                "Only the controller of Stay Hidden, Stay Silent may activate its last ability."
            );
            ruling!(
                "Stay Hidden, Stay Silent",
                "To manifest dread, look at the top two cards of your library. Manifest one"
            );
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Stay Hidden, Stay Silent");
            pay(&mut t, P0, "4UU");
            let c = t.battlefield(P1, "Hill Giant");
            attach(&mut t, s, c);
            pay(&mut t, P1, "4UU");
            assert!(
                refused(&mut t, P1, s, "manifest dread", &[]),
                "P1 doesn't control it"
            );
            t.set_step(P1, Step::PrecombatMain);
            assert!(
                refused(&mut t, P0, s, "manifest dread", &[]),
                "only as a sorcery"
            );
            t.set_step(P0, Step::PrecombatMain);
            let top = stack(&mut t, P0, &["Grizzly Bears", "Shock"]);
            choose(&mut t, P0, &[top[0]]);
            run(&mut t, P0, s, "manifest dread", &[]);
            assert_eq!(t.zone(c), Zone::Library(P1), "into its owner's library");
            // P0, the instruction's player, shuffles P1's library (CR 608.2c).
            interp!("shuffle-into-owners-library-by-the-instructions-player");
            assert!(t.g.turn_events.iter().any(|e| matches!(
                e,
                mtg_engine::events::Event::ShuffledByAnother { library, by }
                    if *library == P1 && *by == P0
            )));
            let fd = t.g.current(top[0]);
            assert_eq!(t.zone(fd), Zone::Battlefield, "manifested");
            assert!(t.obj_now(fd).face_down, "face down");
            assert_eq!(t.pt(fd), (2, 2));
            assert_eq!(t.zone(top[1]), Zone::Graveyard(P0), "the other card");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_shuffle_and_reveal() {
    cr!("602.2", "701.24a", "115.1c");
    let rows: &[Row] = &[
        ("Boggart Forager", || {
            // "{R}, Sacrifice this creature: Target player shuffles their library." Only the
            // target shuffles.
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Boggart Forager");
            pay(&mut t, P0, "R");
            act(&mut t, P0, s, "shuffles their library", &[pl(P1)]).unwrap();
            offers_pl(&t, P0, &[P0, P1, P2], &[]);
            t.resolve_all();
            assert!(shuffled(&t, P1) && !shuffled(&t, P0) && !shuffled(&t, P2));
            assert!(t.in_graveyard(P0, "Boggart Forager"), "sacrificed");
        }),
        ("Lantern of Insight", || {
            // "{T}, Sacrifice this artifact: Target player shuffles."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Lantern of Insight");
            act(&mut t, P0, s, "target player shuffles", &[pl(P2)]).unwrap();
            offers_pl(&t, P0, &[P0, P1, P2], &[]);
            t.resolve_all();
            assert!(shuffled(&t, P2) && !shuffled(&t, P0) && !shuffled(&t, P1));
            assert!(t.in_graveyard(P0, "Lantern of Insight"), "sacrificed");
        }),
        ("Soldier of Fortune", || {
            // "{R}, {T}: Target player shuffles their library."
            let mut t = TestGame::new(3);
            let s = t.battlefield(P0, "Soldier of Fortune");
            pay(&mut t, P0, "R");
            act(&mut t, P0, s, "shuffles their library", &[pl(P0)]).unwrap();
            offers_pl(&t, P0, &[P0, P1, P2], &[]);
            t.resolve_all();
            assert!(shuffled(&t, P0) && !shuffled(&t, P1) && !shuffled(&t, P2));
        }),
        ("Madblind Mountain", || {
            // "{R}, {T}: Shuffle your library. Activate only if you control two or more red
            // permanents." One red permanent (and P1's): refused; two: it works.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Madblind Mountain");
            pay(&mut t, P0, "R");
            t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Grizzly Bears");
            t.lands(P1, "Mountain", 2);
            t.battlefield(P1, "Raging Goblin");
            t.battlefield(P1, "Goblin Piker");
            assert!(
                refused(&mut t, P0, s, "shuffle your library", &[]),
                "one red"
            );
            t.battlefield(P0, "Raging Goblin");
            run(&mut t, P0, s, "shuffle your library", &[]);
            assert!(shuffled(&t, P0) && !shuffled(&t, P1));
        }),
        ("Myr Mindservant", || {
            // "{2}, {T}: Shuffle your library."
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Myr Mindservant");
            pay(&mut t, P0, "2");
            run(&mut t, P0, s, "shuffle your library", &[]);
            assert!(shuffled(&t, P0) && !shuffled(&t, P1));
            assert!(is_tapped(&t, s));
        }),
        ("Aven Windreader", || {
            // "{1}{U}: Target player reveals the top card of their library." P1 reveals its
            // top card; it stays there.
            let mut t = TestGame::new(2);
            let s = t.battlefield(P0, "Aven Windreader");
            pay(&mut t, P0, "1U");
            let top = stack(&mut t, P1, &["Lightning Bolt"]);
            stack(&mut t, P0, &["Grizzly Bears"]);
            act(&mut t, P0, s, "reveals the top card", &[pl(P1)]).unwrap();
            offers_pl(&t, P0, &[P0, P1], &[]);
            t.resolve_all();
            assert!(revealed(&t, "Lightning Bolt"), "revealed");
            assert!(!revealed(&t, "Grizzly Bears"), "only the target's");
            assert_eq!(top_n(&t, P1, 1), top, "it stays on top");
        }),
    ];
    run_rows(rows);
}
