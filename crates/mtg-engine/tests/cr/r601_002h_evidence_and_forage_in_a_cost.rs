//! CR 118.3, 601.2h, 701.59a, 701.61a: collecting evidence and foraging take cards from the
//! graveyard (or a Food) for a cost, and none of them pays for another part of it, for its
//! mana or for delve. Of additional costs one of which must be paid, only those the total
//! cost can be paid with can be chosen. (Found in the review of item leftovers-dec23-1.)

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Action, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::evidence_forage::ALT_COST_METHOD;
use mtg_engine::object::{CastMethod, ObjKind, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const ESCAPE: CastMethod = CastMethod::Keyword(KeywordKind::Escape);

/// P0's main phase, `cards` in P0's graveyard.
fn graveyard(cards: &[&str]) -> (TestGame, Vec<ObjectId>) {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let cards = cards.iter().map(|c| t.graveyard(P0, c)).collect();
    (t, cards)
}

/// The names of the cards in exile, in alphabetical order.
fn exiled(t: &TestGame) -> Vec<String> {
    let name = |c: &ObjectId| t.g.obj(*c).name().to_string();
    let mut v: Vec<String> = t.g.exile.iter().map(name).collect();
    v.sort();
    v
}

/// Whether P0 was asked about the optional additional cost `name`.
fn asked_to_pay(t: &TestGame, name: &str) -> bool {
    let is = |d: &Decision| matches!(d, Decision::OptionalCost { name: n, .. } if n == name);
    t.asked().iter().any(|(_, d)| is(d))
}

/// Whether the ability of `source` that costs mana and something else is among P0's legal
/// actions, and its index among the activated abilities.
fn offered(t: &mut TestGame, source: ObjectId) -> (bool, usize) {
    t.g.recompute();
    t.g.turn.priority = Some(P0);
    let abilities = t.g.obj(source).chars.abilities.clone();
    let costs = |a: &AbilityKind| match a {
        AbilityKind::Activated(act) => Some(act.cost.mana.is_some() && !act.cost.parts.is_empty()),
        _ => None,
    };
    let activated = abilities.iter().filter(|a| costs(&a.kind).is_some());
    let (i, a) = activated
        .enumerate()
        .find(|(_, a)| costs(&a.kind) == Some(true))
        .unwrap();
    let action = Action::Activate {
        source,
        ability: a.uid,
    };
    (t.g.legal_actions(P0).contains(&action), i)
}

/// Feed the Cycle ({1}{B}, "As an additional cost to cast this spell, forage or pay {B}.")
/// escaping with Underworld Breach, "exile three other cards from your graveyard": six other
/// cards pay for foraging too, five don't, but {B} or a Food does.
#[test]
fn foraging_and_escaping_dont_exile_the_same_card() {
    cr!("118.3", "601.2b", "601.2h", "701.61a", "702.138a");
    ruling!(
        "Feed the Cycle",
        "If you don't have enough cards in your graveyard or a Food on the battlefield, you can't choose to forage."
    );
    supported("Feed the Cycle");
    for (others, swamps, food, castable, cards) in [
        (5, 2, false, false, 0),
        (6, 2, false, true, 6),
        (5, 3, false, true, 3),
        (5, 2, true, true, 3),
        (2, 3, true, false, 0),
    ] {
        let what = format!("{others} others, {swamps} Swamps, a Food: {food}");
        let (mut t, _) = graveyard(&vec!["Island"; others]);
        t.battlefield(P0, "Underworld Breach");
        let target = t.battlefield(P1, "Grizzly Bears");
        let lands = t.lands(P0, "Swamp", swamps);
        let food = food.then(|| t.battlefield(P0, "Gingerbrute"));
        let feed = t.graveyard(P0, "Feed the Cycle");
        assert_eq!(can_cast(&mut t, P0, feed, ESCAPE), castable, "{what}");
        let r = t.cast(P0, feed).method(ESCAPE).target(target).try_go();
        assert_eq!(r.is_ok(), castable, "{what}");
        assert_eq!(t.g.exile.len(), cards, "{what}");
        let tapped = lands.iter().filter(|l| is_tapped(&t, **l)).count();
        assert_eq!(tapped, if castable { swamps } else { 0 }, "{what}");
        if let Some(f) = food {
            assert_eq!(t.on_battlefield(f), !castable, "{what}");
        }
    }
}

/// Extract a Confession ("As an additional cost to cast this spell, you may collect evidence
/// 6.") escaping: the cards exiled for the escape cost are three that leave evidence, and
/// where none do collecting it isn't offered.
#[test]
fn the_escape_cost_leaves_the_evidence() {
    cr!("118.3", "601.2b", "601.2h", "701.59a", "701.59b", "702.138a");
    ruling!(
        "Extract a Confession",
        "If you can't exile enough cards to meet or exceed the required mana value, you can't choose to collect evidence at all."
    );
    supported("Extract a Confession");
    let all = ["Hill Giant", "Grizzly Bears", "Forest", "Forest", "Forest"];
    for (others, offered) in [(&all[..], true), (&all[..4], false), (&all[1..], false)] {
        let (mut t, cards) = graveyard(others);
        t.battlefield(P0, "Underworld Breach");
        t.lands(P0, "Swamp", 2);
        let spell = t.graveyard(P0, "Extract a Confession");
        assert!(can_cast(&mut t, P0, spell, ESCAPE));
        // P0 would exile the first three cards, Hill Giant among them, to escape.
        choose_objects(&mut t, P0, &cards[..3]);
        t.cast(P0, spell).method(ESCAPE).kicked(true).go();
        assert_eq!(asked_to_pay(&t, "collect evidence"), offered);
        assert_eq!(t.g.exile.len(), if offered { 5 } else { 3 });
    }
}

/// Conspiracy Unraveler ("You may collect evidence 10 rather than pay the mana cost for
/// spells you cast.") and Crimestopper Sprite ("... you may collect evidence 6."): the two
/// collections are of different cards.
#[test]
fn two_collections_of_evidence_are_of_different_cards() {
    cr!("118.3", "118.9d", "601.2b", "601.2h", "701.59a");
    supported("Crimestopper Sprite");
    for (cards, both) in [
        // Mana values 6, 6 and 4: 6 + 4 and 6, not 6 + 6 and 4.
        (["Duplicant", "Craw Wurm", "Hill Giant"].as_slice(), true),
        (&["Craw Wurm", "Hill Giant", "Grizzly Bears"], false),
        // 8 and 8, or 16: as much as both take, but it can't be shared out.
        (&["Avatar of Woe", "Avatar of Woe"], false),
        (&["Draco"], false),
        // 11 and 6.
        (&["Darksteel Colossus", "Craw Wurm"], true),
    ] {
        let (mut t, _) = graveyard(cards);
        t.battlefield(P0, "Conspiracy Unraveler");
        let sprite = t.hand(P0, "Crimestopper Sprite");
        let method = CastMethod::Alternative(ALT_COST_METHOD);
        assert!(can_cast(&mut t, P0, sprite, method.clone()), "{cards:?}");
        t.cast(P0, sprite).method(method).kicked(true).go();
        assert_eq!(asked_to_pay(&t, "collect evidence"), both, "{cards:?}");
        if both {
            assert_eq!(exiled(&t).len(), cards.len(), "{cards:?}");
        }
    }
}

/// Camellia, the Seedmiser ("{2}, Forage: ...") with a Treasure and Lotus Petal to pay the {2} and
/// two cards in the graveyard: the third to forage with is the Petal. The Treasure isn't a card
/// and can't leave the graveyard, so with a Mountain rather than the Petal there are only two.
#[test]
fn a_token_sacrificed_for_mana_isnt_a_card_to_forage_with() {
    cr!("108.2b", "111.8", "601.2g", "602.2b", "701.61a");
    supported("Camellia, the Seedmiser");
    for (source, payable) in [("Mountain", false), ("Lotus Petal", true)] {
        let (mut t, _) = graveyard(&["Forest"]);
        t.lands(P0, "Mountain", 1);
        let strike = t.hand(P0, "Strike It Rich");
        t.cast(P0, strike).go();
        t.resolve();
        let treasure = t.named_on_battlefield("Treasure Token")[0];
        t.battlefield(P0, source);
        let camellia = t.battlefield(P0, "Camellia, the Seedmiser");
        let (listed, i) = offered(&mut t, camellia);
        assert_eq!(listed, payable, "{source}");
        let r = t.activate(P0, camellia, i, &[]);
        assert_eq!(r.is_ok(), payable, "{source}");
        assert_eq!(t.on_battlefield(treasure), !payable, "{source}");
        if payable {
            assert_eq!(exiled(&t), ["Forest", "Lotus Petal", "Strike It Rich"]);
            let candidates = t.offered().iter().find_map(|(_, d)| match d {
                Decision::ChooseEntities { candidates, .. } => Some(candidates.len()),
                _ => None,
            });
            assert_eq!(candidates, Some(3));
        }
    }
}

/// Nor is a token evidence, whatever its mana value: one that's a copy of Scaled Wurm, of mana
/// value 8, sacrificed to Ashnod's Altar as Extract a Confession ("... you may collect evidence
/// 6.") is cast.
#[test]
fn a_token_sacrificed_for_mana_isnt_evidence() {
    cr!("108.2b", "111.8", "601.2g", "701.59a");
    supported("Extract a Confession");
    let (mut t, _) = graveyard(&["Hill Giant", "Grizzly Bears"]);
    t.lands(P0, "Swamp", 1);
    t.battlefield(P0, "Ashnod's Altar");
    let token = t.battlefield(P0, "Scaled Wurm");
    t.g.objects[token.0 as usize].kind = ObjKind::Token;
    let spell = t.hand(P0, "Extract a Confession");
    t.cast(P0, spell).kicked(true).go();
    assert!(asked_to_pay(&t, "collect evidence"));
    assert!(!t.on_battlefield(token));
    assert_eq!(exiled(&t), ["Grizzly Bears", "Hill Giant"]);
}

/// Hedge Whisperer ("{3}{G}, {T}, Collect evidence 4: ...") with three lands and Molt Tender
/// ("{T}, Exile a card from your graveyard: Add one mana of any color."): the card exiled for
/// mana isn't the evidence.
#[test]
fn a_mana_ability_doesnt_exile_the_evidence() {
    cr!("118.3", "601.2g", "602.2b", "701.59a", "701.59b");
    interp!("default-cost-helpers");
    supported("Hedge Whisperer");
    for (cards, payable) in [
        (["Hill Giant", "Forest"].as_slice(), true),
        (&["Forest", "Hill Giant"], true),
        (&["Hill Giant"], false),
        (&["Grizzly Bears", "Grizzly Bears"], false),
        (&["Grizzly Bears", "Grizzly Bears", "Grizzly Bears"], true),
    ] {
        let (mut t, _) = graveyard(cards);
        let lands = t.lands(P0, "Forest", 3);
        t.battlefield(P0, "Molt Tender");
        let whisperer = t.battlefield(P0, "Hedge Whisperer");
        let (listed, i) = offered(&mut t, whisperer);
        assert_eq!(listed, payable, "{cards:?}");
        let r = t.activate(P0, whisperer, i, &[lands[0].into()]);
        assert_eq!(r.is_ok(), payable, "{cards:?}");
        let left = if payable { 0 } else { cards.len() };
        assert_eq!(t.graveyard_size(P0), left, "{cards:?}");
    }
}

/// Crimestopper Sprite ({2}{U}) with Teval, Arbiter of Virtue ("Spells you cast have delve.")
/// and one Island: Craw Wurm, of mana value 6, is left as the evidence and two of the six
/// Llanowar Elves pay for {2}, wherever in the graveyard the Wurm is.
#[test]
fn delve_leaves_the_evidence() {
    cr!("118.3", "601.2b", "601.2h", "701.59a", "701.59b", "702.66a");
    interp!("default-cost-helpers");
    supported("Teval, Arbiter of Virtue");
    for place in [0, 3, 6] {
        let mut cards = vec!["Llanowar Elves"; 6];
        cards.insert(place, "Craw Wurm");
        let (mut t, _) = graveyard(&cards);
        t.battlefield(P0, "Teval, Arbiter of Virtue");
        t.lands(P0, "Island", 1);
        let sprite = t.hand(P0, "Crimestopper Sprite");
        assert!(can_cast(&mut t, P0, sprite, CastMethod::Normal));
        t.cast(P0, sprite).kicked(true).go();
        assert!(asked_to_pay(&t, "collect evidence"), "{place}");
        let taken = ["Craw Wurm", "Llanowar Elves", "Llanowar Elves"];
        assert_eq!(exiled(&t), taken, "{place}");
    }
}

/// Camellia, the Seedmiser ("{2}, Forage: ...") with Krark-Clan Ironworks ("Sacrifice an
/// artifact: Add {C}{C}."): the only Food isn't sacrificed for the mana.
#[test]
fn the_only_food_is_kept_to_forage_with() {
    cr!("118.3", "601.2g", "602.2b", "701.61a");
    ruling!(
        "Camellia, the Seedmiser",
        "You can't sacrifice a Food to pay multiple costs."
    );
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    supported("Camellia, the Seedmiser");
    for (cards, foods, ornithopter, payable) in [
        (0, 1, true, true),
        (2, 1, true, true),
        (0, 2, false, true),
        // The Food for mana, and three cards.
        (3, 1, false, true),
        // The Ironworks can be sacrificed for its own mana.
        (0, 1, false, true),
        // The Ornithopter sacrificed for mana is the third card (601.2g, then 601.2h).
        (2, 0, true, true),
        (0, 0, true, false),
        (1, 0, false, false),
    ] {
        let what = format!("{cards} cards, {foods} Foods, Ornithopter: {ornithopter}");
        let (mut t, _) = graveyard(&vec!["Forest"; cards]);
        for _ in 0..foods {
            t.battlefield(P0, "Gingerbrute");
        }
        if ornithopter {
            t.battlefield(P0, "Ornithopter");
        }
        t.battlefield(P0, "Krark-Clan Ironworks");
        let camellia = t.battlefield(P0, "Camellia, the Seedmiser");
        let (listed, i) = offered(&mut t, camellia);
        assert_eq!(listed, payable, "{what}");
        let r = t.activate(P0, camellia, i, &[]);
        assert_eq!(r.is_ok(), payable, "{what}");
    }
    // The Ornithopter and the Ironworks as the second and the third card: legal, but the engine
    // plans only one permanent sacrificed to another's mana ability for a cost (register
    // `default-cost-helpers`), so the player makes the mana first.
    let (mut t, _) = graveyard(&["Forest"]);
    let ornithopter = t.battlefield(P0, "Ornithopter");
    let ironworks = t.battlefield(P0, "Krark-Clan Ironworks");
    let camellia = t.battlefield(P0, "Camellia, the Seedmiser");
    for artifact in [ornithopter, ironworks] {
        t.answer_choose(P0, &[Entity::Object(artifact)]);
        t.activate(P0, ironworks, 0, &[]).unwrap();
    }
    assert_eq!(t.g.player(P0).mana_pool.total(), 4);
    let (listed, i) = offered(&mut t, camellia);
    assert!(listed);
    t.activate(P0, camellia, i, &[]).unwrap();
    assert_eq!(exiled(&t).len(), 3);
}

/// The parts of one cost take the cards of the graveyard between them, whatever its player
/// would choose for the first: a creature card, three to forage, and evidence.
#[test]
fn a_part_leaves_enough_for_foraging_and_evidence() {
    cr!("118.3", "601.2h", "602.2b", "701.59a", "701.61a");
    let text = "{1}, Exile a creature card from your graveyard, Forage, Collect evidence 4: \
                You gain 1 life.";
    for (cards, payable) in [
        (
            ["Hill Giant", "Grizzly Bears", "Forest", "Forest", "Forest"].as_slice(),
            true,
        ),
        (
            &["Hill Giant", "Forest", "Forest", "Forest", "Forest"],
            false,
        ),
        (&["Hill Giant", "Grizzly Bears", "Forest", "Forest"], false),
        // Evidence of one card or two: then only two cards are left to forage with.
        (
            &[
                "Grizzly Bears",
                "Grizzly Bears",
                "Grizzly Bears",
                "Forest",
                "Forest",
            ],
            false,
        ),
        (
            &[
                "Grizzly Bears",
                "Grizzly Bears",
                "Hill Giant",
                "Forest",
                "Forest",
            ],
            true,
        ),
    ] {
        let (mut t, ids) = graveyard(cards);
        t.lands(P0, "Forest", 1);
        let def = card_from_text("Test Den", "{1}", "Enchantment", None, text);
        let den = t.custom(P0, def, Zone::Battlefield);
        let (listed, i) = offered(&mut t, den);
        assert_eq!(listed, payable, "{cards:?}");
        choose_objects(&mut t, P0, &ids[..1]);
        choose_objects(&mut t, P0, &ids[1..]);
        let r = t.activate(P0, den, i, &[]);
        assert_eq!(r.is_ok(), payable, "{cards:?}");
        assert_eq!(t.g.exile.len(), if payable { 5 } else { 0 }, "{cards:?}");
    }
}

/// Bitter Triumph ("As an additional cost to cast this spell, discard a card or pay 3 life.")
/// escaping: with two other cards in the graveyard the card discarded must be the third, so
/// P0 can't choose to pay the life.
#[test]
fn only_an_additional_cost_that_leaves_the_total_payable_can_be_chosen() {
    cr!("118.3", "601.2b", "601.2h", "702.138a");
    supported("Bitter Triumph");
    for (others, choices) in [(2, 1), (3, 2)] {
        let (mut t, _) = graveyard(&vec!["Island"; others]);
        t.battlefield(P0, "Underworld Breach");
        t.lands(P0, "Swamp", 2);
        let target = t.battlefield(P1, "Grizzly Bears");
        let forest = t.hand(P0, "Forest");
        let triumph = t.graveyard(P0, "Bitter Triumph");
        assert!(can_cast(&mut t, P0, triumph, ESCAPE));
        let life = t.life(P0);
        // P0 would pay the life.
        t.answer(
            P0,
            DecisionKind::Option,
            mtg_engine::decision::Answer::Index(1),
        );
        t.cast(P0, triumph).method(ESCAPE).target(target).go();
        let to_choose = |d: &Decision| match d {
            Decision::ChooseOption { options, .. } => Some(options.len()),
            _ => None,
        };
        let asked = t.asked().iter().find_map(|(_, d)| to_choose(d));
        assert_eq!(asked.unwrap_or(1), choices);
        assert_eq!(t.in_hand(P0, "Forest"), choices == 2);
        assert_eq!(t.life(P0), life - if choices == 2 { 3 } else { 0 });
        assert!(choices == 2 || t.zone(t.g.current(forest)) == Zone::Exile);
    }
}
