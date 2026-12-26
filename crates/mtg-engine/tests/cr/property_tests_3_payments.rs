//! Bugs property 9 of `docs/PROPERTIES.md` (legal actions) found in the automatic payment and in
//! which targets are judged legal before a spell is cast (work item property-tests-3).

use crate::r105_util::card_from_text;
use crate::r111_tokens::run_text;
use crate::r601_audit_common::{can_cast, supported, untapped_lands};
use mtg_engine::decision::Action;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters;
use mtg_engine::*;

fn main_phase(battlefield: &[&str], lands: &[&str]) -> TestGame {
    let mut t = TestGame::new(2);
    for c in battlefield {
        supported(c);
        t.battlefield(P0, c);
    }
    for l in lands {
        t.lands(P0, l, 1);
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

/// Whether the list has an activation of an ability of `source` whose text contains `text`.
fn listed(t: &mut TestGame, source: ObjectId, text: &str) -> bool {
    t.g.recompute();
    let abilities = t.g.obj(source).chars.abilities.clone();
    let its = |uid: u64| {
        abilities
            .iter()
            .any(|a| a.uid == uid && a.text.contains(text))
    };
    let all = t.g.legal_actions(P0);
    all.iter().any(
        |a| matches!(a, Action::Activate { source: s, ability } if *s == source && its(*ability)),
    )
}

/// Simian Spirit Guide: "Exile this card from your hand: Add {R}." Its ability functions while
/// the card is in its owner's hand (113.6m), and mana abilities may be activated while a spell is
/// cast (605.3a), so what its mana pays for can be cast. The automatic payment looked at
/// permanents alone, and what only such a card could pay for wasn't offered.
#[test]
fn a_card_in_hand_with_a_mana_ability_pays() {
    cr!("113.6m", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    supported("Simian Spirit Guide");
    supported("Lightning Bolt");
    // (A last resort, as a discard for mana is.)
    for (mountains, exiled) in [(0, 1), (1, 0)] {
        let mut t = main_phase(&[], &vec!["Mountain"; mountains]);
        t.hand(P0, "Simian Spirit Guide");
        let bolt = t.hand(P0, "Lightning Bolt");
        assert!(can_cast(&mut t, P0, bolt, CastMethod::Normal));
        t.cast(P0, bolt).target(P1).go();
        assert_eq!(t.g.exile.len(), exiled, "{mountains} Mountains");
        assert_eq!(t.hand_size(P0), 1 - exiled);
    }
    // It can't pay for itself: it's on the stack then (601.2a).
    let mut t = main_phase(&[], &["Mountain"; 2]);
    let guide = t.hand(P0, "Simian Spirit Guide");
    assert!(!can_cast(&mut t, P0, guide, CastMethod::Normal));
    // One of two pays for the other.
    t.hand(P0, "Simian Spirit Guide");
    assert!(can_cast(&mut t, P0, guide, CastMethod::Normal));
    // An opponent's, or one on the battlefield, doesn't pay.
    let mut t = main_phase(&["Simian Spirit Guide"], &[]);
    t.hand(P1, "Simian Spirit Guide");
    let bolt = t.hand(P0, "Lightning Bolt");
    assert!(!can_cast(&mut t, P0, bolt, CastMethod::Normal));
}

/// A card exiled for mana doesn't pay another part of the cost too: Tormenting Voice's "As an
/// additional cost to cast this spell, discard a card.", delve ("Each card you exile from your
/// graveyard while casting this spell pays for {1}."), Skaab Ruinator's three creature cards.
#[test]
fn a_card_exiled_for_mana_pays_nothing_else() {
    cr!("118.3", "601.2g", "601.2h", "702.66a");
    // Tormenting Voice ({1}{R}) with a Mountain.
    supported("Tormenting Voice");
    for (other, ok) in [(false, false), (true, true)] {
        let mut t = main_phase(&[], &["Mountain"]);
        t.hand(P0, "Simian Spirit Guide");
        let voice = t.hand(P0, "Tormenting Voice");
        if other {
            t.hand(P0, "Grizzly Bears");
        }
        assert_eq!(can_cast(&mut t, P0, voice, CastMethod::Normal), ok);
        if ok {
            t.cast(P0, voice).go();
            assert!(t.in_exile("Simian Spirit Guide"));
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
        }
    }
    // Gurmag Angler ({6}{B}): one of four Forests and Jack-o'-Lantern make the {B}, three Forests
    // and three other cards pay the {6}.
    supported("Gurmag Angler");
    supported("Jack-o'-Lantern");
    for (others, ok) in [(2, false), (3, true)] {
        let mut t = main_phase(&[], &["Forest"; 4]);
        t.graveyard(P0, "Jack-o'-Lantern");
        for _ in 0..others {
            t.graveyard(P0, "Shock");
        }
        let angler = t.hand(P0, "Gurmag Angler");
        let took =
            can_cast(&mut t, P0, angler, CastMethod::Normal) && t.cast(P0, angler).try_go().is_ok();
        assert_eq!(took, ok, "{others} other cards");
        assert_eq!(t.graveyard_size(P0), if ok { 0 } else { others + 1 });
    }
    // Skaab Ruinator ({1}{U}{U}, "As an additional cost to cast this spell, exile three creature
    // cards from your graveyard."): Jack-o'-Lantern isn't a creature card, Simian Spirit Guide in
    // the graveyard makes no mana.
    supported("Skaab Ruinator");
    let mut t = main_phase(&[], &["Island"; 2]);
    for _ in 0..3 {
        t.graveyard(P0, "Simian Spirit Guide");
    }
    let ruinator = t.hand(P0, "Skaab Ruinator");
    assert!(!can_cast(&mut t, P0, ruinator, CastMethod::Normal));
    // From a hand, one does, and isn't one of the three.
    t.hand(P0, "Simian Spirit Guide");
    assert!(can_cast(&mut t, P0, ruinator, CastMethod::Normal));
    t.cast(P0, ruinator).go();
    assert_eq!((t.hand_size(P0), t.graveyard_size(P0)), (0, 0));
}

/// Jack-o'-Lantern: "{1}, Exile this card from your graveyard: Add one mana of any color."
#[test]
fn a_card_in_a_graveyard_with_a_mana_ability_pays() {
    cr!("113.6m", "601.2g", "605.3a");
    supported("Jack-o'-Lantern");
    let mut t = main_phase(&[], &["Forest"]);
    let bolt = t.hand(P0, "Lightning Bolt");
    assert!(!can_cast(&mut t, P0, bolt, CastMethod::Normal));
    t.graveyard(P0, "Jack-o'-Lantern");
    assert!(can_cast(&mut t, P0, bolt, CastMethod::Normal));
    t.cast(P0, bolt).target(P1).go();
    assert!(t.in_exile("Jack-o'-Lantern"));
}

/// Aether Hub and Servant of the Conduit: "{T}, Pay {E}: Add one mana of any color." Paying {E}
/// removes one energy counter from the player (107.14), so it's done as often as they have
/// counters (118.3). Such abilities weren't used to pay.
#[test]
fn mana_abilities_that_cost_energy_pay_while_there_is_energy() {
    cr!("107.14", "118.3", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    supported("Wind Drake"); // {2}{U}
    for (e, colored, ok) in [
        (0, "Wind Drake", false),
        (1, "Wind Drake", true),
        // {U}{U} needs both, and two energy.
        (1, "Counterspell", false),
        (2, "Counterspell", true),
    ] {
        let mut t = main_phase(&["Aether Hub", "Servant of the Conduit"], &["Forest"]);
        energy(&mut t, e);
        let spell = t.hand(P0, colored);
        if colored == "Counterspell" {
            let bolt = t.hand(P0, "Lightning Bolt");
            supported("Lightning Bolt");
            // Something to counter, paid for by hand.
            let mountain = t.lands(P0, "Mountain", 1)[0];
            t.activate(P0, mountain, 0, &[]).unwrap();
            t.cast(P0, bolt).target(P1).go();
        }
        assert_eq!(
            can_cast(&mut t, P0, spell, CastMethod::Normal),
            ok,
            "{colored} with {e} energy"
        );
        if ok {
            let target = t.g.stack.first().copied();
            let mut cast = t.cast(P0, spell);
            if let Some(bolt) = target {
                cast = cast.target(bolt);
            }
            cast.go();
            assert_eq!(t.g.players[0].counter(counters::ENERGY), 0);
        }
    }
    // Conversion Apparatus: "{T}, Pay {E}{E}{E}: Add three mana in any combination of colors."
    for (e, ok) in [(2, false), (3, true)] {
        let mut t = main_phase(&["Conversion Apparatus"], &[]);
        energy(&mut t, e);
        let drake = t.hand(P0, "Wind Drake");
        assert_eq!(can_cast(&mut t, P0, drake, CastMethod::Normal), ok);
    }
}

/// A cost that takes mana and energy ("{U}, Pay {E}{E}: Draw a card.", made up): the mana
/// abilities leave the energy its other part takes (601.2g–h).
#[test]
fn the_energy_the_rest_of_the_cost_takes_is_kept() {
    cr!("107.14", "118.3", "601.2g", "601.2h", "602.2b");
    let text = "{U}, Pay {E}{E}: Draw a card.";
    for (e, ok) in [(2, false), (3, true)] {
        let mut t = main_phase(&["Aether Hub"], &[]);
        energy(&mut t, e);
        let def = crate::r105_util::card_from_text("Energy Reader", "{2}", "Artifact", None, text);
        let reader = t.custom(P0, def, object::Zone::Battlefield);
        assert_eq!(listed(&mut t, reader, "Draw a card"), ok, "{e} energy");
        assert_eq!(t.activate(P0, reader, 0, &[]).is_ok(), ok);
        let left = t.g.players[0].counter(counters::ENERGY);
        assert_eq!(left, if ok { 0 } else { e });
    }
}

/// Thornvault Forager: "{T}, Forage: Add two mana in any combination of colors." To forage is to
/// exile three cards from the graveyard or sacrifice a Food (701.61a). It wasn't used to pay.
#[test]
fn a_mana_ability_that_forages_pays() {
    cr!("118.3", "601.2g", "605.3a", "701.61a");
    interp!("automatic-mana-payment");
    supported("Counterspell");
    for (cards, food, ok) in [
        (2, false, false),
        (3, false, true),
        (2, true, true),
        (0, true, true),
    ] {
        let mut t = main_phase(&["Thornvault Forager"], &[]);
        for _ in 0..cards {
            t.graveyard(P0, "Shock");
        }
        if food {
            supported("Gingerbrute"); // An artifact creature that's a Food.
            t.battlefield(P0, "Gingerbrute");
        }
        t.battlefield(P1, "Gingerbrute");
        supported("Azorius Guildmage");
        let spell = t.hand(P0, "Azorius Guildmage"); // {W/U}{W/U}
        assert_eq!(
            can_cast(&mut t, P0, spell, CastMethod::Normal),
            ok,
            "{cards} cards, Food: {food}"
        );
        if ok {
            t.cast(P0, spell).go();
            let left = t.graveyard_size(P0);
            assert_eq!(left, if food { cards + 1 } else { 0 });
        }
    }
    // The cards delve exiles aren't foraged with too: Gurmag Angler ({6}{B}) with two Swamps and
    // the Forager takes four cards (its {G}), and three can't pay for both (two mana, or {3}).
    for (cards, ok) in [(3, false), (4, true)] {
        let mut t = main_phase(&["Thornvault Forager"], &["Swamp"; 2]);
        for _ in 0..cards {
            t.graveyard(P0, "Shock");
        }
        let angler = t.hand(P0, "Gurmag Angler");
        let took =
            can_cast(&mut t, P0, angler, CastMethod::Normal) && t.cast(P0, angler).try_go().is_ok();
        assert_eq!(took, ok, "{cards} cards");
    }
}

/// Cryptex: "{T}, Collect evidence 3: Add one mana of any color. Put an unlock counter on this
/// artifact." To collect evidence 3 is to exile cards with total mana value 3 or greater from the
/// graveyard (701.59a).
#[test]
fn a_mana_ability_that_collects_evidence_pays() {
    cr!("601.2g", "605.3a", "701.59a", "701.59b");
    interp!("automatic-mana-payment");
    for (cards, ok, left) in [
        (&["Shock", "Shock"][..], false, 2),
        (&["Shock", "Shock", "Shock"], true, 0),
        (&["Shock", "Air Elemental"], true, 1),
        (&["Forest", "Forest", "Forest"], false, 3),
    ] {
        let mut t = main_phase(&["Cryptex"], &[]);
        for c in cards {
            t.graveyard(P0, c);
        }
        let bolt = t.hand(P0, "Lightning Bolt");
        assert_eq!(
            can_cast(&mut t, P0, bolt, CastMethod::Normal),
            ok,
            "{cards:?}"
        );
        if ok {
            t.cast(P0, bolt).target(P1).go();
        }
        assert_eq!(t.graveyard_size(P0), left, "{cards:?}");
    }
}

/// Icatian Store: "{T}, Remove any number of storage counters from this land: Add {W} for each
/// storage counter removed this way." The player chooses how many (107.1c) and announces it as they
/// activate the ability (601.2b, 602.2b), as X is in another cost (107.3a). Such abilities, and
/// those with X in their cost, weren't used to pay.
#[test]
fn a_mana_ability_with_x_in_its_cost_pays() {
    cr!("107.1c", "107.3a", "118.3", "601.2b", "601.2g", "602.2b", "605.3a");
    interp!("automatic-mana-payment");
    supported("Savannah Lions"); // {W}
    supported("Serra Angel"); // {3}{W}{W}
    for (land, kind, n, lands, spell, ok, left) in [
        ("Icatian Store", "storage", 0, 0, "Savannah Lions", false, 0),
        // Only as many as are needed.
        ("Icatian Store", "storage", 3, 0, "Savannah Lions", true, 2),
        ("Icatian Store", "storage", 4, 0, "Serra Angel", false, 4),
        ("Icatian Store", "storage", 6, 0, "Serra Angel", true, 1),
        ("Icatian Store", "storage", 2, 3, "Serra Angel", true, 0),
        // "{T}, Remove any number of charge counters from this artifact: Add {W}, then add an
        // additional {W} for each charge counter removed this way."
        (
            "White Mana Battery",
            "charge",
            0,
            0,
            "Savannah Lions",
            true,
            0,
        ),
        ("White Mana Battery", "charge", 4, 0, "Serra Angel", true, 0),
        (
            "White Mana Battery",
            "charge",
            3,
            0,
            "Serra Angel",
            false,
            3,
        ),
        // "{1}, Remove X storage counters from this land: Add X mana in any combination of {W}
        // and/or {U}."
        // (and "{T}: Add {C}.", which may pay that {1})
        ("Calciform Pools", "storage", 5, 1, "Serra Angel", true, 1),
        ("Calciform Pools", "storage", 4, 1, "Serra Angel", true, 0),
        ("Calciform Pools", "storage", 3, 1, "Serra Angel", false, 3),
        ("Calciform Pools", "storage", 5, 0, "Serra Angel", true, 0),
        ("Calciform Pools", "storage", 4, 0, "Serra Angel", false, 4),
    ] {
        let mut t = main_phase(&[land], &vec!["Forest"; lands]);
        let source = the(&t, land);
        t.g.add_counters(Entity::Object(source), kind, n, None);
        let card = t.hand(P0, spell);
        let what = format!("{land} with {n} counters, {lands} Forests, {spell}");
        assert_eq!(can_cast(&mut t, P0, card, CastMethod::Normal), ok, "{what}");
        assert_eq!(t.cast(P0, card).try_go().is_ok(), ok, "{what}");
        assert_eq!(t.counters(source, kind), left, "{what}");
        if ok {
            assert_eq!(untapped_lands(&t, P0), 0, "{what}");
        }
    }
    // Hazel of the Rootbloom: "{T}, Pay 2 life, Tap X untapped tokens you control: Add X mana in
    // any combination of colors."
    supported("Hazel of the Rootbloom");
    for (tokens, ok) in [(4, false), (5, true)] {
        let mut t = main_phase(&["Hazel of the Rootbloom"], &[]);
        for _ in 0..tokens {
            let token = t.battlefield(P0, "Memnite");
            t.g.objects[token.0 as usize].kind = object::ObjKind::Token;
        }
        let angel = t.hand(P0, "Serra Angel");
        assert_eq!(can_cast(&mut t, P0, angel, CastMethod::Normal), ok);
        assert_eq!(t.cast(P0, angel).try_go().is_ok(), ok);
        assert_eq!(t.life(P0), if ok { 18 } else { 20 });
    }
    // Wizard's Rockets: "{X}, {T}, Sacrifice this artifact: Add X mana in any combination of
    // colors."
    for (forests, spell, ok) in [
        (1, "Savannah Lions", true),
        (4, "Serra Angel", false),
        (5, "Serra Angel", true),
    ] {
        let mut t = main_phase(&["Wizard's Rockets"], &vec!["Forest"; forests]);
        let card = t.hand(P0, spell);
        assert_eq!(
            can_cast(&mut t, P0, card, CastMethod::Normal),
            ok,
            "{spell} with {forests} Forests"
        );
        assert_eq!(t.cast(P0, card).try_go().is_ok(), ok);
    }
}

/// ED-E, Lonesome Eyebot: "{2}, Sacrifice ED-E: Draw a card, ..." Mana abilities are activated
/// before the cost is paid (601.2g–h, 602.2b), so ED-E may first be tapped for Moonsnare
/// Prototype's "{T}, Tap an untapped artifact or creature you control: Add {C}.": its being
/// tapped doesn't keep it from being sacrificed. Not if the cost taps it (118.3).
#[test]
fn a_permanent_is_tapped_for_mana_and_then_sacrificed() {
    cr!("118.3", "601.2g", "601.2h", "602.2b");
    let mut t = main_phase(
        &["ED-E, Lonesome Eyebot", "Moonsnare Prototype"],
        &["Forest"],
    );
    t.library_top(P0, "Shock");
    let ede = the(&t, "ED-E, Lonesome Eyebot");
    assert!(listed(&mut t, ede, "Draw a card"));
    let hand = t.hand_size(P0);
    t.activate(P0, ede, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "ED-E, Lonesome Eyebot"));
    assert_eq!(t.hand_size(P0), hand + 1);
    // Mind Stone's "{1}, {T}, Sacrifice this artifact: Draw a card.": tapped for mana it can't be
    // tapped for its cost.
    let mut t = main_phase(&["Mind Stone", "Moonsnare Prototype"], &[]);
    let stone = the(&t, "Mind Stone");
    assert!(!listed(&mut t, stone, "Draw a card"));
}

/// Quark, Humble Proprietor: "You can't sacrifice Treasure tokens." An event that can't happen is
/// no way to pay a cost (614.17b), so Treasures make no mana for Quark's controller, and what only
/// they could pay for can't be cast or activated. The automatic payment counted them (and Wall of
/// Roots with Solemnity: "Counters can't be put on artifacts, creatures, enchantments, or lands."),
/// so it was offered, and then couldn't be paid for.
#[test]
fn a_mana_ability_whose_cost_cant_happen_pays_nothing() {
    cr!("101.2", "118.3", "601.2g", "601.2h", "602.2b", "605.3a", "614.17b", "701.21a");
    ruling!(
        "Quark, Humble Proprietor",
        "You can't sacrifice them to pay any cost that requires you to sacrifice an artifact or to pay the cost of their own abilities."
    );
    ruling!(
        "Solemnity",
        "If the cost of an ability or an additional cost of a spell requires putting counters on an artifact, creature, enchantment, or land, that cost can’t be paid."
    );
    ruling!(
        "Assault Suit",
        "The equipped creature can't be sacrificed for any reason."
    );
    let treasures = |t: &mut TestGame, p: PlayerId| {
        run_text(t, p, "Create two Treasure tokens.");
        assert_eq!(t.named_on_battlefield("Treasure Token").len(), 2);
    };
    for (quark, land) in [(false, false), (true, false), (true, true)] {
        let mut t = main_phase(
            &["Bubbling Cauldron", "Grizzly Bears"],
            if land { &["Mountain"] } else { &[] },
        );
        if quark {
            t.battlefield(P0, "Quark, Humble Proprietor");
        }
        treasures(&mut t, P0);
        let pays = !quark || land;
        // "{1}, {T}, Sacrifice a creature: You gain 4 life."
        let cauldron = the(&t, "Bubbling Cauldron");
        assert_eq!(listed(&mut t, cauldron, "You gain 4 life"), pays);
        let bolt = t.hand(P0, "Lightning Bolt");
        assert_eq!(can_cast(&mut t, P0, bolt, CastMethod::Normal), pays);
        let cast = t.cast(P0, bolt).target(P1).try_go().is_ok();
        assert_eq!(cast, pays, "Quark {quark}, a Mountain {land}");
        let left = t.named_on_battlefield("Treasure Token").len();
        assert_eq!(left, if quark { 2 } else { 1 });
    }
    // Quark himself the creature to sacrifice: by then the mana abilities have been activated
    // (601.2g), while he was there.
    let mut t = main_phase(&["Bubbling Cauldron", "Quark, Humble Proprietor"], &[]);
    treasures(&mut t, P0);
    let cauldron = the(&t, "Bubbling Cauldron");
    assert!(!listed(&mut t, cauldron, "You gain 4 life"));
    assert!(t.activate(P0, cauldron, 0, &[]).is_err());
    assert!(!t.in_graveyard(P0, "Quark, Humble Proprietor"));
    // An opponent's Treasures are theirs to sacrifice.
    let mut t = main_phase(&["Quark, Humble Proprietor"], &[]);
    treasures(&mut t, P1);
    t.g.recompute();
    t.g.turn.priority = Some(P1);
    let bolt = t.hand(P1, "Lightning Bolt");
    assert!(can_cast(&mut t, P1, bolt, CastMethod::Normal));
    // "Put a -0/-1 counter on this creature: Add {G}."
    for solemnity in [false, true] {
        let mut t = main_phase(&["Wall of Roots"], &[]);
        if solemnity {
            t.battlefield(P1, "Solemnity");
            t.g.recompute();
        }
        let growth = t.hand(P0, "Giant Growth");
        assert_eq!(can_cast(&mut t, P0, growth, CastMethod::Normal), !solemnity);
        let wall = the(&t, "Wall of Roots");
        let cast = t.cast(P0, growth).target(wall).try_go().is_ok();
        assert_eq!(cast, !solemnity);
    }
    // Assault Suit: "Equipped creature ... can't be sacrificed." Blood Pet: "Sacrifice this
    // creature: Add {B}."
    for equipped in [false, true] {
        let mut t = main_phase(&["Blood Pet", "Assault Suit"], &[]);
        let (pet, suit) = (the(&t, "Blood Pet"), the(&t, "Assault Suit"));
        if equipped {
            t.g.attach(suit, pet.into());
            t.g.recompute();
        }
        let push = t.hand(P0, "Fatal Push");
        assert_eq!(can_cast(&mut t, P0, push, CastMethod::Normal), !equipped);
    }
}

/// `n` counters on the permanent called `name`.
fn put_counters(t: &mut TestGame, name: &str, kind: &str, n: u32) {
    let id = the(t, name);
    t.g.objects[id.0 as usize].counters.insert(kind.into(), n);
}

/// Whether a spell that costs `cost` can be cast; if it's listed, it's paid for by default, and
/// only then.
fn castable_for(t: &mut TestGame, cost: &str) -> bool {
    let def = card_from_text("Probe", cost, "Sorcery", None, "You gain 1 life.");
    let spell = t.custom(P0, def, Zone::Hand(P0));
    let listed = can_cast(t, P0, spell, CastMethod::Normal);
    assert_eq!(t.cast(P0, spell).try_go().is_ok(), listed, "{cost}");
    listed
}

/// Petalmane Baku's "{1}, Remove X ki counters from this creature: Add X mana of any one color."
/// can be activated again while there are counters, each time with an X of its own (107.3k): {R}{R}
/// and {B} with X = 2 and X = 1, {U}{U} and {R}{R} with X = 2 twice. Such spells weren't listed.
#[test]
fn a_mana_ability_with_x_is_activated_again_with_the_same_x_or_another() {
    cr!("107.3k", "118.3", "601.2g", "602.2b", "605.3a");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    supported("Petalmane Baku");
    // (The counters it takes: with one less there's too little mana.)
    for (cost, lands, ki) in [
        ("{R}{R}{B}", 2, 3),
        ("{U}{U}{R}{R}", 2, 4),
        ("{U}{U}{U}{R}{R}{B}", 3, 6),
        // The first {1} is paid with the Wastes, the second with one of the {U}{U}{U} of X = 3.
        ("{U}{U}{R}{R}", 1, 5),
    ] {
        for (ki, castable) in [(ki, true), (ki - 1, false)] {
            let mut t = main_phase(&["Petalmane Baku"], &["Wastes"].repeat(lands));
            put_counters(&mut t, "Petalmane Baku", "ki", ki);
            let case = format!("{cost} with {lands} Wastes and {ki} ki counters");
            assert_eq!(castable_for(&mut t, cost), castable, "{case}");
        }
    }
}

/// Orochi Leafcaller's "{G}: Add one mana of any color." can be activated as often as there's {G}:
/// four Forests cast Phyrexian Obliterator ({B}{B}{B}{B}). Of a mana ability that costs mana, no
/// more than three activations were planned, and it wasn't listed.
#[test]
fn a_mana_ability_that_costs_mana_is_activated_as_often_as_the_cost_takes() {
    cr!("118.3", "601.2g", "605.3a", "605.3c");
    interp!("automatic-mana-payment");
    interp!("repeatable-mana-abilities-planned-per-activation");
    for forests in [3, 4] {
        let mut t = main_phase(&["Orochi Leafcaller"], &["Forest"].repeat(forests));
        let obliterator = t.hand(P0, "Phyrexian Obliterator");
        let castable = can_cast(&mut t, P0, obliterator, CastMethod::Normal);
        assert_eq!(castable, forests == 4, "{forests} Forests");
        assert_eq!(t.cast(P0, obliterator).try_go().is_ok(), castable);
    }
    for (name, land, cost) in [
        ("Orochi Leafcaller", "Forest", "{W}{U}{B}{R}{G}"),
        ("Bog Initiate", "Wastes", "{B}{B}{B}{B}{B}"),
        ("Bog Initiate", "Wastes", "{B}{B}{B}{B}{B}{B}{B}{B}"),
    ] {
        supported(name);
        let lands = cost.matches('{').count();
        for (lands, castable) in [(lands, true), (lands - 1, false)] {
            let mut t = main_phase(&[name], &[land].repeat(lands));
            let case = format!("{cost} with {lands} {land}");
            assert_eq!(castable_for(&mut t, cost), castable, "{case}");
        }
    }
}

/// Of two Jack-o'-Lanterns ("{1}, Exile this card from your graveyard: Add one mana of any color.")
/// Cryptex's "{T}, Collect evidence 3: Add one mana of any color." takes one, with two Shocks, and
/// the other pays: Dwarven Hold's {R} for Petalmane Baku's {U}{U}{U}, one {U} of those for the
/// Lantern's {W}, and Cryptex's {R}. Only the one that's evidence was tried, as they're alike, and a
/// {U}{U}{R}{W} spell wasn't listed.
#[test]
fn of_two_cards_alike_the_one_no_other_cost_takes_pays() {
    cr!("118.3", "601.2g", "605.3a", "701.59a");
    interp!("automatic-mana-payment");
    for shocks in [1, 2] {
        let mut t = main_phase(&["Dwarven Hold", "Cryptex", "Petalmane Baku"], &[]);
        put_counters(&mut t, "Dwarven Hold", "storage", 1);
        put_counters(&mut t, "Petalmane Baku", "ki", 3);
        for card in ["Jack-o'-Lantern", "Shock"].repeat(shocks) {
            t.graveyard(P0, card);
        }
        if shocks == 1 {
            // (Both are evidence.)
            t.graveyard(P0, "Jack-o'-Lantern");
        }
        assert_eq!(castable_for(&mut t, "{U}{U}{R}{W}"), shocks == 2);
    }
}

/// What pays for the costs of mana abilities may be more than the spell's own cost: Prismite's
/// "{2}: Add one mana of any color." three times for {W}{R}{G} takes six mana. Only as much as the
/// spell and two such costs take was planned of what one permanent makes with counters, and only as
/// much as the spell takes if its ability costs mana too: Dreadship Reef's "{1}, Remove X storage
/// counters from this land: Add X mana in any combination of {U} and/or {B}."
#[test]
fn as_much_mana_as_several_mana_abilities_cost_is_planned() {
    cr!("107.3a", "118.3", "601.2g", "602.2b", "605.3a");
    interp!("automatic-mana-payment");
    for (name, kind, cost, n) in [
        ("Dreadship Reef", "storage", "{W}", 2),
        ("Dreadship Reef", "storage", "{W}{G}", 4),
        ("Dreadship Reef", "storage", "{W}{R}{G}", 6),
        ("Sand Silos", "storage", "{W}{R}{G}", 6),
        ("Workhorse", counters::PLUS1, "{W}{R}{G}", 6),
        ("Workhorse", counters::PLUS1, "{W}{U}{B}{R}", 8),
    ] {
        supported(name);
        for (n, castable) in [(n, true), (n - 1, false)] {
            let mut t = main_phase(&[name, "Prismite"], &[]);
            put_counters(&mut t, name, kind, n);
            if name == "Dreadship Reef" {
                // Its "{T}: Add {C}." can't be used, but a Wastes pays the {1}.
                let reef = the(&t, name);
                t.g.objects[reef.0 as usize].tapped = true;
                t.battlefield(P0, "Wastes");
            }
            let case = format!("{cost} with {n} counters on {name}");
            assert_eq!(castable_for(&mut t, cost), castable, "{case}");
        }
    }
}

/// Dense Foliage: "Creatures can't be the targets of spells." Peace Talks: "... players and
/// permanents can't be the targets of spells or activated abilities." A spell not cast yet and an
/// ability not activated yet are judged as what they'll be when their targets are chosen (601.2c,
/// 602.2b): with no other target they can't be cast or activated. They were offered.
#[test]
fn what_spells_and_abilities_cant_target_is_judged_before_theyre_on_the_stack() {
    cr!("113.3b", "601.2c", "602.2b");
    // Tel-Jilad Justice: "Destroy target artifact. Scry 2."
    supported("Tel-Jilad Justice");
    for (foliage, artifact, ok) in [
        (true, "Ornithopter", false),
        (false, "Ornithopter", true),
        (true, "Mind Stone", true),
    ] {
        let mut t = main_phase(&[], &["Forest"; 2]);
        if foliage {
            supported("Dense Foliage");
            t.battlefield(P1, "Dense Foliage");
        }
        t.battlefield(P1, artifact);
        let justice = t.hand(P0, "Tel-Jilad Justice");
        assert_eq!(
            can_cast(&mut t, P0, justice, CastMethod::Normal),
            ok,
            "{artifact}, Dense Foliage: {foliage}"
        );
    }
    // Wand of Ith's "{3}, {T}: Target player reveals a card ..."
    for talks in [false, true] {
        let mut t = main_phase(&["Wand of Ith"], &["Plains"; 5]);
        t.hand(P1, "Shock");
        if talks {
            supported("Peace Talks");
            let talks = t.hand(P0, "Peace Talks");
            t.cast(P0, talks).go();
            t.resolve_all();
        }
        let wand = the(&t, "Wand of Ith");
        assert_eq!(listed(&mut t, wand, "Target player"), !talks);
    }
    // Volatile Stormdrake: "hexproof from activated and triggered abilities". Royal Assassin can't
    // target it, Shock can.
    supported("Volatile Stormdrake");
    supported("Royal Assassin");
    let mut t = main_phase(&["Royal Assassin"], &["Mountain"]);
    let drake = t.battlefield(P1, "Volatile Stormdrake");
    t.g.tap(drake);
    let assassin = the(&t, "Royal Assassin");
    assert!(!listed(&mut t, assassin, "Destroy target tapped creature"));
    let shock = t.hand(P0, "Shock");
    t.cast(P0, shock).target(drake).go();
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Volatile Stormdrake"));
}

/// "Creatures can't be the targets of spells." isn't about abilities, those of a spell on the
/// stack included: Ulamog, the Ceaseless Hunger's "When you cast this spell, exile two target
/// permanents." triggers (603.3d) and its source is the spell (113.7).
#[test]
fn an_ability_of_a_spell_isnt_a_spell() {
    cr!("113.3c", "113.7", "601.2i", "603.3d");
    supported("Ulamog, the Ceaseless Hunger");
    supported("Dense Foliage");
    let mut t = main_phase(&[], &["Wastes"; 10]);
    t.battlefield(P1, "Dense Foliage");
    let a = t.battlefield(P1, "Grizzly Bears");
    let b = t.battlefield(P1, "Serra Angel");
    let ulamog = t.hand(P0, "Ulamog, the Ceaseless Hunger");
    t.answer_targets(P0, &[a.into(), b.into()]);
    t.cast(P0, ulamog).go();
    t.settle();
    t.resolve();
    assert!(t.in_exile("Grizzly Bears") && t.in_exile("Serra Angel"));
}

/// Benthic Explorers: "{T}, Untap a tapped land an opponent controls: Add one mana of any type
/// that land could produce." The land is untapped as the cost is paid (its ruling), and the mana
/// is of a type it could produce (106.7): the payment untaps one that makes what it needs.
#[test]
fn a_mana_ability_that_untaps_an_opponents_land_pays() {
    cr!("106.7", "118.3", "601.2g", "605.3a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    supported("Benthic Explorers");
    for (tapped, ok) in [
        (&["Forest", "Mountain", "Plains"][..], true),
        (&["Forest"], false),
    ] {
        let mut t = main_phase(&["Benthic Explorers"], &[]);
        for l in tapped {
            let land = t.lands(P1, l, 1)[0];
            t.g.tap(land);
        }
        t.lands(P1, "Mountain", 1);
        let bolt = t.hand(P0, "Lightning Bolt");
        assert_eq!(can_cast(&mut t, P0, bolt, CastMethod::Normal), ok);
        assert_eq!(t.cast(P0, bolt).target(P1).try_go().is_ok(), ok);
        let forest = the(&t, "Forest");
        assert!(t.g.obj(forest).tapped);
        let mountains = t.named_on_battlefield("Mountain");
        assert!(mountains.iter().all(|m| !t.g.obj(*m).tapped));
    }
}

/// Wax // Wane: Wax, {G}, "Target creature gets +2/+2 until end of turn."; Wane, {W}. Only the
/// half being cast is put onto the stack and has characteristics there (709.3a–b), so Wax can
/// target Black Knight (protection from white, 702.16b), whatever color the card is in a hand
/// (709.4b), and not a creature with protection from green.
#[test]
fn a_half_of_a_split_card_is_judged_by_its_own_color() {
    cr!("601.2c", "702.16b", "709.3a", "709.3b", "709.4b");
    supported("Wax // Wane");
    for (creature, ok) in [
        ("Black Knight", true),
        ("Karplusan Strider", true),
        ("Mirran Crusader", false),
    ] {
        supported(creature);
        let mut t = main_phase(&[creature], &["Forest"]);
        let card = t.hand(P0, "Wax // Wane");
        let wax = CastMethod::Half(0);
        assert_eq!(can_cast(&mut t, P0, card, wax.clone()), ok, "{creature}");
        if ok {
            let knight = the(&t, creature);
            t.cast(P0, card).method(wax).target(knight).go();
            t.resolve_all();
            assert_eq!(
                t.pt(knight).0,
                if creature == "Black Knight" { 4 } else { 5 }
            );
        }
    }
}

/// Kaervek's Spite: "As an additional cost to cast this spell, sacrifice all permanents you
/// control and discard your hand." Mana abilities are activated before that cost is paid (601.2g),
/// so what one of them sacrifices is no longer among those permanents: with two Swamps and an
/// Island, Terrarion ("{2}, {T}, Sacrifice this artifact: Add two mana in any combination of
/// colors.") makes the {B} the Swamps don't. It was kept for the additional cost, as if that
/// took the number of permanents there were before, and the spell wasn't offered.
#[test]
fn sacrificing_all_permanents_keeps_none_from_making_mana() {
    cr!("601.2g", "601.2h", "605.3a");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    supported("Kaervek's Spite");
    for (islands, ok) in [(2, true), (1, true), (0, false)] {
        let mut t = main_phase(&["Terrarion"], &["Swamp", "Swamp"]);
        t.lands(P0, "Island", islands);
        let spite = t.hand(P0, "Kaervek's Spite");
        assert_eq!(can_cast(&mut t, P0, spite, CastMethod::Normal), ok);
        if ok {
            t.cast(P0, spite).target(P1).go();
            assert!(t.g.battlefield.is_empty());
            t.resolve_all();
            assert_eq!(t.life(P1), 15);
        }
    }
}
