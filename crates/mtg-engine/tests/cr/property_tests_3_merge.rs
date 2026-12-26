//! Bugs found where two redesigns of the automatic payment met (the review of property-tests-3's
//! merge with engine-fixes-dec24-2): on random boards with convoke, improvise, delve, assist,
//! harmonize, foraging, evidence, filter lands, and mana abilities that cost energy, life, counters
//! or {X}, each spell was judged by trying every payment the rules allow, written out apart from the
//! engine.

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

/// The first player's main phase, with these permanents, in this order.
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

/// A sorcery with this mana cost and text in the first player's hand, which also draws a card.
fn sorcery(t: &mut TestGame, cost: &str, text: &str) -> ObjectId {
    let text = [text, "Draw a card."].join("\n");
    let card = card_from_text("Test Spell", cost, "Sorcery", None, text.trim_start());
    t.custom(P0, card, Zone::Hand(P0))
}

fn castable(t: &mut TestGame, card: ObjectId) -> bool {
    can_cast(t, P0, card, CastMethod::Normal)
}

fn graveyard(t: &mut TestGame, cards: &[&str]) -> Vec<ObjectId> {
    let put = |c: &&str| t.graveyard(P0, c);
    cards.iter().map(put).collect()
}

fn exiled(t: &TestGame, card: ObjectId) -> bool {
    t.obj_now(card).zone == Zone::Exile
}

const HARMONIZE: CastMethod = CastMethod::Keyword(KeywordKind::Harmonize);

/// The first player's main phase, with these permanents and a Songcrafter Mage (3/2), which gave
/// `card` in their graveyard harmonize: "Its harmonize cost is equal to its mana cost."
fn given_harmonize(battlefield: &[&str], card: &str) -> (TestGame, ObjectId) {
    let mut t = main_phase(battlefield);
    supported(card);
    let card = t.graveyard(P0, card);
    t.answer_targets(P0, &[Entity::Object(card)]);
    t.enter(P0, "Songcrafter Mage");
    t.resolve_all();
    (t, card)
}

/// The names of the first player's tapped creatures.
fn tapped_creatures(t: &TestGame) -> Vec<String> {
    let mine = t.g.permanents().filter(|o| o.controller == P0);
    let tapped = mine.filter(|o| o.tapped && o.is_creature());
    let mut names: Vec<String> = tapped.map(|o| o.chars.name.to_string()).collect();
    names.sort();
    names
}

/// Which half of a {2/C} symbol is paid depends on what improvise can pay for, and that on mana
/// that may be spent on the spell: for the default X, each way is judged with that alone.
#[test]
fn the_default_x_counts_no_mana_that_cant_be_spent_beside_a_two_brid_symbol() {
    cr!("106.6", "107.3a", "107.4e", "601.2h", "702.126a");
    interp!("default-numbers", "castability-is-optimistic");
    // {X}{2/G}{2/R}: Ancient Tomb's {C}{C} pays for one symbol, two artifacts for the other, and
    // Mishra's Workshop ("Spend this mana only to cast artifact spells.") for nothing.
    let board = [
        "Mishra's Workshop",
        "Ancient Tomb",
        "Memnite",
        "Ornithopter",
    ];
    let mut t = main_phase(&board);
    let spell = sorcery(&mut t, "{X}{2/G}{2/R}", "Improvise");
    assert!(castable(&mut t, spell));
    let spell = t.cast(P0, spell).go();
    assert_eq!((x_of(&t, spell), mana_spent(&t, spell)), (Some(0), 2));
    // With a third artifact, X = 1.
    let mut t = main_phase(&[&board[..], &["Darksteel Relic"]].concat());
    let spell = sorcery(&mut t, "{X}{2/G}{2/R}", "Improvise");
    let spell = t.cast(P0, spell).go();
    assert_eq!((x_of(&t, spell), mana_spent(&t, spell)), (Some(1), 2));
}

/// The same for the mana that creatures convoke: which each pays is settled by paying, not by
/// what mana that can't be spent on the spell could pay.
#[test]
fn the_default_x_is_judged_with_each_choice_of_the_mana_creatures_convoke() {
    cr!("106.6", "107.3a", "107.4f", "601.2h", "702.51a");
    interp!("default-numbers", "castability-is-optimistic");
    // {X}{G/P}{W/P}{B}{2/G}: City of Brass makes the {B}, Llanowar Elves (new this turn) and 4 life
    // pay for the {2/G}, {G/P} and {W/P}, and Memnite for X = 1. Ancient Ziggurat's mana can only
    // be spent on a creature spell.
    let mut t = main_phase(&["Ancient Ziggurat", "City of Brass", "Memnite"]);
    t.battlefield_sick(P0, "Llanowar Elves");
    let spell = sorcery(&mut t, "{X}{G/P}{W/P}{B}{2/G}", "Convoke");
    assert!(castable(&mut t, spell));
    let spell = t.cast(P0, spell).go();
    assert_eq!((x_of(&t, spell), mana_spent(&t, spell)), (Some(1), 1));
    assert_eq!(t.life(P0), 16);
}

/// Nothing has to improvise, so mana alone may pay for more than improvise leaves payable: it needs
/// what gives it to the spell (Inspiring Statuary) until the cost is paid.
#[test]
fn the_default_x_may_be_what_mana_alone_pays_for() {
    cr!("107.3a", "601.2g", "601.2h", "702.126a");
    interp!("default-numbers");
    // The Island, the Mountain and both Moxen make {U}{R}{U}{U}, and Krark-Clan Ironworks {C}{C} for
    // each of the six artifacts ("Sacrifice an artifact: Add {C}{C}.").
    let mut t = main_phase(&[
        "Island",
        "Mountain",
        "Krark-Clan Ironworks",
        "Ornithopter",
        "Mox Sapphire",
        "Mox Sapphire",
        "Inspiring Statuary",
        "Inspiring Statuary",
    ]);
    let blaze = t.hand(P0, "Blaze");
    let spell = t.cast(P0, blaze).target(P1).go();
    assert_eq!((x_of(&t, spell), mana_spent(&t, spell)), (Some(15), 16));
}

/// Haunting Wind: "Whenever an artifact becomes tapped ..., this enchantment deals 1 damage to that
/// artifact's controller." It's no mana ability: its damage is dealt once the spell is cast, so the
/// life that Pristine Talismans gain ("{T}: Add {C}. You gain 1 life.") pays for Phyrexian mana.
#[test]
fn damage_dealt_after_the_cost_is_paid_takes_no_life_from_it() {
    cr!("107.4f", "119.4", "601.2g", "601.2h", "603.3");
    interp!("automatic-mana-payment");
    // With 1 life, 3 once the Talismans have paid the {2}, or 2 with one Talisman whose mana can't
    // pay for anything.
    for (cost, first, ok, left) in [
        ("{2}{G/P}", "Pristine Talisman", true, 1),
        ("{2}{G/P}{G/P}", "Pristine Talisman", false, 1),
        ("{G}{G/P}", "Forest", true, 0),
    ] {
        let mut t = main_phase(&[first, "Pristine Talisman", "Haunting Wind"]);
        t.g.players[0].life = 1;
        let spell = sorcery(&mut t, cost, "");
        assert_eq!(castable(&mut t, spell), ok, "{cost}");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), ok, "{cost}");
        assert_eq!(t.life(P0), left, "{cost}");
    }
}

/// Servant of the Conduit ("{T}, Pay {E}: Add one mana of any color.") leaves too little energy for
/// Conversion Apparatus ("{T}, Pay {E}{E}{E}: Add three mana in any combination of colors.").
#[test]
fn energy_spent_for_one_mana_isnt_there_for_three() {
    cr!("107.14", "118.3", "601.2g");
    interp!("automatic-mana-payment");
    let mut t = main_phase(&["Servant of the Conduit", "Conversion Apparatus"]);
    let own = &mut t.g.players[0].counters;
    own.insert(counters::ENERGY.into(), 3);
    let talisman = t.hand(P0, "Pristine Talisman");
    assert!(castable(&mut t, talisman));
    let spell = t.cast(P0, talisman).go();
    assert_eq!(mana_spent(&t, spell), 3);
    assert!(!is_tapped(&t, the(&t, "Servant of the Conduit")));
    let left = t.g.players[0].counters.get(counters::ENERGY);
    assert_eq!(left.copied().unwrap_or(0), 0);
    // Nor where Ancient Tomb ("{T}: Add {C}{C}. This land deals 2 damage to you.") would make
    // enough mana but leave too little life for the spell's other cost.
    let mut t = main_phase(&[
        "Servant of the Conduit",
        "Conversion Apparatus",
        "Ancient Tomb",
    ]);
    t.g.players[0].life = 2;
    t.g.players[0].counters.insert(counters::ENERGY.into(), 3);
    let pay = "As an additional cost to cast this spell, pay 2 life.";
    let spell = sorcery(&mut t, "{3}", pay);
    assert!(castable(&mut t, spell));
    t.cast(P0, spell).go();
    assert!(!is_tapped(&t, the(&t, "Ancient Tomb")));
}

/// Mana made for a cost pays for as many of its Phyrexian symbols as it must for the life left to
/// pay for its other parts.
#[test]
fn no_more_life_is_paid_for_symbols_than_the_other_parts_leave() {
    cr!("107.4f", "119.4", "601.2h");
    interp!("automatic-mana-payment");
    let mut t = main_phase(&["Plains", "Swamp"]);
    t.g.players[0].life = 5;
    let pay = "As an additional cost to cast this spell, pay 2 life.";
    let spell = sorcery(&mut t, "{W/B/P}{W/P}{G/P}", pay);
    assert!(castable(&mut t, spell));
    let spell = t.cast(P0, spell).go();
    assert_eq!((mana_spent(&t, spell), t.life(P0)), (2, 1));
    // Ashiok, Wicked Manipulator: "If you would pay life while your library has at least that many
    // cards in it, exile that many cards from the top of your library instead." The life is still
    // there for the next payment.
    ruling!(
        "Ashiok, Wicked Manipulator",
        "Ashiok's first ability doesn't allow you to attempt to pay an amount of life greater than your current life total."
    );
    let mut t = main_phase(&["Ashiok, Wicked Manipulator"]);
    t.g.players[0].life = 5;
    for _ in 0..8 {
        t.library_top(P0, "Ornithopter");
    }
    let spell = sorcery(&mut t, "{W/P}{G/P}", pay);
    assert!(castable(&mut t, spell));
    t.cast(P0, spell).go();
    assert_eq!((t.life(P0), t.g.exile.len()), (5, 6));
}

/// The parts of a total cost are paid in any order: Gingerbrute, a Food, is tapped for convoke or
/// improvise and then sacrificed to forage.
#[test]
fn a_food_tapped_for_a_spell_is_sacrificed_to_forage_for_it() {
    cr!("601.2h", "701.61a", "702.51a", "702.126a");
    interp!("default-cost-helpers");
    ruling!(
        "Gingerbrute",
        "If an effect refers to a Food, it means any Food artifact, not just a Food artifact token."
    );
    for keyword in ["Convoke", "Improvise"] {
        let mut t = main_phase(&["Mountain", "Island", "Gingerbrute"]);
        let forage = "As an additional cost to cast this spell, forage.";
        let spell = sorcery(&mut t, "{2}{R}", &[keyword, forage].join("\n"));
        assert!(castable(&mut t, spell), "{keyword}");
        let spell = t.cast(P0, spell).go();
        assert_eq!(mana_spent(&t, spell), 2, "{keyword}");
        assert!(t.in_graveyard(P0, "Gingerbrute"), "{keyword}");
    }
}

/// Mana abilities are activated before costs are paid: K'rrik, Son of Yawgmoth ("For each {B} in a
/// cost, you may pay 2 life rather than pay that mana.") sacrificed for mana lets no life pay {B}.
#[test]
fn what_lets_life_pay_for_mana_isnt_sacrificed_for_it_first() {
    cr!("601.2g", "601.2h", "611.3b");
    interp!("automatic-mana-payment");
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "K'rrik's ability doesn't modify or reduce costs you pay. It changes only how you may pay those costs."
    );
    // Phyrexian Altar: "Sacrifice a creature: Add one mana of any color."
    let krrik = "K'rrik, Son of Yawgmoth";
    for (cost, with_memnite, ok) in [
        ("{W}{B}", false, false),
        ("{W}{B}", true, true),
        ("{W}{G}{B}", true, false),
        // (All of it paid with mana.)
        ("{W}{G}", true, true),
    ] {
        let mut t = main_phase(&["Phyrexian Altar", krrik]);
        if with_memnite {
            t.battlefield(P0, "Memnite");
        }
        let spell = sorcery(&mut t, cost, "");
        assert_eq!(castable(&mut t, spell), ok, "{cost}");
        let took = t.cast(P0, spell).try_go();
        assert_eq!(took.is_ok(), ok, "{cost}: {took:?}");
        let life = cost.contains('B') && ok;
        assert_eq!(t.life(P0), if life { 18 } else { 20 }, "{cost}");
        let left = t.named_on_battlefield(krrik).len();
        assert_eq!(left, usize::from(life || !ok), "{cost}");
    }
}

/// Chromatic Orrery: "You may spend mana as though it were mana of any color."
#[test]
fn what_lets_mana_be_spent_as_though_of_any_color_isnt_sacrificed_for_it() {
    cr!("601.2g", "601.2h", "609.4b", "611.3b");
    interp!("automatic-mana-payment");
    // Krark-Clan Ironworks: "Sacrifice an artifact: Add {C}{C}." It's sacrificed to itself for
    // {U}{U}, and {U}{U}{U} would take the Orrery too.
    for (cost, ok) in [("{U}{U}", true), ("{U}{U}{U}", false)] {
        let mut t = main_phase(&["Chromatic Orrery", "Krark-Clan Ironworks"]);
        let orrery = the(&t, "Chromatic Orrery");
        t.g.tap(orrery);
        let spell = sorcery(&mut t, cost, "");
        assert_eq!(castable(&mut t, spell), ok, "{cost}");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), ok, "{cost}");
        assert!(t.on_battlefield(orrery), "{cost}");
        assert_eq!(t.in_graveyard(P0, "Krark-Clan Ironworks"), ok, "{cost}");
    }
}

/// The same for one kind of cost: Agatha's Soul Cauldron ("You may spend mana as though it were mana
/// of any color to activate abilities of creatures you control.") isn't one of the artifacts that
/// Krark-Clan Ironworks ("Sacrifice an artifact: Add {C}{C}.") takes for Arcanis's
/// "{2}{U}{U}: Return Arcanis to its owner's hand."
#[test]
fn what_lets_an_abilitys_mana_be_of_any_color_isnt_sacrificed_for_it() {
    cr!("601.2g", "601.2h", "602.2b", "609.4b", "611.3b");
    interp!("automatic-mana-payment");
    let board = [
        "Agatha's Soul Cauldron",
        "Krark-Clan Ironworks",
        "Arcanis the Omnipotent",
        "Darksteel Relic",
    ];
    for n in [3, 4] {
        let mut t = main_phase(&board[..n]);
        let arcanis = the(&t, board[2]);
        t.g.turn.priority = Some(P0);
        let actions = t.g.legal_actions(P0);
        let own = |a: &&Action| matches!(a, Action::Activate { source, .. } if *source == arcanis);
        assert_eq!(actions.iter().filter(own).count(), 1 + (n - 3), "{n}");
        assert_eq!(t.activate(P0, arcanis, 1, &[]).is_ok(), n == 4, "{n}");
        assert_eq!(t.named_on_battlefield(board[0]).len(), 1, "{n}");
    }
}

/// A total cost that includes mana lets its payer activate mana abilities even if something else
/// pays for all that mana: here for the life that Pristine Talisman gains.
#[test]
fn a_mana_ability_gains_life_for_a_cost_whose_mana_delve_pays() {
    cr!("107.4f", "119.4", "601.2g", "601.2h", "702.66a");
    interp!("automatic-mana-payment");
    ruling!("Pristine Talisman", "Pristine Talisman has a mana ability.");
    // {1}{W/P}{G/P} with 3 life and "If you would gain life, you gain twice that much life
    // instead.": a card is exiled for the {1}.
    let mut t = main_phase(&["Pristine Talisman", "Boon Reflection"]);
    t.g.players[0].life = 3;
    let card = t.graveyard(P0, "Shock");
    let spell = sorcery(&mut t, "{1}{W/P}{G/P}", "Delve");
    t.answer_choose(P0, &[Entity::Object(card)]);
    let spell = t.cast(P0, spell).go();
    assert!(exiled(&t, card));
    assert_eq!((mana_spent(&t, spell), t.life(P0)), (0, 1));
}

/// Creatures convoke with what delve leaves of the generic mana in view.
#[test]
fn the_values_of_x_offered_count_what_delve_and_then_convoke_can_pay() {
    cr!("107.3a", "107.4f", "601.2h", "702.51a", "702.66a");
    interp!("default-numbers");
    // {X}{R/G/P}{G}{G/W}: four cards, Swamp and Gingerbrute pay for X = 6, Birchlore Rangers the
    // {G}, Mana Confluence the {G/W} and 2 life the {R/G/P}.
    let mut t = main_phase(&[
        "Birchlore Rangers",
        "Swamp",
        "Mana Confluence",
        "Gingerbrute",
    ]);
    graveyard(&mut t, &["Shock"; 4]);
    let spell = sorcery(&mut t, "{X}{R/G/P}{G}{G/W}", "Convoke\nDelve");
    let spell = t.cast(P0, spell).go();
    assert_eq!(offered_x_max(&t, P0), Some(6));
    assert_eq!((x_of(&t, spell), mana_spent(&t, spell)), (Some(6), 2));
    assert_eq!((t.life(P0), t.graveyard_size(P0)), (17, 0));
}

/// What a spell's additional cost takes from the graveyard is left there by the mana abilities that
/// pay for the rest once delve has paid.
#[test]
fn mana_abilities_and_delve_leave_the_evidence_a_spell_collects() {
    cr!("118.3", "601.2g", "601.2h", "701.59a", "702.66a");
    interp!("default-cost-helpers");
    ruling!(
        "Cryptex",
        "If you can't exile enough cards to meet or exceed the required mana value, you can't choose to collect evidence at all."
    );
    // {1}{W}{W}, delve, "As an additional cost to cast this spell, collect evidence 3.": Thornvault
    // Forager forages for {W}{W} ("{T}, Forage: Add two mana in any combination of colors.") with
    // three of the lands, delve exiles the fourth, and the evidence is Bottle Gnomes.
    let mut t = main_phase(&["Thornvault Forager"]);
    let cards = ["Forest", "Bottle Gnomes", "Forest", "Forest", "Forest"];
    let cards = graveyard(&mut t, &cards);
    let evidence = "As an additional cost to cast this spell, collect evidence 3.";
    let text = ["Delve", evidence].join("\n");
    let spell = sorcery(&mut t, "{1}{W}{W}", &text);
    assert!(castable(&mut t, spell));
    let spell = t.cast(P0, spell).go();
    assert_eq!(mana_spent(&t, spell), 2);
    assert!(cards.iter().all(|c| exiled(&t, *c)));
    // Cryptex ("{T}, Collect evidence 3: Add one mana of any color.") can't have the evidence that
    // the spell needs.
    for (giants, ok) in [(1, false), (2, true)] {
        let mut t = main_phase(&["Cryptex"]);
        graveyard(&mut t, &["Shock"; 2]);
        graveyard(&mut t, &vec!["Hill Giant"; giants]);
        let spell = sorcery(&mut t, "{2}{G}", &text);
        assert_eq!(castable(&mut t, spell), ok, "{giants} Hill Giants");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), ok, "{giants}");
    }
}

/// A spell with several keywords that pay for part of its cost, all of which it needs.
#[test]
fn improvise_and_delve_pay_for_a_spell_together() {
    cr!("106.6", "601.2h", "702.66a", "702.126a");
    interp!("default-cost-helpers", "castability-is-optimistic");
    // {5}: Wastes, two artifacts and two cards. Mishra's Workshop's {C}{C}{C} can't be spent on it,
    // though it's counted before the spell is cast.
    let mut t = main_phase(&["Wastes", "Mishra's Workshop", "Memnite", "Ornithopter"]);
    graveyard(&mut t, &["Shock"; 2]);
    let spell = sorcery(&mut t, "{5}", "Improvise\nDelve");
    assert!(castable(&mut t, spell));
    let spell = t.cast(P0, spell).go();
    assert_eq!((mana_spent(&t, spell), t.graveyard_size(P0)), (1, 0));
    // {2}{G}{G}: Cryptex and Llanowar Elves make the {G}{G}, with Hill Giant for the evidence, so
    // improvise can count on delve only for Shock, and taps Ornithopter.
    let mut t = main_phase(&[
        "Mishra's Workshop",
        "Cryptex",
        "Llanowar Elves",
        "Ornithopter",
    ]);
    let cards = graveyard(&mut t, &["Shock", "Hill Giant"]);
    let spell = sorcery(&mut t, "{2}{G}{G}", "Improvise\nDelve");
    assert!(castable(&mut t, spell));
    let spell = t.cast(P0, spell).go();
    assert_eq!(mana_spent(&t, spell), 2);
    assert!(cards.iter().all(|c| exiled(&t, *c)));
    assert!(is_tapped(&t, the(&t, "Ornithopter")));
}

/// Molt Tender ("{T}, Exile a card from your graveyard: Add one mana of any color.") takes one of
/// two cards, and Blood Pet, sacrificed for {B}, is the second one that delve exiles.
#[test]
fn a_card_that_feeds_delve_takes_the_place_of_one_a_mana_ability_exiles() {
    cr!("118.3", "601.2g", "601.2h", "702.66a");
    interp!("default-cost-helpers");
    let mut t = main_phase(&["Molt Tender", "Blood Pet"]);
    let cards = graveyard(&mut t, &["Shock"; 2]);
    let spell = sorcery(&mut t, "{2}{B}{G}", "Delve");
    assert!(castable(&mut t, spell));
    let spell = t.cast(P0, spell).go();
    assert_eq!((mana_spent(&t, spell), t.graveyard_size(P0)), (2, 0));
    assert!(cards.iter().all(|c| exiled(&t, *c)));
    assert!(t.in_exile("Blood Pet"));
    // With one card there, for Molt Tender, two of them pay for {B}{B}, and {2} of {4}{G} as cards.
    let mut t = main_phase(&["Molt Tender", "Blood Pet", "Blood Pet"]);
    let cards = graveyard(&mut t, &["Shock"]);
    let spell = sorcery(&mut t, "{4}{G}", "Delve");
    assert!(castable(&mut t, spell));
    let spell = t.cast(P0, spell).go();
    assert_eq!((mana_spent(&t, spell), t.graveyard_size(P0)), (3, 0));
    assert!(exiled(&t, cards[0]));
}

/// The player asked to help pay for a spell with assist pays first, so what else pays for it by
/// default counts on their help if it can't be paid for without.
#[test]
fn a_spell_with_assist_is_paid_for_with_another_players_help() {
    cr!("106.6", "107.3a", "107.4e", "601.2h", "702.51a", "702.126a", "702.132a", "702.180a");
    interp!("default-cost-helpers", "default-numbers");
    // {1}{W}{2/B}: the opponent pays {1} and {2}, as Mishra's Workshop ("Spend this mana only to
    // cast artifact spells.") can't. {3}{W}, improvise: they pay {2} and Ornithopter the rest, as
    // Mox Pearl makes the {W}.
    let cases = [
        ("{1}{W}{2/B}", "Assist", ["Plains", "Mishra's Workshop"], 3),
        (
            "{3}{W}",
            "Improvise\nAssist",
            ["Mox Pearl", "Ornithopter"],
            2,
        ),
    ];
    for (cost, keywords, board, help) in cases {
        let mut t = main_phase(&board);
        let theirs = t.lands(P1, "Wastes", help);
        let spell = sorcery(&mut t, cost, keywords);
        assert!(castable(&mut t, spell), "{cost}");
        t.answer_choose(P0, &[Entity::Player(P1)]);
        t.answer(P1, DecisionKind::Number, Answer::Number(help as i64));
        let spell = t.cast(P0, spell).go();
        assert_eq!(mana_spent(&t, spell), help + 1, "{cost}");
        assert!(theirs.iter().all(|land| is_tapped(&t, *land)), "{cost}");
    }
    // {3}{G}, convoke, harmonized: they pay {3}, and Grizzly Bears has to convoke the {G}, so by
    // default it isn't the creature that harmonize taps for {2}.
    let mut t = main_phase(&["Grizzly Bears"]);
    t.lands(P1, "Wastes", 3);
    let text = "Convoke\nAssist\nDraw a card.\nHarmonize {3}{G}";
    let card = card_from_text("Test Spell", "{3}{G}", "Sorcery", None, text);
    let spell = t.custom(P0, card, Zone::Graveyard(P0));
    assert!(can_cast(&mut t, P0, spell, HARMONIZE));
    t.answer(P0, DecisionKind::Entities, Answer::Default);
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer(P1, DecisionKind::Number, Answer::Number(3));
    let spell = t.cast(P0, spell).method(HARMONIZE).go();
    assert_eq!(mana_spent(&t, spell), 3);
    // Gang Up ({X}{B}, "Destroy target creature with power X or less.") for {1} more: a Swamp pays for
    // no X without the opponent's three Mountains, and for 2 with them; more values are offered, as
    // the Workshop has {C}{C}{C}.
    supported("Gang Up");
    let mut t = main_phase(&["Swamp", "Mishra's Workshop", "Thalia, Guardian of Thraben"]);
    t.lands(P1, "Mountain", 3);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let gang_up = t.hand(P0, "Gang Up");
    t.answer_choose(P0, &[Entity::Player(P1)]);
    t.answer(P1, DecisionKind::Number, Answer::Number(3));
    let spell = t.cast(P0, gang_up).target(bears).go();
    assert_eq!(offered_x_max(&t, P0), Some(5));
    assert_eq!((x_of(&t, spell), mana_spent(&t, spell)), (Some(2), 4));
}

/// A creature is tapped for only one part of a cost: for harmonize, one that the spell's additional
/// cost can do without, and for that, one that harmonize doesn't tap.
#[test]
fn a_creature_tapped_to_harmonize_isnt_tapped_for_an_additional_cost() {
    cr!("118.3", "601.2b", "601.2h", "702.180a", "702.180b");
    ruling!(
        "Songcrafter Mage",
        "tapping up to one untapped creature you control rather than paying the spell’s mana cost"
    );
    interp!("default-cost-helpers");
    // New Blood ({2}{B}{B}): "As an additional cost to cast this spell, tap an untapped Vampire you
    // control." The Mage takes the {2} off, or with another Vampire Sengir Vampire, the greater one.
    for (vampires, tapped) in [
        (
            &["Sengir Vampire"][..],
            ["Sengir Vampire", "Songcrafter Mage"],
        ),
        (
            &["Sengir Vampire", "Bloodthrone Vampire"],
            ["Bloodthrone Vampire", "Sengir Vampire"],
        ),
    ] {
        let (mut t, new_blood) =
            given_harmonize(&[&["Swamp", "Swamp"], vampires].concat(), "New Blood");
        let bears = t.battlefield(P1, "Grizzly Bears");
        assert!(can_cast(&mut t, P0, new_blood, HARMONIZE));
        t.cast(P0, new_blood).method(HARMONIZE).target(bears).go();
        assert_eq!(tapped_creatures(&t), tapped);
        t.resolve_all();
        assert_eq!(t.obj_now(bears).controller, P0);
    }
    // One Vampire alone can't be tapped for both.
    let (mut t, new_blood) = given_harmonize(&["Swamp", "Swamp", "Sengir Vampire"], "New Blood");
    t.battlefield(P1, "Grizzly Bears");
    let mage = the(&t, "Songcrafter Mage");
    t.g.objects[mage.0 as usize].tapped = true;
    assert!(!can_cast(&mut t, P0, new_blood, HARMONIZE));
}

/// The same for costs that tap several: teamwork's total power, conspire's two creatures.
#[test]
fn creatures_that_several_parts_of_a_cost_tap_are_different_ones() {
    cr!("118.3", "601.2b", "601.2h", "702.78a", "702.180a", "702.194a");
    interp!("default-cost-helpers");
    // Timeline Inquiry ({3}{U}, teamwork 2) and Burn Trail ({3}{R}, conspire): Craw Wurm (6/4) takes
    // the {3} off, and the others are tapped for the additional cost.
    for (card, land, red, tapped) in [
        (
            "Timeline Inquiry",
            "Island",
            None,
            vec!["Craw Wurm", "Songcrafter Mage"],
        ),
        (
            "Burn Trail",
            "Mountain",
            Some("Hill Giant"),
            vec!["Craw Wurm", "Hill Giant", "Songcrafter Mage"],
        ),
    ] {
        let board: Vec<&str> = [land, "Craw Wurm"].into_iter().chain(red).collect();
        let (mut t, card) = given_harmonize(&board, card);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        let mut cast = t.cast(P0, card).method(HARMONIZE);
        if red.is_some() {
            cast = cast.target(P1);
        }
        cast.go();
        assert_eq!(optional_costs_asked(&t, P0).len(), 1);
        assert_eq!(tapped_creatures(&t), tapped);
    }
    // With only two red creatures and one Mountain, conspire can't be paid as well.
    let (mut t, trail) = given_harmonize(&["Mountain", "Hill Giant"], "Burn Trail");
    t.cast(P0, trail).method(HARMONIZE).target(P1).go();
    assert!(optional_costs_asked(&t, P0).is_empty());
    assert_eq!(tapped_creatures(&t).len(), 1);
}

/// The halves of a cost's hybrid symbols are settled for what the default choices pay: a creature
/// that's tapped to harmonize a spell doesn't convoke it too.
#[test]
fn the_halves_of_a_harmonized_spells_symbols_count_no_creature_twice() {
    cr!("118.3", "601.2b", "601.2f", "601.2h", "702.51a", "702.180a");
    interp!("hybrid-half-for-a-reduction", "default-cost-helpers");
    // Flame Javelin ({2/R}{2/R}{2/R}) with harmonize and convoke. Songcrafter Mage (3/2, red) takes
    // {3} off: three Wastes pay for the rest of {2}{2}{2}, and nothing for the {R} of {R}{2}{2}, as
    // the Mage would to convoke. Another red creature does.
    for (red, wastes_tapped) in [(None, 3), (Some("Goblin Piker"), 1)] {
        let board: Vec<&str> = ["Wand of the Worldsoul"].into_iter().chain(red).collect();
        let (mut t, javelin) = given_harmonize(&board, "Flame Javelin");
        let wastes = t.lands(P0, "Wastes", 3);
        // "{T}: The next spell you cast this turn has convoke."
        let wand = the(&t, "Wand of the Worldsoul");
        t.activate(P0, wand, 1, &[]).unwrap();
        t.resolve_all();
        t.cast(P0, javelin).method(HARMONIZE).target(P1).go();
        let tapped = wastes.iter().filter(|w| t.obj(**w).tapped).count();
        assert_eq!(tapped, wastes_tapped);
        t.resolve_all();
        assert_eq!(t.life(P1), 16);
    }
}

/// By default no creature is tapped to harmonize a spell whose total cost it would leave as it is,
/// though it has power.
#[test]
fn by_default_no_creature_is_tapped_to_harmonize_for_colored_mana() {
    cr!("601.2f", "702.180a", "702.180b");
    ruling!(
        "Songcrafter Mage",
        "Tapping a creature won’t reduce colored mana components of harmonize costs."
    );
    interp!("default-cost-helpers");
    // Lightning Bolt costs {R}, {1}{R} with Thalia ("Noncreature spells cost {1} more to cast."), and
    // three mana with Trinisphere, whatever was taken off before.
    for (with, mountains, tapped) in [
        ("Swamp", 1, 0),
        ("Thalia, Guardian of Thraben", 1, 1),
        ("Trinisphere", 3, 0),
    ] {
        let (mut t, bolt) = given_harmonize(&[with], "Lightning Bolt");
        t.lands(P0, "Mountain", mountains);
        t.cast(P0, bolt).method(HARMONIZE).target(P1).go();
        assert_eq!(tapped_creatures(&t).len(), tapped, "{with}");
        t.resolve_all();
        assert_eq!(t.life(P1), 17, "{with}");
    }
}

/// Of two artifacts that give a spell improvise, one has to stay until its cost is paid, so it's the
/// one to tap, though many artifacts could be tapped.
#[test]
fn one_of_several_that_give_improvise_is_tapped_first() {
    cr!("601.2g", "601.2h", "611.3b", "702.126a");
    interp!("default-numbers", "default-cost-helpers");
    // Blaze ({X}{R}) with "Nonartifact spells you cast have improvise.": each Krark-Clan Stoker
    // ("{T}, Sacrifice an artifact: Add {R}{R}.") sacrifices one of the six artifacts, and the four
    // others, a Statuary among them, are tapped.
    let mut t = main_phase(&[
        "Mountain",
        "Krark-Clan Stoker",
        "Krark-Clan Stoker",
        "Ornithopter",
        "Ornithopter",
        "Ornithopter",
        "Ornithopter",
        "Inspiring Statuary",
        "Inspiring Statuary",
    ]);
    let blaze = t.hand(P0, "Blaze");
    let spell = t.cast(P0, blaze).target(P1).go();
    assert_eq!((x_of(&t, spell), mana_spent(&t, spell)), (Some(8), 5));
    assert!(!t.named_on_battlefield("Inspiring Statuary").is_empty());
}

/// Stoke the Flames ({2}{R}{R}, convoke) with "Nonartifact spells you cast have improvise.": the
/// Birds and the Mox have to make {R}{R}, so convoke taps only the Bears, and improvise only the
/// Statuary.
#[test]
fn improvise_and_convoke_each_leave_what_the_mana_needs() {
    cr!("601.2g", "601.2h", "702.51a", "702.126a");
    interp!("default-cost-helpers");
    supported("Stoke the Flames");
    let mut t = main_phase(&[
        "Birds of Paradise",
        "Grizzly Bears",
        "Mox Ruby",
        "Inspiring Statuary",
    ]);
    let stoke = t.hand(P0, "Stoke the Flames");
    assert!(castable(&mut t, stoke));
    let spell = t.cast(P0, stoke).target(P1).go();
    assert_eq!(mana_spent(&t, spell), 2);
}

/// What lets life pay for {B} isn't used up by being tapped: Springleaf Drum ("{T}, Tap an untapped
/// creature you control: Add one mana of any color.") taps K'rrik for {W}, and 2 life pay the {B}.
#[test]
fn what_lets_life_pay_for_mana_may_be_tapped_for_it() {
    cr!("601.2g", "601.2h", "611.3b");
    interp!("automatic-mana-payment");
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "K'rrik's ability lets you pay 2 life for {B} in any cost you pay, including the mana costs of spells"
    );
    let krrik = "K'rrik, Son of Yawgmoth";
    let mut t = main_phase(&["Springleaf Drum", krrik]);
    let spell = sorcery(&mut t, "{W}{B}", "");
    assert!(castable(&mut t, spell));
    let spell = t.cast(P0, spell).go();
    assert_eq!((mana_spent(&t, spell), t.life(P0)), (1, 18));
    assert!(t.obj_now(the(&t, krrik)).tapped);
}

/// Damage can bring a life total below 0 while a cost is paid, since no player gets priority: with
/// 1 life, the life Pristine Talisman gains after Ancient Tomb's damage leaves 0, and not the 1 life
/// that's to be paid. The mana two other abilities make together does it without the Tomb.
#[test]
fn life_gained_after_damage_doesnt_begin_from_zero() {
    cr!("118.3", "119.4", "601.2g", "601.2h", "704.3");
    interp!("automatic-mana-payment");
    let pay = "As an additional cost to cast this spell, pay 1 life.";
    // {2} and {G}: Wizard's Rockets ("{X}, {T}, Sacrifice this artifact: Add X mana in any
    // combination of colors.") makes the {G}.
    for (more, ok) in [("Wastes", false), ("Dreadship Reef", true)] {
        let mut t = main_phase(&[
            "Ancient Tomb",
            "Pristine Talisman",
            "Wizard's Rockets",
            "Swamp",
            more,
        ]);
        t.g.players[0].life = 1;
        // "{1}, Remove X storage counters from this land: Add X mana in any combination of {U}
        // and/or {B}."
        let land = the(&t, more);
        t.g.add_counters(Entity::Object(land), "storage", 2, None);
        let spell = sorcery(&mut t, "{3}{G}", pay);
        assert_eq!(castable(&mut t, spell), ok, "{more}");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), ok, "{more}");
        assert_eq!(t.life(P0), 1, "{more}");
    }
}

/// Two costs that collect evidence share the graveyard's cards, whichever has fewest cards for its
/// own: Cryptex ("{T}, Collect evidence 3: Add one mana of any color.") takes one Grizzly Bears and
/// a Shock, and the spell the others.
#[test]
fn the_evidence_a_spell_collects_leaves_some_for_the_mana_ability_that_pays_for_it() {
    cr!("118.3", "601.2g", "601.2h", "701.59a", "701.59b");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    ruling!(
        "Cryptex",
        "Cryptex's first ability is a mana ability. It doesn't use the stack and can't be responded to."
    );
    let evidence = "As an additional cost to cast this spell, collect evidence 3.";
    let cards = ["Grizzly Bears", "Shock", "Shock", "Grizzly Bears"];
    for n in [3, 4] {
        let mut t = main_phase(&["Cryptex"]);
        graveyard(&mut t, &cards[..n]);
        let spell = sorcery(&mut t, "{B}", evidence);
        assert_eq!(castable(&mut t, spell), n == 4, "{n} cards");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), n == 4, "{n} cards");
        assert_eq!(t.g.exile.len(), if n == 4 { 4 } else { 0 }, "{n} cards");
    }
}

/// A mana ability's evidence is planned with the cards there as the payment begins, not with the
/// card of a creature that another one sacrifices first: which that is, the player chooses then.
#[test]
fn whats_sacrificed_for_mana_isnt_counted_on_as_evidence_for_more() {
    cr!("400.7", "601.2g", "605.3a", "701.59a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // Ashnod's Altar makes {C}{C} of each creature: for Prismatic Lenses ("{1}, {T}: Add one mana of
    // any color.") and the generic mana. Cryptex makes the third color.
    let lenses = [
        "Cryptex",
        "Prismatic Lens",
        "Prismatic Lens",
        "Ashnod's Altar",
        "Hill Giant",
        "Grizzly Bears",
    ];
    // Nomadic Elf ("{1}{G}: Add one mana of any color.") is sacrificed to pay for its own ability.
    let elf = ["Nomadic Elf", "Ashnod's Altar", "Forest", "Cryptex"];
    for (board, cost, mana) in [
        (&lenses[..], "{1}{W}{U}{B}", 4),
        (&lenses[..], "{2}{W}{U}{B}", 5),
        (&elf[..], "{1}{W}{B}", 3),
    ] {
        let mut t = main_phase(board);
        graveyard(&mut t, &["Grizzly Bears", "Shock"]);
        let spell = sorcery(&mut t, cost, "");
        assert!(castable(&mut t, spell), "{cost}");
        let spell = t.cast(P0, spell).go();
        assert_eq!(mana_spent(&t, spell), mana, "{cost}");
        let of = |c: &ObjectId| t.g.mana_value_of(*c);
        assert!(t.g.exile.iter().map(of).sum::<u32>() >= 3, "{cost}");
    }
}

/// Nor is what comes back as it's sacrificed: Hostage Taker, sacrificed for mana, at once gives back
/// Sol Ring, which it exiled "until this creature leaves the battlefield". The player may sacrifice
/// another creature first.
#[test]
fn what_comes_back_as_mana_is_made_isnt_counted_on_for_more() {
    cr!("601.2g", "605.3a", "610.3");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    supported("Hostage Taker");
    for first in ["Hostage Taker", "Grizzly Bears"] {
        let mut t = main_phase(&["Sol Ring"]);
        let ring = the(&t, "Sol Ring");
        t.answer_targets(P0, &[Entity::Object(ring)]);
        t.enter(P0, "Hostage Taker");
        t.settle();
        t.resolve_all();
        assert!(exiled(&t, ring));
        // Ashnod's Altar makes {C}{C} of each creature, and each Prismatic Lens a color for {1}.
        let others = ["Ashnod's Altar", "Prismatic Lens", "Prismatic Lens"];
        others.iter().chain(&["Grizzly Bears"]).for_each(|c| {
            t.battlefield(P0, c);
        });
        let spell = sorcery(&mut t, "{2}{W}{U}", "");
        assert!(castable(&mut t, spell));
        let first = the(&t, first);
        t.answer_choose(P0, &[Entity::Object(first)]);
        let spell = t.cast(P0, spell).go();
        assert_eq!(mana_spent(&t, spell), 4);
        assert!(!t.on_battlefield(first));
    }
}

/// Life pays for no symbol while the player has less than it asks for, even if they'd pay something
/// else instead: at 1 life, with Ashiok, all of {G/P}{R}{U}{G/P} is for mana.
#[test]
fn no_life_beyond_the_life_total_is_counted_on_for_symbols() {
    cr!("107.4f", "119.4", "601.2g", "601.2h");
    interp!("automatic-mana-payment");
    ruling!(
        "Ashiok, Wicked Manipulator",
        "Ashiok's first ability doesn't allow you to attempt to pay an amount of life greater than your current life total."
    );
    // Dreadship Reef's "{1}, Remove X storage counters from this land: Add X mana in any
    // combination of {U} and/or {B}." makes one mana more, and Wizard's Rockets ("{X}, {T},
    // Sacrifice this artifact: Add X mana in any combination of colors.") the colors.
    let board = ["Dreadship Reef", "Wizard's Rockets", "Wastes", "Wastes"];
    for ashiok in [false, true] {
        let mut t = main_phase(&board);
        if ashiok {
            t.battlefield(P0, "Ashiok, Wicked Manipulator");
        }
        for _ in 0..12 {
            t.library_top(P0, "Ornithopter");
        }
        t.g.players[0].life = 1;
        let reef = the(&t, "Dreadship Reef");
        t.g.add_counters(Entity::Object(reef), "storage", 2, None);
        let spell = sorcery(&mut t, "{G/P}{R}{U}{G/P}", "");
        assert!(castable(&mut t, spell), "Ashiok: {ashiok}");
        let spell = t.cast(P0, spell).go();
        assert_eq!((mana_spent(&t, spell), t.life(P0)), (4, 1));
        assert!(t.g.exile.is_empty());
    }
}

/// What pays for a mana ability that costs mana may be sacrificed for that once its own mana is
/// made, also if that took cards or dealt damage.
#[test]
fn a_permanent_makes_its_own_mana_before_its_sacrificed_for_a_filters_cost() {
    cr!("118.3", "601.2g", "605.3a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // Cryptex exiles two cards for {B}. Krark-Clan Ironworks ("Sacrifice an artifact: Add
    // {C}{C}.") sacrifices it, for Izzet Signet's {1} and {1} of the spell, and then one of the
    // others for the {2}.
    let mut t = main_phase(&["Izzet Signet", "Krark-Clan Ironworks", "Cryptex"]);
    graveyard(&mut t, &["Grizzly Bears", "Grizzly Bears"]);
    let spell = sorcery(&mut t, "{3}{U}{R}{B}", "");
    assert!(castable(&mut t, spell));
    t.cast(P0, spell).go();
    assert!(t.in_graveyard(P0, "Cryptex"));
    // Elves of Deep Shadow make {B} ("This creature deals 1 damage to you."), and then the Signet's
    // {1} and {1} of the spell with Ashnod's Altar ("Sacrifice a creature: Add {C}{C}.").
    let mut t = main_phase(&["Izzet Signet", "Ashnod's Altar", "Elves of Deep Shadow"]);
    let spell = sorcery(&mut t, "{1}{U}{R}{B}", "");
    assert!(castable(&mut t, spell));
    t.cast(P0, spell).go();
    assert_eq!(t.life(P0), 19);
    assert!(t.in_graveyard(P0, "Elves of Deep Shadow"));
    // Priest of Yawgmoth ("{T}, Sacrifice an artifact: Add an amount of {B} equal to the sacrificed
    // artifact's mana value.") makes {B}{B} with Howling Mine, and then the {G} of Selvala's "{G},
    // {T}: Add X mana in any combination of colors, where X is the greatest power among creatures
    // you control." with Phyrexian Altar.
    let selvala = "Selvala, Heart of the Wilds";
    let board = [
        "Priest of Yawgmoth",
        "Howling Mine",
        "Phyrexian Altar",
        selvala,
    ];
    let mut t = main_phase(&board);
    let spell = sorcery(&mut t, "{B}{B}{W}{U}", "");
    assert!(castable(&mut t, spell));
    t.cast(P0, spell).go();
    assert!(t.in_graveyard(P0, "Priest of Yawgmoth"));
    assert!(t.obj_now(the(&t, selvala)).tapped);
}

/// A cost includes a mana payment also if its {B} is paid with life: with K'rrik, The Great Henge
/// ("{T}: Add {G}{G}. You gain 2 life.") may be tapped first, for the life. For a {W/P} paid with 2
/// life it may not.
#[test]
fn a_mana_ability_gains_the_life_paid_rather_than_black_mana() {
    cr!("107.4f", "119.4", "601.2b", "601.2g", "601.2h");
    interp!("automatic-mana-payment");
    ruling!(
        "K'rrik, Son of Yawgmoth",
        "If you choose to pay {B} this way, K'rrik's ability allows you to pay life rather than pay that mana."
    );
    for (cost, ok) in [("{B}", true), ("{B/P}", true), ("{W/P}", false)] {
        let mut t = main_phase(&["K'rrik, Son of Yawgmoth", "The Great Henge"]);
        t.g.players[0].life = 1;
        let spell = sorcery(&mut t, cost, "");
        assert_eq!(castable(&mut t, spell), ok, "{cost}");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), ok, "{cost}");
        assert_eq!(t.life(P0), 1, "{cost}");
        assert_eq!(t.obj_now(the(&t, "The Great Henge")).tapped, ok, "{cost}");
    }
}

/// Life that a mana ability gains is there for the rest of the cost whichever cost its mana pays,
/// and for the mana abilities activated after it that pay life.
#[test]
fn life_gained_for_mana_counts_where_several_mana_abilities_cost_mana() {
    cr!("119.4", "601.2g", "601.2h", "605.3a");
    interp!("automatic-mana-payment");
    // Petalmane Baku: "{1}, Remove X ki counters from this creature: Add X mana of any one color."
    // Dreadship Reef: "{1}, Remove X storage counters from this land: Add X mana in any combination
    // of {U} and/or {B}." The three mana of the others pay for both and for the seventh.
    let pay = "As an additional cost to cast this spell, pay 2 life.";
    for (cost, ok) in [("{6}{W}", true), ("{7}{W}", false)] {
        let mut t = main_phase(&[
            "Forest",
            "Petalmane Baku",
            "Dreadship Reef",
            "Pristine Talisman",
        ]);
        t.g.players[0].life = 1;
        for (name, kind) in [("Petalmane Baku", "ki"), ("Dreadship Reef", "storage")] {
            let o = the(&t, name);
            t.g.add_counters(Entity::Object(o), kind, 3, None);
        }
        let spell = sorcery(&mut t, cost, pay);
        assert_eq!(castable(&mut t, spell), ok, "{cost}");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), ok, "{cost}");
        assert_eq!(t.life(P0), if ok { 0 } else { 1 }, "{cost}");
    }
    // Mana Confluence: "{T}, Pay 1 life: Add one mana of any color." Two pay for the Signets.
    for (others, ok) in [("Pristine Talisman", true), ("Wastes", false)] {
        let mut t = main_phase(&[
            "Mana Confluence",
            "Mana Confluence",
            "Izzet Signet",
            "Golgari Signet",
            others,
            others,
        ]);
        t.g.players[0].life = 1;
        let spell = sorcery(&mut t, "{2}{U}{R}{B}{G}", "");
        assert_eq!(castable(&mut t, spell), ok, "{others}");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), ok, "{others}");
        assert_eq!(t.life(P0), 1, "{others}");
    }
}

/// With several mana abilities that cost mana, too, a Phyrexian symbol that life can't pay takes mana
/// of its own color, and the life that mana costs isn't there for one, so as little as possible is
/// spent.
#[test]
fn several_mana_abilities_that_cost_mana_pay_the_symbols_that_life_cant() {
    cr!("107.4f", "119.4", "601.2g", "601.2h", "605.3a");
    interp!("automatic-mana-payment", "default-numbers");
    let with_counters = |board: &[&str], counters: &[(&str, &str, u32)]| {
        let mut t = main_phase(board);
        for &(name, kind, n) in counters {
            let o = the(&t, name);
            t.g.add_counters(Entity::Object(o), kind, n, None);
        }
        t
    };
    // At 1 life: {U} and {B} from Dreadship Reef's counters, {R} from the Mountain, {G} from
    // Chromatic Star, and the third of the Reef's mana or the Wastes' for each {1}.
    let board = ["Dreadship Reef", "Mountain", "Chromatic Star", "Wastes"];
    for (cost, ok) in [
        ("{1}{U}{B/P}{R}{R/G/P}", true),
        ("{2}{U}{B/P}{R}{R/G/P}", false),
    ] {
        let mut t = with_counters(&board, &[("Dreadship Reef", "storage", 3)]);
        t.g.players[0].life = 1;
        let spell = sorcery(&mut t, cost, "");
        assert_eq!(castable(&mut t, spell), ok, "{cost}");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), ok, "{cost}");
        assert_eq!(t.life(P0), 1, "{cost}");
    }
    // At 8 life, Ancient Tomb's damage leaves 6: 3 for the additional cost, and 2 for just one of
    // the symbols.
    let pay = "As an additional cost to cast this spell, pay 3 life.";
    let board = [
        "Petalmane Baku",
        "Ancient Tomb",
        "Dreadship Reef",
        "Caves of Koilos",
        "Island",
    ];
    for (cost, ok) in [("{6}{R/P}{G}{R/G/P}", true), ("{7}{R/P}{G}{R/G/P}", false)] {
        let counters = [
            ("Petalmane Baku", "ki", 3),
            ("Dreadship Reef", "storage", 2),
        ];
        let mut t = with_counters(&board, &counters);
        t.g.players[0].life = 8;
        let spell = sorcery(&mut t, cost, pay);
        assert_eq!(castable(&mut t, spell), ok, "{cost}");
        assert_eq!(t.cast(P0, spell).try_go().is_ok(), ok, "{cost}");
        // (Caves of Koilos makes {C}, for no damage.)
        assert_eq!(t.life(P0), if ok { 1 } else { 8 }, "{cost}");
    }
    // Another Tomb doesn't help: with the damage of both, life would pay for none of the symbols.
    let counters = [
        ("Petalmane Baku", "ki", 3),
        ("Dreadship Reef", "storage", 2),
    ];
    let mut t = with_counters(&[&board[..], &["Ancient Tomb"]].concat(), &counters);
    t.g.players[0].life = 8;
    let spell = sorcery(&mut t, "{X}{R/P}{G}{R/G/P}", pay);
    let spell = t.cast(P0, spell).go();
    assert_eq!((x_of(&t, spell), mana_spent(&t, spell)), (Some(6), 8));
    assert_eq!(t.life(P0), 1);
}

/// The opponent's end step, with the first player to act.
fn their_end_step(t: &mut TestGame) {
    t.set_step(P1, Step::End);
    t.g.turn.priority = Some(P0);
}

#[test]
fn flash_for_a_target_is_offered_only_where_there_is_such_a_target() {
    // A spell "with certain qualities" may be begun as though it had flash only "if any such
    // choices could cause that effect to apply": some legal target must be a commander.
    cr!("601.3", "601.3b", "601.2e", "115.1b");
    supported("Timely Ward");
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 3);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let ward = t.hand(P0, "Timely Ward");
    their_end_step(&mut t);
    assert!(
        !can_cast(&mut t, P0, ward, CastMethod::Normal),
        "no commander"
    );
    // A commander that can't be the target of the Aura spell doesn't help.
    let shrouded = t.battlefield(P1, "Argothian Enchantress");
    t.g.objects[shrouded.0 as usize].is_commander = true;
    their_end_step(&mut t);
    assert!(
        !can_cast(&mut t, P0, ward, CastMethod::Normal),
        "one with shroud"
    );
    // Any player's commander will do.
    let theirs = t.battlefield(P1, "Hill Giant");
    t.g.objects[theirs.0 as usize].is_commander = true;
    their_end_step(&mut t);
    assert!(
        can_cast(&mut t, P0, ward, CastMethod::Normal),
        "a commander"
    );
    assert!(t.cast(P0, ward).target(bears).try_go().is_err());
    let ward = t.g.current(ward);
    t.cast(P0, ward).target(theirs).go();
    // At sorcery speed it needs none.
    let mut t = TestGame::new(2);
    t.lands(P0, "Plains", 3);
    t.battlefield(P0, "Grizzly Bears");
    let ward = t.hand(P0, "Timely Ward");
    t.set_step(P0, Step::PrecombatMain);
    assert!(
        can_cast(&mut t, P0, ward, CastMethod::Normal),
        "a main phase"
    );
}

#[test]
fn flash_for_a_permanent_you_control_is_offered_only_with_one_that_can_be_a_target() {
    // From the hand and by flashback alike.
    cr!("601.3", "601.3b", "601.2e", "702.34a");
    supported("Flash Photography");
    for from_graveyard in [false, true] {
        let mut t = TestGame::new(2);
        let how = if from_graveyard {
            CastMethod::Keyword(KeywordKind::Flashback)
        } else {
            CastMethod::Normal
        };
        let card = if from_graveyard {
            t.graveyard(P0, "Flash Photography")
        } else {
            t.hand(P0, "Flash Photography")
        };
        t.battlefield(P1, "Hill Giant");
        // (Mana already there: a land would be a permanent P0 controls.)
        add_mana(&mut t, P0, ManaType::U, 6);
        their_end_step(&mut t);
        assert!(
            !can_cast(&mut t, P0, card, how.clone()),
            "only an opponent's"
        );
        t.battlefield(P0, "Argothian Enchantress");
        their_end_step(&mut t);
        assert!(!can_cast(&mut t, P0, card, how.clone()), "one with shroud");
        t.battlefield(P0, "Grizzly Bears");
        their_end_step(&mut t);
        assert!(
            can_cast(&mut t, P0, card, how.clone()),
            "a creature of one's own"
        );
        let giant = the(&t, "Hill Giant");
        let at_theirs = t.cast(P0, card).method(how.clone()).target(giant).try_go();
        assert!(at_theirs.is_err(), "the opponent's");
        let card = t.g.current(card);
        let bears = the(&t, "Grizzly Bears");
        t.cast(P0, card).method(how).target(bears).go();
    }
}

#[test]
fn flash_for_a_target_counts_one_that_may_be_a_target_once_the_card_has_left_its_zone() {
    // The card is moved to the stack before the targets are chosen, so Aboshan's Desire no longer
    // gives the commander shroud by the seventh card of the graveyard, which is the Ward itself.
    cr!("601.2a", "601.2c", "601.3b", "702.18a");
    for c in ["Aboshan's Desire", "Danitha, New Benalia's Light"] {
        supported(c);
    }
    for others in [6, 7] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Plains", 3);
        let danitha = t.battlefield(P0, "Danitha, New Benalia's Light");
        let tuvasa = t.battlefield(P0, "Tuvasa the Sunlit");
        t.g.objects[tuvasa.0 as usize].is_commander = true;
        let desire = t.battlefield(P0, "Aboshan's Desire");
        t.g.attach(desire, Entity::Object(tuvasa));
        for _ in 0..others {
            t.graveyard(P0, "Shock");
        }
        let ward = t.graveyard(P0, "Timely Ward");
        t.set_step(P0, Step::BeginningOfCombat);
        assert!(t.obj(tuvasa).has_keyword(KeywordKind::Shroud));
        let ways: Vec<_> = t
            .g
            .legal_actions(P0)
            .into_iter()
            .filter(
                |a| matches!(a, mtg_engine::decision::Action::Cast { card, .. } if *card == ward),
            )
            .collect();
        assert_eq!(!ways.is_empty(), others == 6, "{others} other cards");
        // Danitha is no commander.
        assert!(t.cast(P0, ward).target(danitha).try_go().is_err());
        let ward = t.g.current(ward);
        let cast = t.cast(P0, ward).target(tuvasa).try_go();
        assert_eq!(cast.is_ok(), others == 6, "{others} other cards");
    }
}
