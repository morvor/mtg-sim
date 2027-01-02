//! CR 707.7, 607.2, 603.7c: linked abilities a copy has are linked to one another on the
//! copy, the way they were on the original — the abilities its keywords stand for, its "as
//! this enters" abilities, delayed triggered abilities they create, and the cards they
//! exile however they exile them. Found by the dynamic copy property
//! (`mtg_engine::properties::copies::check_dynamic`, docs/PROPERTIES.md): each of these
//! worked on the original and not on a copy.

use crate::r200_common::name_card;
use crate::r300_common::{can_cast, can_play_land};
use mtg_engine::decision::Answer;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// `P0`'s copy of `what` (an object on the battlefield) made by `cloner` entering.
fn copy_of(t: &mut TestGame, cloner: &str, what: ObjectId) -> ObjectId {
    t.answer_choose(P0, &[Entity::Object(what)]);
    let c = t.enter(P0, cloner);
    t.g.current(c)
}

fn fill_pool(t: &mut TestGame) {
    for ty in mtg_engine::mana::ManaType::ALL {
        t.g.players[0].mana_pool.add_type(ty, 8);
    }
}

#[test]
fn a_copys_as_enters_choice_is_seen_by_the_ability_linked_to_it() {
    cr!("707.7", "607.2d", "614.12a");
    // "As this creature enters, choose another creature you control. The chosen creature
    // gets +3/+3 and has flying."
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let pitlord = t.battlefield(P1, "Tyrannical Pitlord");
    t.answer_choose(P0, &[Entity::Object(pitlord)]);
    t.answer_choose(P0, &[Entity::Object(bears)]);
    let c = t.enter(P0, "Clone");
    assert_eq!(t.obj_now(c).chars.name.as_str(), "Tyrannical Pitlord");
    assert_eq!(t.pt(bears), (5, 5));
}

#[test]
fn a_copy_can_activate_its_ability_linked_to_the_card_it_exiled() {
    cr!("707.7", "607.2a", "602.2b");
    // "When this creature enters, exile target non-Ooze creature an opponent controls
    // until this creature leaves the battlefield. {X}{B}: Put target creature card with
    // mana value X exiled with this creature into its owner's graveyard."
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let cube = t.battlefield(P1, "Gelatinous Cube");
    t.answer_targets(P0, &[Entity::Object(bears)]);
    let c = copy_of(&mut t, "Clone", cube);
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Exile);
    fill_pool(&mut t);
    t.answer(P0, DecisionKind::X, Answer::Number(2));
    let exiled = t.g.current(bears);
    t.activate(P0, c, 0, &[Entity::Object(exiled)])
        .expect("the copy's Dissolve can target the card it exiled");
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Graveyard(P1));
}

#[test]
fn a_copys_delayed_trigger_finds_the_card_its_ability_exiled() {
    cr!("707.7", "603.7c", "607.2a");
    // "Whenever this creature attacks, you may exile another target nontoken creature. If
    // you do, this creature becomes a copy of that creature until end of turn. Return the
    // exiled card to the battlefield under its owner's control at the beginning of the
    // next end step."
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let thief = t.battlefield(P1, "Identity Thief");
    let c = copy_of(&mut t, "Clone", thief);
    t.g.objects[c.0 as usize].summoning_sick = false;
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Object(bears)]);
    t.attack(&[(c, Entity::Player(P1))], &[]);
    assert_eq!(t.zone(bears), Zone::Exile);
    t.advance_to(P1, Step::Upkeep);
    assert_eq!(t.zone(bears), Zone::Battlefield);
}

#[test]
fn cards_a_copy_exiles_by_searching_are_exiled_with_it() {
    cr!("707.7", "607.2a");
    // "When this enchantment enters, search your library for seven cards, exile them in a
    // face-down pile, and shuffle that pile. ... If you would draw a card, you may instead
    // put the top card of the pile you exiled into your hand."
    let mut t = TestGame::new(2);
    let pt = t.battlefield(P1, "Parallel Thoughts");
    copy_of(&mut t, "Copy Enchantment", pt);
    t.resolve_all();
    let exiled = t.g.exile.len();
    assert_eq!(exiled, 7);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::Draw);
    t.advance_to_step(Step::PrecombatMain);
    // The draw was replaced: the top card of the pile went to the hand.
    assert_eq!(t.g.exile.len(), exiled - 1);
    assert_eq!(t.hand_size(P0), 1);
}

#[test]
fn the_abilities_a_copys_keywords_stand_for_are_linked_like_the_keywords() {
    cr!("707.7", "607.2a", "702.75a");
    // "Hideaway 4. Whenever this Vehicle deals combat damage to a player, you may cast the
    // exiled card without paying its mana cost. If you do, return this Vehicle to its
    // owner's hand."
    let mut t = TestGame::new(2);
    let buggy = t.battlefield(P1, "Smuggler's Buggy");
    let c = copy_of(&mut t, "Sculpting Steel", buggy);
    t.resolve_all();
    assert_eq!(t.g.exile.len(), 1, "hideaway exiled a card");
    let o = t.obj_now(c);
    let hideaway = o
        .chars
        .abilities
        .iter()
        .filter(|a| a.text.starts_with("Hideaway"))
        .map(|a| a.link)
        .collect::<Vec<_>>();
    let cast = o
        .chars
        .abilities
        .iter()
        .find(|a| a.text.contains("cast the exiled card"))
        .map(|a| a.link);
    // The keyword and the triggered ability it stands for share the copy's link with the
    // ability that casts the exiled card.
    assert!(hideaway.len() >= 2);
    assert!(
        hideaway.iter().all(|l| Some(*l) == cast),
        "{hideaway:?} {cast:?}"
    );
    let exiled = t.g.exile[0];
    assert!(o
        .linked
        .get(&cast.unwrap())
        .is_some_and(|v| v.contains(&exiled)));
}

#[test]
fn a_copy_of_an_ante_card_has_its_ante_text() {
    cr!("407.3", "707.2");
    // "Remove this card from your deck before playing if you're not playing for ante.
    // {T}: Ante this artifact. If you do, put all other cards you own from the ante into
    // your graveyard, then draw a card."
    let mut t = TestGame::new(2);
    let bird = t.battlefield(P1, "Jeweled Bird");
    let c = copy_of(&mut t, "Sculpting Steel", bird);
    t.activate(P0, c, 0, &[]).expect("activate");
    t.resolve_all();
    assert_eq!(t.zone(c), Zone::Ante);
    assert_eq!(t.hand_size(P0), 1);
}

/// Ixalan's Binding: "When this enchantment enters, exile target nonland permanent an opponent
/// controls until this enchantment leaves the battlefield." and "Your opponents can't cast spells
/// with the same name as the exiled card."
#[test]
fn a_copys_restriction_names_the_card_the_copy_exiled() {
    cr!("707.7", "607.2a", "607.5");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P1, "Grizzly Bears");
    let (another, elves) = (t.hand(P1, "Grizzly Bears"), t.hand(P1, "Llanowar Elves"));
    t.lands(P1, "Forest", 2);
    // The one copied exiled nothing.
    let binding = t.battlefield(P0, "Ixalan's Binding");
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[Entity::Object(bears)]);
    let copy = copy_of(&mut t, "Copy Enchantment", binding);
    t.resolve_all();
    assert_eq!(t.zone(bears), Zone::Exile);
    t.advance_to(P1, Step::PrecombatMain);
    assert!(!can_cast(&mut t, P1, another));
    assert!(can_cast(&mut t, P1, elves));
    t.g.destroy(copy, None);
    t.settle();
    assert_eq!(t.zone(bears), Zone::Battlefield);
    assert!(can_cast(&mut t, P1, another));
}

/// Semblance Anvil: "Imprint — When this artifact enters, you may exile a nonland card from your
/// hand." and "Spells you cast that share a card type with the exiled card cost {2} less to cast."
#[test]
fn a_copys_cost_reduction_goes_by_the_card_the_copy_exiled() {
    cr!("707.7", "607.2a", "601.2f");
    let mut t = TestGame::new(2);
    let anvil = t.battlefield(P0, "Semblance Anvil");
    let bolt = t.hand(P0, "Lightning Bolt");
    // An instant for {3}{U} and a sorcery for {2}{U}.
    let (instant, sorcery) = (t.hand(P0, "Fact or Fiction"), t.hand(P0, "Divination"));
    t.lands(P0, "Island", 2);
    t.answer_choose(P0, &[Entity::Object(anvil)]);
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[Entity::Object(bolt)]);
    t.enter(P0, "Sculpting Steel");
    t.resolve_all();
    assert_eq!(t.zone(bolt), Zone::Exile);
    assert!(can_cast(&mut t, P0, instant));
    assert!(!can_cast(&mut t, P0, sorcery));
}

/// Monastery Siege: "As this enchantment enters, choose Khans or Dragons." and "• Dragons — Spells
/// your opponents cast that target you or a permanent you control cost {2} more to cast."
#[test]
fn a_copy_of_a_siege_has_the_ability_chosen_for_it() {
    cr!("707.7", "607.2d", "614.12a");
    ruling!(
        "Monastery Siege",
        "its controller will make a new choice for that Siege"
    );
    for (choice, extra) in [("Khans", false), ("Dragons", true)] {
        let mut t = TestGame::new(2);
        let siege = t.battlefield(P0, "Monastery Siege");
        t.answer_choose(P0, &[Entity::Object(siege)]);
        let chosen = Answer::Index(usize::from(choice == "Dragons"));
        t.answer(P0, DecisionKind::Option, chosen);
        t.enter(P0, "Copy Enchantment");
        let shock = t.hand(P1, "Shock");
        t.lands(P1, "Mountain", 1);
        let cast = t.cast_with(P1, shock, &[Entity::Player(P0)]);
        assert_eq!(cast.is_err(), extra, "{choice}: {cast:?}");
    }
}

/// What the static abilities of copies say of the player, creature type, permanent or names chosen
/// as they entered. Nothing was chosen for the permanents copied. (Numbers, colors and a single
/// name: `rulings/wizards_full_text_and_kept_abilities.rs`.)
#[test]
fn a_copys_rules_go_by_the_choice_made_for_it() {
    cr!("707.7", "607.2d", "614.12a");
    let copying = |players, cloner: &str, original: &str, kind, choice| {
        let mut t = TestGame::new(players);
        let original = t.battlefield(P1, original);
        t.answer_choose(P0, &[Entity::Object(original)]);
        t.answer(P0, kind, choice);
        t.enter(P0, cloner);
        t.settle();
        t
    };

    // Cursed Rack: "The chosen player's maximum hand size is four."
    let p2 = Answer::Entities(vec![Entity::Player(P2)]);
    let mut t = copying(
        3,
        "Sculpting Steel",
        "Cursed Rack",
        DecisionKind::Entities,
        p2,
    );
    t.g.recompute();
    let most = [P0, P1, P2].map(|p| t.g.player(p).max_hand_size);
    assert_eq!(most, [Some(7), Some(7), Some(4)]);

    // Urza's Incubator: "Creature spells of the chosen type cost {2} less to cast."
    let types = &mtg_engine::types::subtype_lists().creature;
    let elf = Answer::Index(types.iter().position(|s| s == "Elf").unwrap());
    let option = DecisionKind::Option;
    let mut t = copying(2, "Sculpting Steel", "Urza's Incubator", option, elf);
    let (visionary, bears) = (t.hand(P0, "Elvish Visionary"), t.hand(P0, "Grizzly Bears"));
    t.lands(P0, "Forest", 1);
    assert!(can_cast(&mut t, P0, visionary));
    assert!(!can_cast(&mut t, P0, bears));

    // Scheming Fence: "As this creature enters, you may choose a nonland permanent." and
    // "Activated abilities of the chosen permanent can't be activated."
    let mut t = TestGame::new(2);
    let fence = t.battlefield(P1, "Scheming Fence");
    let [chosen, other] = [(); 2].map(|_| t.battlefield(P1, "Shivan Dragon"));
    t.lands(P1, "Mountain", 2);
    t.answer_choose(P0, &[Entity::Object(fence)]);
    t.answer_choose(P0, &[Entity::Object(chosen)]);
    t.enter(P0, "Clone");
    t.settle();
    assert!(t.activate(P1, chosen, 0, &[]).is_err());
    assert!(t.activate(P1, other, 0, &[]).is_ok());

    // Null Chamber: "As this enchantment enters, you and an opponent each choose a card name other
    // than a basic land card name." and "Spells with the chosen names can't be cast and lands with
    // the chosen names can't be played."
    let mut t = TestGame::new(2);
    let chamber = t.battlefield(P1, "Null Chamber");
    t.answer_choose(P0, &[Entity::Object(chamber)]);
    name_card(&mut t, P0, "Shock");
    name_card(&mut t, P1, "Mutavault");
    t.enter(P0, "Copy Enchantment");
    t.settle();
    t.lands(P0, "Mountain", 1);
    let [shock, bolt] = ["Shock", "Lightning Bolt"].map(|name| t.hand(P0, name));
    assert!(!can_cast(&mut t, P0, shock) && can_cast(&mut t, P0, bolt));
    let [vault, island] = ["Mutavault", "Island"].map(|name| t.hand(P0, name));
    assert!(!can_play_land(&mut t, P0, vault) && can_play_land(&mut t, P0, island));
}

/// A Vesuvan Doppelganger that entered as a copy of Meddling Mage ("As this creature enters, choose
/// a nonland card name." and "Spells with the chosen name can't be cast.") becomes a copy of
/// Meddling Mage once more: no name was chosen for the abilities it has now.
#[test]
fn the_name_chosen_for_one_copy_isnt_chosen_for_the_next() {
    cr!("607.5a", "607.5", "707.7");
    let mut t = TestGame::new(2);
    let mage = t.battlefield(P1, "Meddling Mage");
    let shock = t.hand(P0, "Shock");
    t.lands(P0, "Mountain", 1);
    name_card(&mut t, P0, "Shock");
    let copy = copy_of(&mut t, "Vesuvan Doppelganger", mage);
    assert_eq!(t.obj_now(copy).chars.name, "Meddling Mage");
    assert!(!can_cast(&mut t, P0, shock));
    // "At the beginning of your upkeep, you may have this creature become a copy of target
    // creature, except it doesn't copy that creature's color and it has this ability."
    t.advance_to(P1, Step::PrecombatMain);
    t.answer_targets(P0, &[Entity::Object(mage)]);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(t.obj_now(copy).chars.name, "Meddling Mage");
    assert!(can_cast(&mut t, P0, shock));
}

/// Likewise for "As Pramikon enters, choose left or right." and "Each player may attack only the
/// nearest opponent in the chosen direction and planeswalkers controlled by that opponent."
#[test]
fn the_direction_chosen_for_one_copy_isnt_chosen_for_the_next() {
    cr!("607.5a", "607.5", "707.7");
    ruling!(
        "Pramikon, Sky Rampart",
        "If no choice was made for Pramikon"
    );
    let config = game::GameConfig {
        attack_multiple_players: true,
        ..Default::default()
    };
    let mut t = TestGame::with_config(3, config);
    // (No direction was chosen for the one copied.)
    let pramikon = t.battlefield(P1, "Pramikon, Sky Rampart");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let attackable = |t: &mut TestGame| {
        t.g.recompute();
        let options = combat::attack_options(&t.g);
        let of = options.into_iter().find(|(c, _)| *c == bears);
        of.map(|(_, whom)| whom).unwrap_or_default()
    };
    let (left, right) = (Entity::Player(P1), Entity::Player(P2));
    t.advance_to(P0, Step::BeginningOfCombat);
    assert_eq!(attackable(&mut t), vec![left, right]);
    let chosen = Answer::Index(1);
    t.answer(P0, DecisionKind::Option, chosen);
    copy_of(&mut t, "Vesuvan Doppelganger", pramikon);
    assert_eq!(attackable(&mut t), vec![right]);
    t.advance_to(P2, Step::PrecombatMain);
    t.answer_targets(P0, &[Entity::Object(pramikon)]);
    t.answer_yes(P0, true);
    t.advance_to(P0, Step::BeginningOfCombat);
    assert_eq!(attackable(&mut t), vec![left, right]);
}

/// `P0` casts Mirrorform at `what`: "Each nonland permanent you control becomes a copy of target
/// non-Aura permanent."
fn all_become_copies_of(t: &mut TestGame, what: ObjectId) {
    fill_pool(t);
    let mirrorform = t.hand(P0, "Mirrorform");
    let cast = t.cast_with(P0, mirrorform, &[Entity::Object(what)]);
    cast.expect("castable");
    t.resolve_all();
    t.g.players[0].mana_pool.empty();
}

/// Likewise for Seal of the Guildpact: "As this artifact enters, choose two colors." and "Each spell
/// you cast costs {1} less to cast for each of the chosen colors it is."
#[test]
fn the_colors_chosen_for_one_copy_arent_chosen_for_the_next() {
    cr!("607.5a", "607.5", "707.7");
    ruling!(
        "Mirrorform",
        "the permanents aren't entering the battlefield when they become copies"
    );
    let mut t = TestGame::new(2);
    let seal = t.battlefield(P1, "Seal of the Guildpact");
    let white_and_blue = Answer::Index(0);
    t.answer(P0, DecisionKind::Option, white_and_blue);
    let copy = copy_of(&mut t, "Sculpting Steel", seal);
    // Divination: {2}{U}.
    let divination = t.hand(P0, "Divination");
    t.lands(P0, "Island", 2);
    assert!(can_cast(&mut t, P0, divination));
    all_become_copies_of(&mut t, seal);
    assert_eq!(t.obj_now(copy).chars.name, "Seal of the Guildpact");
    assert!(!can_cast(&mut t, P0, divination));
    t.lands(P0, "Island", 1);
    assert!(can_cast(&mut t, P0, divination));
}

/// The land types chosen for Illusionary Terrain ("As this enchantment enters, choose two basic land
/// types.") aren't names chosen for the Null Chamber it becomes: "Spells with the chosen names can't
/// be cast and lands with the chosen names can't be played."
#[test]
fn land_types_chosen_before_arent_the_names_chosen_for_a_copy() {
    cr!("607.5a", "607.5", "707.7");
    let mut t = TestGame::new(2);
    let chamber = t.battlefield(P1, "Null Chamber");
    for first_listed in [Answer::Index(0), Answer::Index(0)] {
        t.answer(P0, DecisionKind::Option, first_listed);
    }
    let terrain = t.enter(P0, "Illusionary Terrain");
    assert_eq!(t.obj_now(terrain).choices.list, ["Plains", "Island"]);
    all_become_copies_of(&mut t, chamber);
    assert_eq!(t.obj_now(terrain).chars.name, "Null Chamber");
    let island = t.hand(P0, "Island");
    assert!(can_play_land(&mut t, P0, island));
}
