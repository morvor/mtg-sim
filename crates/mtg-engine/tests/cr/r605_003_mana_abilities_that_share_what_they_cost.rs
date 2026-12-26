//! Payments whose mana abilities, or other costs, want the same energy counters, cards or
//! creatures: one counter, card or permanent pays for one of them (CR 118.3). Found by the review
//! of property-tests-3, most with the random boards of
//! `r605_003_counters_and_cards_for_mana_on_small_boards.rs`.

use crate::r105_util::card_from_text;
use crate::r601_audit_common::{can_cast, is_tapped, offered_x_max, supported, x_of};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

fn main_phase(battlefield: &[&str]) -> TestGame {
    let mut t = TestGame::new(2);
    for c in battlefield {
        supported(c);
        t.battlefield(P0, c);
    }
    t.set_step(P0, Step::PrecombatMain);
    t
}

fn the(t: &TestGame, name: &str) -> ObjectId {
    t.named_on_battlefield(name)[0]
}

fn energy(t: &mut TestGame, n: u32) {
    let counters = &mut t.g.players[0].counters;
    counters.insert(counters::ENERGY.into(), n);
}

fn put(t: &mut TestGame, name: &str, kind: &str, n: u32) {
    let on = the(t, name);
    t.g.add_counters(Entity::Object(on), kind, n, None);
}

/// A made-up sorcery in hand.
fn sorcery(t: &mut TestGame, cost: &str, text: &str) -> ObjectId {
    let text = format!("{text}\nDraw a card.");
    let def = card_from_text("Probe", cost, "Sorcery", None, text.trim());
    t.custom(P0, def, Zone::Hand(P0))
}

/// Whether `card` is offered, having checked that it's cast exactly if it is, the payment left to
/// the engine.
fn castable(t: &mut TestGame, card: ObjectId, what: &str) -> bool {
    let offered = can_cast(t, P0, card, CastMethod::Normal);
    let cast = t.cast(P0, card).try_go();
    assert_eq!(cast.is_ok(), offered, "{what}: {cast:?}");
    offered
}

/// Dwarven Hold: "{T}, Remove any number of storage counters from this land: Add {R} for each
/// storage counter removed this way." Servant of the Conduit: "{T}, Pay {E}: Add one mana of any
/// color." The one energy there is makes the {B} of {2}{B}, the Hold the {2}. A second Servant took
/// the energy for generic mana, as if there were enough for both, and the spell wasn't offered.
#[test]
fn energy_is_kept_for_the_source_that_needs_it() {
    cr!("107.14", "118.3", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    supported("Scathe Zombies"); // {2}{B}
    for (servants, storage, e, ok) in [
        (1, 2, 1, true),
        (2, 2, 1, true),
        (3, 2, 1, true),
        (2, 1, 2, true),
        (2, 1, 1, false),
        (2, 3, 0, false),
    ] {
        let mut t = main_phase(&["Dwarven Hold"]);
        for _ in 0..servants {
            t.battlefield(P0, "Servant of the Conduit");
        }
        put(&mut t, "Dwarven Hold", "storage", storage);
        energy(&mut t, e);
        let zombies = t.hand(P0, "Scathe Zombies");
        let what = format!("{servants} Servants, {storage} storage counters, {e} energy");
        assert_eq!(castable(&mut t, zombies, &what), ok, "{what}");
    }
}

/// So is the energy the rest of the cost takes, where several mana abilities that cost mana are
/// used: with Demon of Dark Schemes ("{2}{B}, Pay {E}{E}{E}{E}: ..."), Aether Hub ("{T}: Add {C}. {T},
/// Pay {E}: Add one mana of any color."), Cascade Bluffs and Graven Cairns, five energy pays, the
/// Hub's {R} making {R}{R} and that {B}{B}, and four doesn't. It was offered, all four spent on
/// mana. (Found by the random boards of `r605_003_counters_and_cards_for_mana_on_small_boards.rs`.)
#[test]
fn the_energy_the_rest_of_the_cost_takes_isnt_spent_for_several_filters() {
    cr!("107.14", "118.3", "601.2h", "602.2b", "605.3a");
    interp!("automatic-mana-payment");
    let offered = |t: &mut TestGame, source: ObjectId| {
        t.g.turn.priority = Some(P0);
        let of = |a: &decision::Action| matches!(a, decision::Action::Activate { source: s, .. } if *s == source);
        t.g.legal_actions(P0).iter().any(of)
    };
    let lands = ["Aether Hub", "Cascade Bluffs", "Graven Cairns"];
    let demon = "Demon of Dark Schemes";
    for (there, pays) in [(5, true), (4, false)] {
        let mut t = main_phase(&lands);
        supported(demon);
        t.battlefield(P0, demon);
        let giant = t.graveyard(P1, "Hill Giant");
        energy(&mut t, there);
        let demon = the(&t, demon);
        assert_eq!(offered(&mut t, demon), pays, "{there} energy");
        let paid = t.activate(P0, demon, 0, &[Entity::Object(giant)]);
        assert_eq!(paid.is_ok(), pays, "{there} energy");
    }
    // With one energy, Mana Confluence makes the colored mana, and the Hub {C} for the {1}. (The Hub
    // did, and the {E} couldn't be paid.)
    let mut t = main_phase(&[
        "Aether Hub",
        "Mana Confluence",
        "Cascade Bluffs",
        "Mystic Gate",
    ]);
    let text = "{1}{R}{W}{W}, Pay {E}: You gain 1 life.";
    let engine = card_from_text("Probe Engine", "{1}", "Enchantment", None, text);
    let engine = t.custom(P0, engine, Zone::Battlefield);
    energy(&mut t, 1);
    assert!(offered(&mut t, engine));
    t.activate(P0, engine, 0, &[]).expect("the cost is paid");
    assert_eq!(t.life(P0), 19);
}

/// The greatest X counts energy once too. With three energy, Conversion Apparatus ("{T}, Pay
/// {E}{E}{E}: Add three mana in any combination of colors."), Dreadship Reef with three storage
/// counters ("{1}, Remove X storage counters from this land: Add X mana in any combination of {U}
/// and/or {B}.", its own {C} paying the {1}) and Solar Transformer's {C} make seven mana, one of
/// them the {R} of Blaze ({X}{R}). The energy makes less with Servant of the Conduit and the
/// Transformer: six mana in all.
#[test]
fn the_greatest_x_spends_energy_where_it_makes_the_most() {
    cr!("107.3a", "107.14", "118.3", "601.2b", "601.2g");
    interp!("default-numbers");
    supported("Blaze");
    let board = [
        "Solar Transformer",
        "Dreadship Reef",
        "Servant of the Conduit",
        "Conversion Apparatus",
    ];
    for (e, greatest) in [(0, None), (1, Some(5)), (2, Some(5)), (3, Some(6))] {
        let mut t = main_phase(&board);
        put(&mut t, "Dreadship Reef", "storage", 3);
        energy(&mut t, e);
        let blaze = t.hand(P0, "Blaze");
        let offered = can_cast(&mut t, P0, blaze, CastMethod::Normal);
        assert_eq!(offered, greatest.is_some(), "{e} energy");
        let Some(x) = greatest else { continue };
        let spell = t.cast(P0, blaze).target(P1).go();
        assert_eq!(offered_x_max(&t, P0), Some(x), "{e} energy");
        assert_eq!(x_of(&t, spell).map(i64::from), Some(x), "{e} energy");
    }
}

/// Every number of storage counters there is can be X, however many there are.
#[test]
fn a_storage_land_with_many_counters_pays_for_as_much() {
    cr!("107.1c", "107.3a", "601.2b", "602.2b");
    interp!("default-numbers");
    let mut t = main_phase(&["Dwarven Hold", "Mountain"]);
    put(&mut t, "Dwarven Hold", "storage", 45);
    let blaze = t.hand(P0, "Blaze");
    let spell = t.cast(P0, blaze).target(P1).go();
    assert_eq!(offered_x_max(&t, P0), Some(45));
    assert_eq!(x_of(&t, spell), Some(45));
}

/// Cryptex: "{T}, Collect evidence 3: Add one mana of any color. ..." Two of them each exile their
/// own cards (701.59a): Hill Giant for one, three Shocks for the other. They both wanted the same
/// ones, so what needs both wasn't offered.
#[test]
fn two_mana_abilities_collect_evidence_with_different_cards() {
    cr!("118.3", "601.2g", "605.3a", "701.59a");
    interp!("automatic-mana-payment");
    supported("Cryptex");
    supported("Goblin Electromancer"); // {U}{R}
    for (cards, ok) in [
        (&["Hill Giant", "Shock", "Shock", "Shock"][..], true),
        (&["Shock", "Grizzly Bears", "Grizzly Bears", "Shock"], true),
        (&["Hill Giant", "Shock", "Shock"], false),
        (&["Hill Giant"], false),
    ] {
        let mut t = main_phase(&["Cryptex", "Cryptex"]);
        for c in cards {
            t.graveyard(P0, c);
        }
        let electromancer = t.hand(P0, "Goblin Electromancer");
        assert_eq!(castable(&mut t, electromancer, ""), ok, "{cards:?}");
        assert_eq!(t.graveyard_size(P0), if ok { 0 } else { cards.len() });
    }
}

/// Jack-o'-Lantern ("{1}, Exile this card from your graveyard: Add one mana of any color.") isn't
/// the evidence, whether a mana ability collects it or the spell's own cost does, where other
/// cards will do.
#[test]
fn a_card_that_makes_mana_isnt_collected_as_evidence_too() {
    cr!("118.3", "601.2g", "601.2h", "701.59a");
    supported("Jack-o'-Lantern");
    let evidence = "As an additional cost to cast this spell, collect evidence 3.";
    // Three cards' order in the graveyard.
    for cards in [
        ["Jack-o'-Lantern", "Shock", "Grizzly Bears"],
        ["Shock", "Grizzly Bears", "Jack-o'-Lantern"],
    ] {
        for (cost, text, battlefield) in [
            // {U}{R} from Cryptex and the Forest's {G} through the Lantern.
            ("{U}{R}", "", &["Cryptex", "Forest"][..]),
            // The {U} from the Lantern, the evidence for the spell.
            ("{U}", evidence, &["Forest"]),
        ] {
            let mut t = main_phase(battlefield);
            for c in cards {
                t.graveyard(P0, c);
            }
            let spell = sorcery(&mut t, cost, text);
            assert!(castable(&mut t, spell, cost), "{cost} with {cards:?}");
            assert_eq!(t.graveyard_size(P0), 0);
        }
    }
}

/// Delve ("Each card you exile from your graveyard while casting this spell pays for {1}.") leaves
/// the cards the mana abilities paying the rest need: Hill Giant for Cryptex, and the three Shocks
/// for another. The first cards of the graveyard were exiled, and if the spell had convoke too
/// (Wand of the Worldsoul: "{T}: The next spell you cast this turn has convoke."), so that no mana
/// ability is activated before they're chosen, the cast failed.
#[test]
fn delve_leaves_the_cards_that_mana_abilities_need() {
    cr!("118.3", "601.2g", "601.2h", "701.59a", "702.66a");
    interp!("default-cost-helpers");
    supported("Wand of the Worldsoul");
    supported("Treasure Cruise"); // {7}{U}
                                  // (The Wand pays {1} if it isn't tapped for convoke.)
    for (convoke, forests) in [(false, 6), (true, 7)] {
        let mut t = main_phase(&["Cryptex", "Wand of the Worldsoul"]);
        t.graveyard(P0, "Hill Giant");
        for _ in 0..forests {
            t.graveyard(P0, "Forest");
        }
        let cruise = t.hand(P0, "Treasure Cruise");
        if convoke {
            let wand = the(&t, "Wand of the Worldsoul");
            t.activate(P0, wand, 1, &[]).expect("the Wand's ability");
            t.resolve();
        }
        let what = format!("convoke: {convoke}");
        assert!(castable(&mut t, cruise, &what), "{what}");
        assert_eq!(t.graveyard_size(P0), 0, "{what}");
    }
    for text in ["Delve", "Convoke\nDelve"] {
        for cards in [
            ["Hill Giant", "Shock", "Shock", "Shock", "Forest"],
            ["Forest", "Shock", "Shock", "Shock", "Hill Giant"],
        ] {
            let mut t = main_phase(&["Cryptex", "Cryptex"]);
            for c in cards {
                t.graveyard(P0, c);
            }
            let spell = sorcery(&mut t, "{1}{U}{R}", text);
            assert!(castable(&mut t, spell, text), "{text}, {cards:?}");
            assert_eq!(t.graveyard_size(P0), 0, "{text}, {cards:?}");
        }
    }
}

/// March of the Multitudes, {X}{G}{W}{W} with convoke. A creature that came under its controller's
/// control this turn can't be tapped for mana (302.6) but can convoke, so it's tapped before Birds
/// of Paradise, whose {W} is needed. The Birds were, and the cast failed.
#[test]
fn creatures_that_cant_make_mana_convoke_first() {
    cr!("302.6", "601.2g", "601.2h", "702.51a");
    interp!("default-cost-helpers");
    ruling!(
        "March of the Multitudes",
        "even one you haven't controlled continuously since the beginning of your most recent turn"
    );
    ruling!(
        "March of the Multitudes",
        "You won't be able to tap it again for convoke"
    );
    supported("March of the Multitudes");
    for sick_first in [false, true] {
        let mut t = main_phase(&["Plains"]);
        if !sick_first {
            t.battlefield(P0, "Birds of Paradise");
        }
        let elves = t.battlefield_sick(P0, "Llanowar Elves");
        if sick_first {
            t.battlefield(P0, "Birds of Paradise");
        }
        let march = t.hand(P0, "March of the Multitudes");
        assert!(can_cast(&mut t, P0, march, CastMethod::Normal));
        t.cast(P0, march).x(0).go();
        assert!(is_tapped(&t, elves));
    }
}

/// Of creatures that could all be tapped for mana, those convoke whose mana the rest of the cost
/// doesn't need: Boreal Druid ("{T}: Add {C}.") for {G}, as Avacyn's Pilgrim ("{T}: Add {W}.")
/// makes a {W}. The first one was tapped, or none.
#[test]
fn the_creature_whose_mana_isnt_needed_convokes() {
    cr!("601.2g", "601.2h", "702.51a");
    interp!("default-cost-helpers");
    for creatures in [
        ["Avacyn's Pilgrim", "Boreal Druid"],
        ["Boreal Druid", "Avacyn's Pilgrim"],
    ] {
        let mut t = main_phase(&["Plains", creatures[0], creatures[1]]);
        let march = t.hand(P0, "March of the Multitudes");
        assert!(can_cast(&mut t, P0, march, CastMethod::Normal));
        let cast = t.cast(P0, march).x(0).try_go();
        assert!(cast.is_ok(), "{creatures:?}: {cast:?}");
    }
}

/// Selvala, Heart of the Wilds: "{G}, {T}: Add X mana in any combination of colors, where X is the
/// greatest power among creatures you control." Prismatic Lens ("{1}, {T}: Add one mana of any
/// color.") makes the {G} from a Swamp's {B}, and with Shivan Dragon (5/5) there Selvala makes the
/// {R}{R}{R}{R}{R} of a {5}{R} spell with convoke, for which the Dragon is tapped. A quick count of the
/// mana there could be left out the color the Lens makes, so by default no creature was tapped as
/// needed, and the casting was reversed.
#[test]
fn a_creature_convokes_beside_mana_made_with_the_color_another_ability_makes() {
    cr!("601.2g", "605.3a", "702.51a");
    interp!("default-cost-helpers");
    for lens in ["Prismatic Lens", "Shimmering Grotto"] {
        let selvala = "Selvala, Heart of the Wilds";
        let mut t = main_phase(&[selvala, "Shivan Dragon", "Swamp", lens]);
        let spell = sorcery(&mut t, "{5}{R}", "Convoke");
        assert!(castable(&mut t, spell, lens));
        assert!(is_tapped(&t, the(&t, "Shivan Dragon")), "{lens}");
    }
}

/// Wizard's Rockets: "{X}, {T}, Sacrifice this artifact: Add X mana in any combination of colors."
/// Eight of them are eight abilities, not one for each X: Cruel Ultimatum ({U}{U}{B}{B}{B}{R}{R})
/// is paid by one with seven Forests. With several, too few of their values were tried.
#[test]
fn the_values_of_x_of_one_ability_dont_count_as_several() {
    cr!("107.3a", "601.2b", "602.2b", "605.3a");
    supported("Cruel Ultimatum");
    supported("Wizard's Rockets");
    for rockets in [1, 2, 8] {
        for (forests, ok) in [(6, false), (7, true)] {
            let mut t = main_phase(&vec!["Wizard's Rockets"; rockets]);
            t.lands(P0, "Forest", forests);
            let ultimatum = t.hand(P0, "Cruel Ultimatum");
            let offered = can_cast(&mut t, P0, ultimatum, CastMethod::Normal);
            assert_eq!(offered, ok, "{rockets} Rockets, {forests} Forests");
            let cast = t.cast(P0, ultimatum).target(P1).try_go();
            assert_eq!(cast.is_ok(), ok, "{rockets} Rockets, {forests} Forests");
        }
    }
}

/// Thermopod: "Sacrifice a creature: Add {R}." Activated as often as the cost of the mana ability
/// it pays for needs too: Henge of Ramos, "{2}, {T}: Add one mana of any color." It was as often
/// as the spell alone needs mana, once for {U}.
#[test]
fn an_ability_is_repeated_for_another_mana_abilitys_cost() {
    cr!("601.2g", "605.3a");
    interp!("repeatable-mana-abilities-planned-per-activation");
    supported("Delver of Secrets // Insectile Aberration"); // {U}
    for (bears, ok) in [(0, false), (1, true)] {
        let mut t = main_phase(&["Thermopod", "Henge of Ramos"]);
        for _ in 0..bears {
            t.battlefield(P0, "Grizzly Bears");
        }
        let delver = t.hand(P0, "Delver of Secrets // Insectile Aberration");
        assert_eq!(castable(&mut t, delver, ""), ok, "{bears} Grizzly Bears");
    }
}

/// Yurlok of Scorch Thrash: "{1}, {T}: Each player adds {B}{R}{G}." The player paying is one of
/// them. It wasn't used to pay.
#[test]
fn mana_each_player_adds_pays() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    supported("Sprouting Thrinax"); // {B}{R}{G}
    for (forests, ok) in [(0, false), (1, true)] {
        let mut t = main_phase(&["Yurlok of Scorch Thrash"]);
        t.lands(P0, "Forest", forests);
        let thrinax = t.hand(P0, "Sprouting Thrinax");
        assert_eq!(castable(&mut t, thrinax, ""), ok, "{forests} Forests");
        let theirs = t.player(P1).mana_pool.total();
        assert_eq!(theirs, if ok { 3 } else { 0 });
    }
}

/// Pili-Pala: "{2}, {Q}: Add one mana of any color." It pays while it's tapped (107.6), if it
/// didn't come under its controller's control this turn (302.6). It wasn't used to pay.
#[test]
fn a_mana_ability_that_untaps_its_permanent_pays() {
    cr!("107.6", "302.6", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    supported("Pili-Pala");
    for (tapped, sick, ok) in [
        (true, false, true),
        (false, false, false),
        (true, true, false),
    ] {
        let mut t = main_phase(&["Forest", "Forest"]);
        let pala = if sick {
            t.battlefield_sick(P0, "Pili-Pala")
        } else {
            t.battlefield(P0, "Pili-Pala")
        };
        if tapped {
            t.g.tap(pala);
        }
        let delver = t.hand(P0, "Delver of Secrets // Insectile Aberration");
        let what = format!("tapped: {tapped}, sick: {sick}");
        assert_eq!(castable(&mut t, delver, &what), ok, "{what}");
        if ok {
            assert!(!is_tapped(&t, pala));
        }
    }
    // Along with another source: the Plains pay for one {R}, Sunbird Standard ("{T}: Add one mana
    // of any color.") makes the other.
    supported("Red Sun's Twilight"); // {X}{R}{R}
    let mut t = main_phase(&["Plains", "Plains", "Sunbird Standard", "Pili-Pala"]);
    let pala = the(&t, "Pili-Pala");
    t.g.tap(pala);
    let twilight = t.hand(P0, "Red Sun's Twilight");
    assert!(castable(&mut t, twilight, "with Sunbird Standard"));
    assert!(!is_tapped(&t, pala));
}
