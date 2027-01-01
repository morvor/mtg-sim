//! Situations of RulesGuru's questions (docs/rulesguru/README.md, second half of batch
//! rg-13), in our own words: split cards (CR 709) and double-faced cards (712).

use crate::r_s01_common::stack_library;
use crate::r_s02_common::{can_play_land, destroy};
use crate::r_s06_common::activate_containing;
use crate::r_s07_common::cast_methods;
use crate::r_s12_common::pregame;
use crate::r_s17_common::{face, name_of};
use crate::r_s24_common::tapped;
use crate::rulesguru_common::*;
use crate::rulesguru_rg07_common::*;
use crate::rulesguru_rg12a_common::choices;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::game::GameConfig;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, FaceState, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

const VALKI: &str = "Valki, God of Lies // Tibalt, Cosmic Impostor";
const TIBALT: &str = "Tibalt, Cosmic Impostor";

fn o(id: ObjectId) -> Entity {
    Entity::Object(id)
}

fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

/// The ways `p` was offered to cast a card since decision `from`, for each such choice.
fn ways_offered(t: &TestGame, p: PlayerId, from: usize) -> Vec<Vec<String>> {
    let asked = t.asked();
    let ways = asked[from..].iter().filter_map(|(q, d)| match d {
        Decision::ChooseCastingMethod { options, .. } if *q == p => Some(options.clone()),
        Decision::ChooseOption {
            prompt, options, ..
        } if *q == p && prompt.contains("to cast") => Some(options.clone()),
        _ => None,
    });
    ways.collect()
}

/// Whether a deck of Forests, Grizzly Bears and `extra` lets its player reveal Jegantha,
/// the Wellspring as their companion.
fn jegantha_allows(extra: &str) -> bool {
    let of = |name: &str, n: usize| vec![card(name); n];
    let mut deck = of("Forest", 24);
    deck.extend(of("Grizzly Bears", 35));
    deck.push(card(extra));
    let config = GameConfig {
        starting_player: Some(P0),
        ..Default::default()
    };
    let mut t = pregame(config, vec![deck, of("Forest", 60)]);
    let side =
        t.g.add_to_sideboard(P0, vec![card("Jegantha, the Wellspring")]);
    t.answer_choose(P0, &[o(side[0])]);
    t.g.start();
    t.g.companion_of(P0) == Some(side[0])
}

#[test]
fn jegantha_sees_the_symbols_of_both_halves_of_a_split_card() {
    cr!("709.4b", "107.4b", "702.139a");
    ruling!(
        "Jegantha, the Wellspring",
        "If any one card has the same symbol twice"
    );
    rulesguru!(3218, 6391);
    // {G}{U} // {4}{W}{U}; {R} // {2}{R}; {1}{R} // {1}{U}: blue, red and {1} twice.
    for twice in ["Beck // Call", "Dead // Gone", "Fire // Ice"] {
        assert!(!jegantha_allows(twice), "{twice}");
    }
    // {2}{U} // {1}{R}: nothing twice.
    assert!(jegantha_allows("Turn // Burn"));
}

#[test]
fn burn_alone_isnt_multicolored_for_rokiric() {
    cr!("709.3b", "105.2b", "709.4d");
    ruling!(
        "Turn // Burn",
        "If only one half is cast, the spell is the color of that half."
    );
    rulesguru!(6834);
    for (method, mana, multicolored) in [
        (CastMethod::Half(1), "RC", false),
        (CastMethod::Keyword(KeywordKind::Fuse), "URCCC", true),
    ] {
        let mut t = game(&["General Ferrous Rokiric", "Turn // Burn", "Hill Giant"]);
        t.battlefield(P0, "General Ferrous Rokiric");
        let giant = t.battlefield(P1, "Hill Giant");
        let card = t.hand(P0, "Turn // Burn");
        add_mana(&mut t, P0, mana);
        if multicolored {
            t.answer_targets(P0, &[o(giant)]);
        }
        t.answer_targets(P0, &[pl(P1)]);
        t.cast(P0, card).method(method).go();
        t.settle();
        assert_eq!(waiting(&t), usize::from(multicolored));
        t.resolve_all();
        assert_eq!(t.life(P1), 18);
        let golems: &[&str] = if multicolored { &["Golem Token"] } else { &[] };
        assert_eq!(token_names(&t, P0), golems);
    }
}

#[test]
fn belzenlok_goes_on_after_a_split_card_of_mana_value_8() {
    cr!("709.4b", "202.3d");
    ruling!(
        "Demonlord Belzenlok",
        "The mana value of a split card, such as a card with aftermath from the Amonkhet block, is equal to the combined mana cost of its two halves."
    );
    rulesguru!(6616);
    let mut t = game(&["Demonlord Belzenlok", "Revival // Revenge"]);
    // Revival costs {W/B}{W/B}, Revenge {4}{W}{B}.
    let library = [
        "Forest",
        "Revival // Revenge",
        "Grizzly Bears",
        "Hill Giant",
    ];
    let top = stack_library(&mut t, P0, &library);
    t.enter(P0, "Demonlord Belzenlok");
    t.resolve_all();
    let zones: Vec<Zone> = top.iter().map(|c| t.zone(*c)).collect();
    let (hand, library) = (Zone::Hand(P0), Zone::Library(P0));
    assert_eq!(zones, [Zone::Exile, hand, hand, library]);
    assert_eq!(t.life(P0), 18);
}

#[test]
fn a_land_on_the_back_of_the_top_card_can_be_played_from_there() {
    cr!("712.9", "305.1", "712.6a");
    ruling!(
        "Agadeem's Awakening // Agadeem, the Undercrypt",
        "If an effect allows you to play a land or cast a spell from among a group of cards, you may play or cast a modal double-faced card with any face that fits the criteria of that effect."
    );
    rulesguru!(2330);
    let mut t = game(&["One with the Multiverse", "Agadeem's Awakening"]);
    let top = t.library_top(P0, "Agadeem's Awakening");
    assert!(!can_play_land(&mut t, P0, top));
    t.battlefield(P0, "One with the Multiverse");
    assert!(can_play_land(&mut t, P0, top));
    t.answer_yes(P0, true);
    t.play_land(P0, top).unwrap();
    assert!(t.on_battlefield(top));
    assert_eq!(name_of(&t, top), "Agadeem, the Undercrypt");
    assert_eq!((t.life(P0), tapped(&t, top)), (17, false));
    // It was the land for the turn.
    let next = t.library_top(P0, "Forest");
    assert!(!can_play_land(&mut t, P0, next));
}

#[test]
fn ixidron_doesnt_turn_a_double_faced_card_face_down() {
    cr!("712.13", "708.2a");
    rulesguru!(2946);
    let mut t = game(&["Ixidron", "Tangled Florahedron", "Grizzly Bears"]);
    let florahedron = t.battlefield(P1, "Tangled Florahedron");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let ixidron = cast_out(&mut t, P0, "Ixidron", "UUCCC", &[]);
    assert!(!t.obj_now(florahedron).face_down);
    assert_eq!(name_of(&t, florahedron), "Tangled Florahedron");
    assert_eq!(t.pt(florahedron), (1, 1));
    assert_eq!(taps_for(&mut t, florahedron), "G");
    assert!(t.obj_now(bears).face_down);
    // It isn't counted either.
    assert_eq!(t.pt(ixidron), (1, 1));
}

#[test]
fn aluren_casts_only_the_cheaper_of_two_creature_faces() {
    cr!("712.8c", "202.3", "712.6e", "118.9");
    rulesguru!(2972);
    const DEANS: &str = "Kianne, Dean of Substance // Imbraham, Dean of Theory";
    let mut t = game(&["Aluren", DEANS]);
    t.battlefield(P0, "Aluren");
    let card = t.hand(P0, DEANS);
    t.set_step(P1, Step::End);
    // Mana for either face doesn't help: the back face has no permission at this time.
    add_mana(&mut t, P0, "UUGCC");
    let ways = cast_methods(&mut t, P0, card);
    assert!(!ways.is_empty());
    assert!(!ways.contains(&CastMethod::Half(1)), "{ways:?}");
    assert!(t
        .cast(P0, card)
        .method(CastMethod::Half(1))
        .try_go()
        .is_err());
    let from = t.asked().len();
    let spell = t.cast(P0, card).method(ways[0].clone()).go();
    assert!(ways_offered(&t, P0, from).is_empty());
    assert_eq!(name_of(&t, spell), "Kianne, Dean of Substance");
    let left = t.g.player(P0).mana_pool.total();
    assert_eq!(left, 5);
    // In its player's main phase, for its mana cost.
    let mut t = game(&["Aluren", DEANS]);
    t.battlefield(P0, "Aluren");
    let card = t.hand(P0, DEANS);
    add_mana(&mut t, P0, "UUCC");
    let spell = t.cast(P0, card).method(CastMethod::Half(1)).go();
    assert_eq!(name_of(&t, spell), "Imbraham, Dean of Theory");
    assert_eq!(t.g.player(P0).mana_pool.total(), 0);
}

#[test]
fn karador_doesnt_cast_the_instant_behind_a_creature() {
    cr!("712.8c", "712.8b", "601.3");
    rulesguru!(3141);
    const CELEBRANT: &str = "Flamescroll Celebrant // Revel in Silence";
    let mut t = game(&["Karador, Ghost Chieftain", CELEBRANT]);
    t.battlefield(P0, "Karador, Ghost Chieftain");
    let card = t.graveyard(P0, CELEBRANT);
    add_mana(&mut t, P0, "WWRC");
    let ways = cast_methods(&mut t, P0, card);
    assert!(
        !ways.is_empty() && !ways.contains(&CastMethod::Half(1)),
        "{ways:?}"
    );
    assert!(t
        .cast(P0, card)
        .method(CastMethod::Half(1))
        .try_go()
        .is_err());
    let spell = t.cast(P0, card).method(ways[0].clone()).go();
    assert_eq!(name_of(&t, spell), "Flamescroll Celebrant");
}

#[test]
fn a_planeswalker_on_the_back_isnt_a_planeswalker_card_in_hand() {
    cr!("712.6a", "712.11");
    ruling!(
        "Liliana, Heretical Healer // Liliana, Defiant Necromancer",
        "While a double-faced card isn’t on the battlefield, consider only the characteristics of its"
    );
    rulesguru!(3247);
    let mut t = game(&[
        "Planebound Accomplice",
        "Liliana, Heretical Healer",
        "Karn Liberated",
    ]);
    let accomplice = t.battlefield(P0, "Planebound Accomplice");
    let liliana = t.hand(P0, "Liliana, Heretical Healer");
    let karn = t.hand(P0, "Karn Liberated");
    add_mana(&mut t, P0, "R");
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.activate(P0, accomplice, 0, &[]).unwrap();
    t.resolve_all();
    assert!(choices(&t, P0, from)
        .iter()
        .all(|c| !c.contains(&o(liliana))));
    assert_eq!(t.zone(liliana), Zone::Hand(P0));
    assert!(t.on_battlefield(karn));
}

#[test]
fn karn_puts_a_modal_double_faced_card_onto_the_battlefield_front_face_up() {
    cr!("712.11", "728.4", "728.5", "712.6a");
    ruling!(
        "Eddie Brock // Venom, Lethal Protector",
        "If it does, it enters the battlefield with its front face up."
    );
    rulesguru!(3428);
    let mut t = game(&["Karn Liberated", "Eddie Brock"]);
    let karn = t.battlefield(P0, "Karn Liberated");
    t.g.obj_mut(karn).counters.insert("loyalty".into(), 20);
    let eddie = t.hand(P1, "Eddie Brock");
    t.answer_choose(P1, &[o(eddie)]);
    t.activate(P0, karn, 0, &[pl(P1)]).unwrap();
    t.resolve();
    assert_eq!(t.zone(eddie), Zone::Exile);
    t.g.obj_mut(karn).activations_this_turn.clear();
    t.activate(P0, karn, 2, &[]).unwrap();
    t.g.resolve_top();
    let there = t.named_on_battlefield("Eddie Brock");
    assert_eq!(there.len(), 1);
    assert_eq!(face(&t, there[0]), FaceState::Front);
    assert_eq!(t.obj_now(there[0]).controller, P0);
    assert!(t.named_on_battlefield("Venom, Lethal Protector").is_empty());
}

#[test]
fn isochron_scepter_looks_only_at_the_front_of_a_card_in_hand() {
    cr!("712.6a", "707.12", "712.8b");
    ruling!(
        "Spikefield Hazard // Spikefield Cave",
        "If an effect allows you to cast (rather than \"play\") a specific modal double-faced card, you can't play it as a land."
    );
    rulesguru!(3770, 3771);
    let mut t = game(&[
        "Isochron Scepter",
        "Flamescroll Celebrant",
        "Spikefield Hazard",
    ]);
    let celebrant = t.hand(P0, "Flamescroll Celebrant");
    let hazard = t.hand(P0, "Spikefield Hazard");
    let from = t.asked().len();
    t.answer_yes(P0, true);
    let scepter = t.enter(P0, "Isochron Scepter");
    t.resolve_all();
    // The Celebrant is a creature card there, whatever is on its back.
    assert!(choices(&t, P0, from)
        .iter()
        .all(|c| !c.contains(&o(celebrant))));
    assert_eq!(t.zone(celebrant), Zone::Hand(P0));
    assert_eq!(t.zone(hazard), Zone::Exile);
    add_mana(&mut t, P0, "CC");
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[pl(P1)]);
    activate_containing(&mut t, P0, scepter, "copy the exiled card").unwrap();
    t.resolve_all();
    assert!(ways_offered(&t, P0, from).is_empty());
    assert_eq!(t.life(P1), 19);
    assert!(t.named_on_battlefield("Spikefield Cave").is_empty());
    assert_eq!(t.g.player(P0).lands_played_this_turn, 0);
}

/// `p` was asked which face of Valki to cast, and did cast the back one.
fn tibalt_was_cast(t: &mut TestGame, p: PlayerId, from: usize) {
    let ways = ways_offered(t, p, from);
    assert_eq!(ways.len(), 1, "{ways:?}");
    assert_eq!(ways[0].len(), 2, "{ways:?}");
    let spell = *t.g.stack.last().unwrap();
    assert_eq!(name_of(t, spell), TIBALT);
    assert_eq!(t.g.mana_value_of(spell), 7);
    t.resolve_all();
    let tibalt = t.named_on_battlefield(TIBALT);
    assert_eq!(tibalt.len(), 1);
    assert_eq!(t.obj_now(tibalt[0]).controller, p);
    assert_eq!(t.counters(tibalt[0], "loyalty"), 5);
}

#[test]
fn a_card_to_be_cast_for_free_can_be_cast_as_its_expensive_back_face() {
    cr!("712.8b", "712.8c", "608.2g", "118.9", "712.6a");
    ruling!(
        "Valki, God of Lies // Tibalt, Cosmic Impostor",
        "On the stack and battlefield, consider whichever face is up. In all other zones, consider only the front face."
    );
    rulesguru!(6508, 6620, 6724);
    // Only the card has to have a mana value of 3 or less, which is its front face's.
    let mut t = game(&["Treasure Keeper", VALKI]);
    let keeper = t.battlefield(P0, "Treasure Keeper");
    stack_library(&mut t, P0, &["Forest", VALKI]);
    let from = t.asked().len();
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    destroy(&mut t, keeper);
    t.resolve();
    tibalt_was_cast(&mut t, P0, from);
    // Bring to Light finds it for its front face too, and says nothing of the spell.
    let mut t = game(&["Bring to Light", VALKI]);
    let valki = t.library_top(P0, VALKI);
    let card = t.hand(P0, "Bring to Light");
    let from = t.asked().len();
    t.answer_choose(P0, &[o(valki)]);
    t.answer_yes(P0, true);
    t.answer(P0, DecisionKind::Option, Answer::Index(1));
    cast_for(&mut t, P0, card, "WUBRG", &[]);
    t.resolve();
    tibalt_was_cast(&mut t, P0, from);
}

#[test]
fn the_owner_of_the_card_spell_queller_exiled_may_cast_its_back_face() {
    cr!("712.8b", "712.8c", "608.2g", "108.3");
    ruling!(
        "Spell Queller",
        "If the player casts the exiled card, they do so as part of the resolution of Spell Queller’s last ability."
    );
    rulesguru!(4308);
    for owner in [P0, P1] {
        let mut t = game(&["Spell Queller", VALKI]);
        t.set_step(owner, Step::PrecombatMain);
        let valki = t.hand(owner, VALKI);
        let spell = cast_for(&mut t, owner, valki, "BC", &[]);
        t.answer_targets(P0, &[o(spell)]);
        let queller = t.enter(P0, "Spell Queller");
        t.resolve();
        assert_eq!(t.zone(valki), Zone::Exile);
        let from = t.asked().len();
        t.answer_yes(owner, true);
        t.answer(owner, DecisionKind::Option, Answer::Index(1));
        destroy(&mut t, queller);
        t.resolve();
        let other = t.g.next_player(owner);
        assert!(t.asked()[from..]
            .iter()
            .all(|(p, d)| { *p != other || matches!(d, Decision::Priority { .. }) }));
        tibalt_was_cast(&mut t, owner, from);
    }
}

#[test]
fn a_creature_on_a_crafted_back_face_isnt_turned_face_down() {
    cr!("712.13", "115.1", "708.2");
    ruling!(
        "Illithid Harvester // Plant Tadpoles",
        "Illithid Harvester's triggered ability can't turn double-faced cards face down."
    );
    rulesguru!(5242);
    let mut t = game(&["Altar of the Wretched", "Illithid Harvester", "Hill Giant"]);
    let altar = t.battlefield(P0, "Altar of the Wretched");
    let giant = t.graveyard(P0, "Hill Giant");
    add_mana(&mut t, P0, "BBCC");
    t.answer_choose(P0, &[o(giant)]);
    activate_containing(&mut t, P0, altar, "Craft").unwrap();
    t.resolve_all();
    let bonemass = t.named_on_battlefield("Wretched Bonemass")[0];
    assert_eq!(t.pt(bonemass), (3, 3));
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.g.tap(bonemass);
    t.g.tap(bears);
    let from = t.asked().len();
    t.answer_targets(P0, &[o(bonemass), o(bears)]);
    t.enter(P0, "Illithid Harvester");
    t.settle();
    // It may be a target.
    assert!(targets_offered(&t, from).contains(&o(bonemass)));
    t.resolve_all();
    assert!(!t.obj_now(bonemass).face_down);
    assert_eq!(name_of(&t, bonemass), "Wretched Bonemass");
    assert_eq!(types(&mut t, bonemass), "Creature — Horror Skeleton");
    assert_eq!(t.pt(bonemass), (3, 3));
    // The other target is a 2/2 Horror without a name now.
    assert!(t.obj_now(bears).face_down);
    assert_eq!(name_of(&t, bears), "");
    assert_eq!(types(&mut t, bears), "Creature — Horror");
    assert_eq!(t.pt(bears), (2, 2));
}
