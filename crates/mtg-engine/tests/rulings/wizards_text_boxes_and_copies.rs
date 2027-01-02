//! Exchanged text boxes, copies, and the abilities Koh takes from a card: what Wizards' rules team
//! answered on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p023_common::clone_of;
use crate::r_p108_common::obj;
use crate::r_s01_common::{attack_with, block_and_finish, supported, tokens};
use crate::r_s02_common::{create_token, destroy};
use crate::r_s04_common::{crew, is_creature, next_upkeep};
use crate::r_s06_common::activate_containing;
use crate::r_s25_common::{cast_new, name_now};
use crate::wizards_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::designations::has_prepare_spell;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::counters::PLUS1;
use mtg_engine::*;

const DEADPOOL: &str = "Deadpool, Trading Card";

/// Whether the object (followed across zone changes) has an ability with `text` in it now.
fn says(t: &mut TestGame, id: ObjectId, text: &str) -> bool {
    t.g.recompute();
    let abilities = &t.obj_now(id).chars.abilities;
    abilities.iter().any(|a| a.text.contains(text))
}

fn flies(t: &mut TestGame, id: ObjectId) -> bool {
    t.g.recompute();
    t.obj_now(id).has_keyword(KeywordKind::Flying)
}

/// A line of Deadpool's text box ("At the beginning of your upkeep, you lose 3 life.").
const DEADPOOLS: &str = "you lose 3 life";

/// Deadpool enters under `p`'s control and exchanges his text box ("As Deadpool enters, you may
/// exchange his text box and another creature's.") with that of `other`.
fn deadpool_takes(t: &mut TestGame, p: PlayerId, other: ObjectId) -> ObjectId {
    supported(DEADPOOL);
    t.answer_yes(p, true);
    t.answer_choose(p, &[obj(other)]);
    let deadpool = t.enter(p, DEADPOOL);
    t.settle();
    assert!(!says(t, deadpool, DEADPOOLS) && says(t, other, DEADPOOLS));
    deadpool
}

/// Exchange of Words ("When this enchantment enters, choose two target creatures. For as long as
/// this enchantment remains on the battlefield, exchange the text boxes of those creatures.")
/// enters under P0's control and exchanges those of `a` and `b`.
fn exchange_of_words(t: &mut TestGame, a: ObjectId, b: ObjectId) -> ObjectId {
    supported("Exchange of Words");
    t.answer_targets(P0, &[obj(a), obj(b)]);
    let words = t.enter(P0, "Exchange of Words");
    t.resolve_all();
    t.g.recompute();
    words
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lkvsn5arzk2p (Matt Tabak, Mar 21, 2025):
/// "this token" in an ability that a nontoken object got by copying a token means that object.
/// (700.7 says so since.) A Clone of an Eldrazi Spawn ("Sacrifice this token: Add {C}.") and of a
/// Pest ("When this token dies, you gain 1 life.").
#[test]
fn this_token_is_the_clone_that_says_it() {
    cr!("700.7", "707.2");
    for name in ["Dread Drone", "Pest Infestation", "Clone"] {
        supported(name);
    }
    let mut t = game_of(2);
    t.enter(P0, "Dread Drone");
    t.resolve_all();
    let spawn = tokens(&t, P0);
    assert_eq!(spawn.len(), 2);
    let clone = clone_of(&mut t, P0, spawn[0]);
    assert!(!t.obj_now(clone).is_token());
    assert_eq!(mana(&t, P0), 0);
    activate_containing(&mut t, P0, clone, "Add {C}").unwrap();
    assert_eq!(mana(&t, P0), 1);
    assert!(t.in_graveyard(P0, "Clone"));
    assert_eq!(tokens(&t, P0).len(), 2);

    let mut t = game_of(2);
    rich(&mut t, P0);
    let infestation = t.hand(P0, "Pest Infestation");
    t.cast(P0, infestation).x(1).targets(&[]).go();
    t.resolve_all();
    let pests = tokens(&t, P0);
    assert_eq!(pests.len(), 2);
    let clone = clone_of(&mut t, P0, pests[0]);
    assert!(!t.obj_now(clone).is_token());
    destroy(&mut t, clone);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Clone"));
    assert_eq!(t.life(P0), 21);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lls3na455k2z and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lls4btqjvk22 (Matt Tabak, Apr 2, 2025): the
/// exchange Deadpool makes lasts indefinitely, whichever of the two creatures leaves. That of
/// Exchange of Words ends with the enchantment, and not with a creature either.
#[test]
fn a_text_box_exchanged_with_deadpool_is_kept_when_either_leaves() {
    cr!("611.2a", "612.5");
    ruling!(
        "Exchange of Words",
        "either of the two creatures leaving the battlefield has no effect on the other creature’s text box. The exchange will only end once Exchange of Words is no longer on the battlefield"
    );
    supported("Serra Angel");
    // Deadpool leaves.
    let mut t = game_of(2);
    let angel = t.battlefield(P1, "Serra Angel");
    let deadpool = deadpool_takes(&mut t, P0, angel);
    assert!(flies(&mut t, deadpool) && !flies(&mut t, angel));
    destroy(&mut t, deadpool);
    assert!(t.in_graveyard(P0, DEADPOOL));
    assert!(!flies(&mut t, angel) && says(&mut t, angel, DEADPOOLS));
    // It's the Angel's controller who loses life, in a later turn too.
    t.advance_to(P1, Step::Upkeep);
    t.resolve_all();
    assert_eq!((t.life(P0), t.life(P1)), (20, 17));
    // The Angel leaves.
    let mut t = game_of(2);
    let angel = t.battlefield(P1, "Serra Angel");
    let deadpool = deadpool_takes(&mut t, P0, angel);
    destroy(&mut t, angel);
    assert!(t.in_graveyard(P1, "Serra Angel"));
    assert!(flies(&mut t, deadpool) && !says(&mut t, deadpool, DEADPOOLS));
    next_upkeep(&mut t, P0);
    t.resolve_all();
    assert_eq!(t.life(P0), 20);
    assert!(flies(&mut t, deadpool));
    // Exchange of Words, with a third creature to show what it gives back.
    let mut t = game_of(2);
    let angel = t.battlefield(P1, "Serra Angel");
    let giant = t.battlefield(P1, "Hill Giant");
    let words = exchange_of_words(&mut t, angel, giant);
    assert!(flies(&mut t, giant) && !flies(&mut t, angel));
    destroy(&mut t, angel);
    assert!(flies(&mut t, giant));
    destroy(&mut t, words);
    assert!(!flies(&mut t, giant));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lltd5iurl22z (Matt Tabak, Apr 2, 2025): the
/// exchange changes text and isn't copiable, so a copy of a Deadpool who took a text box has
/// Deadpool's own text, and may make an exchange of its own as it enters.
#[test]
fn a_copy_of_deadpool_has_his_own_text_and_makes_its_own_exchange() {
    cr!("707.2", "612.5", "707.5");
    for exchanges in [false, true] {
        let mut t = game_of(2);
        let angel = t.battlefield(P1, "Serra Angel");
        let deadpool = deadpool_takes(&mut t, P0, angel);
        let sorcerer = t.battlefield(P0, "Prodigal Sorcerer");
        let asked = t.asked().len();
        t.answer_choose(P1, &[obj(deadpool)]);
        t.answer_yes(P1, exchanges);
        if exchanges {
            t.answer_choose(P1, &[obj(sorcerer)]);
        }
        let clone = t.enter(P1, "Clone");
        t.settle();
        assert_eq!(t.obj_now(clone).chars.name, DEADPOOL);
        // Asked about it, the copy's controller.
        assert!(t.asked()[asked..].iter().any(|(p, d)| *p == P1
            && matches!(d, Decision::YesNo { prompt, .. } if prompt.contains("exchanges text boxes"))));
        // Not the Angel's text that the copied Deadpool has.
        assert!(!flies(&mut t, clone) && flies(&mut t, deadpool));
        assert_eq!(says(&mut t, clone, DEADPOOLS), !exchanges);
        assert_eq!(says(&mut t, clone, "deals 1 damage"), exchanges);
        assert_eq!(says(&mut t, sorcerer, DEADPOOLS), exchanges);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3llzpclzc4k2z (Matt Tabak, Apr 5, 2025): Saw
/// in Half on a crewed Vehicle: the tokens are Vehicles that are creatures only once crewed, and
/// then they have half the power and toughness, rounded up (208.3).
#[test]
fn halves_of_a_crewed_vehicle_are_half_its_size_once_crewed() {
    cr!("208.3", "707.9b", "301.7a", "301.7b");
    interp!("base-pt-set-on-a-noncreature-applies-once-it-is-a-creature");
    for name in ["Saw in Half", "Smuggler's Copter"] {
        supported(name);
    }
    let mut t = game_of(2);
    // 3/3, "Crew 1".
    let copter = t.battlefield(P0, "Smuggler's Copter");
    let giant = t.battlefield(P0, "Hill Giant");
    let bears = t.battlefield(P0, "Grizzly Bears");
    assert!(crew(&mut t, P0, copter, &[giant]));
    t.resolve_all();
    assert!(is_creature(&t, copter));
    cast_new(&mut t, P0, "Saw in Half", &[obj(copter)]);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Smuggler's Copter"));
    let halves = tokens(&t, P0);
    assert_eq!(halves.len(), 2);
    for half in &halves {
        assert!(!is_creature(&t, *half));
        assert!(is_a(&mut t, *half, "Vehicle"));
    }
    assert!(crew(&mut t, P0, halves[0], &[bears]));
    t.resolve_all();
    assert!(is_creature(&t, halves[0]) && !is_creature(&t, halves[1]));
    assert_eq!(t.pt(halves[0]), (2, 2));
}

/// The same with a copy effect whose exception gives another size: Mindlink Mech ("Whenever this
/// Vehicle becomes crewed for the first time each turn, until end of turn, this Vehicle becomes a
/// copy of target nonlegendary creature that crewed it this turn, except it's 4/3, it's a Vehicle
/// artifact in addition to its other types, and it has flying.") crewed by a crewed Smuggler's
/// Copter, a 3/3, is a 4/3.
#[test]
fn mindlink_mech_crewed_by_a_crewed_vehicle_is_a_4_3_copy_of_it() {
    cr!("208.3", "707.9b", "301.7b");
    supported("Mindlink Mech");
    let mut t = game_of(2);
    let mech = t.battlefield(P0, "Mindlink Mech");
    let copter = t.battlefield(P0, "Smuggler's Copter");
    let giant = t.battlefield(P0, "Hill Giant");
    assert!(crew(&mut t, P0, copter, &[giant]));
    t.resolve_all();
    assert_eq!(t.pt(copter), (3, 3));
    assert!(crew(&mut t, P0, mech, &[copter]));
    t.answer_targets(P0, &[obj(copter)]);
    t.resolve_all();
    assert_eq!(name_now(&t, mech), "Smuggler's Copter", "{}", t.dump_log());
    assert!(is_creature(&t, mech) && is_a(&mut t, mech, "Vehicle"));
    assert_eq!(t.pt(mech), (4, 3));
    // Its own loot ability, which the Mech has as a copy.
    assert!(says(&mut t, mech, "draw a card"));
}

/// Goblin Glasswright ("This creature enters prepared.") // Craft with Pride ({R} sorcery: "Create a
/// Treasure token.").
const GLASSWRIGHT: &str = "Goblin Glasswright // Craft with Pride";

fn treasures(t: &TestGame) -> usize {
    let permanents = t.g.permanents();
    permanents
        .filter(|o| o.chars.has_subtype("Treasure"))
        .count()
}

/// The posts for the next two tests, by Matt Tabak: Apr 6, 2026
/// (https://bsky.app/profile/wotcmatt.bsky.social/post/3mitqknwsck2x and replies): a prepare spell
/// isn't part of the text box that Exchange of Words or Deadpool exchanges, and stays with its
/// creature; a prepared creature stays prepared, and the copy of its spell can be cast. May 8, 2026
/// (https://bsky.app/profile/wotcmatt.bsky.social/post/3mledyoo5ac25), shown that the inset frame is
/// "within" the text box (now 723.1): the rules "probably aren't as clear as they could be", and the
/// next one suggests two text boxes.
#[test]
fn a_prepared_creature_stays_prepared_as_its_text_box_is_exchanged() {
    cr!("723.1", "723.2", "723.3c", "612.5");
    interp!("prepare-spell-stays-as-text-boxes-are-exchanged");
    supported(GLASSWRIGHT);
    for with_deadpool in [false, true] {
        let mut t = game_of(2);
        let goblin = t.enter(P0, GLASSWRIGHT);
        t.settle();
        let copy = t.obj_now(goblin).prepared.expect("it enters prepared");
        let other = if with_deadpool {
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(goblin)]);
            let deadpool = t.enter(P0, DEADPOOL);
            t.settle();
            assert!(says(&mut t, goblin, DEADPOOLS));
            deadpool
        } else {
            let angel = t.battlefield(P0, "Serra Angel");
            exchange_of_words(&mut t, goblin, angel);
            assert!(flies(&mut t, goblin));
            angel
        };
        // The other creature says now that it enters prepared, but has no prepare spell.
        assert!(says(&mut t, other, "enters prepared"));
        assert!(!says(&mut t, goblin, "enters prepared"));
        assert!(t.obj_now(other).prepared.is_none());
        let other = t.g.current(other);
        assert!(!has_prepare_spell(&t.g, other));
        // The Goblin has its own, is still prepared, and its copy can be cast.
        let goblin = t.g.current(goblin);
        assert!(has_prepare_spell(&t.g, goblin));
        assert_eq!(t.obj_now(goblin).prepared, Some(copy));
        rich(&mut t, P0);
        t.cast(P0, copy).go();
        t.resolve_all();
        assert_eq!(treasures(&t), 1, "{}", t.dump_log());
        assert!(t.obj_now(goblin).prepared.is_none());
    }
}

/// See above. Paradox Shaper: "At the beginning of your upkeep, if this creature isn't prepared, it
/// becomes prepared." With that text a creature without a prepare spell can't become prepared, and
/// the Shaper has lost its way of becoming prepared.
#[test]
fn a_creature_that_got_the_text_of_a_preparation_creature_cant_become_prepared() {
    cr!("723.2a", "723.2", "723.3a", "612.5");
    interp!("prepare-spell-stays-as-text-boxes-are-exchanged");
    supported("Paradox Shaper");
    for exchanged in [true, false] {
        let mut t = game_of(2);
        let shaper = t.battlefield(P0, "Paradox Shaper");
        let giant = t.battlefield(P0, "Hill Giant");
        if exchanged {
            exchange_of_words(&mut t, shaper, giant);
        }
        assert_eq!(says(&mut t, giant, "becomes prepared"), exchanged);
        next_upkeep(&mut t, P0);
        t.resolve_all();
        assert!(t.obj_now(giant).prepared.is_none());
        assert_eq!(t.obj_now(shaper).prepared.is_some(), !exchanged);
    }
}

/// See above: two preparation creatures exchange their text boxes, Goblin Glasswright and Paradox
/// Shaper. Each keeps its own prepare spell and gets the other's way of becoming prepared: the
/// Goblin becomes prepared in the upkeep, if it isn't any more, with Craft with Pride.
#[test]
fn two_preparation_creatures_exchange_their_ways_of_becoming_prepared() {
    cr!("723.2a", "723.3a", "723.3c", "612.5");
    interp!("prepare-spell-stays-as-text-boxes-are-exchanged");
    for still_prepared in [true, false] {
        let mut t = game_of(2);
        let goblin = t.enter(P0, GLASSWRIGHT);
        t.settle();
        let copy = t.obj_now(goblin).prepared.expect("it enters prepared");
        if !still_prepared {
            rich(&mut t, P0);
            t.cast(P0, copy).go();
            t.resolve_all();
        }
        let shaper = t.battlefield(P0, "Paradox Shaper");
        exchange_of_words(&mut t, goblin, shaper);
        assert!(says(&mut t, goblin, "becomes prepared"));
        assert!(says(&mut t, shaper, "enters prepared"));
        for id in [goblin, shaper] {
            assert!(has_prepare_spell(&t.g, id));
        }
        next_upkeep(&mut t, P0);
        // ("... if this creature isn't prepared ...")
        assert_eq!(t.stack_len(), usize::from(!still_prepared));
        t.resolve_all();
        let now = t.obj_now(goblin).prepared.expect("prepared");
        assert_eq!(now == copy, still_prepared);
        assert_eq!(name_now(&t, now), "Craft with Pride");
        assert!(t.obj_now(shaper).prepared.is_none());
    }
}

/// See above: whatever gives a creature the words, it can become prepared only if it has a prepare
/// spell. Agatha's Soul Cauldron gives Harmonized Trio's ability ("{T}, Tap two untapped creatures
/// you control: This creature becomes prepared.") to Hill Giant, which still can't, and to Goblin
/// Glasswright, which becomes prepared with its own spell.
#[test]
fn an_ability_of_a_preparation_card_prepares_only_what_has_a_prepare_spell() {
    cr!("723.2a", "723.3a", "723.3c");
    supported("Agatha's Soul Cauldron");
    supported("Harmonized Trio");
    for (name, spell) in [
        ("Hill Giant", None),
        (GLASSWRIGHT, Some("Craft with Pride".to_string())),
    ] {
        let mut t = game_of(2);
        let cauldron = t.battlefield(P0, "Agatha's Soul Cauldron");
        let trio = t.graveyard(P0, "Harmonized Trio // Brainstorm");
        let creature = t.battlefield(P0, name);
        t.battlefield(P0, "Grizzly Bears");
        t.battlefield(P0, "Gray Ogre");
        assert!(t.obj_now(creature).prepared.is_none());
        // "{T}: Exile target card from a graveyard. When a creature card is exiled this way, put a
        // +1/+1 counter on target creature you control."
        t.answer_targets(P0, &[obj(trio)]);
        t.answer_targets(P0, &[obj(creature)]);
        t.activate(P0, cauldron, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.counters(creature, PLUS1), 1);
        ready(&mut t, creature);
        activate_containing(&mut t, P0, creature, "becomes prepared").unwrap();
        t.resolve_all();
        let prepared = t.obj_now(creature).prepared;
        assert_eq!(prepared.map(|copy| name_now(&t, copy)), spell);
    }
}

/// See above: Deadpool takes the text box of Lluwen ("Lluwen enters prepared." "Exile a creature card
/// from your graveyard: Lluwen becomes prepared. ..."). With it he can't become prepared, and nor
/// with Skycoach Waypoint ("{3}, {T}: Target creature becomes prepared. (Only creatures with prepare
/// spells can become prepared.)"), which still prepares Lluwen.
#[test]
fn deadpool_with_lluwens_text_cant_become_prepared_and_lluwen_can() {
    cr!("723.2a", "723.3a", "612.5");
    interp!("prepare-spell-stays-as-text-boxes-are-exchanged");
    supported("Lluwen, Exchange Student");
    supported("Skycoach Waypoint");
    let mut t = game_of(2);
    let lluwen = t.battlefield(P0, "Lluwen, Exchange Student // Pest Friend");
    t.graveyard(P0, "Grizzly Bears");
    let deadpool = deadpool_takes(&mut t, P0, lluwen);
    assert!(!says(&mut t, lluwen, "becomes prepared"));
    activate_containing(&mut t, P0, deadpool, "becomes prepared").unwrap();
    t.resolve_all();
    assert!(t.in_exile("Grizzly Bears"));
    for id in [deadpool, lluwen] {
        assert!(t.obj_now(id).prepared.is_none());
    }
    rich(&mut t, P0);
    for (id, can) in [(deadpool, false), (lluwen, true)] {
        let waypoint = t.battlefield(P0, "Skycoach Waypoint");
        t.answer_targets(P0, &[obj(id)]);
        activate_containing(&mut t, P0, waypoint, "becomes prepared").unwrap();
        t.resolve_all();
        assert_eq!(t.obj_now(id).prepared.is_some(), can);
    }
}

/// See above: the exchange isn't copiable. A Clone of the Goblin that got Serra Angel's text has the
/// Goblin's own text and prepare spell, and enters prepared; a Clone of the Angel that says "This
/// creature enters prepared." flies and doesn't.
#[test]
fn clones_of_creatures_with_exchanged_text_boxes_have_their_own_text_and_spell() {
    cr!("707.2", "723.2b", "723.3a", "612.5");
    let mut t = game_of(2);
    let goblin = t.enter(P0, GLASSWRIGHT);
    t.settle();
    let angel = t.battlefield(P0, "Serra Angel");
    exchange_of_words(&mut t, goblin, angel);
    assert!(flies(&mut t, goblin) && !flies(&mut t, angel));
    let clone = clone_of(&mut t, P0, goblin);
    assert!(!flies(&mut t, clone));
    let copy = t.obj_now(clone).prepared.expect("it enters prepared");
    assert_ne!(Some(copy), t.obj_now(goblin).prepared);
    assert_eq!(name_now(&t, copy), "Craft with Pride");
    let clone = clone_of(&mut t, P0, angel);
    assert!(flies(&mut t, clone) && t.obj_now(clone).prepared.is_none());
}

const KOH: &str = "Koh, the Face Stealer";

/// Koh ("Pay 1 life: Choose a creature card exiled with Koh. Koh has all activated and triggered
/// abilities of the last chosen card."), and the cards named, which died and are exiled with Koh.
fn koh_with(exiled: &[&str]) -> (TestGame, ObjectId, Vec<ObjectId>) {
    supported(KOH);
    let mut t = game_of(2);
    let koh = t.battlefield(P0, KOH);
    let mut cards = Vec::new();
    for name in exiled {
        supported(name);
        let c = t.battlefield(P1, name);
        t.answer_yes(P0, true);
        destroy(&mut t, c);
        t.resolve_all();
        let c = t.g.current(c);
        assert_eq!(t.zone(c), Zone::Exile);
        cards.push(c);
    }
    (t, koh, cards)
}

/// Koh's controller pays 1 life to choose `card`, and that ability alone resolves.
fn choose(t: &mut TestGame, koh: ObjectId, card: ObjectId) {
    t.answer_choose(P0, &[obj(card)]);
    activate_containing(t, P0, koh, "Choose a creature card").unwrap();
    t.g.resolve_top();
    t.g.recompute();
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m52mek5tt22z and
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m52ott543c2r (Matt Tabak, Nov 7, 2025),
/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m6klaesics2b (Nov 26, 2025): choosing the
/// same card again, at once or after another card, gives Koh the same ability as before, so one that
/// "triggers only once each turn" isn't reset. Baron Bertram Graywater: "Whenever one or more
/// tokens you control enter, create a 1/1 black Vampire Rogue creature token with lifelink. This
/// ability triggers only once each turn."
#[test]
fn choosing_the_same_card_again_doesnt_reset_an_ability_that_triggers_once_each_turn() {
    cr!("607.2d");
    interp!("abilities-of-a-card-chosen-again-are-the-same");
    let rogues = |t: &TestGame| {
        let ids = tokens(t, P0);
        let is_rogue = |id: &&ObjectId| t.obj(**id).chars.has_subtype("Rogue");
        ids.iter().filter(is_rogue).count()
    };
    // Chosen again in response to the ability; after another card, in response and later.
    for (in_response, between) in [(true, false), (true, true), (false, true), (false, false)] {
        let (mut t, koh, cards) = koh_with(&["Baron Bertram Graywater", "Prodigal Sorcerer"]);
        let (baron, sorcerer) = (cards[0], cards[1]);
        choose(&mut t, koh, baron);
        create_token(&mut t, P0, "Treasure");
        t.settle();
        assert_eq!(t.stack_len(), 1, "the Baron's ability");
        if !in_response {
            t.resolve_all();
            assert_eq!(rogues(&t), 1);
        }
        if between {
            choose(&mut t, koh, sorcerer);
            assert!(says(&mut t, koh, "deals 1 damage"));
            assert!(!says(&mut t, koh, "Vampire Rogue"));
        }
        choose(&mut t, koh, baron);
        assert!(says(&mut t, koh, "Vampire Rogue"));
        // (In response: the Vampire token itself enters with the Baron chosen anew.)
        t.resolve_all();
        create_token(&mut t, P0, "Treasure");
        t.resolve_all();
        assert_eq!(rogues(&t), 1, "{in_response} {between}: {}", t.dump_log());
        // It triggers again the next turn.
        t.advance_to(P1, Step::PrecombatMain);
        create_token(&mut t, P0, "Treasure");
        t.resolve_all();
        assert_eq!(rogues(&t), 2);
    }
}

/// The second of those posts says the same of an exhaust ability already activated. Sabotage
/// Strategist: "Exhaust — {5}{U}{U}: Put three +1/+1 counters on this creature."
#[test]
fn choosing_the_same_card_again_doesnt_reset_an_exhaust_ability() {
    cr!("702.177a", "602.5c", "607.2d");
    interp!("abilities-of-a-card-chosen-again-are-the-same");
    let names = [
        "Sabotage Strategist",
        "Prodigal Sorcerer",
        "Greenbelt Guardian",
    ];
    let (mut t, koh, cards) = koh_with(&names);
    rich(&mut t, P0);
    choose(&mut t, koh, cards[0]);
    activate_containing(&mut t, P0, koh, "three +1/+1 counters").unwrap();
    t.resolve_all();
    assert_eq!(t.counters(koh, PLUS1), 3);
    choose(&mut t, koh, cards[0]);
    assert!(says(&mut t, koh, "three +1/+1 counters"));
    assert!(activate_containing(&mut t, P0, koh, "three +1/+1 counters").is_err());
    choose(&mut t, koh, cards[1]);
    choose(&mut t, koh, cards[0]);
    assert!(says(&mut t, koh, "three +1/+1 counters"));
    assert!(activate_containing(&mut t, P0, koh, "three +1/+1 counters").is_err());
    // Another card's ("Exhaust — {3}{G}: Put three +1/+1 counters on this creature.") is another.
    choose(&mut t, koh, cards[2]);
    activate_containing(&mut t, P0, koh, "three +1/+1 counters").unwrap();
    t.resolve_all();
    assert_eq!(t.counters(koh, PLUS1), 6);
}

/// https://bsky.app/profile/wotcjess.bsky.social/post/3moyl7wr4u22e (Jess Dunks, Jun 23, 2026): Koh
/// gets the triggered ability that decayed stands for from Rot-Curse Rakshasa. (The other ability
/// of decayed, "This creature can't block", is static, so Koh doesn't get that.)
#[test]
fn koh_has_the_triggered_ability_of_decayed_and_not_the_static_one() {
    cr!("702.147a", "604.1", "603.1");
    for chosen in [true, false] {
        let (mut t, koh, cards) = koh_with(&["Rot-Curse Rakshasa"]);
        if chosen {
            choose(&mut t, koh, cards[0]);
        }
        attack_with(&mut t, &[(koh, pl(P1))]);
        block_and_finish(&mut t, P1, &[]);
        assert_eq!(t.life(P1), 14);
        t.resolve_all();
        assert_eq!(t.in_graveyard(P0, KOH), chosen, "{}", t.dump_log());
        // Blocking.
        let (mut t, koh, cards) = koh_with(&["Rot-Curse Rakshasa"]);
        if chosen {
            choose(&mut t, koh, cards[0]);
        }
        let bears = t.battlefield(P1, "Grizzly Bears");
        let life = t.life(P0);
        t.set_step(P1, Step::BeginningOfCombat);
        t.attack(&[(bears, pl(P0))], &[(koh, bears)]);
        assert_eq!(t.life(P0), life);
        assert!(!t.on_battlefield(bears), "killed by Koh, who blocked");
        t.resolve_all();
        assert!(t.on_battlefield(koh));
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lzjxcxybgc2c (Matt Tabak, Sep 23, 2025): the
/// copy Shiko ("When Shiko enters, exile target nonland card with mana value 3 or less from your
/// graveyard. Copy it, then you may cast the copy without paying its mana cost.") makes of Gwen
/// Stacy, a modal double-faced card of mana value 2, has both faces, and either can be cast:
/// Ghost-Spider too, whose mana value is 5.
#[test]
fn either_face_of_shikos_copy_of_a_modal_double_faced_card_can_be_cast() {
    cr!("712.8b", "707.12", "202.3");
    supported("Shiko, Paragon of the Way");
    supported("Gwen Stacy // Ghost-Spider");
    for (face, name, pt) in [(0, "Gwen Stacy", (2, 1)), (1, "Ghost-Spider", (4, 4))] {
        let mut t = game_of(2);
        islands_on_top(&mut t, P0, 3);
        let gwen = t.graveyard(P0, "Gwen Stacy // Ghost-Spider");
        t.answer_targets(P0, &[obj(gwen)]);
        t.answer_yes(P0, true);
        t.answer(P0, DecisionKind::Option, Answer::Index(face));
        t.enter(P0, "Shiko, Paragon of the Way");
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(name).len(), 1, "{}", t.dump_log());
        let it = t.named_on_battlefield(name)[0];
        assert!(t.obj_now(it).is_token());
        assert_eq!(t.pt(it), pt);
        assert_eq!(t.zone(gwen), Zone::Exile);
    }
}
