//! CR 903.5e: the deck-construction abilities of a commander (rulebreaker) of cards7-deck, and
//! what they leave as it is.

use crate::r703_common::oracle_card;
use crate::r903_commander_decks::{colors, deck, has, outside_identity};
use mtg_engine::ability::{AbilityDef, AbilityKind, Cmp};
use mtg_engine::card::{card, CardDef};
use mtg_engine::commander_rules::{
    check_commander_draft_deck, deck_rules_ability, may_bring_in, object_color_identity, CardKind,
    DeckRule, COMMANDER_LEGENDS, MYSTERY_BOOSTER_COMMANDER,
};
use mtg_engine::deck::{check_commander, check_format_legality, DeckProblem};
use mtg_engine::game::GameConfig;
use mtg_engine::kw::partner::check_commander_deck;
use mtg_engine::object::Zone;
use mtg_engine::oracle::render::compare::check_card;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;
use std::sync::Arc;

const MAULAR: &str = "Maular, the Next Evolution";
const GRIZZLEGOM: &str = "Grizzlegom, Hurloon Hero";
const TOLABOW: &str = "Tolabow, Loch Rascal";
const WHTZ: &str = "Whtz, the Bibliophile";
const SELUMA: &str = "Seluma, Light of Aysen";

fn supported(name: &str) -> Arc<CardDef> {
    let c = card(name);
    assert!(c.is_fully_supported(), "{:?}", c.unsupported_text());
    c
}

/// The problems of a 100-card deck of `commander`, the cards named, and basic lands `land`.
fn problems(commander: &Arc<CardDef>, cards: &[&str], land: &str) -> Vec<DeckProblem> {
    let extra = cards.iter().map(|n| card(n)).collect();
    check_commander(&deck(commander, extra, land), commander, &[], false)
}

/// Which of `cards` a deck of `commander` can't have, each tried in a deck of its own.
fn kept_out<'a>(commander: &Arc<CardDef>, cards: &[&'a str], land: &str) -> Vec<&'a str> {
    let mut out = cards.to_vec();
    out.retain(|c| !problems(commander, &[c], land).is_empty());
    out
}

/// A legendary creature with the deck-construction ability `text`.
fn commander(name: &str, cost: &str, text: &str) -> Arc<CardDef> {
    let c = oracle_card(name, "Legendary Creature — Human", cost, Some((1, 1)), text);
    assert!(c.is_fully_supported(), "{:?}", c.unsupported_text());
    Arc::new(c)
}

#[test]
fn aura_cards_of_any_color_identity() {
    // The Unluckiest Planeswalker (red): "Rulebreaker — A deck with this commander can have Aura
    // cards of any color identity and any basic land cards."
    cr!("903.3a", "903.5e", "702.103b", "712.6a");
    let unluckiest = supported("The Unluckiest Planeswalker");
    let allowed = [
        "Pacifism",
        "Curse of Leeches",
        "Animate Dead",
        "Unflinching Courage",
        "Lightning Bolt",
        "Plains",
        "Snow-Covered Island",
    ];
    assert_eq!(kept_out(&unluckiest, &allowed, "Mountain"), [""; 0]);
    let not_allowed = [
        "Ghostly Prison",
        // An Aura spell only when it's cast bestowed.
        "Boon Satyr",
        // Only its back face is an Aura.
        "Binding Geist",
        "Grizzly Bears",
        "Tundra",
    ];
    assert_eq!(kept_out(&unluckiest, &not_allowed, "Mountain"), not_allowed);
}

#[test]
fn creature_cards_of_a_mana_value_of_any_color_identity() {
    // Maular (green): "Rulebreaker — A deck with this commander can have creature cards with
    // mana value 7 or greater of any color identity and any basic land cards."
    cr!("903.5e", "202.3e", "202.3f", "202.3g", "712.6a", "713.5a", "716.4", "719.4");
    release_note!("Maular, the Next Evolution", "61ae5c84");
    let maular = supported(MAULAR);
    let allowed = [
        "Blightsteel Colossus",
        "Sphinx of the Final Word",
        // {5}{W}{W}, its Adventure {3}{W}{W}.
        "Realm-Cloaked Giant",
        // {7}, though its prototype mana cost is {2}{W}.
        "Combat Thresher",
        // {5}{G/U}{G/U}, a modal double-faced card with a land on its back.
        "Drowner of Truth",
        // {2/W}{2/U}{2/B}{2/R}{2/G}: 10.
        "Reaper King",
        // {4}{B/P}{B/P}{B/P}: 7.
        "K'rrik, Son of Yawgmoth",
        // {5}{W}{W}, a meld card.
        "Bruna, the Fading Light",
        // Green cards of any kind, and other colors' basic lands.
        "Llanowar Elves",
        "Overwhelming Stampede",
        "Plains",
        "Snow-Covered Island",
    ];
    assert_eq!(kept_out(&maular, &allowed, "Forest"), [""; 0]);
    let not_allowed = [
        // Mana value 6.
        "Sun Titan",
        // {X}{6}: X is 0.
        "Bladecoil Serpent",
        // Its Adventure costs {5}{U}{U}, the creature {3}{U}.
        "Galvanic Giant",
        // Its back face costs {5}{B}{R}, the creature {1}{B}.
        "Valki, God of Lies",
        // {2}{W}{W}: what it melds into has a greater mana value.
        "Gisela, the Broken Blade",
        // {7}, but only its back face is a creature.
        "Elbrus, the Binding Blade",
        // Not a creature card.
        "Time Stretch",
        // A land card, but not a basic one.
        "Tundra",
        "Azorius Guildgate",
    ];
    assert_eq!(kept_out(&maular, &not_allowed, "Forest"), not_allowed);
    // Leading another deck, it changes nothing there.
    let isamaru = card("Isamaru, Hound of Konda");
    let p = problems(
        &isamaru,
        &["Blightsteel Colossus", "Massacre Wurm"],
        "Plains",
    );
    assert_eq!(p.len(), 1, "{p:?}");
    assert!(outside_identity(&p, "Massacre Wurm"));
}

#[test]
fn a_rulebreaking_commander_does_nothing_as_another_card_of_the_deck() {
    // "The effect of a card's rulebreaker ability applies only if that card is designated as
    // your deck's commander ..."
    cr!("903.5e");
    release_note!("Seluma, Light of Aysen", "78b1217f");
    let isamaru = card("Isamaru, Hound of Konda");
    let p = problems(&isamaru, &[SELUMA, "Fallen Angel"], "Plains");
    assert_eq!(
        p,
        [DeckProblem::OutsideColorIdentity {
            name: "Fallen Angel".into()
        }]
    );
    let titania = card("Titania, Protector of Argoth");
    let cards = [
        MAULAR,
        "Blightsteel Colossus",
        "Sphinx of the Final Word",
        "Island",
    ];
    let p = problems(&titania, &cards, "Forest");
    assert!(outside_identity(&p, "Sphinx of the Final Word"));
    assert!(
        p.contains(&DeckProblem::ManaOutsideColorIdentity {
            name: "Island".into()
        }),
        "{p:?}"
    );
    let krenko = card("Krenko, Mob Boss");
    let d = deck(&krenko, vec![card(WHTZ), card("Mountain")], "Mountain");
    let mut big = d.clone();
    big.push(card("Mountain"));
    for (d, too_many) in [(d, false), (big, true)] {
        let p = check_commander(&d, &krenko, &[], false);
        assert_eq!(
            has(&p, |p| matches!(p, DeckProblem::TooManyCards { .. })),
            too_many
        );
    }
}

#[test]
fn any_land_cards() {
    // Grizzlegom (red-green): "Rulebreaker — A deck with this commander can have any land
    // cards."
    cr!("903.5e", "712.6a");
    let grizzlegom = supported(GRIZZLEGOM);
    let allowed = [
        "Plains",
        "Snow-Covered Swamp",
        // Nonbasic, with basic land types (CR 903.5d): blue and white mana, black and blue.
        "Tundra",
        "Watery Grave",
        // Without them.
        "Azorius Guildgate",
        "Urborg, Tomb of Yawgmoth",
        // The land is the front face, whatever is on the back.
        "Westvale Abbey",
        "Hengegate Pathway",
        // A land card with an Adventure.
        "Midgar, City of Mako",
        // A land that's something else too.
        "Seat of the Synod",
    ];
    assert_eq!(kept_out(&grizzlegom, &allowed, "Mountain"), [""; 0]);
    let not_allowed = [
        "Counterspell",
        // The land is only the back face: a sorcery card.
        "Sea Gate Restoration",
        "Search for Azcanta",
        "Wall of Omens",
    ];
    assert_eq!(kept_out(&grizzlegom, &not_allowed, "Mountain"), not_allowed);
}

#[test]
fn a_rulebreaker_ability_leaves_the_other_rules_alone() {
    // "Rulebreaker abilities don't affect any format-specific deckbuilding restrictions other
    // than ones they explicitly mention": one of each card but basic lands, exactly 100 cards.
    cr!("903.5e", "903.5a", "903.5b", "113.6n");
    release_note!("Seluma, Light of Aysen", "ce634409");
    let two = |name: &str| {
        [DeckProblem::TooManyCopies {
            name: name.into(),
            have: 2,
            max: 1,
        }]
    };
    let too_many = [DeckProblem::TooManyCards {
        have: 101,
        max: 100,
    }];
    // Seluma (white) and Fallen Angel (black).
    let seluma = supported(SELUMA);
    assert_eq!(problems(&seluma, &["Fallen Angel"], "Swamp"), []);
    let p = problems(&seluma, &["Fallen Angel", "Fallen Angel"], "Swamp");
    assert_eq!(p, two("Fallen Angel"));
    let mut d = deck(&seluma, vec![card("Fallen Angel")], "Swamp");
    d.push(card("Swamp"));
    assert_eq!(check_commander(&d, &seluma, &[], false), too_many);
    let grizzlegom = supported(GRIZZLEGOM);
    let p = problems(&grizzlegom, &["Tundra", "Tundra"], "Plains");
    assert_eq!(p, two("Tundra"));
    let mut d = deck(&grizzlegom, vec![card("Tundra")], "Plains");
    d.push(card("Plains"));
    assert_eq!(check_commander(&d, &grizzlegom, &[], false), too_many);
    // Nor whether a card is legal in the format: Tolarian Academy is banned.
    let d = deck(&grizzlegom, vec![card("Tolarian Academy")], "Plains");
    assert!(check_commander(&d, &grizzlegom, &[], false).is_empty());
    let p = check_format_legality(&d, &[], "commander");
    assert!(
        matches!(p.as_slice(), [DeckProblem::NotLegalInFormat { name, .. }] if name == "Tolarian Academy"),
        "{p:?}"
    );
}

#[test]
fn one_chosen_color_for_the_instants_and_sorceries_of_the_deck() {
    // Tolabow (blue): "Rulebreaker — If Tolabow is your commander, the color identity of
    // instant and sorcery cards in your deck can include one color of your choice not in your
    // commander's color identity, and your deck can have any basic land cards."
    cr!("903.5e", "903.4d", "709.4", "712.6a", "716.4");
    release_note!("Tolabow, Loch Rascal", "ba42e708");
    release_note!("Tolabow, Loch Rascal", "3d55d243");
    let tolabow = supported(TOLABOW);
    let fine = |cards: &[&str]| {
        let p = problems(&tolabow, cards, "Mountain");
        assert!(p.is_empty(), "{cards:?}: {p:?}");
    };
    // With green chosen; with red. A sorcery with a land on its back is a sorcery card, and a
    // split card has the colors of both halves.
    fine(&[
        "Giant Growth",
        "Memory's Journey",
        "Counterspell",
        "Give // Take",
        "Forest",
    ]);
    fine(&[
        "Lightning Bolt",
        "Mystic Retrieval",
        "Fire // Ice",
        "Shatterskull Smashing",
    ]);
    // One color for the whole deck: with a green and two red cards, red leaves out the green one.
    let p = problems(
        &tolabow,
        &["Giant Growth", "Lightning Bolt", "Mystic Retrieval"],
        "Island",
    );
    assert_eq!(
        p,
        [DeckProblem::OutsideColorIdentity {
            name: "Giant Growth".into()
        }]
    );
    // Whatever color is chosen, a card with two others is out, and so is one that isn't an
    // instant or sorcery card: a creature card whose Adventure or back face is one included.
    let out = [
        "Wild Hunger",
        "Ancient Grudge",
        "Wear // Tear",
        "Goblin Guide",
        "Bonecrusher Giant",
        "Torrent Sculptor",
        "Shivan Reef",
    ];
    assert_eq!(kept_out(&tolabow, &out, "Island"), out);
    // The chosen color is no part of the commander's color identity: it's still blue in the game.
    let mut t = TestGame::with_config(2, GameConfig::commander_game());
    let c = t.command(P0, TOLABOW);
    t.g.objects[c.0 as usize].is_commander = true;
    assert_eq!(object_color_identity(&t.g, c), Some(colors(&[Color::Blue])));
}

#[test]
fn the_chosen_color_with_two_commanders() {
    // The color is one that isn't in the combined color identity of the two (CR 702.124c).
    cr!("903.5e", "702.124c");
    let tolabow = supported(TOLABOW);
    let red = Arc::new(oracle_card(
        "Test Red Partner",
        "Legendary Creature — Human",
        "{R}",
        Some((1, 1)),
        "Partner",
    ));
    for pair in [[&tolabow, &red], [&red, &tolabow]] {
        let pair = pair.map(Arc::clone);
        let problems = |cards: &[&str]| {
            let mut d = deck(&pair[0], cards.iter().map(|c| card(c)).collect(), "Forest");
            *d.last_mut().unwrap() = pair[1].clone();
            // (Tolabow has no partner ability: that is the first problem.)
            let mut p = check_commander_deck(&d, &pair, &[], false);
            assert!(matches!(p.remove(0), DeckProblem::InvalidCommanders { .. }));
            p
        };
        // Red is in it (a red creature card is fine), so the color is another one: green, for
        // a red-green card.
        assert_eq!(
            problems(&["Wild Hunger", "Lightning Bolt", "Goblin Guide"]),
            []
        );
        // Or white, but then the red-green card is out.
        assert_eq!(problems(&["Lightning Helix", "Swords to Plowshares"]), []);
        assert_eq!(problems(&["Wild Hunger", "Swords to Plowshares"]).len(), 1);
    }
}

#[test]
fn chosen_colors_in_other_numbers() {
    cr!("903.5e");
    let ability = |n: &str, of: &str| {
        format!("If ~ is your commander, the color identity of {of} cards in your deck can include {n} of your choice not in your commander's color identity.")
    };
    // Two colors, for one kind of cards.
    let two = commander("Test Two", "{U}", &ability("two colors", "instant"));
    assert!(
        problems(
            &two,
            &["Lightning Bolt", "Giant Growth", "Lightning Helix"],
            "Island"
        )
        .len()
            == 1
    );
    assert!(problems(&two, &["Lightning Bolt", "Ancient Grudge"], "Island").is_empty());
    assert_eq!(
        kept_out(&two, &["Divination", "Lava Spike"], "Island"),
        ["Lava Spike"]
    );
    // All five colors already: there is none to choose, and nothing to leave out.
    let five = commander(
        "Test Five",
        "{W}{U}{B}{R}{G}",
        &ability("one color", "instant"),
    );
    assert!(problems(&five, &["Wild Hunger", "Ancient Grudge"], "Island").is_empty());
    // Four: only the fifth, for the cards the ability is about.
    let four = commander(
        "Test Four",
        "{W}{U}{B}{R}",
        &ability("two colors", "instant"),
    );
    assert!(problems(&four, &["Ancient Grudge", "Lightning Helix"], "Island").is_empty());
    assert_eq!(
        kept_out(&four, &["Rampant Growth"], "Island"),
        ["Rampant Growth"]
    );
    // Two abilities, one color each: an instant card may have both colors, a sorcery card only
    // the second one.
    let both = commander(
        "Test Both",
        "{U}",
        &format!(
            "{}\n{}",
            ability("one color", "instant"),
            ability("one color", "instant and sorcery")
        ),
    );
    assert!(problems(&both, &["Ancient Grudge", "Lava Spike"], "Island").is_empty());
    assert_eq!(
        problems(
            &both,
            &["Ancient Grudge", "Lava Spike", "Rampant Growth"],
            "Island"
        ),
        [DeckProblem::OutsideColorIdentity {
            name: "Lava Spike".into()
        }]
    );
}

#[test]
fn a_chosen_color_for_a_colorless_commander() {
    // Every color is one that isn't in its color identity.
    cr!("903.5e", "903.12e");
    let text = "If Test Rulebreaker is your commander, the color identity of instant cards in your deck can include one color of your choice not in your commander's color identity, and your deck can have any basic land cards.";
    let colorless = commander("Test Rulebreaker", "{4}", text);
    for instant in [
        "Swords to Plowshares",
        "Counterspell",
        "Disfigure",
        "Shock",
        "Giant Growth",
    ] {
        assert_eq!(problems(&colorless, &[instant], "Island"), [], "{instant}");
        assert_eq!(
            problems(&colorless, &[instant, "Lightning Helix"], "Island").len(),
            1
        );
    }
    // In Brawl its deck may have basic lands of one basic land type anyway (CR 903.12e); with
    // the ability, of all of them.
    let brawl = |c: &Arc<CardDef>| {
        let mut d = vec![c.clone(), card("Plains"), card("Swamp")];
        d.resize(60, card("Island"));
        check_commander(&d, c, &[], true)
    };
    assert_eq!(brawl(&colorless), []);
    let p = brawl(&card("Karn, Silver Golem"));
    assert!(
        matches!(p.as_slice(), [DeckProblem::BasicLandTypes { types }] if types.len() == 3),
        "{p:?}"
    );
}

#[test]
fn two_rulebreaking_commanders_in_a_commander_draft() {
    // The release notes of Mystery Booster Commander Edition ("Game Variant: Commander
    // Draft"): in a draft with its boosters, an eligible commander with one or fewer colors
    // in its color identity can be treated as though it had partner. What either commander's
    // ability says of "your commander" is true of both (CR 702.124e).
    cr!("903.5e", "903.13f", "702.124c", "702.124e");
    interp!("mystery-booster-commander-draft-partners");
    let check = |commanders: [&str; 2], cards: &[&str], set: &str| {
        let commanders = commanders.map(card);
        let mut d = commanders.to_vec();
        d.extend(cards.iter().map(|c| card(c)));
        let pool = d.clone();
        d.resize(60, card("Plains"));
        check_commander_draft_deck(&d, &commanders, &pool, &[set])
    };
    let mbc = MYSTERY_BOOSTER_COMMANDER;
    // Blue and green: big creature cards of any color identity (Maular), and instant and
    // sorcery cards of one other color (Tolabow).
    let pair = [TOLABOW, MAULAR];
    let cards = [
        "Avacyn, Angel of Hope",
        "Fire // Ice",
        "Ancient Grudge",
        "Wood Elves",
    ];
    assert_eq!(check(pair, &cards, mbc), []);
    let mut turned = pair;
    turned.reverse();
    assert_eq!(check(turned, &cards, mbc), []);
    // Not a creature card that's red or white and small, nor instants of two other colors.
    let p = check(
        pair,
        &["Goblin Guide", "Shock", "Swords to Plowshares"],
        mbc,
    );
    assert_eq!(p.len(), 2, "{p:?}");
    assert!(outside_identity(&p, "Goblin Guide"));
    // Two copies of the same commander: each has a color chosen.
    let two = [TOLABOW, TOLABOW];
    assert_eq!(
        check(two, &["Ancient Grudge", "Shock", "Giant Growth"], mbc),
        []
    );
    assert_eq!(
        check(two, &["Ancient Grudge", "Swords to Plowshares"], mbc).len(),
        1
    );
    // With other boosters the two can't be partners, and neither can a commander of two
    // colors with these.
    let partners = |commanders, set| {
        let p = check(commanders, &[], set);
        !has(&p, |p| matches!(p, DeckProblem::InvalidCommanders { .. }))
    };
    assert!(partners(pair, mbc));
    assert!(!partners(pair, COMMANDER_LEGENDS));
    assert!(!partners([TOLABOW, GRIZZLEGOM], mbc));
    assert!(!partners([WHTZ, MAULAR], mbc));
}

#[test]
fn a_rulebreaker_ability_lets_no_companion_in() {
    // It functions only before the game begins: whether a card may be brought into the game
    // from outside it still depends on the commander's color identity alone (CR 903.11a). With
    // "Cat cards of any color identity", Kaheera, the Orphanguard (green and white) may be in a
    // white deck, but can't be brought in as its companion.
    cr!("903.5e", "903.11a", "113.6n");
    for (cost, allowed) in [("{G}{W}", true), ("{W}", false)] {
        let text = "A deck with this commander can have Cat cards of any color identity.";
        let c = commander("Test Rulebreaker", cost, text);
        let kaheera = "Kaheera, the Orphanguard";
        assert_eq!(problems(&c, &[kaheera], "Plains"), []);
        let mut t = TestGame::with_config(2, GameConfig::commander_game());
        let id = t.place_def(P0, c, Zone::Command);
        t.g.objects[id.0 as usize].is_commander = true;
        let companion = t.g.add_to_sideboard(P0, vec![card(kaheera)])[0];
        assert_eq!(
            may_bring_in(&t.g, companion, Zone::Hand(P0)),
            allowed,
            "{cost}"
        );
    }
}

#[test]
fn no_maximum_deck_size() {
    // Whtz (white-blue): "Rulebreaker — A deck with this commander has no maximum deck size."
    cr!("903.5e", "903.5a", "903.5b", "903.5c", "903.5d", "903.12d");
    let whtz = supported(WHTZ);
    let size = |n: usize, brawl: bool| {
        let mut d = vec![whtz.clone()];
        d.resize(n, card("Island"));
        check_commander(&d, &whtz, &[], brawl)
    };
    for n in [100, 101, 200, 1000] {
        assert_eq!(size(n, false), [], "{n} cards");
    }
    // The minimum is still 100, and 60 in Brawl.
    let too_few = |have, min| [DeckProblem::TooFewCards { have, min }];
    assert_eq!(size(99, false), too_few(99, 100));
    assert_eq!(size(59, true), too_few(59, 60));
    assert_eq!(size(61, true), []);
    // So are the other rules, whatever the size.
    let mut d = vec![whtz.clone()];
    d.extend(["Opt", "Opt", "Lightning Bolt", "Mountain"].map(card));
    d.resize(250, card("Plains"));
    let p = check_commander(&d, &whtz, &[], false);
    // (The Mountain is named for two rules: the data gives it a red color identity, and it could
    // produce red mana.)
    assert_eq!(p.len(), 4, "{p:?}");
    assert!(has(
        &p,
        |p| matches!(p, DeckProblem::TooManyCopies { name, have: 2, max: 1 } if name == "Opt")
    ));
    assert!(outside_identity(&p, "Lightning Bolt"));
    assert!(p.contains(&DeckProblem::ManaOutsideColorIdentity {
        name: "Mountain".into()
    }));
    // As one of two commanders, whichever is named first.
    let isamaru = card("Isamaru, Hound of Konda");
    for pair in [
        [isamaru.clone(), whtz.clone()],
        [whtz.clone(), isamaru.clone()],
    ] {
        let mut d = pair.to_vec();
        d.resize(150, card("Plains"));
        let p = check_commander_deck(&d, &pair, &[], false);
        assert!(
            !has(&p, |p| matches!(p, DeckProblem::TooManyCards { .. })),
            "{p:?}"
        );
    }
}

#[test]
fn cards_of_any_color_identity_with_a_basic_land_type() {
    // Dryad Arbor (a green Forest) with "Dryad cards of any color identity": its color identity
    // doesn't keep it out of a white deck, but the green mana it could produce does (CR 903.5d),
    // which the ability doesn't mention.
    cr!("903.5e", "903.5d");
    interp!("rulebreaker-cards-of-any-color-identity-with-basic-land-types");
    let can = |cost: &str, what: &str| {
        let text = format!("A deck with this commander can have {what}.");
        commander("Test Rulebreaker", cost, &text)
    };
    let mana = |name: &str| DeckProblem::ManaOutsideColorIdentity { name: name.into() };
    let dryads = can("{W}", "Dryad cards of any color identity");
    let p = problems(&dryads, &["Dryad Arbor", "Wood Elves"], "Plains");
    assert_eq!(p.len(), 2, "{p:?}");
    assert!(p.contains(&mana("Dryad Arbor")));
    assert!(outside_identity(&p, "Wood Elves"));
    // A card of the kind without a basic land type is fine, and so is Dryad Arbor if the
    // commander's color identity has the mana's color.
    assert_eq!(problems(&dryads, &["Dryad Militant"], "Plains"), []);
    let green = can("{G}", "Dryad cards of any color identity");
    assert_eq!(problems(&green, &["Dryad Arbor"], "Forest"), []);
    // "Any ... cards", without a word on color identity, lifts both rules: that's why the
    // cards say "and any basic land cards" of cards that have no color in their identity.
    let any = can("{W}", "any Dryad cards");
    assert_eq!(problems(&any, &["Dryad Arbor"], "Plains"), []);
    let basics = can(
        "{W}",
        "Dryad cards of any color identity and any basic land cards",
    );
    assert_eq!(problems(&basics, &["Forest"], "Plains"), []);
    assert_eq!(
        problems(&basics, &["Dryad Arbor"], "Plains"),
        [mana("Dryad Arbor")]
    );
}

#[test]
fn other_kinds_of_cards() {
    cr!("903.5e", "202.3d", "709.4b", "709.4c");
    let can = |what: &str| {
        commander(
            "Test Rulebreaker",
            "{W}",
            &format!("A deck with this commander can have {what}."),
        )
    };
    // A split card's mana value is of both halves (Fire // Ice: {1}{R} and {1}{U}).
    let cards = ["Fire // Ice", "Lightning Bolt", "Shivan Dragon"];
    let four = can("instant cards with mana value 4 of any color identity");
    assert_eq!(kept_out(&four, &cards, "Plains"), cards[1..]);
    let low = can("instant and creature cards with mana value 3 or less of any color identity");
    assert_eq!(
        kept_out(&low, &cards, "Plains"),
        ["Fire // Ice", "Shivan Dragon"]
    );
    let non = can("noncreature artifact cards of any color identity");
    let cards = ["Executioner's Capsule", "Baleful Strix"];
    assert_eq!(kept_out(&non, &cards, "Plains"), ["Baleful Strix"]);
    let snow = can("any snow land and Equipment cards");
    let cards = [
        "Snow-Covered Island",
        "Volatile Fjord",
        "Embercleave",
        "Island",
    ];
    assert_eq!(kept_out(&snow, &cards, "Plains"), ["Island"]);
}

#[test]
fn the_words_come_back_from_the_compiled_form() {
    // (The round trip of the abilities: what they change is all in the compiled form.)
    cr!("903.5e");
    for name in [MAULAR, GRIZZLEGOM, TOLABOW, WHTZ] {
        let r = check_card(&supported(name));
        assert!(r.pass, "{r:?}");
    }
    for text in [
        "A deck with this commander can have Angel, artifact creature, and Aura cards with mana value 3 of any color identity.",
        "A deck with this commander can have noncreature artifact cards with mana value 2 or less of any color identity and any snow land cards.",
        "If ~ is your commander, the color identity of enchantment cards in your deck can include two colors of your choice not in your commander's color identity.",
        "If ~ is your commander, your deck has no maximum deck size.",
        "If ~ is your commander, your deck can have Angel cards of any color identity and any basic land cards.",
        "If ~ is your commander, your deck can have any land cards.",
    ] {
        let r = check_card(&commander("Test Rulebreaker", "{W}", &text.replace('~', "Test Rulebreaker")));
        assert!(r.pass, "{r:?}");
    }
    // A form that changes something else doesn't pass for the card's words.
    let kinds = |of: &[(&str, Option<(Cmp, u32)>)]| -> Vec<CardKind> {
        let kind = |(words, mana_value): &(&str, _)| CardKind::parse(words, *mana_value).unwrap();
        of.iter().map(kind).collect()
    };
    let basics = || DeckRule::Any(kinds(&[("basic land", None)]));
    let spells = [("instant", None), ("sorcery", None)];
    let big = |cmp| [("creature", Some((cmp, 7)))];
    for (name, rules) in [
        (
            TOLABOW,
            vec![
                DeckRule::ChosenColors {
                    colors: 2,
                    of: kinds(&spells),
                },
                basics(),
            ],
        ),
        (
            TOLABOW,
            vec![
                DeckRule::ChosenColors {
                    colors: 1,
                    of: kinds(&[spells[0], ("sorcery", Some((Cmp::Le, 3)))]),
                },
                basics(),
            ],
        ),
        (
            TOLABOW,
            vec![DeckRule::AnyColorIdentity(kinds(&spells)), basics()],
        ),
        (MAULAR, vec![DeckRule::Any(kinds(&big(Cmp::Ge))), basics()]),
        (
            MAULAR,
            vec![DeckRule::AnyColorIdentity(kinds(&big(Cmp::Le))), basics()],
        ),
        (
            GRIZZLEGOM,
            vec![DeckRule::AnyColorIdentity(kinds(&[("land", None)]))],
        ),
        (WHTZ, vec![DeckRule::Any(kinds(&[("land", None)]))]),
    ] {
        let mut def = (*supported(name)).clone();
        let ability = &mut def.faces[0].chars.abilities[0];
        let kind = AbilityKind::Static(deck_rules_ability(&rules).unwrap());
        *ability = AbilityDef::new(kind, ability.text.clone());
        assert!(!check_card(&def).pass, "{name}: {rules:?}");
    }
}
