//! Situations of RulesGuru's questions (docs/rulesguru/README.md, batch rg-13), in our own
//! words: face-down permanents, split cards, double-faced cards and meld
//! cards (CR 708, 709, 712, 713).

use crate::r_p022_common::choose_color;
use crate::r_s01_common::tokens;
use crate::r_s02_common::can_cast;
use crate::r_s06_common::{attach_new, attached_to};
use crate::r_s07_common::cast_methods;
use crate::r_s11_common::manifest_card;
use crate::r_s17_common::{enter_transformed, name_of, transform};
use crate::r_s24_common::choose_creature_type;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg08_common::fight;
use crate::rulesguru_rg12a_common::choices;
use mtg_engine::ability::{Effect, Modification, PlayerRef, Sel, Value};
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, FaceState, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::Color;
use mtg_engine::*;

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// Chittering Host, melded at the beginning of P0's combat from its two cards.
fn chittering_host(t: &mut TestGame) -> ObjectId {
    t.battlefield(P0, "Graf Rats");
    t.battlefield(P0, "Midnight Scavengers");
    t.advance_to(P0, Step::BeginningOfCombat);
    t.resolve_all();
    t.named_on_battlefield("Chittering Host")[0]
}

#[test]
fn flickerform_returns_both_cards_of_a_melded_permanent_and_enchants_one() {
    cr!("713.8c", "303.4d");
    ruling!(
        "Flickerform",
        "The card that was enchanted comes back onto the battlefield first"
    );
    rulesguru!(12);
    for which in ["Graf Rats", "Midnight Scavengers"] {
        let mut t = game(&["Graf Rats", "Midnight Scavengers", "Flickerform"]);
        let host = chittering_host(&mut t);
        t.graveyard(P0, "Grizzly Bears");
        t.set_step(P0, Step::PostcombatMain);
        let aura = cast_out(&mut t, P0, "Flickerform", "WC", &[o(host)]);
        add_mana(&mut t, P0, "WWCC");
        t.activate(P0, aura, 0, &[]).expect("flicker");
        t.resolve_all();
        assert!(t.in_exile("Graf Rats") && t.in_exile("Midnight Scavengers"));
        assert!(t.in_exile("Flickerform"));
        let card = t.g.find_in_zone(Zone::Exile, which)[0];
        t.advance_to(P0, Step::End);
        let from = t.asked().len();
        t.answer_choose_moved(P0, &[o(card)]);
        t.resolve();
        // Both cards are back, and the Aura's controller chose which one it enchants.
        let rats = t.named_on_battlefield("Graf Rats");
        let scavengers = t.named_on_battlefield("Midnight Scavengers");
        assert_eq!((rats.len(), scavengers.len()), (1, 1));
        let offered = choices(&t, P0, from);
        let two = |c: &Vec<Entity>| {
            c.len() == 2 && c.contains(&o(rats[0])) && c.contains(&o(scavengers[0]))
        };
        assert!(offered.iter().any(two), "{offered:?}");
        let aura = t.named_on_battlefield("Flickerform")[0];
        assert_eq!(attached_to(&t, aura), Some(o(t.g.current(card))));
        // Midnight Scavengers' own ability triggered as it entered.
        assert_eq!(waiting(&t), 1);
    }
}

#[test]
fn ratchet_bomb_without_counters_destroys_only_the_token_that_copies_nothing() {
    cr!("202.3a", "202.3b", "111.4", "707.8a", "111.3");
    interp!("token-copy-with-its-back-face-up-has-its-front-faces-mana-value");
    rulesguru!(79);
    let mut t = game(&[
        "Headwater Sentries",
        "Stolen Identity",
        "Supply // Demand",
        "Gatstaf Arsonists // Gatstaf Ravagers",
        "Saheeli's Artistry",
        "Ratchet Bomb",
    ]);
    let sentries = t.battlefield(P0, "Headwater Sentries");
    let ravagers = enter_transformed(&mut t, P0, "Gatstaf Arsonists // Gatstaf Ravagers");
    cast_out(&mut t, P0, "Stolen Identity", "UUCCCC", &[o(sentries)]);
    let artistry = t.hand(P0, "Saheeli's Artistry");
    add_mana(&mut t, P0, "UUCCCC");
    t.cast(P0, artistry).modes(&[1]).target(ravagers).go();
    t.resolve_all();
    saproling(&mut t, P0);
    assert_eq!(
        token_names(&t, P0),
        ["Gatstaf Ravagers", "Headwater Sentries", "Saproling"]
    );
    t.set_step(P1, Step::PrecombatMain);
    let bomb = cast_out(&mut t, P1, "Ratchet Bomb", "CC", &[]);
    t.activate(P1, bomb, 1, &[]).expect("sacrificed");
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Ratchet Bomb"));
    assert!(t.on_battlefield(sentries) && t.on_battlefield(ravagers));
    // The copy of Gatstaf Ravagers has a front face with a mana cost of its own.
    assert_eq!(
        token_names(&t, P0),
        ["Gatstaf Ravagers", "Headwater Sentries"]
    );
    for token in tokens(&t, P0) {
        let mv = if name_of(&t, token) == "Headwater Sentries" {
            4
        } else {
            5
        };
        assert_eq!(t.g.mana_value_of(token), mv);
    }
}

#[test]
fn prepare_can_be_cast_past_an_iona_naming_the_other_halfs_color() {
    cr!("709.3a", "709.3b", "601.3");
    rulesguru!(158);
    for (color, castable) in [(Color::Green, true), (Color::White, false)] {
        let mut t = game(&["Iona, Shield of Emeria", "Prepare // Fight"]);
        choose_color(&mut t, P1, color);
        t.enter(P1, "Iona, Shield of Emeria");
        let card = t.hand(P0, "Prepare // Fight");
        assert_eq!(colors(&mut t, card), "WG");
        add_mana(&mut t, P0, "WC");
        let methods = cast_methods(&mut t, P0, card);
        assert_eq!(!methods.is_empty(), castable, "{color:?}: {methods:?}");
        if castable {
            let bears = t.battlefield(P0, "Grizzly Bears");
            assert!(can_cast(&mut t, P0, card, methods[0].clone()));
            t.cast(P0, card)
                .method(methods[0].clone())
                .target(bears)
                .go();
            t.resolve_all();
            assert_eq!(t.pt(bears), (4, 4));
        }
    }
}

#[test]
fn moonmist_transforms_neither_a_face_down_human_nor_a_single_faced_one() {
    cr!("701.27a", "701.27d", "712.12a");
    ruling!(
        "Threats Around Every Corner",
        "If a double-faced card is manifested, it will be put onto the battlefield face down. While face down, it can't transform."
    );
    rulesguru!(629);
    let mut t = game(&[
        "Catapult Fodder",
        "Threats Around Every Corner",
        "Moonmist",
        "Imagecrafter",
    ]);
    let crafter = t.battlefield(P0, "Imagecrafter");
    let fodder = t.library_top(P0, "Catapult Fodder");
    t.answer_choose(P0, &[o(fodder)]);
    cast_out(&mut t, P0, "Threats Around Every Corner", "GCCC", &[]);
    let fodder = t.g.current(fodder);
    assert!(t.on_battlefield(fodder) && t.obj(fodder).face_down);
    let moonmist = t.hand(P1, "Moonmist");
    cast_for(&mut t, P1, moonmist, "GC", &[]);
    choose_creature_type(&mut t, P0, "Human");
    t.activate(P0, crafter, 0, &[o(fodder)]).expect("Human");
    t.resolve();
    assert_eq!(types(&mut t, fodder), "Creature — Human");
    t.resolve_all();
    assert!(t.obj(fodder).face_down);
    assert_eq!(name_of(&t, fodder), "");
    assert_eq!(t.pt(fodder), (2, 2));
    assert_eq!(t.obj(fodder).face, FaceState::Front);
    assert_eq!(name_of(&t, crafter), "Imagecrafter");
}

#[test]
fn a_permanents_own_ability_about_its_dying_does_nothing_while_its_face_down() {
    cr!("614.4", "708.2", "708.9", "704.5g");
    interp!("own-ability-about-a-move-applies-only-if-the-permanent-has-it");
    rulesguru!(686, 1013);
    // "If Legacy Weapon would be put into a graveyard from anywhere, ... shuffle it into its
    // owner's library instead." "If a permanent would be put into a graveyard, exile it
    // instead."
    for (card, blocker) in [
        ("Legacy Weapon", "Alpha Myr"),
        ("Samurai of the Pale Curtain", "Glass Golem"),
    ] {
        let mut t = game(&[card, blocker]);
        let attacker = manifest_card(&mut t, P0, card);
        t.g.objects[attacker.0 as usize].summoning_sick = false;
        let golem = t.battlefield(P1, blocker);
        let library = t.library_size(P0);
        let blocks = [(golem, attacker)];
        fight(&mut t, &[(attacker, Entity::Player(P1))], P1, &blocks);
        t.resolve_all();
        // Each of the two dealt the other lethal damage.
        assert!(t.in_graveyard(P0, card), "{card}");
        assert!(t.in_graveyard(P1, blocker), "{card}");
        assert_eq!(t.library_size(P0), library);
        // Face up it would have applied.
        let face_up = t.battlefield(P0, card);
        t.g.destroy(face_up, None);
        t.resolve_all();
        assert_eq!(count_in(&t, Zone::Graveyard(P0), card), 1, "{card}");
    }
}

#[test]
fn torrential_gearhulk_casts_either_half_of_leave_and_chance() {
    cr!("709.3a", "709.4c", "702.127a", "608.2g");
    ruling!(
        "Leave // Chance",
        "If another effect allows you to cast a split card with aftermath from a graveyard, you may cast either half. If you cast the half that has aftermath, you'll exile the card if it would leave the stack."
    );
    rulesguru!(1232);
    for half in [0, 1] {
        let mut t = game(&["Leave // Chance", "Torrential Gearhulk"]);
        let card = t.graveyard(P0, "Leave // Chance");
        let bears = t.battlefield(P0, "Grizzly Bears");
        let shock = t.hand(P0, "Shock");
        t.answer_targets(P0, &[o(card)]);
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Option, Answer::Index(half));
        if half == 0 {
            t.answer_targets(P0, &[o(bears)]);
        } else {
            t.answer_choose(P0, &[o(shock)]);
        }
        let asked = t.asked().len();
        t.enter(P0, "Torrential Gearhulk");
        t.resolve_all();
        let offered = t.asked()[asked..].iter().find_map(|(_, d)| match d {
            Decision::ChooseOption { options, .. } => Some(options.clone()),
            _ => None,
        });
        assert_eq!(offered.expect("a choice"), ["Cast Leave", "Cast Chance"]);
        assert_eq!(t.in_hand(P0, "Grizzly Bears"), half == 0);
        assert_eq!(t.in_graveyard(P0, "Shock"), half == 1);
        assert!(t.in_exile("Leave // Chance"));
    }
}

#[test]
fn blazing_shoal_exiling_a_split_card_has_both_halves_mana_value_as_x() {
    cr!("202.3d", "709.4b", "118.9", "107.3a");
    ruling!(
        "Reduce // Rubble",
        "While not on the stack, the characteristics of a split card are the combination of its two halves."
    );
    rulesguru!(1244);
    let mut t = game(&["Blazing Shoal", "Reduce // Rubble"]);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let shoal = t.hand(P0, "Blazing Shoal");
    t.hand(P0, "Reduce // Rubble");
    let methods = cast_methods(&mut t, P0, shoal);
    let free = methods
        .into_iter()
        .find(|m| matches!(m, CastMethod::Alternative(_)));
    let free = free.expect("the alternative cost");
    t.cast(P0, shoal).method(free).target(bears).go();
    assert!(t.in_exile("Reduce // Rubble"));
    t.resolve();
    assert_eq!(t.pt(bears), (2 + 6, 2));
}

#[test]
fn rayami_gets_nothing_from_an_exiled_withengar() {
    cr!("712.6a", "614.1a");
    rulesguru!(1645);
    let mut t = game(&["Rayami, First of the Fallen", "Elbrus, the Binding Blade"]);
    let rayami = t.battlefield(P0, "Rayami, First of the Fallen");
    let demon = enter_transformed(&mut t, P0, "Elbrus, the Binding Blade");
    assert!(has(&mut t, demon, KeywordKind::Flying) && has(&mut t, demon, KeywordKind::Trample));
    t.g.destroy(demon, None);
    t.resolve_all();
    let card = t.g.current(demon);
    assert_eq!(t.zone(card), Zone::Exile);
    assert_eq!(t.counters(card, "blood"), 1);
    assert_eq!(types(&mut t, card), "Artifact — Equipment");
    for k in [KeywordKind::Flying, KeywordKind::Trample] {
        assert!(!has(&mut t, rayami, k));
    }
    // A creature card that had them gives them.
    let angel = t.battlefield(P1, "Serra Angel");
    t.g.destroy(angel, None);
    t.resolve_all();
    assert!(has(&mut t, rayami, KeywordKind::Flying));
}

/// Mana values of the other copies of a transformed permanent: a Clone isn't double-faced and a
/// copy made without a mana cost has none on either face.
#[test]
fn only_a_double_faced_copy_with_a_mana_cost_has_its_front_faces_mana_value() {
    cr!("202.3a", "202.3b", "707.8", "707.8a", "707.9b");
    interp!("token-copy-with-its-back-face-up-has-its-front-faces-mana-value");
    let mut t = game(&["Gatstaf Arsonists // Gatstaf Ravagers", "Clone"]);
    let ravagers = enter_transformed(&mut t, P0, "Gatstaf Arsonists // Gatstaf Ravagers");
    assert_eq!(t.g.mana_value_of(ravagers), 5);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[o(ravagers)]);
    let clone = t.enter(P0, "Clone");
    assert_eq!(name_of(&t, clone), "Gatstaf Ravagers");
    assert_eq!(t.g.mana_value_of(clone), 0);
    for (mods, mv) in [(vec![], 5), (vec![Modification::NoManaCost], 0)] {
        let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
        ctx.targets = vec![vec![o(ravagers)]];
        let before = tokens(&t, P0);
        let copy = Effect::CreateTokenCopy {
            of: Sel::Target(0),
            count: Value::c(1),
            controller: PlayerRef::You,
            tapped: false,
            attacking: false,
            mods,
        };
        t.g.exec(&copy, &mut ctx);
        t.settle();
        let made = tokens(&t, P0);
        let token = *made.iter().find(|k| !before.contains(k)).expect("a token");
        assert_eq!(name_of(&t, token), "Gatstaf Ravagers");
        assert_eq!(t.g.mana_value_of(token), mv);
        transform(&mut t, token);
        assert_eq!(name_of(&t, token), "Gatstaf Arsonists");
        assert_eq!(t.g.mana_value_of(token), mv);
    }
}

#[test]
fn a_split_card_in_a_graveyard_has_one_mana_value_for_seasons_past() {
    cr!("202.3d", "709.4", "709.4b");
    rulesguru!(1724);
    // With a card of each mana value from 1 to 5, only the one with 5 competes.
    let others = [
        "Llanowar Elves",
        "Grizzly Bears",
        "Gray Ogre",
        "Hill Giant",
        "Serra Angel",
    ];
    let mut t = game(&["Seasons Past", "Integrity // Intervention"]);
    let split = t.graveyard(P0, "Integrity // Intervention");
    let mut chosen = vec![o(split)];
    chosen.extend(others.iter().map(|c| o(t.graveyard(P0, c))));
    let spell = t.hand(P0, "Seasons Past");
    cast_for(&mut t, P0, spell, "GGCCCC", &[]);
    t.answer_choose(P0, &chosen);
    t.resolve();
    assert_eq!(t.zone(split), Zone::Hand(P0));
    for card in &others[..4] {
        assert!(t.in_hand(P0, card), "{card}");
    }
    assert!(t.in_graveyard(P0, "Serra Angel"));
}

#[test]
fn sunforger_doesnt_find_a_split_card_with_too_great_a_total() {
    cr!("202.3d", "709.4b", "701.23a");
    ruling!(
        "Onward // Victory",
        "While not on the stack, the characteristics of a split card are the combination of its two halves."
    );
    rulesguru!(1881);
    // (Integrity // Intervention's 5 is too great too; Lightning Bolt is found and cast.)
    for (card, found) in [
        ("Onward // Victory", false),
        ("Integrity // Intervention", false),
        ("Lightning Bolt", true),
    ] {
        let mut t = game(&["Sunforger", card]);
        let bears = t.battlefield(P0, "Grizzly Bears");
        let forger = attach_new(&mut t, P0, "Sunforger", bears);
        let wanted = t.library_top(P0, card);
        add_mana(&mut t, P0, "RW");
        activate_containing_at(&mut t, P0, forger, "Search your library", &[]).expect("activated");
        t.clear_answers();
        t.answer_choose(P0, &[o(wanted)]);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.resolve_all();
        assert_eq!(t.life(P1), if found { 17 } else { 20 }, "{card}");
        assert_eq!(t.pt(bears), (2, 2), "{card}");
        assert_eq!(t.zone(wanted) == Zone::Library(P0), !found, "{card}");
    }
}

/// The choice is among those of the two cards the Aura can enchant (CR 303.4i): of Hanweir
/// Battlements, a land, and Hanweir Garrison, Flickerform enchants the Garrison unasked.
#[test]
fn flickerform_enchants_the_one_of_two_cards_it_can() {
    cr!("303.4d", "303.4i", "713.8c");
    let mut t = game(&["Hanweir Battlements", "Hanweir Garrison", "Flickerform"]);
    let battlements = t.battlefield(P0, "Hanweir Battlements");
    t.battlefield(P0, "Hanweir Garrison");
    add_mana(&mut t, P0, "RRCCC");
    activate_containing_at(&mut t, P0, battlements, "meld", &[]).expect("activated");
    t.resolve_all();
    t.clear_answers();
    let township = t.named_on_battlefield("Hanweir, the Writhing Township")[0];
    let aura = cast_out(&mut t, P0, "Flickerform", "WC", &[o(township)]);
    add_mana(&mut t, P0, "WWCC");
    t.activate(P0, aura, 0, &[]).expect("flicker");
    t.resolve_all();
    t.advance_to(P0, Step::End);
    let from = t.asked().len();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Hanweir Battlements").len(), 1);
    let garrison = t.named_on_battlefield("Hanweir Garrison")[0];
    let aura = t.named_on_battlefield("Flickerform")[0];
    assert_eq!(attached_to(&t, aura), Some(o(garrison)));
    assert_eq!(choices(&t, P0, from), [vec![o(garrison)]]);
}
