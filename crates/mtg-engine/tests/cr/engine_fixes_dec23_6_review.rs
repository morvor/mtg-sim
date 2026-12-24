//! Review of the engine fixes of `engine_fixes_dec23_6.rs`: further boards for its points (cards
//! that were a melded permanent before, copies of Primal Clay, cards returned to a hand or
//! discarded into a hidden zone, spells cast from an opponent's hand, payments with several mana
//! abilities that cost mana, spells and optional costs that could be paid for).

use crate::engine_fixes_dec23_6::check;
use crate::r601_audit_common::{can_cast, offered_x_max, untapped_lands, x_of};
use crate::r614_audit_common::{cast_resolve, mana_for, obj, supported};
use mtg_engine::card::card;
use mtg_engine::decision::Decision;
use mtg_engine::game::Variant;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn main_phase() -> TestGame {
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// `cards` melded into `back` under `p`'s control.
fn melded(t: &mut TestGame, p: PlayerId, cards: [&str; 2], back: &str) -> ObjectId {
    let [a, b] = cards.map(|c| t.exile(p, c));
    let one = merge::meld(&mut t.g, a, b, card(back), p).expect("meld");
    t.g.recompute();
    t.g.flush_events();
    t.resolve_all();
    one
}

const RATS: [&str; 2] = ["Graf Rats", "Midnight Scavengers"];

fn objects(ids: &[ObjectId]) -> Vec<Entity> {
    ids.iter().map(|o| obj(*o)).collect()
}

// --- 1. Cards that were a melded permanent before --------------------------------------------

/// The cards of a melded permanent of `p` that died earlier this turn.
fn died(t: &mut TestGame, p: PlayerId, cards: [&str; 2], back: &str) -> Vec<ObjectId> {
    let one = melded(t, p, cards, back);
    t.g.destroy(one, None);
    t.settle();
    t.resolve_all();
    let v = t.g.player(p).graveyard.clone();
    assert_eq!(v.len(), 2, "{}", t.dump_log());
    v
}

/// The cards of a Chittering Host of `p`'s an Unsummon returned to their hand.
fn returned(t: &mut TestGame, p: PlayerId) -> Vec<ObjectId> {
    let host = melded(t, p, RATS, "Chittering Host");
    cast_resolve(t, P1, "Unsummon", &[obj(host)]);
    let v = t.g.player(p).hand.clone();
    assert_eq!(v.len(), 2, "{}", t.dump_log());
    v
}

#[test]
fn cards_in_a_graveyard_that_were_a_melded_permanent_are_counted_each() {
    cr!("400.7", "713.8c", "713.8e");
    // "... you may exile one or more creature cards from your graveyard. When you do, each
    // other creature gets -X/-X until end of turn, where X is the number of cards exiled this
    // way."
    let mut t = main_phase();
    let both = died(&mut t, P0, RATS, "Chittering Host");
    let wall = t.battlefield(P1, "Ancient Brontodon");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &objects(&both));
    cast_resolve(&mut t, P0, "Specter of Mortality", &[]);
    assert_eq!(t.graveyard_size(P0), 0, "{}", t.dump_log());
    assert_eq!(t.pt(wall), (7, 7), "{}", t.dump_log());
    // "Each player may exile any number of cards from their graveyard. Then each player loses
    // 1 life for each card in their graveyard."
    let mut t = main_phase();
    let both = died(&mut t, P0, RATS, "Chittering Host");
    t.library_top(P0, "Island");
    t.answer_choose(P0, &objects(&both));
    cast_resolve(&mut t, P0, "Grave Consequences", &[]);
    assert_eq!(t.life(P0), 20, "{}", t.dump_log());
    // "Return X target cards with different mana values from your graveyard to your hand. If
    // eight or more cards were returned to your hand this way, your life total becomes equal
    // to your starting life total."
    let mut t = main_phase();
    let mut eight = died(&mut t, P0, RATS, "Chittering Host");
    for name in [
        "Ornithopter",
        "Shock",
        "Trained Armodon",
        "Hill Giant",
        "Craw Wurm",
        "Ancient Brontodon",
    ] {
        eight.push(t.graveyard(P0, name));
    }
    t.g.players[0].life = 3;
    t.lands(P0, "Forest", 11);
    let rest = t.hand(P0, "Long Rest");
    let cast = t.cast(P0, rest).x(8);
    cast.targets(&objects(&eight)).go();
    t.resolve_all();
    assert_eq!((t.hand_size(P0), t.life(P0)), (8, 20), "{}", t.dump_log());
    // "For each permanent type, return up to one card of that type from your graveyard to the
    // battlefield. You lose 3 life for each card returned this way."
    let mut t = main_phase();
    let urza = ["Urza, Lord Protector", "The Mightstone and Weakstone"];
    let both = died(&mut t, P0, urza, "Urza, Planeswalker");
    let named = |t: &TestGame, name: &str| {
        let is = |o: &&ObjectId| t.g.obj(**o).chars.name == name;
        *both.iter().find(is).expect("in the graveyard")
    };
    let [creature, artifact] = urza.map(|n| named(&t, n));
    t.answer_choose(P0, &[obj(artifact)]);
    t.answer_choose(P0, &[obj(creature)]);
    cast_resolve(&mut t, P0, "Revival Experiment", &[]);
    assert!(t.on_battlefield(artifact) && t.on_battlefield(creature));
    assert_eq!(t.life(P0), 14, "{}", t.dump_log());
}

#[test]
fn cards_in_a_hand_that_were_a_melded_permanent_are_counted_each() {
    cr!("400.7", "713.8c", "713.8e");
    ruling!(
        "Scent of Nightshade",
        "You reveal cards, and thereby the value of X, on resolution."
    );
    // "Reveal any number of black cards in your hand. Target creature gets -X/-X until end of
    // turn, where X is the number of cards revealed this way."
    for n in [1, 2] {
        let mut t = main_phase();
        let both = returned(&mut t, P0);
        let wall = t.battlefield(P1, "Ancient Brontodon");
        t.answer_choose(P0, &objects(&both[..n]));
        cast_resolve(&mut t, P0, "Scent of Nightshade", &[obj(wall)]);
        let left = 9 - n as i32;
        assert_eq!(t.pt(wall), (left, left), "{}", t.dump_log());
    }
    // "Draw four cards, then choose X cards in your hand and discard the rest." (X is 0.)
    let mut t = main_phase();
    returned(&mut t, P0);
    for _ in 0..4 {
        t.library_top(P0, "Island");
    }
    cast_resolve(&mut t, P0, "Breakthrough", &[]);
    assert_eq!(t.hand_size(P0), 0, "{}", t.dump_log());
    // "Exile any number of cards from your hand face down. Put that many cards from the top of
    // your library into your hand."
    let mut t = main_phase();
    let both = returned(&mut t, P0);
    for _ in 0..4 {
        t.library_top(P0, "Island");
    }
    let rack = t.battlefield(P0, "Scroll Rack");
    t.lands(P0, "Island", 1);
    t.answer_choose(P0, &objects(&both));
    t.activate(P0, rack, 0, &[]).unwrap();
    t.resolve_all();
    let hand = t.g.player(P0).hand.iter();
    let names: Vec<_> = hand.map(|o| t.g.obj(*o).chars.name.as_str()).collect();
    assert_eq!(names, ["Island", "Island"], "{}", t.dump_log());
}

#[test]
fn choosing_a_card_that_was_part_of_a_melded_permanent_chooses_that_card_only() {
    cr!("400.7", "713.8c");
    for k in [0, 1] {
        // "Target player reveals their hand. You choose a nonland card from it. That player
        // discards that card."
        for name in ["Drill Bit", "Thoughtseize"] {
            let mut t = main_phase();
            let both = returned(&mut t, P1);
            t.answer_choose(P0, &[obj(both[k])]);
            cast_resolve(&mut t, P0, name, &[Entity::Player(P1)]);
            assert_eq!(t.g.player(P1).hand, [both[1 - k]], "{name} {k}");
        }
        // "Target player chooses a card in their hand and discards the rest."
        let mut t = main_phase();
        let both = returned(&mut t, P0);
        t.answer_choose(P0, &[obj(both[k])]);
        cast_resolve(&mut t, P0, "Monomania", &[Entity::Player(P0)]);
        assert_eq!(t.g.player(P0).hand, [both[k]], "{k}: {}", t.dump_log());
        // "Each opponent chooses a creature card in their graveyard. Put those cards onto the
        // battlefield under your control."
        let mut t = main_phase();
        let both = died(&mut t, P1, RATS, "Chittering Host");
        t.answer_choose(P1, &[obj(both[k])]);
        cast_resolve(&mut t, P0, "Dredge the Mire", &[]);
        assert_eq!(t.graveyard_size(P1), 1, "{k}: {}", t.dump_log());
        assert!(t.on_battlefield(both[k]), "{k}: {}", t.dump_log());
    }
    // "If {U} was spent to cast this spell, return up to one target creature to its owner's
    // hand. If {B} was spent to cast this spell, target player reveals their hand, you choose
    // a nonland card from it, then that player discards that card." The spell itself returned
    // the melded permanent, and still chooses one card.
    for pick in RATS {
        let mut t = main_phase();
        let host = melded(&mut t, P1, RATS, "Chittering Host");
        t.lands(P0, "Island", 2);
        t.lands(P0, "Swamp", 2);
        let grasp = t.hand(P0, "River's Grasp");
        t.cast(P0, grasp).target(host).target(P1).go();
        // The two cards become the next two objects as the spell resolves.
        let next = t.g.objects.len() + usize::from(pick == RATS[1]);
        t.answer_choose(P0, &[obj(ObjectId(next as u32))]);
        t.resolve_all();
        assert_eq!(t.hand_size(P1), 1, "{pick}: {}", t.dump_log());
        assert_eq!(t.graveyard_size(P1), 1, "{pick}: {}", t.dump_log());
        assert!(t.in_graveyard(P1, pick), "{pick}: {}", t.dump_log());
    }
}

#[test]
fn a_melded_commander_put_into_the_command_zone_is_one_card_fewer_returned() {
    cr!("713.8e", "903.9b", "903.9c");
    ruling!(
        "Paradoxical Outcome",
        "If a melded or merged permanent is returned to your hand this way, you'll draw a card for each of its components that are cards."
    );
    let angels = ["Bruna, the Fading Light", "Gisela, the Broken Blade"];
    for commander in 0..2 {
        for command in [false, true] {
            let mut t = main_phase();
            t.g.config.variant = Variant::Commander;
            let cards = angels.map(|c| t.exile(P0, c));
            t.g.objects[cards[commander].0 as usize].is_commander = true;
            let back = card("Brisela, Voice of Nightmares");
            let brisela = merge::meld(&mut t.g, cards[0], cards[1], back, P0).expect("meld");
            t.g.recompute();
            t.g.flush_events();
            t.resolve_all();
            for _ in 0..3 {
                t.library_top(P0, "Island");
            }
            mana_for(&mut t, P0, "Paradoxical Outcome");
            let outcome = t.hand(P0, "Paradoxical Outcome");
            t.answer_yes(P0, command);
            t.answer_targets(P0, &[obj(brisela)]);
            t.cast(P0, outcome).go();
            t.resolve_all();
            // Each card returned, and one drawn for each.
            let returned = if command { 1 } else { 2 };
            assert_eq!(t.hand_size(P0), 2 * returned, "{}", t.dump_log());
            assert_eq!(t.g.command.len(), 2 - returned, "{}", t.dump_log());
        }
    }
}

#[test]
fn creatures_that_died_are_read_as_they_last_existed_on_the_battlefield() {
    cr!("608.2h", "713.8c", "713.8e");
    ruling!(
        "The Skullspore Nexus",
        "Use the power of the nontoken creatures that died as they last existed on the battlefield"
    );
    // A 5/5 (a Grizzly Bears with three +1/+1 counters) and a Chittering Host with one, 6/7:
    // the two creatures' total power is 11.
    let mut t = main_phase();
    t.battlefield(P0, "The Skullspore Nexus");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let host = melded(&mut t, P0, RATS, "Chittering Host");
    t.g.add_counters(obj(bears), types::counters::PLUS1, 3, None);
    t.g.recompute();
    let total = t.pt(bears).0 + t.pt(host).0;
    cast_resolve(&mut t, P0, "Damnation", &[]);
    let dinosaur = t.named_on_battlefield("Fungus Dinosaur Token");
    assert_eq!(dinosaur.len(), 1, "{}", t.dump_log());
    assert_eq!(t.pt(dinosaur[0]), (total, total), "{}", t.dump_log());
}

// --- 4. The choice of a copy of Primal Clay --------------------------------------------------

#[test]
fn a_vesuvan_shapeshifter_keeps_its_choice_once_it_no_longer_is_the_copy() {
    // "As this creature enters or is turned face up, you may choose another creature on the
    // battlefield. If you do, until this creature is turned face down, it becomes a copy of
    // that creature, except ..."
    cr!("613.2a", "614.12", "614.1e", "611.2b", "707.2");
    interp!("as-enters-choice-outlasts-the-copy-effect");
    ruling!(
        "Vesuvan Shapeshifter",
        "Any \"As [this creature] enters the battlefield\" or \"[This creature] enters the battlefield with\" abilities of the copied creature will also work."
    );
    ruling!(
        "Aquamorph Entity",
        "or a Vesuvan Shapeshifter turns face up as a copy of one, the controller of the creature entering gets to make the choice"
    );
    use mtg_engine::facedown::{turn_face_down, turn_face_up};
    use mtg_engine::keywords::KeywordKind::Flying;
    for (name, pick, pt, flying) in [
        ("Aquamorph Entity", 1, (1, 5), false),
        ("Primal Clay", 1, (2, 2), true),
    ] {
        // The copy it is as it enters, or (only the Entity's choice is also made then) as it's
        // turned face up.
        for turned_up in [false, true] {
            if turned_up && name == "Primal Clay" {
                continue;
            }
            let mut t = TestGame::new(2);
            t.set_step(P1, Step::PrecombatMain);
            t.answer(P1, DecisionKind::Option, Answer::Index(0));
            let copied = cast_resolve(&mut t, P1, name, &[]);
            let copied = t.g.current(copied);
            let bears = t.battlefield(P1, "Grizzly Bears");
            t.set_step(P0, Step::PrecombatMain);
            t.answer_choose(P0, &[obj(if turned_up { bears } else { copied })]);
            t.answer(P0, DecisionKind::Option, Answer::Index(pick));
            let shapeshifter = cast_resolve(&mut t, P0, "Vesuvan Shapeshifter", &[]);
            let shapeshifter = t.g.current(shapeshifter);
            if turned_up {
                assert!(turn_face_down(&mut t.g, shapeshifter));
                t.settle();
                t.answer_choose(P0, &[obj(copied)]);
                assert!(turn_face_up(&mut t.g, shapeshifter, true));
                t.settle();
            }
            let what = format!("{name} {turned_up}");
            assert_eq!(t.obj(shapeshifter).chars.name.as_str(), name, "{what}");
            assert_eq!(t.pt(shapeshifter), pt, "{what}");
            assert!(turn_face_down(&mut t.g, shapeshifter));
            t.settle();
            assert_eq!(t.pt(shapeshifter), (2, 2), "{what}");
            // Turned face up without copying anything, it's of the size chosen; as a copy of
            // Grizzly Bears, a copy effect later than the choice, it's a 2/2 without flying.
            t.answer_choose(P0, &[]);
            assert!(turn_face_up(&mut t.g, shapeshifter, true));
            t.settle();
            let now = t.obj(shapeshifter);
            assert_eq!(now.chars.name.as_str(), "Vesuvan Shapeshifter", "{what}");
            assert_eq!(now.has_keyword(Flying), flying, "{what}");
            assert_eq!(t.pt(shapeshifter), pt, "{what}");
            assert!(turn_face_down(&mut t.g, shapeshifter));
            t.settle();
            t.answer_choose(P0, &[obj(bears)]);
            assert!(turn_face_up(&mut t.g, shapeshifter, true));
            t.settle();
            assert!(!t.obj(shapeshifter).has_keyword(Flying), "{what}");
            assert_eq!(t.pt(shapeshifter), (2, 2), "{what}");
        }
    }
}

// --- 5. Cards returned to a hand this way ----------------------------------------------------

#[test]
fn only_what_got_to_the_hand_was_returned_to_the_hand_this_way() {
    cr!("608.2c", "614.6", "903.9b", "704.5d");
    interp!("put-a-card-this-way-asks-where-it-went");
    ruling!(
        "The Eagles Are Coming!",
        "Any creature tokens that were returned to your hand are counted by the delayed triggered ability. You'll get a Bird Soldier token for each of them."
    );
    // P0's commander Isamaru and another creature of theirs are returned; Isamaru goes to the
    // command zone instead if `command`.
    for command in [false, true] {
        let board = |other: &str| {
            let mut t = main_phase();
            t.g.config.variant = Variant::Commander;
            let hound = t.battlefield(P0, "Isamaru, Hound of Konda");
            t.g.obj_mut(hound).is_commander = true;
            let second = match other {
                "Goblin Token" => {
                    cast_resolve(&mut t, P0, "Dragon Fodder", &[]);
                    t.named_on_battlefield(other)[0]
                }
                _ => t.battlefield(P0, other),
            };
            t.answer_yes(P0, command);
            (t, [obj(hound), obj(second)])
        };
        let hands = usize::from(!command);
        // "Return any number of target nonland, nontoken permanents you control to their
        // owners' hands. Draw a card for each card returned to your hand this way."
        let (mut t, both) = board("Grizzly Bears");
        for _ in 0..3 {
            t.library_top(P0, "Island");
        }
        mana_for(&mut t, P0, "Paradoxical Outcome");
        let outcome = t.hand(P0, "Paradoxical Outcome");
        t.answer_targets(P0, &both);
        t.cast(P0, outcome).go();
        t.resolve_all();
        assert_eq!(t.g.command.len(), usize::from(command));
        assert_eq!(t.hand_size(P0), 2 * (1 + hands), "{}", t.dump_log());
        // "Return one or two target nonland permanents to their owners' hands. Then if you
        // control a Merfolk, create a 1/1 white and blue Merfolk creature token for each
        // permanent returned to its owner's hand this way."
        let (mut t, both) = board("Goblin Token");
        t.battlefield(P0, "Merfolk of the Pearl Trident");
        mana_for(&mut t, P0, "Wanderwine Farewell");
        let farewell = t.hand(P0, "Wanderwine Farewell");
        t.cast(P0, farewell).targets(&both).go();
        t.resolve_all();
        let merfolk = t.named_on_battlefield("Merfolk Token").len();
        assert_eq!(merfolk, 1 + hands, "{}", t.dump_log());
        // "Return any number of target creatures you own to your hand [kicked]. At the
        // beginning of the next upkeep, create a 4/4 white Bird Soldier creature token with
        // flying for each creature returned to your hand this way."
        let (mut t, both) = board("Goblin Token");
        mana_for(&mut t, P0, "The Eagles Are Coming!");
        t.lands(P0, "Plains", 4);
        let eagles = t.hand(P0, "The Eagles Are Coming!");
        t.cast(P0, eagles).kicked(true).targets(&both).go();
        t.resolve_all();
        assert!(!t.on_battlefield(both[1].object().unwrap()));
        t.advance_to(P1, Step::Upkeep);
        t.resolve_all();
        let birds = t.named_on_battlefield("Bird Soldier Token").len();
        assert_eq!(birds, 1 + hands, "{}", t.dump_log());
    }
}

// --- 3. Discarded cards put into a hidden zone ------------------------------------------------

/// What happens to the cards a player discards.
#[derive(Clone, Copy, Debug, PartialEq)]
enum To {
    Graveyard,
    /// "... discard it, but you may put it on top of your library instead of into your
    /// graveyard": not revealed.
    LibraryOfLeng,
    /// "If a card would be put into enchanted player's graveyard from anywhere, instead that
    /// card is revealed and put on the bottom of that player's library."
    WheelOfSunAndMoon,
}

use To::*;

/// `p` has `hand` in their hand, and what they discard goes where `to` says.
fn discarding(p: PlayerId, hand: &[&str], to: To) -> (TestGame, Vec<ObjectId>) {
    let mut t = main_phase();
    for _ in 0..3 {
        t.library_top(P0, "Island");
        t.library_top(P1, "Island");
    }
    match to {
        Graveyard => {}
        LibraryOfLeng => {
            t.battlefield(p, "Library of Leng");
        }
        WheelOfSunAndMoon => {
            t.lands(P0, "Plains", 2);
            let wheel = t.hand(P0, "Wheel of Sun and Moon");
            t.cast(P0, wheel).target(p).go();
            t.resolve_all();
        }
    }
    let ids: Vec<ObjectId> = hand.iter().map(|c| t.hand(p, c)).collect();
    // (Library of Leng's option.)
    for _ in ids.iter().filter(|_| to == LibraryOfLeng) {
        t.answer_yes(p, true);
    }
    (t, ids)
}

fn in_library(t: &TestGame, card: ObjectId) -> bool {
    matches!(t.g.obj(t.g.current(card)).zone, object::Zone::Library(_))
}

#[test]
fn a_card_discarded_onto_the_library_is_a_card_discarded_this_way() {
    cr!("701.9c");
    ruling!(
        "Library of Leng",
        "The ability replaces the normal discard action with a discard action"
    );
    for to in [Graveyard, LibraryOfLeng, WheelOfSunAndMoon] {
        // "Each other player discards a card. You draw a card for each card discarded this way."
        let (mut t, ids) = discarding(P1, &["Hill Giant"], to);
        cast_resolve(&mut t, P0, "Syphon Mind", &[]);
        assert_eq!(in_library(&t, ids[0]), to != Graveyard, "{to:?}");
        assert_eq!(t.hand_size(P0), 1, "{to:?} {}", t.dump_log());
        // "Target opponent discards two cards. If fewer than two cards were discarded this way,
        // you draw cards equal to the difference."
        let (mut t, _) = discarding(P1, &["Hill Giant", "Forest"], to);
        cast_resolve(&mut t, P0, "Skull Raid", &[Entity::Player(P1)]);
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 0), "{to:?}");
        // "... each opponent discards a card. For each opponent who can't, you draw a card."
        let (mut t, _) = discarding(P1, &["Hill Giant"], to);
        cast_resolve(&mut t, P0, "Refurbished Familiar", &[]);
        assert_eq!((t.hand_size(P0), t.hand_size(P1)), (0, 0), "{to:?}");
        // "... discard your hand. Each opponent sacrifices a creature of their choice for each
        // card discarded this way."
        let (mut t, _) = discarding(P0, &["Hill Giant", "Forest"], to);
        for _ in 0..3 {
            t.battlefield(P1, "Grizzly Bears");
        }
        cast_resolve(&mut t, P0, "Malfegor", &[]);
        let left = t.named_on_battlefield("Grizzly Bears").len();
        assert_eq!(left, 1, "{to:?} {}", t.dump_log());
        // "... then draws as many cards as they discarded this way."
        let (mut t, _) = discarding(P1, &["Hill Giant", "Forest"], to);
        cast_resolve(&mut t, P0, "Forget", &[Entity::Player(P1)]);
        assert_eq!(t.hand_size(P1), 2, "{to:?} {}", t.dump_log());
    }
}

#[test]
fn a_discarded_card_revealed_on_its_way_to_a_hidden_zone_is_known() {
    cr!("701.9c", "701.50a", "608.2h");
    ruling!("Wheel of Sun and Moon", "they are instead all revealed");
    for to in [Graveyard, LibraryOfLeng, WheelOfSunAndMoon] {
        // Only Library of Leng's card has undefined characteristics.
        let known = to != LibraryOfLeng;
        for card in ["Hill Giant", "Forest"] {
            let land = card == "Forest";
            let what = format!("{to:?}, {card}");
            // Connive.
            let (mut t, ids) = discarding(P0, &[card], to);
            t.answer_choose(P0, &[obj(ids[0])]);
            let informant = cast_resolve(&mut t, P0, "Raffine's Informant", &[]);
            let counters = t.counters(t.g.current(informant), types::counters::PLUS1);
            assert_eq!(counters == 1, known && !land, "{what}");
            // "This creature deals damage to that player equal to that card's mana value."
            let (mut t, _) = discarding(P1, &[card], to);
            t.answer_targets(P0, &[Entity::Player(P1)]);
            cast_resolve(&mut t, P0, "Hellhole Rats", &[]);
            let damage = 20 - t.life(P1);
            assert_eq!(damage, if known && !land { 4 } else { 0 }, "{what}");
            // "... You gain 3 life for each land card discarded this way."
            let (mut t, _) = discarding(P1, &[card], to);
            cast_resolve(&mut t, P0, "Gerrard's Verdict", &[Entity::Player(P1)]);
            assert_eq!(t.life(P0) == 23, known && land, "{what}");
            // "Whenever an opponent discards a creature card, create a 2/2 black Zombie
            // creature token."
            let (mut t, _) = discarding(P1, &[card], to);
            t.battlefield(P0, "Waste Not");
            cast_resolve(&mut t, P0, "Mind Rot", &[Entity::Player(P1)]);
            let zombies = t.named_on_battlefield("Zombie Token").len();
            assert_eq!(zombies == 1, known && !land, "{what}");
        }
    }
}

#[test]
fn a_card_revealed_as_its_discarded_is_known_wherever_it_goes() {
    cr!("701.9c", "701.20a");
    ruling!(
        "Library of Leng",
        "the card is not revealed unless the spell or ability requiring the discard specifically says it is"
    );
    ruling!(
        "Nephalia Academy",
        "When you apply Nephalia Academy\u{2019}s effect, the card was still discarded."
    );
    let zombies = |t: &TestGame| t.named_on_battlefield("Zombie Token").len();
    // "Target opponent reveals their hand. You choose a card from it. That player discards that
    // card.": Library of Leng's card was revealed.
    let (mut t, ids) = discarding(P1, &["Hill Giant"], LibraryOfLeng);
    t.battlefield(P0, "Waste Not");
    t.answer_choose(P0, &[obj(ids[0])]);
    cast_resolve(&mut t, P0, "Coercion", &[Entity::Player(P1)]);
    assert!(in_library(&t, ids[0]), "{}", t.dump_log());
    assert_eq!(zombies(&t), 1, "{}", t.dump_log());
    // "Your opponents play with their hands revealed.", and "Play with the top card of your
    // library revealed."
    for (p, shows) in [(P0, "Telepathy"), (P1, "Courser of Kruphix")] {
        let (mut t, ids) = discarding(P1, &["Hill Giant"], LibraryOfLeng);
        t.battlefield(p, shows);
        t.battlefield(P0, "Waste Not");
        cast_resolve(&mut t, P0, "Mind Rot", &[Entity::Player(P1)]);
        assert!(in_library(&t, ids[0]), "{shows}: {}", t.dump_log());
        assert_eq!(zombies(&t), 1, "{shows}: {}", t.dump_log());
    }
    // "... you may reveal that card and put it on top of your library instead", and "If
    // Darksteel Colossus would be put into a graveyard from anywhere, reveal Darksteel Colossus
    // and shuffle it into its owner's library instead."
    for (card, academy, damage) in [("Hill Giant", true, 4), ("Darksteel Colossus", false, 11)] {
        let (mut t, ids) = discarding(P1, &[card], Graveyard);
        if academy {
            t.battlefield(P1, "Nephalia Academy");
            t.answer_yes(P1, true);
        }
        t.battlefield(P0, "Waste Not");
        t.answer_targets(P0, &[Entity::Player(P1)]);
        cast_resolve(&mut t, P0, "Hellhole Rats", &[]);
        assert!(in_library(&t, ids[0]), "{card}: {}", t.dump_log());
        assert_eq!((20 - t.life(P1), zombies(&t)), (damage, 1), "{card}");
    }
}

#[test]
fn a_card_discarded_into_a_hidden_zone_cant_be_found_there() {
    cr!("400.7j", "701.9c", "608.2h");
    ruling!(
        "Necropotence",
        "If a discarded card isn\u{2019}t put into your graveyard"
    );
    for to in [Graveyard, LibraryOfLeng, WheelOfSunAndMoon] {
        let there = to == Graveyard;
        // "... draw a card, then discard a card. If there are four or more chorus counters on
        // Malcolm, you may cast the discarded card without paying its mana cost."
        let (mut t, ids) = discarding(P0, &["Hill Giant"], to);
        let malcolm = t.battlefield(P0, "Malcolm, Alluring Scoundrel");
        t.g.add_counters(obj(malcolm), "chorus", 4, None);
        t.answer_choose(P0, &[obj(ids[0])]);
        if to != LibraryOfLeng {
            t.answer_yes(P0, true);
        }
        t.set_step(P0, Step::BeginningOfCombat);
        t.answer(
            P0,
            DecisionKind::Attackers,
            Answer::Attackers(vec![(malcolm, Entity::Player(P1))]),
        );
        t.advance_to(P0, Step::CombatDamage);
        t.resolve_all();
        assert_eq!(t.on_battlefield(ids[0]), there, "{to:?} {}", t.dump_log());
        assert_eq!(in_library(&t, ids[0]), !there, "{to:?} {}", t.dump_log());
        // "Whenever you discard a card, exile that card from your graveyard.", though the card
        // may be revealed on top of the library.
        for courser in [false, true] {
            let (mut t, ids) = discarding(P0, &["Hill Giant"], to);
            t.battlefield(P0, "Necropotence");
            if courser {
                t.battlefield(P0, "Courser of Kruphix");
            }
            cast_resolve(&mut t, P0, "Mind Rot", &[Entity::Player(P0)]);
            assert_eq!(t.g.exile.len(), there as usize, "{to:?} {}", t.dump_log());
            assert_eq!(in_library(&t, ids[0]), !there, "{to:?} {}", t.dump_log());
        }
        // "Whenever you discard a creature card, you may pay {2}{U}. If you do, create a tapped
        // token that's a copy of that card, except it's a 4/4 black Zombie.": it's copied as it
        // last existed, once it's known that a creature card was discarded.
        let (mut t, _) = discarding(P0, &["Serra Angel"], to);
        t.battlefield(P0, "Hashaton, Scarab's Fist");
        t.lands(P0, "Island", 3);
        for _ in 0..2 {
            t.answer_yes(P0, true);
        }
        cast_resolve(&mut t, P0, "Mind Rot", &[Entity::Player(P0)]);
        let made = t.named_on_battlefield("Serra Angel");
        assert_eq!(made.len(), (to != LibraryOfLeng) as usize, "{to:?}");
        for token in made {
            assert_eq!(t.pt(token), (4, 4));
            assert!(t.obj(token).chars.has_subtype("Zombie"), "{to:?}");
        }
        // "You may choose an artifact or creature card with mana value 1 you discarded this way
        // ...": a card in the library isn't among the choices.
        let (mut t, ids) = discarding(P0, &["Llanowar Elves"], to);
        let kayla = t.battlefield(P0, "Queen Kayla bin-Kroog");
        t.lands(P0, "Island", 4);
        t.answer_choose_moved(P0, &[obj(ids[0])]);
        t.activate(P0, kayla, 0, &[]).unwrap();
        t.resolve_all();
        assert_eq!(t.on_battlefield(ids[0]), there, "{to:?} {}", t.dump_log());
        let elves = |c: &Entity| {
            c.object()
                .is_some_and(|o| !t.g.is_live(o) && t.g.obj(o).stand_in.is_some())
        };
        let offered = |(_, d): &(PlayerId, Decision)| matches!(d, Decision::ChooseEntities { candidates, .. } if candidates.iter().any(elves));
        assert!(!t.asked().iter().any(offered), "{to:?} {:?}", t.asked());
    }
}

// --- 8. Spells cast from an opponent's hand --------------------------------------------------

#[test]
fn an_effect_about_your_hand_isnt_about_an_opponents() {
    cr!("402.1", "118.9", "101.2", "601.3", "305.1");
    ruling!(
        "Access Maze",
        "The spells you cast using Access Maze's ability have an alternative cost that's paying life equal to their mana value."
    );
    // P0's Sen Triplets: "... You may play lands and cast spells from that player's hand this
    // turn."
    let sen_triplets = || {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Sen Triplets");
        t.advance_to(P0, Step::Upkeep);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        t.resolve_all();
        t.advance_to(P0, Step::PrecombatMain);
        t
    };
    let castable = |t: &mut TestGame, id: ObjectId| {
        t.g.turn.priority = Some(P0);
        t.g.legal_actions(P0)
            .iter()
            .any(|a| matches!(a, mtg_engine::decision::Action::Cast { card, .. } if *card == id))
    };
    for whose in [P0, P1] {
        let own = whose == P0;
        // "Once each turn, you may pay {0} rather than pay the mana cost for a colorless spell
        // you cast from your hand."
        let mut t = sen_triplets();
        t.battlefield(P0, "Darksteel Monolith");
        let colorless = t.hand(whose, "Ulamog, the Ceaseless Hunger");
        assert_eq!(castable(&mut t, colorless), own, "{whose:?}");
        // "Once during each of your turns, you may cast a spell from your hand by paying life
        // equal to its mana value rather than paying its mana cost."
        let mut t = sen_triplets();
        let room = t.battlefield(P0, "Cramped Vents // Access Maze");
        assert!(mtg_engine::rooms::unlock(&mut t.g, room, 1, P0));
        t.settle();
        let giant = t.hand(whose, "Hill Giant");
        assert_eq!(castable(&mut t, giant), own, "{whose:?}");
        // "You can't play lands or cast spells from your hand."
        let mut t = sen_triplets();
        t.battlefield(P0, "Experimental Frenzy");
        let (giant, forest) = (t.hand(whose, "Hill Giant"), t.hand(whose, "Forest"));
        mana_for(&mut t, P0, "Hill Giant");
        assert_eq!(castable(&mut t, giant), !own, "{whose:?}");
        assert_eq!(t.play_land(P0, forest).is_ok(), !own, "{whose:?}");
        // "... Until your next turn, players may play cards they exiled this way, and they
        // can't play cards from their hand."
        let mut t = sen_triplets();
        let vessel = t.battlefield(P0, "Memory Vessel");
        let (giant, forest) = (t.hand(whose, "Hill Giant"), t.hand(whose, "Forest"));
        t.activate(P0, vessel, 0, &[]).unwrap();
        t.resolve_all();
        mana_for(&mut t, P0, "Hill Giant");
        assert_eq!(castable(&mut t, giant), !own, "{whose:?}");
        assert_eq!(t.play_land(P0, forest).is_ok(), !own, "{whose:?}");
    }
}

#[test]
fn a_spell_cast_from_an_opponents_graveyard_isnt_cast_from_yours() {
    cr!("400.3", "601.2a", "603.2");
    // "Whenever Wrexial deals combat damage to a player, you may cast target instant or sorcery
    // card from that player's graveyard without paying its mana cost."; "Whenever you cast a
    // spell from your graveyard, draw a card." (Secrets of the Dead); "Whenever a player casts a
    // spell from a graveyard, draw a card." (River Kelpie).
    supported("Wrexial, the Risen Deep");
    for (watcher, any) in [("Secrets of the Dead", false), ("River Kelpie", true)] {
        supported(watcher);
        let mut t = main_phase();
        let wrexial = t.battlefield(P0, "Wrexial, the Risen Deep");
        t.battlefield(P0, watcher);
        // "Draw a card. Flashback {2}{U}" in P0's graveyard, "~ deals 3 damage to target player
        // or planeswalker." in P1's.
        let think = t.graveyard(P0, "Think Twice");
        let spike = t.graveyard(P1, "Lava Spike");
        t.answer_targets(P0, &[obj(spike)]);
        t.answer_yes(P0, true);
        t.answer_targets(P0, &[Entity::Player(P1)]);
        let attack = vec![(wrexial, Entity::Player(P1))];
        t.answer(P0, DecisionKind::Attackers, Answer::Attackers(attack));
        let hand = t.hand_size(P0);
        t.advance_to(P0, Step::CombatDamage);
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - 5 - 3, "{watcher}: {}", t.dump_log());
        assert_eq!(t.hand_size(P0) - hand, usize::from(any), "{watcher}");
        t.advance_to(P0, Step::PostcombatMain);
        t.lands(P0, "Island", 3);
        let hand = t.hand_size(P0);
        t.cast(P0, think)
            .method(CastMethod::Keyword(keywords::KeywordKind::Flashback))
            .go();
        t.resolve_all();
        assert_eq!(t.hand_size(P0) - hand, 2, "{watcher}: {}", t.dump_log());
    }
}

// --- 9. Payments with several mana abilities that cost mana ------------------------------------

#[test]
fn a_mana_ability_that_costs_mana_pays_for_another() {
    cr!("605.3a", "601.2g", "106.4");
    // "{U/R}, {T}: Add {U}{U}, {U}{R}, or {R}{R}." makes the {U} for "{W/U}, {T}: Add {W}{W},
    // {W}{U}, or {U}{U}.", also if none of the mana it makes is needed otherwise.
    let lands = ["Mystic Gate", "Cascade Bluffs", "Mountain"];
    check(
        &lands,
        &["{W}", "{W}{W}{U}", "{W}{U}{R}", "{C}{C}{R}"],
        &["{W}{W}{U}{1}", "{W}{C}", "{B}"],
    );
    let mut t = main_phase();
    for land in lands {
        t.battlefield(P0, land);
    }
    let giant = t.battlefield(P1, "Hill Giant");
    let swords = t.hand(P0, "Swords to Plowshares");
    assert!(can_cast(&mut t, P0, swords, CastMethod::Normal));
    t.cast(P0, swords).target(obj(giant)).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 23);
    // "{2}, {T}: Add one mana of any color."
    check(
        &["Celestial Prism", "Izzet Signet", "Forest"],
        &["{B}", "{U}{R}"],
        &["{B}{1}", "{C}"],
    );
    // Three in a row: the Swamp pays for the Izzet Signet, that for the Dimir Signet, and that
    // for the Mossfire Valley.
    check(
        &["Izzet Signet", "Dimir Signet", "Mossfire Valley", "Swamp"],
        &["{R}{W/U}{R}{G}", "{R}{R}{G}{B}"],
        &["{R}{R}{G}{G}", "{5}"],
    );
    let signets = ["Izzet", "Golgari", "Selesnya", "Boros", "Dimir"].map(|s| format!("{s} Signet"));
    let mut all: Vec<&str> = signets.iter().map(|s| s.as_str()).collect();
    all.push("Wastes");
    check(&all, &["{1}{W}{U}{B}{R}{G}"], &["{7}", "{C}{W}"]);
}

#[test]
fn a_mana_ability_that_costs_mana_is_activated_more_than_once() {
    cr!("605.3a", "601.2g", "106.4");
    // "{T}: Add {G}." "{1}: Add {R} or {W}." and "{T}: Add {C}{C}."
    check(
        &["Skyshroud Elf", "Sol Ring"],
        &["{1}{R}{R}", "{R}{W}{R}", "{G}{R}{W}"],
        &["{R}{R}{R}{1}", "{U}"],
    );
    // "{T}: Add three mana of any one color.": one {U} for a Signet, whose {G} pays for the
    // other, or one for each.
    check(
        &["Selesnya Signet", "Golgari Signet", "Gilded Lotus"],
        &["{R/G}{B/W}{W}{U}{G}", "{U}{U}{B}{G}{W}"],
        &["{U}{U}{U}{G}", "{U}{R}"],
    );
}

#[test]
fn the_permanent_that_gives_the_mana_ability_is_sacrificed_after_one_that_pays_for_a_signet() {
    cr!("605.3b", "604.2", "611.3a");
    // "All Slivers have 'Sacrifice this permanent: Add {B}{B}.'": the Metallic Sliver first,
    // for the Signet's {1}, then the Basal Sliver.
    for slivers in [
        ["Basal Sliver", "Metallic Sliver"],
        ["Metallic Sliver", "Basal Sliver"],
    ] {
        check(
            &[&slivers[..], &["Izzet Signet"]].concat(),
            &["{U}{R}{B}{B}{B}", "{B}{B}{B}{B}"],
            &["{U}{R}{B}{B}{B}{B}"],
        );
    }
    // "All Slivers have '{T}: Add one mana of any color.'": both are tapped for mana first.
    check(
        &["Basal Sliver", "Gemhide Sliver"],
        &["{G}{R}{B}{B}{B}{B}"],
        &["{G}{R}{W}{B}{B}{B}"],
    );
}

#[test]
fn a_creature_tapped_for_mana_may_then_be_sacrificed() {
    cr!("118.3", "601.2g", "601.2h", "605.3a");
    ruling!(
        "Village Rites",
        "You must sacrifice exactly one creature to cast this spell"
    );
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // "{T}, Tap an untapped creature you control: Add one mana of any color.", and "As an
    // additional cost to cast this spell, sacrifice a creature."
    let rites = ["Springleaf Drum", "Grizzly Bears"];
    let reap = ["Swamp", "Springleaf Drum", "Grizzly Bears"];
    for (mine, spell) in [(&rites[..], "Village Rites"), (&reap[..], "Altar's Reap")] {
        assert!(listed(mine, &[], &[], spell), "{spell}");
        assert!(!listed(&mine[..mine.len() - 1], &[], &[], spell), "{spell}");
        let (mut t, card) = with_spell(mine, &[], &[], spell);
        t.cast(P0, card).go();
        t.resolve_all();
        assert!(t.in_graveyard(P0, "Grizzly Bears"), "{spell}");
        assert_eq!(t.hand_size(P0), 2, "{spell}");
    }
    // One creature is sacrificed for {W}, and the other tapped for {W} and then exiled.
    let mine = ["Springleaf Drum", "Phyrexian Altar"];
    let mine = times(4, "Plains", &[&mine[..], &["Grizzly Bears"; 2]].concat());
    assert!(listed(&mine, &[], &[], "Fear of Abduction"));
    assert!(!listed(&mine[1..], &[], &[], "Fear of Abduction"));
    let (mut t, fear) = with_spell(&mine, &[], &[], "Fear of Abduction");
    t.cast(P0, fear).go();
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    assert!(t.in_exile("Grizzly Bears"));
    // Sacrificed for mana: to another mana ability, or to its own.
    let altar = "Ashnod's Altar";
    check(
        &["Springleaf Drum", altar, "Grizzly Bears"],
        &["{C}{C}{U}"],
        &["{4}", "{C}{C}{C}"],
    );
    check(
        &["Springleaf Drum", "Springleaf Drum", altar, "Grizzly Bears"],
        &["{C}{C}{U}"],
        &["{4}"],
    );
    check(&["Jaspera Sentinel", "Blood Pet"], &["{U}{B}"], &["{U}{U}"]);
    check(
        &["Survivors' Encampment", "Thermopod"],
        &["{U}{R}"],
        &["{U}{R}{1}"],
    );
}

#[test]
fn a_creature_sacrificed_for_mana_isnt_there_to_be_tapped() {
    cr!("601.2g", "601.2h", "702.78a", "118.3");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // Two Mountains, Springleaf Drum and "Sacrifice a Goblin: Add {R}." pay for Burn Trail.
    // Its conspire cost taps the two Giants, so the Drum must tap the Goblin before it's
    // sacrificed.
    let mine = ["Skirk Prospector", "Hill Giant", "Hill Giant"];
    let mine = [&mine[..], &["Springleaf Drum", "Mountain", "Mountain"]].concat();
    for giants in [2, 1] {
        let (mut t, trail) = with_spell(&mine[..], &[], &[], "Burn Trail");
        if giants == 1 {
            let giant = t.named_on_battlefield("Hill Giant")[0];
            t.g.obj_mut(giant).tapped = true;
            t.g.recompute();
        }
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, trail).target(Entity::Player(P1)).go();
        let conspire = offers(&t).iter().any(|(name, _)| name.contains("conspire"));
        assert_eq!(conspire, giants == 2);
        assert!(t.in_graveyard(P0, "Skirk Prospector"));
        t.settle();
        t.resolve_all();
        assert_eq!(t.life(P1), 20 - 3 * giants, "{}", t.dump_log());
    }
}

#[test]
fn an_untapped_creature_to_be_sacrificed_isnt_tapped_for_mana() {
    cr!("601.2g", "602.2b", "118.3");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // "Sacrifice an untapped creature: Enchanted creature gets +2/+0 until end of turn.", for
    // {2} more with Suppression Field: a Mountain, and a creature tapped for mana by its own
    // ability or by Springleaf Drum's.
    for (mine, can) in [
        (&["Llanowar Elves"][..], false),
        (&["Llanowar Elves", "Memnite"], true),
        (&["Springleaf Drum", "Memnite"], false),
        (&["Springleaf Drum", "Memnite", "Memnite"], true),
    ] {
        let mut t = main_phase();
        let giant = t.battlefield(P1, "Hill Giant");
        let betrothed = t.battlefield(P0, "Betrothed of Fire");
        t.attach(betrothed, obj(giant));
        for name in ["Suppression Field", "Mountain"].iter().chain(mine) {
            t.battlefield(P0, name);
        }
        t.settle();
        t.g.turn.priority = Some(P0);
        let listed =
            t.g.legal_actions(P0)
                .iter()
                .any(|a| matches!(a, Action::Activate { source, .. } if *source == betrothed));
        assert_eq!(listed, can, "{mine:?}");
        assert_eq!(t.activate(P0, betrothed, 0, &[]).is_ok(), can, "{mine:?}");
    }
}

// --- 10. What could be paid for -----------------------------------------------------------------

/// P0's main phase, with `mine` on the battlefield (`theirs`: P1's), `hand` in P0's hand and
/// the card `spell` there too.
fn with_spell(mine: &[&str], theirs: &[&str], hand: &[&str], spell: &str) -> (TestGame, ObjectId) {
    supported(spell);
    let mut t = main_phase();
    for name in mine {
        t.battlefield(P0, name);
    }
    for name in theirs {
        t.battlefield(P1, name);
    }
    for name in hand {
        t.hand(P0, name);
    }
    let spell = t.hand(P0, spell);
    t.settle();
    (t, spell)
}

/// Whether P0 could cast the card `spell` of [`with_spell`].
fn listed(mine: &[&str], theirs: &[&str], hand: &[&str], spell: &str) -> bool {
    let (mut t, spell) = with_spell(mine, theirs, hand, spell);
    can_cast(&mut t, P0, spell, CastMethod::Normal)
}

/// The optional costs P0 was offered, each with the most times it could be paid.
fn offers(t: &TestGame) -> Vec<(String, Option<u32>)> {
    let offer = |(_, d): &(PlayerId, Decision)| match d {
        Decision::OptionalCost { name, max, .. } => Some((name.clone(), *max)),
        _ => None,
    };
    t.asked().iter().filter_map(offer).collect()
}

/// `n` times the card `name`, and `more`.
fn times<'a>(n: usize, name: &'a str, more: &[&'a str]) -> Vec<&'a str> {
    let mut all = vec![name; n];
    all.extend(more);
    all
}

#[test]
fn a_spell_must_be_payable_with_one_of_its_modes_whatever_is_spliced_onto_it() {
    cr!("700.2h", "702.172a", "601.2b", "601.2h", "702.47a");
    ruling!(
        "Jailbreak Scheme",
        "You must choose at least one of the listed modes and pay its associated additional cost in order to cast a spell with spree."
    );
    interp!("castability-is-optimistic");
    // {U}, "+ {3} — ...", "+ {2} — ...". Everdream: "Splice onto instant or sorcery {2}{U}".
    for hand in [&[][..], &["Everdream"], &["Everdream", "Splicer's Skill"]] {
        for (islands, castable) in [(1, false), (2, false), (3, true)] {
            let mine = times(islands, "Island", &["Memnite"]);
            assert_eq!(
                listed(&mine, &[], hand, "Jailbreak Scheme"),
                castable,
                "{islands} Islands, {hand:?}"
            );
        }
    }
}

#[test]
fn an_additional_cost_is_offered_only_if_a_mode_could_be_paid_for_too() {
    cr!("700.2h", "702.172a", "601.2b", "601.2f", "601.2h", "702.47a", "702.56a");
    interp!("unaffordable-choices-arent-offered");
    // Trash the Town {G}, "+ {2} — ...", "+ {1} — ...", "+ {1} — ...", and Everdream's splice
    // cost {2}{U}: at least five mana.
    for (forests, offered) in [(2, false), (3, false), (4, true)] {
        let mine = times(forests, "Forest", &["Island", "Memnite"]);
        let (mut t, spell) = with_spell(&mine, &[], &["Everdream"], "Trash the Town");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, spell).go();
        let splice = || ("splice".to_string(), Some(1));
        let all: Vec<_> = offers(&t).into_iter().map(|(n, _)| (n, Some(1))).collect();
        assert_eq!(all, Vec::from_iter(offered.then(splice)), "{forests}");
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0) - hand, usize::from(offered), "{forests}");
    }
    // Djinn Illuminatus: "Each instant and sorcery spell you cast has replicate. The replicate
    // cost is equal to its mana cost." Jailbreak Scheme with a mode that costs {2} and the
    // rest of the mana for replicate's {U}.
    for (islands, most) in [(3, None), (4, Some(1)), (5, Some(2))] {
        let mine = times(islands, "Island", &["Djinn Illuminatus"]);
        let (mut t, spell) = with_spell(&mine, &[], &[], "Jailbreak Scheme");
        let all = Answer::Number(most.unwrap_or(0).into());
        t.answer(P0, DecisionKind::OptionalCost, all);
        t.cast(P0, spell).go();
        let asked: Vec<_> = offers(&t).into_iter().map(|(_, max)| max).collect();
        assert_eq!(asked, Vec::from_iter(most.map(Some)), "{islands} Islands");
        assert_eq!(untapped_lands(&t, P0), 0, "{islands} Islands");
    }
}

#[test]
fn x_is_a_mana_value_that_can_be_sacrificed() {
    cr!("107.3a", "601.2b", "601.2h", "118.3", "734.1");
    ruling!(
        "Nahiri's Sacrifice",
        "You choose the value of X, the targets, and how damage will be divided as you cast Nahiri's Sacrifice."
    );
    interp!("unaffordable-choices-arent-offered");
    // "As an additional cost to cast this spell, sacrifice an artifact or creature with mana
    // value X. Nahiri's Sacrifice deals X damage divided as you choose among any number of
    // target creatures." With a Hill Giant and a Grizzly Bears, X is 4 or 2.
    for (x, sacrificed) in [(None, "Hill Giant"), (Some(2), "Grizzly Bears")] {
        let mine = ["Mountain", "Mountain", "Hill Giant", "Grizzly Bears"];
        let (mut t, spell) = with_spell(&mine, &["Rhox"], &[], "Nahiri's Sacrifice");
        let rhox = t.named_on_battlefield("Rhox")[0];
        let cast = t.cast(P0, spell).target(obj(rhox));
        match x {
            None => cast.go(),
            Some(x) => cast.x(x).go(),
        };
        assert_eq!(offered_x_max(&t, P0), Some(4));
        assert!(t.in_graveyard(P0, sacrificed), "{x:?}: {}", t.dump_log());
        t.resolve_all();
        let damage = t.obj(rhox).damage;
        assert_eq!(damage, if x.is_none() { 4 } else { 2 }, "{x:?}");
    }
    // Nothing has mana value 3 (or 9): such a casting is illegal, and reversed.
    for x in [3, 9] {
        let mine = ["Mountain", "Mountain", "Hill Giant", "Grizzly Bears"];
        let (mut t, spell) = with_spell(&mine, &["Rhox"], &[], "Nahiri's Sacrifice");
        let rhox = t.named_on_battlefield("Rhox")[0];
        let cast = t.cast(P0, spell).target(obj(rhox)).x(x).try_go();
        assert!(cast.is_err(), "{x}: {}", t.dump_log());
        assert_eq!(untapped_lands(&t, P0), 2, "{x}");
        assert!(t.in_hand(P0, "Nahiri's Sacrifice"), "{x}");
    }
}

#[test]
fn delve_and_convoke_help_to_pay_for_a_splice_cost() {
    cr!("702.47a", "601.2f", "702.66a", "702.66b", "702.51a", "702.51b");
    ruling!(
        "Treasure Cruise",
        "It can also be used to pay for additional costs that include generic mana."
    );
    ruling!(
        "Chord of Calling",
        "When calculating a spell's total cost, include any alternative costs, additional costs, or anything else that increases or reduces the cost to cast the spell."
    );
    // Everdream: "Draw a card. Splice onto instant or sorcery {2}{U}". Treasure Cruise {7}{U}
    // with it: {9}{U}{U}.
    for (islands, cards, offered) in [(3, 8, true), (2, 9, true), (2, 8, false), (2, 7, false)] {
        let mine = times(islands, "Island", &[]);
        let (mut t, cruise) = with_spell(&mine, &[], &["Everdream"], "Treasure Cruise");
        for _ in 0..cards {
            t.graveyard(P0, "Memnite");
        }
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        assert_eq!(t.cast(P0, cruise).try_go().is_ok(), islands + cards >= 8);
        assert_eq!(offers(&t).len(), usize::from(offered), "{islands} {cards}");
        let hand = t.hand_size(P0);
        t.resolve_all();
        let drawn = 3 + usize::from(offered);
        assert_eq!(t.hand_size(P0) - hand, drawn, "{islands} {cards}");
    }
    // Sprout Swarm {1}{G}, "Buyback {3}": a Forest, an Island and three Grizzly Bears pay for
    // the buyback or the splice, {4}{G} or {3}{G}{U}.
    for (bears, offered) in [(2, false), (3, true)] {
        let mine = times(bears, "Grizzly Bears", &["Forest", "Island"]);
        let (mut t, swarm) = with_spell(&mine, &[], &["Everdream"], "Sprout Swarm");
        for pay in [false, true] {
            t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(pay));
        }
        t.cast(P0, swarm).go();
        let names: Vec<_> = offers(&t).into_iter().map(|(name, _)| name).collect();
        let expected = if offered {
            &["buyback", "splice"][..]
        } else {
            &[]
        };
        assert_eq!(names, expected, "{bears} Grizzly Bears");
        let hand = t.hand_size(P0);
        t.resolve_all();
        assert_eq!(t.hand_size(P0) - hand, usize::from(offered), "{bears}");
    }
}

#[test]
fn a_splice_no_target_leaves_payable_isnt_offered() {
    cr!("702.47a", "702.47b", "601.2b", "601.2c", "601.2f", "118.3");
    interp!("unaffordable-choices-arent-offered");
    let asked = |mine: &[&str], theirs: &[&str], hand: &[&str], spell: &str| {
        let (mut t, spell) = with_spell(mine, theirs, hand, spell);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, spell).go();
        let splices = offers(&t).into_iter().filter(|(name, _)| name == "splice");
        splices.count()
    };
    // March of Otherworldly Light ({X}{W}, "Exile target artifact, creature, or enchantment
    // with mana value X or less.") with a Bonesplitter to exile needs X = 1; Everdream's splice
    // cost is {2}{U}.
    for (plains, splices) in [(3, 0), (4, 1)] {
        let mine = times(plains, "Plains", &["Island"]);
        let theirs = ["Bonesplitter"];
        let n = asked(
            &mine,
            &theirs,
            &["Everdream"],
            "March of Otherworldly Light",
        );
        assert_eq!(n, splices, "{plains} Plains");
    }
    // Lightning Bolt with only creatures of an opponent's Callaphe ("Creatures and enchantments
    // you control have 'Spells your opponents cast that target this permanent cost {1} more to
    // cast.'") to target would cost {1}{R} (and Splicer's Skill {3}{W}), but it may target a
    // player; Barrel Down Sokenzan ({2}{R}) only a creature.
    for (lands, spell, splices) in [
        (4, "Lightning Bolt", 1),
        (6, "Barrel Down Sokenzan", 0),
        (7, "Barrel Down Sokenzan", 1),
    ] {
        let mine = times(lands, "Plains", &["Mountain"]);
        let theirs = ["Callaphe, Beloved of the Sea"];
        let n = asked(&mine, &theirs, &["Splicer's Skill"], spell);
        assert_eq!(n, splices, "{spell} with {lands} Plains");
    }
}

#[test]
fn an_arcane_spell_has_only_the_targets_a_card_could_give_it() {
    cr!("702.47a", "702.47b", "601.2c", "601.2f", "601.3");
    ruling!(
        "Horobi's Whisper",
        "You choose all targets for the spell after revealing cards you want to splice, including any targets required by the text of any of those cards."
    );
    interp!("castability-is-optimistic");
    // Killian: "Spells you cast that target a creature cost {2} less to cast." Part the Veil
    // ({3}{U}, "Return all creatures you control to their owner's hand.") targets one only with
    // a card spliced onto it: Horobi's Whisper ("destroy target nonblack creature. Splice onto
    // Arcane—Exile four cards from your graveyard."), not Everdream or Evermind.
    let mine = ["Killian, Ink Duelist", "Island", "Swamp"];
    let whisper = ["Horobi's Whisper"];
    for (hand, cards, castable) in [
        (&[][..], 0, false),
        (&["Evermind", "Everdream"], 0, false),
        (&whisper, 3, false),
        (&whisper, 4, true),
    ] {
        let (mut t, veil) = with_spell(&mine, &["Grizzly Bears"], hand, "Part the Veil");
        for _ in 0..cards {
            t.graveyard(P0, "Memnite");
        }
        let context = format!("{hand:?}, {cards} cards");
        let can = can_cast(&mut t, P0, veil, CastMethod::Normal);
        assert_eq!(can, castable, "{context}");
        assert_eq!(t.cast(P0, veil).try_go().is_ok(), castable, "{context}");
        t.resolve_all();
        let gone = t.named_on_battlefield("Grizzly Bears").is_empty();
        assert_eq!(gone, castable, "{context}");
    }
}

#[test]
fn a_spell_whose_targets_depend_on_a_cost_needs_them_paid_or_not() {
    cr!("601.2c", "601.3", "702.33a", "702.174m");
    ruling!(
        "Into the Flood Maw",
        "Some instant or sorcery spells require alternative or additional targets if the gift was promised. You ignore these targeting requirements if the gifts aren’t promised for those spells."
    );
    interp!("castability-is-optimistic");
    // "Return target creature an opponent controls to its owner's hand. If the gift was
    // promised, instead return target nonland permanent an opponent controls to its owner's
    // hand."
    let maw = "Into the Flood Maw";
    assert!(!listed(&["Island", "Memnite"], &["Forest"], &[], maw));
    assert!(listed(&["Island"], &["Bonesplitter"], &[], maw));
    assert!(listed(&["Island"], &["Memnite"], &[], maw));
    // "Counter target creature spell. If the gift was promised, instead counter target spell."
    let islands = ["Island", "Island"];
    assert!(!listed(&islands, &["Memnite"], &[], "Long River's Pull"));
    // "Fight with Fire deals 5 damage to target creature. If this spell was kicked, it deals 10
    // damage divided as you choose among any number of targets instead." ({2}{R}, kicker
    // {5}{R}): without a creature it must be kicked.
    for (mountains, creature, castable) in [
        (3, false, false),
        (8, false, false),
        (9, false, true),
        (3, true, true),
    ] {
        let theirs = if creature { "Grizzly Bears" } else { "Forest" };
        let mine = times(mountains, "Mountain", &[]);
        let context = format!("{mountains} Mountains, {theirs}");
        let fight = "Fight with Fire";
        assert_eq!(listed(&mine, &[theirs], &[], fight), castable, "{context}");
    }
}

#[test]
fn a_reduction_is_counted_only_while_its_target_or_its_cost_is_possible() {
    cr!("118.3", "601.2b", "601.2f", "601.3", "109.2");
    ruling!(
        "Hamlet Glutton",
        "Bargain represents an optional additional cost."
    );
    interp!("castability-is-optimistic");
    // Hamlet Glutton ({5}{G}{G}): "Bargain (You may sacrifice an artifact, enchantment, or token
    // as you cast this spell.) This spell costs {2} less to cast if it's bargained."
    let forests = |n, more: &[&'static str]| times(n, "Forest", more);
    for (mine, castable) in [
        (forests(5, &["Grizzly Bears"]), false),
        (forests(5, &["Bonesplitter"]), true),
        (forests(4, &["Bonesplitter"]), false),
        (forests(7, &[]), true),
    ] {
        assert_eq!(
            listed(&mine, &[], &[], "Hamlet Glutton"),
            castable,
            "{mine:?}"
        );
    }
    // Bite Down on Crime ({3}{G}): "As an additional cost to cast this spell, you may collect
    // evidence 6. This spell costs {2} less to cast if evidence was collected."
    for (evidence, castable) in [(&["Rhox"][..], true), (&["Hill Giant"], false)] {
        let mine = forests(2, &["Memnite"]);
        let (mut t, bite) = with_spell(&mine, &["Memnite"], &[], "Bite Down on Crime");
        for name in evidence {
            t.graveyard(P0, name);
        }
        let can = can_cast(&mut t, P0, bite, CastMethod::Normal);
        assert_eq!(can, castable, "{evidence:?}");
    }
    // Killian ("Spells you cast that target a creature cost {2} less to cast.") doesn't make
    // Soulless Revival ({1}{B}, "Return target creature card from your graveyard to your hand.")
    // cheaper.
    let mine = ["Killian, Ink Duelist", "Swamp"];
    let (mut t, revival) = with_spell(&mine, &[], &[], "Soulless Revival");
    t.graveyard(P0, "Memnite");
    assert!(!can_cast(&mut t, P0, revival, CastMethod::Normal));
    t.battlefield(P0, "Swamp");
    assert!(can_cast(&mut t, P0, revival, CastMethod::Normal));
}

#[test]
fn a_cost_is_paid_only_as_often_as_an_x_with_a_target_allows() {
    cr!("601.2b", "601.2c", "601.2f", "702.56a", "107.3a");
    ruling!(
        "Djinn Illuminatus",
        "If you cast an instant or sorcery spell that has {X} in its mana cost, the value of X in the spell's replicate cost will be the same as the value of X you chose for its mana cost."
    );
    interp!("unaffordable-choices-arent-offered");
    // Disembowel ({X}{B}, "Destroy target creature with mana value X.") with replicate {X}{B}:
    // to destroy creatures with mana value 1, {1}{B} each. (With X = 0, five Swamps would pay
    // for it four times more.)
    for (swamps, most) in [(5, Some(1)), (6, Some(2)), (3, None)] {
        let mine = times(swamps, "Swamp", &["Djinn Illuminatus"]);
        let theirs = ["Raging Goblin", "Llanowar Elves", "Savannah Lions"];
        let (mut t, spell) = with_spell(&mine, &theirs, &[], "Disembowel");
        let times = most.unwrap_or(0);
        t.answer(P0, DecisionKind::OptionalCost, Answer::Number(times.into()));
        let spell = t.cast(P0, spell).go();
        let asked: Vec<_> = offers(&t).into_iter().map(|(_, max)| max).collect();
        assert_eq!(asked, Vec::from_iter(most.map(Some)), "{swamps} Swamps");
        assert_eq!(x_of(&t, spell), Some(1), "{swamps} Swamps");
        assert_eq!(
            untapped_lands(&t, P0) as u32,
            swamps as u32 - 2 * (times + 1)
        );
    }
}

#[test]
fn a_gift_without_which_the_spell_cant_be_paid_for_is_promised_by_default() {
    cr!("702.174a", "702.174k", "601.2b", "601.2f");
    interp!("unaffordable-choices-arent-offered");
    // Wildfire Howl ({1}{R}{R}) has a target only if the gift was promised, and then Hinata
    // ("Spells you cast cost {1} less to cast for each target.") makes it cost {R}{R}.
    for (mountains, needed) in [(2, true), (3, false)] {
        let mine = times(mountains, "Mountain", &["Hinata, Dawn-Crowned"]);
        assert!(listed(&mine, &[], &[], "Wildfire Howl"));
        assert!(!listed(&mine[1..], &[], &[], "Wildfire Howl") || !needed);
        let (mut t, howl) = with_spell(&mine, &[], &[], "Wildfire Howl");
        t.cast(P0, howl).go();
        let min = t.asked().iter().find_map(|(_, d)| match d {
            Decision::OptionalCost { min, .. } => Some(*min),
            _ => None,
        });
        assert_eq!(min, Some(u32::from(needed)), "{mountains} Mountains");
        t.resolve_all();
        assert_eq!(t.hand_size(P1), usize::from(needed), "{}", t.dump_log());
        assert_eq!(untapped_lands(&t, P0), 0);
    }
}

#[test]
fn creatures_that_make_the_mana_arent_there_to_be_tapped_for_teamwork() {
    cr!("702.194a", "601.2b", "601.2g", "601.2h", "118.3");
    interp!("unaffordable-choices-arent-offered");
    // Heroic Teamwork ({2}{W}) with teamwork 3 ("you may tap any number of creatures you
    // control with total power 3 or more").
    for (mine, taps) in [
        (&["Plains", "Grizzly Bears", "Llanowar Elves"][..], Some(2)),
        (&["Grizzly Bears", "Llanowar Elves"], None),
        // With one more creature the Elves are free to make the mana, or the Drum to tap one.
        (&["Grizzly Bears", "Llanowar Elves", "Memnite"], Some(3)),
        (&["Springleaf Drum", "Memnite", "Hill Giant"], Some(2)),
        (&["Springleaf Drum", "Grizzly Bears", "Memnite"], None),
        // The Myr is needed for the mana, and the others have enough power between them.
        (&["Palladium Myr", "Grizzly Bears", "Memnite"], Some(3)),
        (&["Palladium Myr", "Memnite"], None),
    ] {
        let mine = times(2, "Plains", mine);
        let (mut t, heroic) = with_spell(&mine, &["Rhox"], &[], "Heroic Teamwork");
        t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(true));
        t.cast(P0, heroic).go();
        assert_eq!(offers(&t).len(), usize::from(taps.is_some()), "{mine:?}");
        let tapped = t.g.permanents().filter(|o| o.is_creature() && o.tapped);
        assert_eq!(tapped.count(), taps.unwrap_or(1), "{mine:?}");
    }
}

#[test]
fn mana_abilities_leave_the_life_the_rest_of_the_cost_takes() {
    cr!("601.2g", "601.2h", "119.4", "118.3b");
    // Bitter Triumph ({1}{B}): "As an additional cost to cast this spell, discard a card or
    // pay 3 life." Tarnished Citadel makes {C}, or {B} and 3 damage; Mana Confluence makes {B}
    // for 1 life. Only {C} and that {B} leave 3 life of 5.
    let lands = ["Tarnished Citadel", "Mana Confluence"];
    let with_life = |life| {
        let (mut t, triumph) = with_spell(&lands, &["Rhox"], &[], "Bitter Triumph");
        t.g.players[0].life = life;
        (t, triumph)
    };
    for life in [2, 3, 4, 5, 6, 7] {
        let (mut t, triumph) = with_life(life);
        let castable = can_cast(&mut t, P0, triumph, CastMethod::Normal);
        assert_eq!(castable, life >= 4, "{life} life");
    }
    let (mut t, triumph) = with_life(5);
    let rhox = t.g.permanents().find(|o| o.is_creature()).unwrap().id;
    t.cast(P0, triumph).target(rhox).go();
    assert_eq!(t.life(P0), 1);
    t.resolve_all();
    assert!(!t.on_battlefield(rhox));
}

#[test]
fn several_mana_abilities_that_cost_mana_are_paid_with_what_takes_the_least_life() {
    cr!("605.3a", "601.2g", "601.2h", "119.4");
    // Fire Covenant ({1}{B}{R}): "As an additional cost to cast this spell, pay X life." City of
    // Brass pays for Izzet Signet, and its {U} for Dimir Signet: Treasonous Ogre's "Pay 3 life:
    // Add {R}" would leave too little.
    let mine = [
        "Treasonous Ogre",
        "City of Brass",
        "Izzet Signet",
        "Dimir Signet",
    ];
    let (mut t, covenant) = with_spell(&mine, &["Rhox"], &[], "Fire Covenant");
    t.g.players[0].life = 5;
    let rhox = t.named_on_battlefield("Rhox")[0];
    let covenant = t.cast(P0, covenant).target(rhox).x(4).go();
    assert_eq!(x_of(&t, covenant), Some(4));
    assert_eq!(t.life(P0), 1);
}
