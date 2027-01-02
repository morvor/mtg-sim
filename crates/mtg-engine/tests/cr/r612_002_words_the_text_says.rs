//! CR 612.2: a text-changing effect changes the color words, land types and creature types an
//! object's text says: wherever its abilities use them, and no others. What a card means
//! without saying the word ("all colors", "every basic land type", "outlaws") stays.

use crate::r105_util::add_pool;
use mtg_engine::decision::{Action, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn rich(t: &mut TestGame, p: PlayerId) {
    for m in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
        ManaType::C,
    ] {
        add_pool(t, p, &[m; 10]);
    }
}

/// `P0` casts the real card `name`, with any targets.
fn cast(t: &mut TestGame, name: &str, targets: &[Entity]) -> ObjectId {
    let c = t.hand(P0, name);
    rich(t, P0);
    if !targets.is_empty() {
        t.answer_targets(P0, targets);
    }
    t.cast(P0, c).go()
}

/// `P0` casts a text-changing spell at `on`, which replaces `from` with `to` as it resolves.
fn reword(t: &mut TestGame, spell: &str, on: ObjectId, from: &str, to: &str) {
    let mut words: Vec<String> = match spell {
        "Sleight of Mind" => mtg_engine::text_change::color_words(),
        "Magical Hack" => ["Plains", "Island", "Swamp", "Mountain", "Forest"]
            .map(String::from)
            .to_vec(),
        // Artificial Evolution: the creature types on the object, then the others.
        _ => {
            let on = t.g.current(on);
            let own = t.g.obj(on).chars.subtypes.iter().map(|s| s.to_string());
            let mut v: Vec<String> = own.filter(|s| is_creature_type(s)).collect();
            for s in &subtype_lists().creature {
                if !v.contains(s) {
                    v.push(s.to_string());
                }
            }
            v
        }
    };
    for w in [from, to] {
        let i = words.iter().position(|x| x == w).unwrap();
        t.answer(P0, DecisionKind::Option, Answer::Index(i));
        words.remove(i);
        words.retain(|x| x != "Wall");
    }
    cast(t, spell, &[on.into()]);
    t.resolve();
}

fn text(t: &TestGame, id: ObjectId) -> String {
    t.obj_now(id).chars.rules_text.to_string()
}

#[test]
fn a_word_changes_wherever_an_ability_uses_it() {
    cr!("612.1", "612.2");
    // Voracious Dragon: "twice the number of Goblins it devoured". Of two Elves and a Goblin,
    // it has devoured two Elves.
    let mut t = TestGame::new(2);
    let food: Vec<Entity> = ["Llanowar Elves", "Elvish Mystic", "Raging Goblin"]
        .map(|n| t.battlefield(P0, n).into())
        .to_vec();
    let dragon = cast(&mut t, "Voracious Dragon", &[]);
    reword(&mut t, "Artificial Evolution", dragon, "Goblin", "Elf");
    assert!(text(&t, dragon).ends_with("twice the number of Elves it devoured."));
    t.answer_choose(P0, &food);
    t.answer_targets(P0, &[P1.into()]);
    t.resolve_all();
    assert_eq!(t.life(P1), 16);

    // Quarry Colossus: beneath the top X cards, "where X is the number of Plains you control".
    let mut t = TestGame::new(2);
    for land in ["Plains", "Island", "Island"] {
        t.battlefield(P0, land);
    }
    let bears = t.battlefield(P1, "Grizzly Bears");
    let colossus = cast(&mut t, "Quarry Colossus", &[]);
    reword(&mut t, "Magical Hack", colossus, "Plains", "Island");
    t.answer_targets(P0, &[bears.into()]);
    t.resolve_all();
    let library = &t.g.player(P1).library;
    let above = library.iter().rev().position(|c| *c == t.g.current(bears));
    assert_eq!(above, Some(2));

    // Adrestia: "if an Assassin crewed it this turn" and "becomes an Assassin".
    for (crew, draws) in [("Raging Goblin", true), ("Royal Assassin", false)] {
        let mut t = TestGame::new(2);
        let ship = t.battlefield(P0, "Adrestia");
        let crew = t.battlefield(P0, crew);
        reword(&mut t, "Artificial Evolution", ship, "Assassin", "Goblin");
        t.answer_choose(P0, &[crew.into()]);
        let abilities = t.g.legal_actions(P0);
        let crewing = abilities
            .into_iter()
            .find(|a| matches!(a, Action::Activate { source, .. } if *source == ship));
        t.g.perform_action(P0, crewing.unwrap()).unwrap();
        t.resolve_all();
        let hand = t.hand_size(P0);
        t.attack(&[(ship, P1.into())], &[]);
        assert_eq!(t.hand_size(P0), hand + usize::from(draws));
        assert_eq!(t.obj_now(ship).chars.has_subtype("Goblin"), draws);
    }

    // Time to Reflect: "target creature that blocked or was blocked by a Zombie this turn" is no
    // longer one that did.
    for changed in [false, true] {
        let mut t = TestGame::new(2);
        let corpse = t.battlefield(P1, "Walking Corpse");
        let wall = t.battlefield(P0, "Wall of Wood");
        t.set_step(P1, Step::PrecombatMain);
        t.attack(&[(corpse, P0.into())], &[(wall, corpse)]);
        let reflect = cast(&mut t, "Time to Reflect", &[wall.into()]);
        if changed {
            reword(&mut t, "Artificial Evolution", reflect, "Zombie", "Goblin");
        }
        t.resolve_all();
        assert_eq!(t.zone(wall) == Zone::Battlefield, changed);
    }
}

#[test]
fn a_landwalk_ability_named_by_another_ability_changes() {
    cr!("612.1", "612.2");
    // Stormtide Leviathan: "All lands are Islands in addition to their other types. Creatures
    // without flying or islandwalk can't attack."
    for changed in [false, true] {
        let mut t = TestGame::new(2);
        let leviathan = t.battlefield(P1, "Stormtide Leviathan");
        let raiders = t.battlefield(P0, "Bog Raiders");
        let bear = t.battlefield(P0, "River Bear");
        let land = t.battlefield(P0, "Wastes");
        if changed {
            reword(&mut t, "Magical Hack", leviathan, "Island", "Swamp");
        }
        t.set_step(P0, Step::BeginningOfCombat);
        assert_eq!(
            (t.g.can_attack(raiders), t.g.can_attack(bear)),
            (changed, !changed)
        );
        let types = ["Island", "Swamp"].map(|ty| t.obj_now(land).chars.has_subtype(ty));
        assert_eq!(types, [!changed, changed]);
    }
    // Undertow: "Creatures with islandwalk can be blocked as though they didn't have islandwalk."
    for changed in [false, true] {
        let mut t = TestGame::new(2);
        let undertow = t.battlefield(P1, "Undertow");
        for land in ["Island", "Swamp"] {
            t.battlefield(P1, land);
        }
        let blocker = t.battlefield(P1, "Grizzly Bears");
        let raiders = t.battlefield(P0, "Bog Raiders");
        let bear = t.battlefield(P0, "River Bear");
        if changed {
            reword(&mut t, "Magical Hack", undertow, "Island", "Swamp");
        }
        let both = [raiders, bear].map(|a| (a, P1.into()));
        t.answer(
            P0,
            DecisionKind::Attackers,
            Answer::Attackers(both.to_vec()),
        );
        t.advance_to(P0, Step::DeclareAttackers);
        assert_eq!(t.g.can_block(blocker, raiders), changed);
        assert_eq!(t.g.can_block(blocker, bear), !changed);
    }
}

#[test]
fn the_words_of_a_choice_change() {
    cr!("612.1", "612.2");
    // Mangara's Equity: "As this enchantment enters, choose black or red." and "Whenever a
    // creature of the chosen color deals damage to you ...".
    let mut t = TestGame::new(2);
    let equity = cast(&mut t, "Mangara's Equity", &[]);
    reword(&mut t, "Sleight of Mind", equity, "black", "green");
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.resolve_all();
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.set_step(P1, Step::PrecombatMain);
    t.attack(&[(bears, P0.into())], &[]);
    assert!(t.in_graveyard(P1, "Grizzly Bears"));

    // Tundra Kavu: "Target land becomes a Plains or an Island until end of turn."
    let mut t = TestGame::new(2);
    let kavu = t.battlefield(P0, "Tundra Kavu");
    let land = t.battlefield(P0, "Wastes");
    reword(&mut t, "Magical Hack", kavu, "Plains", "Swamp");
    let before = t.asked().len();
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.activate(P0, kavu, 0, &[land.into()]).unwrap();
    t.resolve_all();
    assert!(t.obj_now(land).chars.has_subtype("Swamp"));
    let asked = &t.asked()[before..];
    assert!(asked
        .iter()
        .any(|(_, d)| matches!(d, Decision::ChooseOption { options, .. }
        if options.iter().map(String::as_str).eq(["swamp", "island"]))));

    // Sarpadian Empires, Vol. VII: "choose white Citizen, blue Camarid, black Thrull, red
    // Goblin, or green Saproling", changed twice while it's a spell.
    let mut t = TestGame::new(2);
    let book = cast(&mut t, "Sarpadian Empires, Vol. VII", &[]);
    reword(&mut t, "Artificial Evolution", book, "Goblin", "Elf");
    reword(&mut t, "Sleight of Mind", book, "red", "green");
    t.answer(P0, DecisionKind::Option, Answer::Index(3));
    t.resolve_all();
    let book = t.g.current(book);
    rich(&mut t, P0);
    t.activate(P0, book, 0, &[]).unwrap();
    t.resolve_all();
    let token =
        *t.g.battlefield
            .iter()
            .find(|o| t.g.obj(**o).is_token())
            .unwrap();
    let c = &t.g.obj(token).chars;
    assert_eq!(c.subtypes.to_vec(), ["Elf"]);
    assert_eq!(c.colors, ColorSet::single(Color::Green));
}

#[test]
fn what_a_card_only_means_isnt_changed() {
    cr!("612.2");
    // Fallaji Wayfarer: "Fallaji Wayfarer is all colors."
    let mut t = TestGame::new(2);
    let scout = t.battlefield(P0, "Fallaji Wayfarer");
    reword(&mut t, "Sleight of Mind", scout, "white", "black");
    assert_eq!(t.obj_now(scout).chars.colors, ColorSet::ALL);

    // Breaker of Creation: "Hexproof from each color". Iridescent Angel: "protection from each
    // color", so its text is changed while it's a spell. Matt Tabak of Wizards (Feb 1, 2026) says so
    // of both: https://bsky.app/profile/wotcmatt.bsky.social/post/3mdsuc2ethc25
    for name in ["Breaker of Creation", "Iridescent Angel"] {
        let mut t = TestGame::new(2);
        let creature = cast(&mut t, name, &[]);
        reword(&mut t, "Sleight of Mind", creature, "white", "black");
        t.resolve_all();
        let creature = t.g.current(creature);
        let swords = t.hand(P1, "Swords to Plowshares");
        rich(&mut t, P1);
        let swords = t.cast(P1, swords).target(creature);
        assert!(swords.try_go().is_err(), "{name}");
    }

    // Dryad of the Ilysian Grove: "Lands you control are every basic land type".
    let mut t = TestGame::new(2);
    let dryad = t.battlefield(P0, "Dryad of the Ilysian Grove");
    let land = t.battlefield(P0, "Wastes");
    reword(&mut t, "Magical Hack", dryad, "Plains", "Island");
    for ty in ["Plains", "Island", "Swamp", "Mountain", "Forest"] {
        assert!(t.obj_now(land).chars.has_subtype(ty), "{ty}");
    }

    // At Knifepoint: "outlaws you control have first strike". A Pirate is an outlaw (CR 700.12),
    // and a Goblin isn't.
    let mut t = TestGame::new(2);
    let enchantment = t.battlefield(P0, "At Knifepoint");
    let pirate = t.battlefield(P0, "Kitesail Corsair");
    let goblin = t.battlefield(P0, "Raging Goblin");
    reword(
        &mut t,
        "Artificial Evolution",
        enchantment,
        "Pirate",
        "Goblin",
    );
    let strikes = |id| t.obj_now(id).chars.has_keyword(KeywordKind::FirstStrike);
    assert!(strikes(pirate) && !strikes(goblin));
    // Vial Smasher, Gleeful Grenadier: "Whenever another outlaw you control enters, ...", with
    // the outlaws named only in reminder text.
    let mut t = TestGame::new(2);
    let smasher = t.battlefield(P0, "Vial Smasher, Gleeful Grenadier");
    reword(&mut t, "Artificial Evolution", smasher, "Pirate", "Goblin");
    for (name, life) in [("Raging Goblin", 20), ("Kitesail Corsair", 19)] {
        t.enter(P0, name);
        t.settle();
        t.resolve_all();
        assert_eq!(t.life(P1), life, "{name}");
    }
}

#[test]
fn a_word_within_a_word_and_in_the_plural_changes_again_and_again() {
    cr!("612.2");
    ruling!(
        "Glamerdye",
        "it will also change \"nonred\" to \"nongreen.\""
    );
    // Doom Blade: "Destroy target nonblack creature." In the end it's nonred again for a white
    // creature, with "nonwhite" in between.
    let mut t = TestGame::new(2);
    let lions = t.battlefield(P1, "Savannah Lions");
    let blade = cast(&mut t, "Doom Blade", &[lions.into()]);
    reword(&mut t, "Sleight of Mind", blade, "black", "white");
    assert_eq!(text(&t, blade), "Destroy target nonwhite creature.");
    reword(&mut t, "Sleight of Mind", blade, "white", "red");
    assert_eq!(text(&t, blade), "Destroy target nonred creature.");
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Savannah Lions"));

    // Imperious Perfect: "Other Elves you control get +1/+1."
    let mut t = TestGame::new(2);
    let perfect = t.battlefield(P0, "Imperious Perfect");
    let goblin = t.battlefield(P0, "Raging Goblin");
    let dwarf = t.battlefield(P0, "Dwarven Grunt");
    reword(&mut t, "Artificial Evolution", perfect, "Elf", "Dwarf");
    assert!(text(&t, perfect).starts_with("Other Dwarves you control get +1/+1."));
    assert_eq!((t.pt(goblin), t.pt(dwarf)), ((1, 1), (2, 2)));
    reword(&mut t, "Artificial Evolution", perfect, "Dwarf", "Goblin");
    assert!(text(&t, perfect).starts_with("Other Goblins you control get +1/+1."));
    assert_eq!((t.pt(goblin), t.pt(dwarf)), ((2, 2), (1, 1)));
}

#[test]
fn a_spells_alternative_cost_has_the_words_it_has_on_the_stack() {
    // Swirl the Mists: "All instances of color words in the text of spells and permanents are
    // changed to the chosen color word." A card becomes a spell before its cost is announced.
    cr!("601.2a", "601.2b", "612.1", "118.9");
    ruling!(
        "Swirl the Mists",
        "also affects spells that are cast and permanents that enter after Swirl the Mists enters"
    );
    // Force of Will: "You may pay 1 life and exile a blue card from your hand". Spinning
    // Darkness: "You may exile the top three black cards of your graveyard".
    for swirl in [false, true] {
        for (fuel, red) in [("Opt", false), ("Lightning Bolt", true)] {
            let mut t = TestGame::new(2);
            if swirl {
                t.answer(P0, DecisionKind::Option, Answer::Index(3));
                t.enter(P0, "Swirl the Mists");
                t.settle();
            }
            let spell = cast(&mut t, "Ornithopter", &[]);
            let force = t.hand(P0, "Force of Will");
            let fuel = t.hand(P0, fuel);
            t.g.players[P0.idx()].mana_pool = Default::default();
            let options = t.g.cast_options(P0, force);
            let way = options.iter().find(|o| o.alt_cost.is_some()).unwrap();
            let method = way.method.clone();
            let builder = t.cast(P0, force).target(spell).method(method);
            assert_eq!(builder.try_go().is_ok(), red == swirl, "{swirl} {red}");
            assert_eq!(t.zone(fuel) == Zone::Exile, red == swirl);
        }
        for (fuel, red) in [("Dark Ritual", false), ("Lightning Bolt", true)] {
            let mut t = TestGame::new(2);
            if swirl {
                t.answer(P0, DecisionKind::Option, Answer::Index(3));
                t.enter(P0, "Swirl the Mists");
                t.settle();
            }
            // Red or black creatures can't be its target then.
            let bears = t.battlefield(P1, "Grizzly Bears");
            let fuel = [0; 3].map(|_| t.graveyard(P0, fuel));
            let darkness = t.hand(P0, "Spinning Darkness");
            let options = t.g.cast_options(P0, darkness);
            let way = options.iter().find(|o| o.alt_cost.is_some()).unwrap();
            let method = way.method.clone();
            let builder = t.cast(P0, darkness).target(bears).method(method);
            assert_eq!(builder.try_go().is_ok(), red == swirl, "{swirl} {red}");
            for c in fuel {
                assert_eq!(t.zone(c) == Zone::Exile, red == swirl);
            }
        }
    }
}
