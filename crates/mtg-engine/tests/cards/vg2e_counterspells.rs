//! verified-gap-2 (chunk E): activated abilities that counter a target spell (of a color, a
//! type, targeting something, "unless its controller pays {N}") or a target activated or
//! triggered ability. Each row puts the target and a decoy differing only in the filtered
//! quality on the stack, checks the decoy isn't offered, that the countered spell went to its
//! owner's graveyard and did nothing (CR 701.6a) while the decoy resolved, "unless pays" both
//! paid (the spell resolves, the mana spent) and not, and each cost (with a decoy for its
//! filter) and activation restriction.

use super::vg2e_common::*;
use mtg_engine::testing::*;
use mtg_engine::*;

/// `p` activates `src`'s ability containing `text` targeting `what` (a spell or an ability on
/// the stack); the choice offered it and `also`, none of `decoys`; then the stack resolves.
#[allow(clippy::too_many_arguments)]
fn counter(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    what: ObjectId,
    also: &[ObjectId],
    decoys: &[ObjectId],
) {
    act(t, p, src, text, &[ob(what)]).expect("activating");
    let mut yes = vec![what];
    yes.extend_from_slice(also);
    offers(t, p, &yes, decoys);
    t.resolve_all();
}

/// Asserts the spell `id` was countered (it didn't resolve) and is in its owner's graveyard
/// (CR 701.6a).
fn countered(t: &TestGame, id: ObjectId, owner: PlayerId) {
    use mtg_engine::events::Event;
    let name = t.obj_now(id).chars.name.to_string();
    assert!(
        t.g.turn_events
            .iter()
            .any(|e| matches!(e, Event::Countered { what, .. } if *what == id)),
        "{name} countered"
    );
    assert!(
        !t.g.turn_events
            .iter()
            .any(|e| matches!(e, Event::SpellResolved { spell } if *spell == id)),
        "{name} didn't resolve"
    );
    assert_eq!(
        t.zone(id),
        Zone::Graveyard(owner),
        "{name} in its owner's graveyard"
    );
}

#[test]
fn vg2e_counter_target_spell_of_a_kind() {
    cr!("602.2", "701.6a", "115.1c");
    let rows: &[Row] = &[
        ("Lifeforce", || {
            // "{G}{G}: Counter target black spell." (Deathgrip, Douse: the same structure.)
            // The black instant is countered; a red instant isn't offered, and resolves.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Lifeforce");
            pay(&mut t, P0, "GG");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let blade = p1_casts(&mut t, "Doom Blade", &[ob(bears)]);
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            counter(&mut t, P0, src, "black spell", blade, &[], &[shock]);
            countered(&t, blade, P1);
            assert!(t.on_battlefield(bears), "Doom Blade did nothing");
            assert_eq!(t.life(P0), 18, "the Shock resolved");
        }),
        ("Order of the Sacred Torch", || {
            // "{T}, Pay 1 life: Counter target black spell." (Stromgald Cabal: the same
            // structure.)
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Order of the Sacred Torch");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let blade = p1_casts(&mut t, "Doom Blade", &[ob(bears)]);
            let growth = p1_casts(&mut t, "Giant Growth", &[ob(bears)]);
            counter(&mut t, P0, src, "black spell", blade, &[], &[growth]);
            countered(&t, blade, P1);
            assert!(t.on_battlefield(bears), "Doom Blade did nothing");
            assert_eq!(t.pt(bears), (5, 5), "the Giant Growth resolved");
            assert_eq!(t.life(P0), 19, "paid 1 life");
        }),
        ("Stronghold Biologist", || {
            // "{U}{U}, {T}, Discard a card: Counter target creature spell." A noncreature
            // spell isn't offered; refused with an empty hand.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Stronghold Biologist");
            pay(&mut t, P0, "UU");
            t.hand(P0, "Shock");
            let bears = p1_casts(&mut t, "Grizzly Bears", &[]);
            let alarm = p1_casts(&mut t, "Raise the Alarm", &[]);
            counter(&mut t, P0, src, "creature spell", bears, &[], &[alarm]);
            countered(&t, bears, P1);
            assert!(t.in_graveyard(P0, "Shock"), "discarded");
            assert_eq!(toks(&t, P1).len(), 2, "Raise the Alarm resolved");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Stronghold Biologist");
            pay(&mut t, P0, "UU");
            let bears = p1_casts(&mut t, "Grizzly Bears", &[]);
            assert!(
                refused(&mut t, P0, src, "creature spell", &[ob(bears)]),
                "no card"
            );
        }),
        ("Soulsworn Jury", || {
            // "{1}{U}, Sacrifice this creature: Counter target creature spell." An artifact
            // creature spell is one; an artifact spell isn't.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Soulsworn Jury");
            pay(&mut t, P0, "1U");
            let memnite = p1_casts(&mut t, "Memnite", &[]);
            let needle = p1_casts(&mut t, "Lodestone Needle", &[]);
            counter(&mut t, P0, src, "creature spell", memnite, &[], &[needle]);
            countered(&t, memnite, P1);
            assert!(t.in_graveyard(P0, "Soulsworn Jury"), "sacrificed");
            assert!(t.on_battlefield(needle), "the artifact resolved");
        }),
        ("Stronghold Machinist", || {
            // "{U}{U}, {T}, Discard a card: Counter target noncreature spell." A creature
            // spell isn't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Stronghold Machinist");
            pay(&mut t, P0, "UU");
            t.hand(P0, "Shock");
            let bears = p1_casts(&mut t, "Grizzly Bears", &[]);
            let alarm = p1_casts(&mut t, "Raise the Alarm", &[]);
            counter(&mut t, P0, src, "noncreature spell", alarm, &[], &[bears]);
            countered(&t, alarm, P1);
            assert!(toks(&t, P1).is_empty(), "no tokens");
            assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1, "resolved");
            assert!(t.in_graveyard(P0, "Shock"), "discarded");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Stronghold Machinist");
            pay(&mut t, P0, "UU");
            let alarm = p1_casts(&mut t, "Raise the Alarm", &[]);
            assert!(
                refused(&mut t, P0, src, "noncreature", &[ob(alarm)]),
                "no card"
            );
        }),
        ("Glen Elendra Archmage", || {
            // "{U}, Sacrifice this creature: Counter target noncreature spell." (Persist
            // returns it with a -1/-1 counter.)
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Glen Elendra Archmage");
            pay(&mut t, P0, "U");
            let bears = p1_casts(&mut t, "Grizzly Bears", &[]);
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            counter(&mut t, P0, src, "noncreature spell", shock, &[], &[bears]);
            countered(&t, shock, P1);
            assert_eq!(t.life(P0), 20, "the Shock did nothing");
            assert_eq!(t.named_on_battlefield("Grizzly Bears").len(), 1, "resolved");
            let a = t.named_on_battlefield("Glen Elendra Archmage");
            assert_eq!(a.len(), 1, "persist returned it");
            assert_eq!(t.counters(a[0], "-1/-1"), 1);
        }),
        ("Null Brooch", || {
            // "{2}, {T}, Discard your hand: Counter target noncreature spell." All of P0's
            // hand is discarded; an artifact creature spell is a creature spell.
            ruling!(
                "Null Brooch",
                "A \u{201c}creature spell\u{201d} is any spell with the type Creature, even if it has other types such as Artifact"
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Null Brooch");
            pay(&mut t, P0, "2");
            in_hand(&mut t, P0, &["Shock", "Grizzly Bears", "Island"]);
            let memnite = p1_casts(&mut t, "Memnite", &[]);
            let needle = p1_casts(&mut t, "Lodestone Needle", &[]);
            counter(
                &mut t,
                P0,
                src,
                "noncreature spell",
                needle,
                &[],
                &[memnite],
            );
            countered(&t, needle, P1);
            hands(&t, &[0, 0]);
            yards(&t, &[3, 1]);
            assert_eq!(t.named_on_battlefield("Memnite").len(), 1, "resolved");
        }),
        ("Unyaro Griffin", || {
            // "Sacrifice this creature: Counter target red instant or sorcery spell." Each
            // half; a red creature spell and a white instant aren't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Unyaro Griffin");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let goblin = p1_casts(&mut t, "Raging Goblin", &[]);
            let alarm = p1_casts(&mut t, "Raise the Alarm", &[]);
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            counter(
                &mut t,
                P0,
                src,
                "red instant or sorcery",
                shock,
                &[],
                &[goblin, alarm],
            );
            countered(&t, shock, P1);
            assert_eq!(t.life(P0), 20, "the Shock did nothing");
            assert!(t.on_battlefield(bears));
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Unyaro Griffin");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let slash = p1_casts(&mut t, "Flame Slash", &[ob(bears)]);
            counter(&mut t, P0, src, "red instant or sorcery", slash, &[], &[]);
            countered(&t, slash, P1);
            assert!(t.on_battlefield(bears), "the sorcery countered");
        }),
        ("Ertai, Wizard Adept", || {
            // "{2}{U}{U}, {T}: Counter target spell." Any spell; an ability isn't a spell.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Ertai, Wizard Adept");
            pay(&mut t, P0, "2UU");
            let sorc = t.battlefield(P1, "Prodigal Sorcerer");
            let bears = p1_casts(&mut t, "Grizzly Bears", &[]);
            let ab = act(&mut t, P1, sorc, "1 damage", &[pl(P0)])
                .unwrap()
                .unwrap();
            counter(&mut t, P0, src, "counter target spell", bears, &[], &[ab]);
            countered(&t, bears, P1);
            assert_eq!(t.life(P0), 19, "the ability resolved");
            // P0's Shock, which P1 gained control of (Aethersnatch), goes to its owner's
            // graveyard, not its controller's (CR 701.6a, 400.3).
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Ertai, Wizard Adept");
            let shock = super::vg1b_common::pay(&mut t, P0, "Shock");
            let sp = t.cast(P0, shock).target(P1).go();
            let snatch = super::vg1b_common::pay(&mut t, P1, "Aethersnatch");
            t.answer_yes(P1, false);
            t.cast(P1, snatch).target(sp).go();
            t.resolve();
            assert_eq!(t.obj_now(sp).controller, P1, "P1 controls P0's Shock");
            pay(&mut t, P0, "2UU");
            counter(&mut t, P0, src, "counter target spell", sp, &[], &[]);
            countered(&t, sp, P0);
            assert_eq!(t.life(P1), 20, "the Shock did nothing");
        }),
        ("Ertai, the Corrupted", || {
            // "{U}, {T}, Sacrifice a creature or enchantment: Counter target spell." Each
            // kind of sacrifice; an artifact and a land can't be.
            for ench in [false, true] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Ertai, the Corrupted");
                pay(&mut t, P0, "U");
                let fodder = if ench {
                    t.battlefield(P0, "Glorious Anthem")
                } else {
                    t.battlefield(P0, "Grizzly Bears")
                };
                let stone = t.battlefield(P0, "Mind Stone");
                let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
                choose(&mut t, P0, &[fodder]);
                counter(&mut t, P0, src, "counter target spell", shock, &[], &[]);
                countered(&t, shock, P1);
                assert_eq!(t.life(P0), 20);
                let islands = t.named_on_battlefield("Island");
                let mut no = vec![stone];
                no.extend(islands);
                chose_among_moved(&t, fodder, &[fodder], &no);
                assert!(!t.on_battlefield(fodder), "sacrificed");
            }
        }),
        ("Voidmage Prodigy", || {
            // "{U}{U}, Sacrifice a Wizard: Counter target spell." A non-Wizard can't be
            // sacrificed.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Voidmage Prodigy");
            pay(&mut t, P0, "UU");
            let wiz = t.battlefield(P0, "Fugitive Wizard");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Fugitive Wizard");
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            choose(&mut t, P0, &[wiz]);
            counter(&mut t, P0, src, "counter target spell", shock, &[], &[]);
            countered(&t, shock, P1);
            chose_among_moved(&t, wiz, &[wiz, src], &[bears, theirs]);
            assert_eq!(t.life(P0), 20);
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_counter_target_spell_that_targets() {
    cr!("602.2", "701.6a", "115.1c");
    let rows: &[Row] = &[
        ("Hydromorph Guardian", || {
            // "{U}, Sacrifice this creature: Counter target spell that targets a creature you
            // control." (Hydromorph Gull: the same structure.) A spell targeting P1's
            // creature, P0, or P0's noncreature artifact isn't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Hydromorph Guardian");
            pay(&mut t, P0, "U");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let stone = t.battlefield(P0, "Mind Stone");
            let s1 = p1_casts(&mut t, "Shock", &[ob(bears)]);
            let s2 = p1_casts(&mut t, "Shock", &[ob(theirs)]);
            let s3 = p1_casts(&mut t, "Shock", &[pl(P0)]);
            let s4 = p1_casts(&mut t, "Shatter", &[ob(stone)]);
            counter(
                &mut t,
                P0,
                src,
                "targets a creature you control",
                s1,
                &[],
                &[s2, s3, s4],
            );
            countered(&t, s1, P1);
            assert!(t.on_battlefield(bears), "the Shock did nothing");
            assert_eq!(t.life(P0), 18, "the others resolved");
            assert!(!t.on_battlefield(stone), "the Shatter resolved");
            assert!(t.in_graveyard(P0, "Hydromorph Guardian"), "sacrificed");
        }),
        ("Mistfolk", || {
            // "{U}: Counter target spell that targets this creature." A spell targeting
            // another creature of P0's isn't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Mistfolk");
            pay(&mut t, P0, "U");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let s1 = p1_casts(&mut t, "Shock", &[ob(src)]);
            let s2 = p1_casts(&mut t, "Shock", &[ob(bears)]);
            counter(&mut t, P0, src, "that targets ~", s1, &[], &[s2]);
            countered(&t, s1, P1);
            assert!(t.on_battlefield(src), "the Shock did nothing");
            assert!(!t.on_battlefield(bears), "the other resolved");
        }),
        ("Ring of Immortals", || {
            // "{3}, {T}: Counter target instant or Aura spell that targets a permanent you
            // control." Each half; an instant targeting P1's creature or P0, and a sorcery
            // targeting P0's creature, aren't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Ring of Immortals");
            pay(&mut t, P0, "3");
            let w = t.battlefield(P0, "Ancient Brontodon");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let aura = p1_casts(&mut t, "Pacifism", &[ob(w)]);
            let s1 = p1_casts(&mut t, "Shock", &[ob(w)]);
            let s2 = p1_casts(&mut t, "Shock", &[ob(theirs)]);
            let s3 = p1_casts(&mut t, "Shock", &[pl(P0)]);
            counter(
                &mut t,
                P0,
                src,
                "instant or aura spell",
                s1,
                &[aura],
                &[s2, s3],
            );
            countered(&t, s1, P1);
            assert_eq!(marked(&t, w), 0, "the Shock did nothing");
            assert!(t.on_battlefield(aura), "the Aura resolved");
            assert_eq!(t.life(P0), 18, "the Shock at P0 resolved");
            // A sorcery targeting P0's creature isn't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Ring of Immortals");
            pay(&mut t, P0, "3");
            let w = t.battlefield(P0, "Ancient Brontodon");
            let slash = p1_casts(&mut t, "Flame Slash", &[ob(w)]);
            let s1 = p1_casts(&mut t, "Shock", &[ob(w)]);
            counter(&mut t, P0, src, "instant or aura spell", s1, &[], &[slash]);
            assert_eq!(marked(&t, w), 4, "only the Flame Slash's damage");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Ring of Immortals");
            pay(&mut t, P0, "3");
            let w = t.battlefield(P0, "Ancient Brontodon");
            let aura = p1_casts(&mut t, "Pacifism", &[ob(w)]);
            counter(&mut t, P0, src, "instant or aura spell", aura, &[], &[]);
            countered(&t, aura, P1);
        }),
        ("Diplomatic Escort", || {
            // "{U}, {T}, Discard a card: Counter target spell or ability that targets a
            // creature." Each half; a spell and an ability targeting a player, and a spell
            // targeting a noncreature artifact, aren't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Diplomatic Escort");
            pay(&mut t, P0, "U");
            t.hand(P0, "Island");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let sorc = t.battlefield(P1, "Prodigal Sorcerer");
            let rod = t.battlefield(P1, "Rod of Ruin");
            let stone = t.battlefield(P0, "Mind Stone");
            let s1 = p1_casts(&mut t, "Shock", &[ob(bears)]);
            let s2 = p1_casts(&mut t, "Shock", &[pl(P0)]);
            let s3 = p1_casts(&mut t, "Shatter", &[ob(stone)]);
            pay(&mut t, P1, "3");
            let a1 = act(&mut t, P1, sorc, "1 damage", &[ob(bears)])
                .unwrap()
                .unwrap();
            let a2 = act(&mut t, P1, rod, "1 damage", &[pl(P0)])
                .unwrap()
                .unwrap();
            counter(
                &mut t,
                P0,
                src,
                "targets a creature",
                s1,
                &[a1],
                &[s2, s3, a2],
            );
            countered(&t, s1, P1);
            assert_eq!(marked(&t, bears), 1, "only the Sorcerer's 1");
            assert_eq!(t.life(P0), 17, "the others resolved");
            assert!(t.in_graveyard(P0, "Island"), "discarded");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Diplomatic Escort");
            pay(&mut t, P0, "U");
            t.hand(P0, "Island");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let sorc = t.battlefield(P1, "Prodigal Sorcerer");
            t.set_step(P1, Step::PrecombatMain);
            let a1 = act(&mut t, P1, sorc, "1 damage", &[ob(bears)])
                .unwrap()
                .unwrap();
            counter(&mut t, P0, src, "targets a creature", a1, &[], &[]);
            assert_eq!(marked(&t, bears), 0, "the ability countered");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_counter_unless_pays() {
    cr!("602.2", "701.6a", "118.12", "115.1c");
    let rows: &[Row] = &[
        ("Disruptive Student", || {
            // "{T}: Counter target spell unless its controller pays {1}." (Disruptive
            // Pitmage: the same structure.) Not paid: countered; paid: it resolves.
            for pays in [false, true] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Disruptive Student");
                let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
                let extra = t.lands(P1, "Wastes", 1);
                t.answer_yes(P1, pays);
                counter(
                    &mut t,
                    P0,
                    src,
                    "unless its controller pays",
                    shock,
                    &[],
                    &[],
                );
                if pays {
                    assert_eq!(t.life(P0), 18, "paid: it resolved");
                    assert!(all_tapped(&t, &extra), "{{1}} paid");
                } else {
                    countered(&t, shock, P1);
                    assert_eq!(t.life(P0), 20);
                    assert!(!all_tapped(&t, &extra), "nothing paid");
                }
            }
        }),
        ("Vodalian Mage", || {
            // "{U}, {T}: Counter target spell unless its controller pays {1}." P1 can't pay
            // with no untapped mana.
            for pays in [false, true] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Vodalian Mage");
                pay(&mut t, P0, "U");
                let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
                if pays {
                    t.lands(P1, "Wastes", 1);
                }
                t.answer_yes(P1, true);
                counter(
                    &mut t,
                    P0,
                    src,
                    "unless its controller pays",
                    shock,
                    &[],
                    &[],
                );
                if pays {
                    assert_eq!(t.life(P0), 18, "paid: it resolved");
                } else {
                    countered(&t, shock, P1);
                    assert_eq!(t.life(P0), 20, "no mana to pay");
                }
            }
        }),
        ("Wizard Replica", || {
            // "{U}, Sacrifice this creature: Counter target spell unless its controller pays
            // {2}." One extra mana isn't enough.
            for (extra, resolves) in [(1, false), (2, true)] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Wizard Replica");
                pay(&mut t, P0, "U");
                let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
                t.lands(P1, "Wastes", extra);
                t.answer_yes(P1, true);
                counter(
                    &mut t,
                    P0,
                    src,
                    "unless its controller pays",
                    shock,
                    &[],
                    &[],
                );
                assert_eq!(t.life(P0), if resolves { 18 } else { 20 }, "{extra} mana");
                assert!(t.in_graveyard(P0, "Wizard Replica"), "sacrificed");
            }
        }),
        ("Soratami Savant", || {
            // "{3}, Return a land you control to its owner's hand: Counter target spell
            // unless its controller pays {3}." A nonland permanent and P1's land can't be
            // returned.
            for (extra, resolves) in [(2, false), (3, true)] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Soratami Savant");
                pay(&mut t, P0, "3");
                let land = t.battlefield(P0, "Island");
                let stone = t.battlefield(P0, "Mind Stone");
                let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
                t.lands(P1, "Wastes", extra);
                t.answer_yes(P1, true);
                choose(&mut t, P0, &[land]);
                counter(
                    &mut t,
                    P0,
                    src,
                    "unless its controller pays",
                    shock,
                    &[],
                    &[],
                );
                assert_eq!(t.life(P0), if resolves { 18 } else { 20 }, "{extra} mana");
                in_hand_of(&t, land, P0);
                let theirs = t.named_on_battlefield("Mountain");
                let mut no = vec![stone];
                no.extend(theirs);
                chose_among_moved(&t, land, &[land], &no);
            }
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Soratami Savant");
            t.battlefield(P0, "Mind Stone");
            colorless(&mut t, 3);
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            assert!(
                refused(&mut t, P0, src, "unless", &[ob(shock)]),
                "no land of P0's"
            );
        }),
        ("Judge's Familiar", || {
            // "Sacrifice this creature: Counter target instant or sorcery spell unless its
            // controller pays {1}." (Cursecatcher: the same structure.) Each half; a creature
            // spell isn't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Judge's Familiar");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let goblin = p1_casts(&mut t, "Raging Goblin", &[]);
            let shock = p1_casts(&mut t, "Shock", &[ob(bears)]);
            counter(&mut t, P0, src, "instant or sorcery", shock, &[], &[goblin]);
            countered(&t, shock, P1);
            assert_eq!(t.life(P0), 20);
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Judge's Familiar");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let slash = p1_casts(&mut t, "Flame Slash", &[ob(bears)]);
            t.lands(P1, "Wastes", 1);
            t.answer_yes(P1, true);
            counter(&mut t, P0, src, "instant or sorcery", slash, &[], &[]);
            assert!(!t.on_battlefield(bears), "paid: the sorcery resolved");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Judge's Familiar");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let slash = p1_casts(&mut t, "Flame Slash", &[ob(bears)]);
            t.lands(P1, "Wastes", 1);
            t.answer_yes(P1, false);
            counter(&mut t, P0, src, "instant or sorcery", slash, &[], &[]);
            countered(&t, slash, P1);
            assert!(t.on_battlefield(bears), "declined: countered");
        }),
        ("Diversion Unit", || {
            // "{U}, Sacrifice this creature: Counter target instant or sorcery spell unless
            // its controller pays {3}." Each half; a creature spell isn't offered.
            for (extra, resolves) in [(2, false), (3, true)] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Diversion Unit");
                pay(&mut t, P0, "U");
                let goblin = p1_casts(&mut t, "Raging Goblin", &[]);
                let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
                t.lands(P1, "Wastes", extra);
                t.answer_yes(P1, true);
                counter(&mut t, P0, src, "instant or sorcery", shock, &[], &[goblin]);
                assert_eq!(t.life(P0), if resolves { 18 } else { 20 }, "{extra} mana");
            }
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Diversion Unit");
            pay(&mut t, P0, "U");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let slash = p1_casts(&mut t, "Flame Slash", &[ob(bears)]);
            counter(&mut t, P0, src, "instant or sorcery", slash, &[], &[]);
            countered(&t, slash, P1);
            assert!(t.on_battlefield(bears), "the sorcery countered");
        }),
        ("Vodalian Hexcatcher", || {
            // "Sacrifice a Merfolk: Counter target noncreature spell unless its controller
            // pays {1}." The Hexcatcher itself or another Merfolk; a non-Merfolk can't be
            // sacrificed; a creature spell isn't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Vodalian Hexcatcher");
            let m = t.battlefield(P0, "Merfolk of the Pearl Trident");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Coral Merfolk");
            let goblin = p1_casts(&mut t, "Raging Goblin", &[]);
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            choose(&mut t, P0, &[m]);
            counter(&mut t, P0, src, "noncreature spell", shock, &[], &[goblin]);
            countered(&t, shock, P1);
            chose_among_moved(&t, m, &[m, src], &[bears, theirs]);
            assert!(!t.on_battlefield(m), "sacrificed");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Vodalian Hexcatcher");
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            t.lands(P1, "Wastes", 1);
            t.answer_yes(P1, true);
            choose(&mut t, P0, &[src]);
            counter(&mut t, P0, src, "noncreature spell", shock, &[], &[]);
            assert_eq!(t.life(P0), 18, "paid: it resolved");
        }),
        ("Martyr of Frost", || {
            // "{2}, Reveal X blue cards from your hand, Sacrifice this creature: Counter
            // target spell unless its controller pays {X}." Two of P0's three blue cards
            // revealed: X = 2 (not the number of blue cards in hand); a red card can't be
            // revealed for it.
            for (extra, resolves) in [(1, false), (2, true)] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Martyr of Frost");
                pay(&mut t, P0, "2");
                let blue = in_hand(&mut t, P0, &["Unsummon", "Divination", "Counterspell"]);
                let red = t.hand(P0, "Shock");
                let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
                t.lands(P1, "Wastes", extra);
                t.answer_yes(P1, true);
                x_is(&mut t, P0, 2);
                choose(&mut t, P0, &blue[..2]);
                counter(
                    &mut t,
                    P0,
                    src,
                    "unless its controller pays",
                    shock,
                    &[],
                    &[],
                );
                assert_eq!(t.life(P0), if resolves { 18 } else { 20 }, "X = 2, {extra}");
                chose_among(&t, blue[0], &blue, &[red]);
                hands(&t, &[4, 0]);
            }
        }),
        ("Callow Jushi // Jaraku the Interloper", || {
            // Jaraku: "Remove a ki counter from Jaraku: Counter target spell unless its
            // controller pays {2}." Refused with the ki counters on another permanent.
            for (extra, resolves) in [(1, false), (2, true)] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Callow Jushi // Jaraku the Interloper");
                assert!(mtg_engine::flip::flip(&mut t.g, src));
                t.g.recompute();
                let other = with_counters(
                    &mut t,
                    P0,
                    "Faithful Squire // Kaiso, Memory of Loyalty",
                    "ki",
                    2,
                );
                let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
                assert!(
                    refused(&mut t, P0, src, "remove a ki counter", &[ob(shock)]),
                    "the counters are on the other one"
                );
                add_counters(&mut t, src, "ki", 1);
                t.lands(P1, "Wastes", extra);
                t.answer_yes(P1, true);
                counter(&mut t, P0, src, "remove a ki counter", shock, &[], &[]);
                assert_eq!(t.life(P0), if resolves { 18 } else { 20 }, "{extra} mana");
                has_counters(&t, src, &[]);
                has_counters(&t, other, &[("ki", 2)]);
            }
        }),
        ("Mausoleum Wanderer", || {
            // "Sacrifice this creature: Counter target instant or sorcery spell unless its
            // controller pays {X}, where X is this creature's power." Pumped to 2/2 by
            // another Spirit entering and equipped with a Bonesplitter (+2/+0): 4/2, so X =
            // 4 (its power as it was sacrificed, not its toughness). Each half; a creature
            // spell isn't offered.
            for (extra, resolves) in [(3, false), (4, true)] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Mausoleum Wanderer");
                t.enter(P0, "Kami of Ancient Law");
                t.resolve_all();
                assert_eq!(t.pt(src), (2, 2), "the trigger resolved");
                let e = t.battlefield(P0, "Bonesplitter");
                attach(&mut t, e, src);
                assert_eq!(t.pt(src), (4, 2), "+2/+0");
                let goblin = p1_casts(&mut t, "Raging Goblin", &[]);
                let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
                t.lands(P1, "Wastes", extra);
                t.answer_yes(P1, true);
                counter(&mut t, P0, src, "instant or sorcery", shock, &[], &[goblin]);
                assert_eq!(t.life(P0), if resolves { 18 } else { 20 }, "X = 4, {extra}");
            }
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Mausoleum Wanderer");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let slash = p1_casts(&mut t, "Flame Slash", &[ob(bears)]);
            counter(&mut t, P0, src, "instant or sorcery", slash, &[], &[]);
            countered(&t, slash, P1);
            assert!(t.on_battlefield(bears), "the sorcery countered");
        }),
        ("Lilting Refrain", || {
            // "Sacrifice this enchantment: Counter target spell unless its controller pays
            // {X}, where X is the number of verse counters on this enchantment." Two verse
            // counters: X = 2.
            for (extra, resolves) in [(1, false), (2, true)] {
                let mut t = TestGame::new(2);
                let src = with_counters(&mut t, P0, "Lilting Refrain", "verse", 2);
                let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
                t.lands(P1, "Wastes", extra);
                t.answer_yes(P1, true);
                counter(
                    &mut t,
                    P0,
                    src,
                    "unless its controller pays",
                    shock,
                    &[],
                    &[],
                );
                assert_eq!(t.life(P0), if resolves { 18 } else { 20 }, "X = 2, {extra}");
                assert!(t.in_graveyard(P0, "Lilting Refrain"), "sacrificed");
            }
        }),
        ("Mirrorshell Crab", || {
            // "Channel — {2}{U}, Discard this card: Counter target spell or ability unless its
            // controller pays {3}." Activated from P0's hand; each half; refused with nothing
            // to target (the card stays in hand).
            ruling!(
                "Mirrorshell Crab",
                "If a channel ability requires a target, you may not activate it without a target just to discard the card."
            );
            ruling!(
                "Mirrorshell Crab",
                "Discarding the card is part of the cost to activate a channel ability."
            );
            let mut t = TestGame::new(2);
            let crab = t.hand(P0, "Mirrorshell Crab");
            pay(&mut t, P0, "2U");
            assert!(refused(
                &mut t,
                P0,
                crab,
                "counter target spell or ability",
                &[]
            ));
            assert_eq!(t.zone(crab), Zone::Hand(P0), "not discarded");
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            counter(
                &mut t,
                P0,
                crab,
                "counter target spell or ability",
                shock,
                &[],
                &[],
            );
            countered(&t, shock, P1);
            assert_eq!(t.life(P0), 20);
            assert!(t.in_graveyard(P0, "Mirrorshell Crab"), "discarded");
            let mut t = TestGame::new(2);
            let crab = t.hand(P0, "Mirrorshell Crab");
            pay(&mut t, P0, "2U");
            let sorc = t.battlefield(P1, "Prodigal Sorcerer");
            t.set_step(P1, Step::PrecombatMain);
            let ab = act(&mut t, P1, sorc, "1 damage", &[pl(P0)])
                .unwrap()
                .unwrap();
            t.lands(P1, "Wastes", 2);
            t.answer_yes(P1, true);
            counter(
                &mut t,
                P0,
                crab,
                "counter target spell or ability",
                ab,
                &[],
                &[],
            );
            assert_eq!(t.life(P0), 20, "2 can't pay {{3}}: the ability countered");
            // Paid: the spell resolves.
            let mut t = TestGame::new(2);
            let crab = t.hand(P0, "Mirrorshell Crab");
            pay(&mut t, P0, "2U");
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            let extra = t.lands(P1, "Wastes", 3);
            t.answer_yes(P1, true);
            counter(
                &mut t,
                P0,
                crab,
                "counter target spell or ability",
                shock,
                &[],
                &[],
            );
            assert!(all_tapped(&t, &extra), "{{3}} paid");
            assert_eq!(t.life(P0), 18, "paid: the Shock resolved");
        }),
        ("Disciple of the Ring", || {
            // "{1}, Exile an instant or sorcery card from your graveyard: Choose one — •
            // Counter target noncreature spell unless its controller pays {2}. • This
            // creature gets +1/+1 until end of turn. • Tap target creature. • Untap target
            // creature." Each mode; a creature card and P1's instant can't be exiled; a
            // noncreature isn't offered to tap or untap; the counter mode not paid (1 can't
            // pay {2}) and paid.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Disciple of the Ring");
            colorless(&mut t, 4);
            let cards = [
                t.graveyard(P0, "Shock"),
                t.graveyard(P0, "Divination"),
                t.graveyard(P0, "Unsummon"),
                t.graveyard(P0, "Flame Slash"),
            ];
            let bears_card = t.graveyard(P0, "Grizzly Bears");
            let theirs = t.graveyard(P1, "Shock");
            let goblin = p1_casts(&mut t, "Raging Goblin", &[]);
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            t.lands(P1, "Wastes", 1);
            t.answer_yes(P1, true);
            choose(&mut t, P0, &[cards[0]]);
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
            counter(&mut t, P0, src, "choose one", shock, &[], &[goblin]);
            countered(&t, shock, P1);
            assert_eq!(t.life(P0), 20, "1 can't pay {{2}}");
            chose_among_moved(&t, cards[0], &cards, &[bears_card, theirs]);
            exiled(&t, cards[0]);
            t.set_step(P0, Step::PrecombatMain);
            choose(&mut t, P0, &[cards[1]]);
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
            run(&mut t, P0, src, "choose one", &[]);
            assert_eq!(t.pt(src), (4, 5), "+1/+1");
            let g = t.battlefield(P1, "Hill Giant");
            let stone = t.battlefield(P1, "Mind Stone");
            choose(&mut t, P0, &[cards[2]]);
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![2]));
            act(&mut t, P0, src, "choose one", &[ob(g)]).unwrap();
            offers(&t, P0, &[g, src], &[stone]);
            t.resolve_all();
            assert!(is_tapped(&t, g), "tapped");
            choose(&mut t, P0, &[cards[3]]);
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![3]));
            act(&mut t, P0, src, "choose one", &[ob(g)]).unwrap();
            offers(&t, P0, &[g, src], &[stone]);
            t.resolve_all();
            assert!(!is_tapped(&t, g), "untapped");
            next_turn(&mut t);
            assert_eq!(t.pt(src), (3, 4), "until end of turn");
            // The counter mode, paid: the spell resolves.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Disciple of the Ring");
            colorless(&mut t, 1);
            let card = t.graveyard(P0, "Shock");
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            let extra = t.lands(P1, "Wastes", 2);
            t.answer_yes(P1, true);
            choose(&mut t, P0, &[card]);
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![0]));
            counter(&mut t, P0, src, "choose one", shock, &[], &[]);
            assert!(all_tapped(&t, &extra), "{{2}} paid");
            assert_eq!(t.life(P0), 18, "paid: the Shock resolved");
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Disciple of the Ring");
            colorless(&mut t, 1);
            t.graveyard(P0, "Grizzly Bears");
            t.graveyard(P1, "Shock");
            t.answer(P0, DecisionKind::Modes, Answer::Indices(vec![1]));
            assert!(
                refused(&mut t, P0, src, "choose one", &[]),
                "no instant or sorcery card"
            );
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_counter_target_ability() {
    cr!("602.2", "701.6a", "115.1c");
    let rows: &[Row] = &[
        ("Azorius Guildmage", || {
            // "{2}{U}: Counter target activated ability." A triggered ability and a spell
            // aren't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Azorius Guildmage");
            pay(&mut t, P0, "2U");
            let sorc = t.battlefield(P1, "Prodigal Sorcerer");
            let v = p1_casts(&mut t, "Elvish Visionary", &[]);
            t.resolve();
            let trig = *t.g.stack.last().expect("the Visionary's trigger");
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            let ab = act(&mut t, P1, sorc, "1 damage", &[pl(P0)])
                .unwrap()
                .unwrap();
            counter(
                &mut t,
                P0,
                src,
                "activated ability",
                ab,
                &[],
                &[trig, shock],
            );
            assert_eq!(t.life(P0), 18, "only the Shock's 2");
            hands(&t, &[0, 1]);
            let _ = v;
        }),
        ("Rimewind Cryomancer", || {
            // "{1}, {T}: Counter target activated ability. Activate only if you control four
            // or more snow permanents." Three (and P1's): refused; four: it works. A
            // triggered ability and a spell aren't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Rimewind Cryomancer");
            pay(&mut t, P0, "1");
            t.lands(P0, "Snow-Covered Island", 2);
            t.battlefield(P0, "Rimebound Dead");
            t.lands(P1, "Snow-Covered Island", 2);
            let sorc = t.battlefield(P1, "Prodigal Sorcerer");
            p1_casts(&mut t, "Elvish Visionary", &[]);
            t.resolve();
            let trig = *t.g.stack.last().expect("the Visionary's trigger");
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            let ab = act(&mut t, P1, sorc, "1 damage", &[pl(P0)])
                .unwrap()
                .unwrap();
            assert!(
                refused(&mut t, P0, src, "activated ability", &[ob(ab)]),
                "three"
            );
            t.battlefield(P0, "Snow-Covered Plains");
            counter(
                &mut t,
                P0,
                src,
                "activated ability",
                ab,
                &[],
                &[trig, shock],
            );
            assert_eq!(t.life(P0), 18, "only the Shock's 2");
            hands(&t, &[0, 1]);
        }),
        ("Brown Ouphe", || {
            // "{1}{G}, {T}: Counter target activated ability from an artifact source." The
            // ability of a creature that isn't an artifact and the triggered ability of an
            // artifact (Prophetic Prism's) aren't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Brown Ouphe");
            pay(&mut t, P0, "1G");
            let rod = t.battlefield(P1, "Rod of Ruin");
            let sorc = t.battlefield(P1, "Prodigal Sorcerer");
            p1_casts(&mut t, "Prophetic Prism", &[]);
            t.resolve();
            let trig = *t.g.stack.last().expect("the Prism's trigger");
            pay(&mut t, P1, "3");
            let a1 = act(&mut t, P1, rod, "1 damage", &[pl(P0)])
                .unwrap()
                .unwrap();
            let a2 = act(&mut t, P1, sorc, "1 damage", &[pl(P0)])
                .unwrap()
                .unwrap();
            counter(&mut t, P0, src, "artifact source", a1, &[], &[a2, trig]);
            assert_eq!(t.life(P0), 19, "only the Sorcerer's 1");
            hands(&t, &[0, 1]);
        }),
        ("Adric, Mathematical Genius", || {
            // "Ultimate Sacrifice — {1}{U}, Sacrifice Adric: Counter target activated or
            // triggered ability." Each half; a spell isn't offered.
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Adric, Mathematical Genius");
            pay(&mut t, P0, "1U");
            let sorc = t.battlefield(P1, "Prodigal Sorcerer");
            p1_casts(&mut t, "Elvish Visionary", &[]);
            t.resolve();
            let trig = *t.g.stack.last().expect("the Visionary's trigger");
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            let ab = act(&mut t, P1, sorc, "1 damage", &[pl(P0)])
                .unwrap()
                .unwrap();
            counter(
                &mut t,
                P0,
                src,
                "counter target activated or triggered",
                trig,
                &[ab],
                &[shock],
            );
            hands(&t, &[0, 0]);
            assert_eq!(t.life(P0), 17, "the others resolved");
            assert!(
                t.in_graveyard(P0, "Adric, Mathematical Genius"),
                "sacrificed"
            );
            let mut t = TestGame::new(2);
            let src = t.battlefield(P0, "Adric, Mathematical Genius");
            pay(&mut t, P0, "1U");
            let sorc = t.battlefield(P1, "Prodigal Sorcerer");
            t.set_step(P1, Step::PrecombatMain);
            let ab = act(&mut t, P1, sorc, "1 damage", &[pl(P0)])
                .unwrap()
                .unwrap();
            counter(
                &mut t,
                P0,
                src,
                "counter target activated or triggered",
                ab,
                &[],
                &[],
            );
            assert_eq!(t.life(P0), 20, "the activated ability countered");
        }),
    ];
    run_rows(rows);
}

#[test]
fn vg2e_counter_named_or_own() {
    cr!("602.2", "701.6a", "115.1c");
    let rows: &[Row] = &[
        ("Declaration of Naught", || {
            // "As this enchantment enters, choose a card name. {U}: Counter target spell with
            // the chosen name." Shock named: a Lightning Bolt isn't offered.
            let mut t = TestGame::new(2);
            t.answer(P0, DecisionKind::Name, Answer::Text("Shock".into()));
            let src = t.enter(P0, "Declaration of Naught");
            pay(&mut t, P0, "U");
            let shock = p1_casts(&mut t, "Shock", &[pl(P0)]);
            let bolt = p1_casts(&mut t, "Lightning Bolt", &[pl(P0)]);
            counter(&mut t, P0, src, "chosen name", shock, &[], &[bolt]);
            countered(&t, shock, P1);
            assert_eq!(t.life(P0), 17, "only the Bolt's 3");
        }),
        ("Goblin Artisans", || {
            // "{T}: Flip a coin. If you win the flip, draw a card. If you lose the flip,
            // counter target artifact spell you control that isn't the target of an ability
            // from another creature named Goblin Artisans." P1's artifact spell and P0's
            // nonartifact spell aren't offered; nor P0's artifact spell targeted by another
            // Artisans' ability. Won: P0 draws, the spell resolves; lost: it's countered.
            for win in [true, false] {
                let mut t = TestGame::new(2);
                let src = t.battlefield(P0, "Goblin Artisans");
                let other = t.battlefield(P0, "Goblin Artisans");
                let mine = super::vg1b_common::pay(&mut t, P0, "Mind Stone");
                let mine = t.cast(P0, mine).go();
                let mine2 = super::vg1b_common::pay(&mut t, P0, "Lodestone Needle");
                let mine2 = t.cast(P0, mine2).go();
                let theirs = super::vg1b_common::pay(&mut t, P1, "Lodestone Needle");
                let theirs = t.cast(P1, theirs).go();
                let growth = super::vg1b_common::pay(&mut t, P0, "Giant Growth");
                let growth = t.cast(P0, growth).target(other).go();
                act(&mut t, P0, other, "flip a coin", &[ob(mine2)]).unwrap();
                act(&mut t, P0, src, "flip a coin", &[ob(mine)]).unwrap();
                coin(&mut t, win);
                offers(&t, P0, &[mine], &[theirs, growth, mine2]);
                let hand = t.hand_size(P0);
                t.resolve();
                if win {
                    assert_eq!(t.hand_size(P0), hand + 1, "won: a card drawn");
                    assert!(on_stack(&t, mine), "not countered");
                } else {
                    assert_eq!(t.hand_size(P0), hand, "lost: no card");
                    countered(&t, mine, P0);
                }
            }
        }),
    ];
    run_rows(rows);
}
