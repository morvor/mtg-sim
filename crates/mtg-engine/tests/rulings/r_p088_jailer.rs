//! Rulings batch P088 — Yixlid Jailer ("Cards in graveyards lose all abilities."):
//! characteristic-defining abilities (CR 604.3, 613.1f), abilities that let a card be
//! cast from a graveyard (CR 601.2, 702.34), abilities that trigger from a graveyard
//! (CR 603.6c, 603.10), and abilities of the card in other zones.

use crate::r_p088_common::*;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

#[test]
fn tarmogoyf_in_a_graveyard_is_0_1_under_yixlid_jailer() {
    cr!("604.3", "613.1f", "208.2a");
    ruling!(
        "Yixlid Jailer",
        "If a card in a graveyard has an ability that defines a * in its power or toughness, that * is 0. For example, Tarmogoyf is a 0/1 creature card in your graveyard while you control Yixlid Jailer."
    );
    supported("Yixlid Jailer");
    supported("Tarmogoyf");
    let mut t = TestGame::new(2);
    let goyf = t.graveyard(P0, "Tarmogoyf");
    // Without Jailer: a creature card is in a graveyard (Tarmogoyf itself), 1/2.
    assert_eq!(t.pt(goyf), (1, 2));
    t.battlefield(P0, "Yixlid Jailer");
    assert_eq!(t.pt(goyf), (0, 1));
}

#[test]
fn yixlid_jailer_stops_flashback_but_not_other_permissions() {
    cr!("601.2", "601.2a", "601.2b", "601.2f", "702.34a", "613.1f");
    ruling!(
        "Yixlid Jailer",
        "If a spell or ability allows you to cast a spell from your graveyard, the first step in doing so is to move it to the stack. That spell's additional and alternative costs may be applied. However, if a card's own ability allows you to cast it from your graveyard (such as a flashback ability) Yixlid Jailer stops that ability."
    );
    supported("Think Twice");
    supported("Muldrotha, the Gravetide");
    supported("Kavu Titan");
    // Think Twice ("Draw a card. Flashback {2}{U}"): can't be cast from the graveyard.
    let mut t = TestGame::new(2);
    let tt = t.graveyard(P0, "Think Twice");
    pool(&mut t, P0, &[(ManaType::U, 3)]);
    assert!(can_cast(
        &mut t,
        P0,
        tt,
        CastMethod::Keyword(mtg_engine::keywords::KeywordKind::Flashback)
    ));
    t.battlefield(P1, "Yixlid Jailer");
    assert!(!can_cast(
        &mut t,
        P0,
        tt,
        CastMethod::Keyword(mtg_engine::keywords::KeywordKind::Flashback)
    ));
    // Muldrotha's permission still lets P0 cast Kavu Titan from the graveyard, and its
    // kicker (an additional cost, functioning on the stack) applies.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Yixlid Jailer");
    t.battlefield(P0, "Muldrotha, the Gravetide");
    let titan = t.graveyard(P0, "Kavu Titan");
    t.lands(P0, "Forest", 5);
    t.cast(P0, titan).kicked(true).go();
    t.resolve_all();
    assert_eq!(t.zone(titan), Zone::Battlefield);
    assert_eq!(t.counters(titan, counters::PLUS1), 3);
}

/// "That spell's additional and alternative costs may be applied." It has the abilities that
/// offer them on the stack, and Muldrotha is the permission to cast it from the graveyard. A card
/// is turned face down before it's put onto the stack, so morph isn't among them.
#[test]
fn yixlid_jailer_leaves_a_spells_alternative_costs() {
    cr!("113.6d", "601.2a", "601.2b", "702.37c", "708.4");
    ruling!(
        "Yixlid Jailer",
        "If a spell or ability allows you to cast a spell from your graveyard, the first step in doing so is to move it to the stack. That spell's additional and alternative costs may be applied."
    );
    use mtg_engine::keywords::KeywordKind;
    // The mana paid for it that way.
    for (card, method, with_jailer, mana) in [
        (
            "Mulldrifter",
            CastMethod::Keyword(KeywordKind::Evoke),
            true,
            3,
        ),
        (
            "Goblin Heelcutter",
            CastMethod::Keyword(KeywordKind::Dash),
            true,
            3,
        ),
        (
            "Leafcrown Dryad",
            CastMethod::Keyword(KeywordKind::Bestow),
            true,
            4,
        ),
        (
            "Skinthinner",
            CastMethod::FaceDown(KeywordKind::Morph),
            false,
            3,
        ),
        // Its own permission to be cast from the graveyard.
        (
            "Ox of Agonas",
            CastMethod::Keyword(KeywordKind::Escape),
            false,
            2,
        ),
    ] {
        supported(card);
        for jailer in [false, true] {
            let mut t = TestGame::new(2);
            for c in ["Muldrotha, the Gravetide", "Grizzly Bears"] {
                t.battlefield(P0, c);
            }
            if jailer {
                t.battlefield(P1, "Yixlid Jailer");
            }
            for _ in 0..8 {
                t.graveyard(P0, "Island");
            }
            let c = t.graveyard(P0, card);
            pool(
                &mut t,
                P0,
                &[(ManaType::U, 2), (ManaType::R, 2), (ManaType::G, 2)],
            );
            let castable = with_jailer || !jailer;
            assert_eq!(
                can_cast(&mut t, P0, c, method.clone()),
                castable,
                "{card} {method:?}, Yixlid Jailer {jailer}"
            );
            let spell = t.cast(P0, c).method(method.clone()).try_go();
            assert_eq!(spell.is_ok(), castable, "{card} {method:?} {jailer}");
            if castable {
                assert_eq!(
                    6 - t.g.player(P0).mana_pool.total(),
                    mana,
                    "{card} {jailer}"
                );
            }
        }
    }
}

/// So may a cost that another ability of the card offers in place of its mana cost: Snuff Out's
/// "If you control a Swamp, you may pay 4 life rather than pay this spell's mana cost." But
/// whether a player may begin to cast it as though it had flash is asked before the card moves,
/// where it has no ability that says so: not Rout's "You may cast this spell as though it had
/// flash if you pay {2} more to cast it.", nor Qasali Ambusher's "If a creature is attacking you
/// and you control a Forest and a Plains, you may cast this creature without paying its mana cost
/// and as though it had flash.", nor the "any time you could cast an instant" of Patron of the
/// Orochi's Snake offering, whose cost can be paid all the same.
#[test]
fn yixlid_jailer_leaves_a_cost_instead_of_the_mana_cost_but_not_the_casting_with_flash() {
    cr!("113.6d", "601.2a", "601.2b", "601.3", "601.3c");
    ruling!(
        "Yixlid Jailer",
        "If a spell or ability allows you to cast a spell from your graveyard, the first step in doing so is to move it to the stack. That spell's additional and alternative costs may be applied."
    );
    use crate::r_s01_common::attack_with;
    use crate::r_s08_common::legal_cast_methods;
    use mtg_engine::keywords::KeywordKind;
    use mtg_engine::turn::Step;
    for name in [
        "Yawgmoth's Agenda",
        "Snuff Out",
        "Rout",
        "Qasali Ambusher",
        "Patron of the Orochi",
    ] {
        supported(name);
    }
    for jailer in [false, true] {
        let game = || {
            let mut t = TestGame::new(2);
            // "You may play lands and cast spells from your graveyard."
            t.battlefield(P0, "Yawgmoth's Agenda");
            if jailer {
                t.battlefield(P1, "Yixlid Jailer");
            }
            t
        };
        // Snuff Out, with a Swamp and no other mana.
        let mut t = game();
        t.battlefield(P0, "Swamp");
        let bears = t.battlefield(P1, "Grizzly Bears");
        let snuff_out = t.graveyard(P0, "Snuff Out");
        let ways = legal_cast_methods(&mut t, P0, snuff_out);
        assert!(
            matches!(ways[..], [CastMethod::Alternative(_)]),
            "{jailer}: {ways:?}"
        );
        let cast = t.cast(P0, snuff_out).method(ways[0].clone());
        cast.target(bears).go();
        assert_eq!(t.life(P0), 16);
        t.resolve_all();
        assert!(!t.on_battlefield(bears));
        // Rout ({3}{W}{W}) in P0's upkeep, then as the sorcery it is.
        for (step, castable, cost) in [(Step::Upkeep, !jailer, 7), (Step::PrecombatMain, true, 5)] {
            let mut t = game();
            t.set_step(P0, step);
            let rout = t.graveyard(P0, "Rout");
            pool(&mut t, P0, &[(ManaType::W, 7)]);
            let ways = legal_cast_methods(&mut t, P0, rout);
            assert_eq!(!ways.is_empty(), castable, "{jailer} {step:?}: {ways:?}");
            let way = ways.first().cloned().unwrap_or(CastMethod::Normal);
            let spell = t.cast(P0, rout).method(way).try_go();
            assert_eq!(spell.is_ok(), castable, "{jailer} {step:?}");
            if castable {
                assert_eq!(7 - t.g.player(P0).mana_pool.total(), cost, "{step:?}");
            }
        }
        // Patron of the Orochi ({6}{G}{G}) with a Coiling Oracle ({G}{U}) for the offering.
        let offering = CastMethod::Keyword(KeywordKind::Offering);
        for (step, castable) in [(Step::Upkeep, !jailer), (Step::PrecombatMain, true)] {
            let mut t = game();
            t.set_step(P0, step);
            let snake = t.battlefield(P0, "Coiling Oracle");
            let patron = t.graveyard(P0, "Patron of the Orochi");
            pool(&mut t, P0, &[(ManaType::G, 6)]);
            let ways = legal_cast_methods(&mut t, P0, patron);
            let wanted = if castable {
                &[offering.clone()][..]
            } else {
                &[]
            };
            assert_eq!(ways, wanted, "{jailer} {step:?}");
            let spell = t.cast(P0, patron).method(offering.clone()).try_go();
            assert_eq!(spell.is_ok(), castable, "{jailer} {step:?}");
            assert_eq!(t.on_battlefield(snake), !castable, "{jailer} {step:?}");
        }
        // Qasali Ambusher while a creature attacks P0.
        let mut t = game();
        t.lands(P0, "Forest", 1);
        t.lands(P0, "Plains", 1);
        let bears = t.battlefield(P1, "Grizzly Bears");
        let ambusher = t.graveyard(P0, "Qasali Ambusher");
        t.set_step(P1, Step::BeginningOfCombat);
        attack_with(&mut t, &[(bears, Entity::Player(P0))]);
        let ways = legal_cast_methods(&mut t, P0, ambusher);
        assert_eq!(!ways.is_empty(), !jailer, "{ways:?}");
        let way = ways.first().cloned().unwrap_or(CastMethod::Normal);
        let spell = t.cast(P0, ambusher).method(way).try_go();
        assert_eq!(spell.is_ok(), !jailer);
    }
}

/// The costs and targets of a spell are those it has on the stack, with the abilities it lacked
/// in the graveyard: Frogmite has affinity for artifacts, and Doom Blade needs a target.
#[test]
fn a_card_without_abilities_in_the_graveyard_is_offered_by_the_abilities_of_its_spell() {
    cr!("601.2a", "601.2c", "601.2f", "702.41a");
    ruling!(
        "Yixlid Jailer",
        "If a spell or ability allows you to cast a spell from your graveyard, the first step in doing so is to move it to the stack."
    );
    // Four artifacts make Frogmite ({4}, "Affinity for artifacts") cost nothing.
    for artifacts in [3, 4] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Muldrotha, the Gravetide");
        t.battlefield(P1, "Yixlid Jailer");
        for _ in 0..artifacts {
            t.battlefield(P0, "Ornithopter");
        }
        let frogmite = t.graveyard(P0, "Frogmite");
        let castable = artifacts == 4;
        assert_eq!(can_cast(&mut t, P0, frogmite, CastMethod::Normal), castable);
        assert_eq!(t.cast(P0, frogmite).try_go().is_ok(), castable);
    }
    // "Destroy target nonblack creature.": Yixlid Jailer is black.
    for bears in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Yawgmoth's Agenda");
        t.battlefield(P1, "Yixlid Jailer");
        if bears {
            t.battlefield(P1, "Grizzly Bears");
        }
        let blade = t.graveyard(P0, "Doom Blade");
        pool(&mut t, P0, &[(ManaType::B, 2)]);
        assert_eq!(can_cast(&mut t, P0, blade, CastMethod::Normal), bears);
        assert_eq!(t.cast(P0, blade).try_go().is_ok(), bears);
    }
}

#[test]
fn yixlid_jailer_stops_abilities_that_trigger_from_the_graveyard() {
    cr!("603.6c", "603.10", "613.1f", "702.29a");
    rulesguru!(196);
    ruling!(
        "Yixlid Jailer",
        "If an ability triggers when the object that has it is put into a graveyard from anywhere other than the battlefield, such as Krosan Tusker or Narcomoeba, that ability triggers from the graveyard. Yixlid Jailer stops those abilities from triggering at all. This includes abilities that trigger when a card is put into a graveyard \"from anywhere,\" even if that card was on the battlefield."
    );
    supported("Narcomoeba");
    supported("Krosan Tusker");
    supported("Dread");
    for jailer in [false, true] {
        let mut t = TestGame::new(2);
        if jailer {
            t.battlefield(P1, "Yixlid Jailer");
        }
        // Narcomoeba: "When this card is put into your graveyard from your library, you
        // may put it onto the battlefield."
        let n = t.library_top(P0, "Narcomoeba");
        t.answer_yes(P0, true);
        t.g.mill(P0, 1);
        t.resolve_all();
        assert_eq!(
            t.zone(n) == Zone::Battlefield,
            !jailer,
            "Narcomoeba {jailer}"
        );
        // Krosan Tusker: "When you cycle this card, you may search your library for a
        // basic land card ..."
        let tusker = t.hand(P0, "Krosan Tusker");
        pool(&mut t, P0, &[(ManaType::G, 1), (ManaType::C, 2)]);
        crate::r_s04_common::cycle(&mut t, P0, tusker, 0).expect("cycle");
        t.settle();
        assert_eq!(
            triggers_on_stack(&t, "search"),
            usize::from(!jailer),
            "Tusker {jailer}"
        );
        t.resolve_all();
        // Dread: "When Dread is put into a graveyard from anywhere, shuffle it into its
        // owner's library." — from the battlefield too.
        let dread = t.battlefield(P0, "Dread");
        destroy(&mut t, dread);
        t.resolve_all();
        let want = if jailer {
            Zone::Graveyard(P0)
        } else {
            Zone::Library(P0)
        };
        assert_eq!(t.zone(dread), want, "Dread {jailer}");
    }
}

#[test]
fn yixlid_jailer_doesnt_stop_dies_abilities() {
    cr!("603.6c", "603.10a");
    ruling!(
        "Yixlid Jailer",
        "If an ability triggers when the object that has it is put into a graveyard from the battlefield, that ability triggers from the battlefield and isn't affected by Yixlid Jailer."
    );
    supported("Doomed Dissenter");
    // Doomed Dissenter: "When this creature dies, create a 2/2 black Zombie creature
    // token."
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Yixlid Jailer");
    let d = t.battlefield(P0, "Doomed Dissenter");
    destroy(&mut t, d);
    t.resolve_all();
    assert_eq!(crate::r_s25_common::creature_tokens(&t, P0), 1);
}

#[test]
fn as_enters_abilities_apply_to_cards_returned_from_the_graveyard() {
    cr!("614.1c", "614.12", "613.1f");
    ruling!(
        "Yixlid Jailer",
        "Some cards have abilities that apply \"as [this card] enters the battlefield\" or state that \"[this card] enters the battlefield with\" counters. Although these cards won't have these abilities in the graveyard, they will be applied if the cards are put onto the battlefield from the graveyard (due to Zombify, perhaps). What matters is that these cards will have these abilities on the battlefield."
    );
    supported("Zombify");
    supported("Servant of the Scale");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Yixlid Jailer");
    let servant = t.graveyard(P0, "Servant of the Scale");
    assert!(t.obj_now(servant).chars.abilities.is_empty());
    cast_new(&mut t, P0, "Zombify", &[obj(servant)]);
    t.resolve_all();
    assert_eq!(t.zone(servant), Zone::Battlefield);
    assert_eq!(t.counters(servant, counters::PLUS1), 1);
}

#[test]
fn darksteel_colossus_never_reaches_the_graveyard_under_yixlid_jailer() {
    cr!("614.1a", "614.6", "613.1f");
    ruling!(
        "Yixlid Jailer",
        "Some replacement effects cause a card to be put somewhere else instead of being put into a graveyard (such as that of Darksteel Colossus). These effects mean the card is never actually put into the graveyard, so Yixlid Jailer doesn't affect that ability."
    );
    supported("Darksteel Colossus");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Yixlid Jailer");
    let colossus = t.hand(P0, "Darksteel Colossus");
    t.g.discard(P0, colossus, None);
    t.g.flush_events();
    t.settle();
    assert_eq!(t.zone(colossus), Zone::Library(P0));
    assert_eq!(t.graveyard_size(P0), 0);
}
