//! Item `research-settled-1`, point 4: "put that card there and the rest here" with one verb
//! is one move of all the cards at the same time; a repeated verb, "then" or a separate
//! sentence is two moves, one after the other (interpretation
//! `dig-chosen-then-rest-separate-moves`; Mark Gottlieb on Oath of Druids, Jan 28, 2010; John
//! Carter on Gamekeeper, Dec 10, 2005).
//!
//! It shows with an ability that works from the graveyard as something else enters: Dragon
//! Breath ("When a creature with mana value 6 or greater enters, you may return this card
//! from your graveyard to the battlefield attached to that creature.") and Bloodghast
//! ("Landfall — Whenever a land you control enters, you may return this card from your
//! graveyard to the battlefield.").

use crate::r_p076_common::mana;
use crate::r_residue_counters_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::mana::ManaType;
use mtg_engine::one_move::one_verb_splits;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// P0's library, from the top: `cards`.
fn library(t: &mut TestGame, cards: &[&str]) -> Vec<ObjectId> {
    let mut ids: Vec<ObjectId> = cards.iter().rev().map(|c| t.library_top(P0, c)).collect();
    ids.reverse();
    ids
}

/// P0's Oath of Druids resolves in P0's upkeep with `cards` on top of the library.
fn oath(cards: &[&str], others: &[(PlayerId, &str)]) -> (TestGame, Vec<ObjectId>) {
    supported("Oath of Druids");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Oath of Druids");
    t.battlefield(P1, "Grizzly Bears");
    for (p, c) in others {
        t.battlefield(*p, c);
    }
    let ids = library(&mut t, cards);
    t.answer_targets(P0, &[Entity::Player(P1)]);
    for _ in 0..3 {
        t.answer_yes(P0, true);
    }
    t.advance_to(P0, Step::End);
    t.advance_to(P0, Step::Upkeep);
    t.resolve_all();
    (t, ids)
}

#[test]
fn a_dragon_breath_revealed_with_oath_of_druids_is_in_the_graveyard_as_the_creature_enters() {
    cr!("608.2c", "608.2f", "603.6a");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Dragon Breath");
    // "The player puts that card onto the battlefield and all other cards revealed this way
    // into their graveyard."
    let (t, _) = oath(&["Forest", "Dragon Breath", "Craw Wurm"], &[]);
    let wurm = t.named_on_battlefield("Craw Wurm")[0];
    let breath = t.named_on_battlefield("Dragon Breath");
    assert_eq!(breath.len(), 1, "it triggered");
    assert_eq!(t.obj_now(breath[0]).attached_to, Some(Entity::Object(wurm)));
    assert!(t.in_graveyard(P0, "Forest"));
}

#[test]
fn a_dragon_breath_revealed_with_gamekeeper_isnt_in_the_graveyard_yet() {
    cr!("608.2c", "603.6a");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Gamekeeper");
    // "When this creature dies, you may exile it. If you do, reveal cards from the top of
    // your library until you reveal a creature card. Put that card onto the battlefield and
    // put all other cards revealed this way into your graveyard."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let keeper = t.battlefield(P0, "Gamekeeper");
    library(&mut t, &["Forest", "Dragon Breath", "Craw Wurm"]);
    for _ in 0..3 {
        t.answer_yes(P0, true);
    }
    destroy(&mut t, keeper);
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Craw Wurm").len(), 1);
    assert!(t.in_graveyard(P0, "Dragon Breath"), "it didn't trigger");
    assert!(t.in_graveyard(P0, "Forest"));
}

#[test]
fn a_bloodghast_put_into_the_graveyard_with_the_land_entering_triggers() {
    cr!("608.2c", "608.2f", "603.6a");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Cavalier of Thorns");
    supported("Bloodghast");
    // "When this creature enters, reveal the top five cards of your library. Put a land card
    // from among them onto the battlefield and the rest into your graveyard."
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let ids = library(
        &mut t,
        &["Forest", "Bloodghast", "Hill Giant", "Shock", "Opt"],
    );
    t.answer_choose(P0, &[obj(ids[0])]);
    t.answer_yes(P0, true);
    t.enter(P0, "Cavalier of Thorns");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Forest").len(), 1);
    assert_eq!(t.named_on_battlefield("Bloodghast").len(), 1, "landfall");
    assert_eq!(t.graveyard_size(P0), 3);
}

#[test]
fn a_bloodghast_put_into_the_graveyard_after_the_land_doesnt_trigger() {
    cr!("608.2c", "603.6a");
    interp!("dig-chosen-then-rest-separate-moves");
    // Avenging Druid repeats the verb: "you may reveal cards from the top of your library
    // until you reveal a land card. If you do, put that card onto the battlefield and put all
    // other cards revealed this way into your graveyard." Shigeki, Jukai Visionary has two
    // sentences: "You may put a land card from among them onto the battlefield tapped. Put
    // the rest into your graveyard."
    supported("Avenging Druid");
    let mut t = TestGame::new(2);
    let druid = t.battlefield(P0, "Avenging Druid");
    library(&mut t, &["Bloodghast", "Forest"]);
    for _ in 0..3 {
        t.answer_yes(P0, true);
    }
    attack_with(&mut t, &[(druid, Entity::Player(P1))]);
    t.advance_to(P0, Step::PostcombatMain);
    assert_eq!(t.named_on_battlefield("Forest").len(), 1);
    assert!(t.in_graveyard(P0, "Bloodghast"), "Avenging Druid");

    supported("Shigeki, Jukai Visionary");
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    let shigeki = t.battlefield(P0, "Shigeki, Jukai Visionary");
    t.lands(P0, "Forest", 2);
    let ids = library(&mut t, &["Bloodghast", "Island", "Shock", "Opt"]);
    t.answer_choose(P0, &[obj(ids[1])]);
    t.answer_yes(P0, true);
    t.activate(P0, shigeki, 0, &[]).expect("activated");
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Island").len(), 1);
    assert!(t.in_graveyard(P0, "Bloodghast"), "Shigeki");
}

#[test]
fn a_creature_that_cant_enter_from_the_library_isnt_one_of_the_rest() {
    cr!("608.2c", "608.2f", "101.2");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Grafdigger's Cage");
    // Grafdigger's Cage: "Creature cards in graveyards and libraries can't enter the
    // battlefield." Oath of Druids puts "all other cards revealed this way" into the
    // graveyard: the creature card stays in the library.
    let (t, ids) = oath(&["Forest", "Craw Wurm"], &[(P1, "Grafdigger's Cage")]);
    assert!(t.named_on_battlefield("Craw Wurm").is_empty());
    assert!(t.in_graveyard(P0, "Forest"));
    assert!(!t.in_graveyard(P0, "Craw Wurm"));
    assert_eq!(t.g.player(P0).library.last(), Some(&t.g.current(ids[1])));
}

/// {G}{G}{U}{U}{U}{R}{R}.
fn ultimatum_mana(t: &mut TestGame) {
    mana(t, P0, ManaType::G, 2);
    mana(t, P0, ManaType::U, 3);
    mana(t, P0, ManaType::R, 2);
}

#[test]
fn a_chosen_card_that_cant_enter_is_one_of_the_rest() {
    cr!("608.2c", "608.2d", "101.2", "303.4g");
    interp!("dig-chosen-then-rest-separate-moves");
    interp!("unenterable-aura-not-chosen");
    ruling!(
        "Genesis Ultimatum",
        "If the Aura can’t legally be attached to anything, you can’t choose to put it onto the battlefield; in this case, it would be put into your hand along with any other cards that weren’t put onto the battlefield this way."
    );
    supported("Genesis Ultimatum");
    // "Put any number of permanent cards from among them onto the battlefield and the rest
    // into your hand." With Grafdigger's Cage, a creature card in the library can't enter, so
    // it can't be chosen and it's put into the hand; nor can an Aura that could only enchant
    // that creature or one entering with it. The land enters.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Grafdigger's Cage");
    let ids = library(&mut t, &["Pacifism", "Craw Wurm", "Forest"]);
    let c = t.hand(P0, "Genesis Ultimatum");
    ultimatum_mana(&mut t);
    t.answer_choose(P0, &[obj(ids[2])]);
    t.cast(P0, c).go();
    t.resolve_all();
    let offered: Vec<Vec<Entity>> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if p == P0 => Some(candidates),
            _ => None,
        })
        .collect();
    assert_eq!(offered, [[obj(ids[2])]]);
    assert_eq!(t.named_on_battlefield("Forest").len(), 1);
    assert!(t.in_hand(P0, "Craw Wurm"));
    assert!(t.in_hand(P0, "Pacifism"));
    // A creature entering with the Aura isn't there yet for it to enchant (CR 303.4f).
    let mut t = TestGame::new(2);
    let ids = library(&mut t, &["Pacifism", "Craw Wurm"]);
    let c = t.hand(P0, "Genesis Ultimatum");
    ultimatum_mana(&mut t);
    t.answer_choose(
        P0,
        &ids[1..]
            .iter()
            .map(|o| Entity::Object(*o))
            .collect::<Vec<_>>(),
    );
    t.cast(P0, c).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Craw Wurm").len(), 1);
    assert!(t.in_hand(P0, "Pacifism"));
}

#[test]
fn what_got_there_this_way_is_asked_once_the_cards_have_moved() {
    cr!("608.2c", "118.12", "614.6");
    interp!("dig-chosen-then-rest-separate-moves");
    interp!("put-a-card-this-way-asks-where-it-went");
    supported("Inscribed Tablet");
    supported("Lotus Vale");
    // "Put a land card from among them into your hand and the rest on the bottom of your
    // library in a random order. If you didn't put a card into your hand this way, draw a
    // card."
    for (top, drawn) in [("Forest", 0), ("Shock", 1)] {
        let mut t = TestGame::new(2);
        t.library_top(P0, "Hill Giant");
        library(
            &mut t,
            &[top, "Craw Wurm", "Craw Wurm", "Craw Wurm", "Craw Wurm"],
        );
        let tablet = t.battlefield(P0, "Inscribed Tablet");
        t.lands(P0, "Forest", 1);
        t.activate(P0, tablet, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.in_hand(P0, "Forest"), drawn == 0, "{top}");
        assert_eq!(t.in_hand(P0, "Hill Giant"), drawn == 1, "{top}");
        assert_eq!(t.hand_size(P0), 1, "{top}");
    }
    // Lotus Vale, put onto the battlefield by its own effect ("If this land would enter,
    // sacrifice two untapped lands instead. If you do, put this land onto the battlefield."),
    // is one of the cards put there, not one of the rest.
    let mut t = TestGame::new(2);
    t.lands(P0, "Island", 2);
    let ids = library(&mut t, &["Lotus Vale", "Shock"]);
    let c = t.hand(P0, "Genesis Ultimatum");
    ultimatum_mana(&mut t);
    t.answer_choose(P0, &[Entity::Object(ids[0])]);
    t.cast(P0, c).go();
    t.resolve_all();
    assert_eq!(t.named_on_battlefield("Lotus Vale").len(), 1);
    assert!(t.named_on_battlefield("Island").is_empty());
    assert!(t.in_hand(P0, "Shock"));
    assert!(!t.in_hand(P0, "Lotus Vale"));
}

#[test]
fn a_chosen_land_that_cant_enter_is_one_of_the_rest() {
    cr!("101.2", "608.2c", "608.2d");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Worms of the Earth");
    // Worms of the Earth: "Lands can't enter the battlefield." No land card can be chosen to be
    // put there, so it's one of the rest, whether the text says so with the same verb ("Put a
    // land card from among them onto the battlefield and the rest into your graveyard.") or in
    // the next sentence ("You may put a land card from among them onto the battlefield tapped.
    // Put the rest into your graveyard.").
    for name in ["Cavalier of Thorns", "Shigeki, Jukai Visionary"] {
        supported(name);
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, "Worms of the Earth");
        let ids = library(
            &mut t,
            &["Swamp", "Shock", "Opt", "Hill Giant", "Craw Wurm"],
        );
        t.answer_choose(P0, &[obj(ids[0])]);
        t.answer_yes(P0, true);
        let revealed = if name == "Cavalier of Thorns" {
            t.enter(P0, name);
            5
        } else {
            let shigeki = t.battlefield(P0, name);
            t.lands(P0, "Forest", 2);
            t.activate(P0, shigeki, 0, &[]).expect("activated");
            4
        };
        t.resolve_all();
        assert!(t.named_on_battlefield("Swamp").is_empty(), "{name}");
        assert!(t.in_graveyard(P0, "Swamp"), "{name}");
        assert_eq!(t.graveyard_size(P0), revealed, "{name}");
    }
}

#[test]
fn a_chosen_card_that_cant_enter_as_a_copy_stays_in_the_library() {
    cr!("303.4g", "608.2c", "614.12a", "614.17d");
    interp!("chosen-card-that-cant-enter-as-what-it-would-be");
    ruling!(
        "Mirrormade",
        "If there's nothing legal for Mirrormade to enchant, it stays in its current zone (unless it's a spell, in which case it's put into its owner's graveyard)."
    );
    ruling!(
        "Copy Enchantment",
        "If there's nothing legal for the Aura to enchant, Copy Enchantment stays in its current zone (unless it's a spell, in which case it's put into its owner's graveyard)."
    );
    // "Put any number of permanent cards from among them onto the battlefield and the rest into
    // your hand." One verb: the card was chosen for the battlefield, so it isn't one of the
    // rest. Each of the first two would enter as a copy of Demonic Appetite ("Enchant creature
    // you control"), and its player controls no creature; Clone, as a copy of Dryad Arbor with
    // Worms of the Earth ("Lands can't enter the battlefield").
    let copying = |name: &str| -> TestGame {
        let mut t = TestGame::new(2);
        let copied = if name == "Clone" {
            t.battlefield(P1, "Worms of the Earth");
            t.battlefield(P1, "Dryad Arbor")
        } else {
            let bears = t.battlefield(P1, "Grizzly Bears");
            let aura = t.battlefield(P1, "Demonic Appetite");
            assert!(t.g.attach(aura, obj(bears)));
            aura
        };
        t.answer_yes(P0, true);
        let ids = library(&mut t, &["Shock", name, "Opt"]);
        t.answer_choose(P0, &[obj(ids[1])]);
        t.answer_choose(P0, &[obj(copied)]);
        t
    };
    supported("Demonic Appetite");
    for name in ["Mirrormade", "Copy Enchantment", "Clone"] {
        supported(name);
        let mut t = copying(name);
        let c = t.hand(P0, "Genesis Ultimatum");
        ultimatum_mana(&mut t);
        t.cast(P0, c).go();
        t.resolve_all();
        let last = *t.g.player(P0).library.last().unwrap();
        assert_eq!(t.g.obj(last).chars.name, name, "{name}\n{}", t.dump_log());
        assert!(t.in_hand(P0, "Shock"), "{name}");
        assert!(t.in_hand(P0, "Opt"), "{name}");
        assert!(!t.in_hand(P0, name), "{name}");
    }
    // "You may put a creature card from among them onto the battlefield. Put the rest on the
    // bottom of your library in any order." Another sentence, done once the first has been:
    // Clone wasn't put onto the battlefield, so it's one of the rest.
    supported("Summoning Trap");
    let mut t = copying("Clone");
    cast_new(&mut t, P0, "Summoning Trap", &[]);
    t.resolve_all();
    let library = &t.g.player(P0).library;
    let bottom = library[..7]
        .iter()
        .any(|o| t.g.obj(*o).chars.name == "Clone");
    assert!(bottom, "Summoning Trap\n{}", t.dump_log());
}

#[test]
fn a_grave_troll_doesnt_count_the_cards_put_into_the_graveyard_as_it_enters() {
    cr!("608.2f", "614.12");
    interp!("dig-chosen-then-rest-separate-moves");
    supported("Animal Magnetism");
    supported("Golgari Grave-Troll");
    // "Reveal the top five cards of your library. An opponent chooses a creature card from
    // among them. Put that card onto the battlefield and the rest into your graveyard."
    // Golgari Grave-Troll "enters with a +1/+1 counter on it for each creature card in your
    // graveyard": the one there already, not the two put there at the same time.
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.graveyard(P0, "Grizzly Bears");
    let ids = library(
        &mut t,
        &[
            "Hill Giant",
            "Shock",
            "Golgari Grave-Troll",
            "Craw Wurm",
            "Forest",
        ],
    );
    t.answer_choose(P1, &[obj(ids[2])]);
    cast_new(&mut t, P0, "Animal Magnetism", &[]);
    t.resolve_all();
    let troll = t.named_on_battlefield("Golgari Grave-Troll")[0];
    assert_eq!(plus1(&t, troll), 1);
    for c in ["Hill Giant", "Shock", "Craw Wurm", "Forest"] {
        assert!(t.in_graveyard(P0, c), "{c}");
    }
}

/// The [`mtg_engine::ability::Effect::OneMove`]s in the abilities of `name`'s faces, and the
/// one-verb splits in their texts.
fn joined(def: &mtg_engine::card::CardDef) -> (usize, usize) {
    let mut out = (0, 0);
    for f in &def.faces {
        for a in &f.chars.abilities {
            let n = one_verb_splits(&a.text);
            if n > 0 {
                out.0 += format!("{:?}", a.kind).matches("OneMove(").count();
                out.1 += n;
            }
        }
    }
    out
}

#[test]
fn each_wording_with_one_verb_is_read_as_one_move() {
    cr!("608.2c", "608.2f");
    interp!("dig-chosen-then-rest-separate-moves");
    for name in [
        // "[verb] that card ... and all other cards revealed this way ..."
        "Oath of Druids",
        "Hermit Druid",
        "Animal Magnetism",
        // "a land card from among them ... and the rest ..."
        "Cavalier of Thorns",
        "Tracker's Instincts",
        "Genesis Ultimatum",
        // "N of them ... and the rest/the other ..."
        "Underrealm Lich",
        "Forbidden Alchemy",
        "Tower Geist",
        "Commune with Evil",
        // "all land cards revealed this way ... and the rest ..."
        "Mulch",
        "Your Fate Is Thrice Sealed",
        // "the chosen card(s) ... and the rest/the other ..."
        "Gifts Ungiven",
        "Intuition",
        "Murmurs from Beyond",
        "Selective Adaptation",
        // piles
        "Fact or Fiction",
        "Steam Augury",
        "Boneyard Parley",
    ] {
        supported(name);
        let (joined, splits) = joined(&card(name));
        assert!(splits > 0 && joined > 0, "{name}: {joined} of {splits}");
    }
    for name in [
        // The verb is repeated, or it's another sentence.
        "Gamekeeper",
        "Avenging Druid",
        "Over the Top",
        "Abundance",
        "Shigeki, Jukai Visionary",
        "See the Unwritten",
    ] {
        supported(name);
        assert_eq!(joined(&card(name)), (0, 0), "{name}");
    }
}
