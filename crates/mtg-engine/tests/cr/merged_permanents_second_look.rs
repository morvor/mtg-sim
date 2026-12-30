//! A second look at the cards of a merged or melded permanent (CR 713.8, 731.3): boards where
//! the permanent and the cards it became must be told apart.

use crate::r601_audit_common::can_cast;
use crate::r614_audit_common::{obj, supported};
use crate::r730_merging::mutate_with;
use mtg_engine::card::card;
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

/// A Gemrazer (mana value 4) merged with `card` of `p`, on top of it or under it.
fn merged(t: &mut TestGame, p: PlayerId, card: &str, on_top: bool) -> ObjectId {
    let host = t.battlefield(p, card);
    let (active, step) = (t.g.turn.active, t.g.turn.step);
    t.set_step(p, Step::PrecombatMain);
    mutate_with(t, p, "Gemrazer", host, on_top);
    t.set_step(active, step);
    host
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

fn dies(t: &mut TestGame, o: ObjectId) {
    t.g.destroy(o, None);
    t.settle();
    t.resolve_all();
}

// --- "The exiled creature" of a cost -----------------------------------------------------------

/// The mana Food Chain ("Exile a creature you control: Add X mana of any one color, where X is 1
/// plus the exiled creature's mana value. ...") makes from `creature`.
fn food_chain(t: &mut TestGame, creature: ObjectId) -> usize {
    let chain = t.battlefield(P0, "Food Chain");
    t.answer_choose(P0, &[obj(creature)]);
    t.activate(P0, chain, 0, &[]).expect("activate Food Chain");
    assert!(!t.on_battlefield(creature), "{}", t.dump_log());
    t.g.player(P0).mana_pool.total()
}

#[test]
fn the_exiled_creatures_mana_value_is_what_it_was_on_the_battlefield() {
    cr!("608.2h", "202.3b", "713.8c", "731.2b", "731.3c", "707.2", "708.2a");
    // (The same words: "the exiled creature, not the exiled card".)
    ruling!(
        "Curie, Emergent Intelligence",
        "Curie's last ability refers to the exiled creature, not the exiled card."
    );
    supported("Food Chain");
    // Gemrazer (mana value 4) merged with Grizzly Bears (2): the permanent has the mana value of
    // the component on top, whatever both cards' are in exile.
    for (on_top, mana) in [(true, 5), (false, 3)] {
        let mut t = main_phase();
        let one = merged(&mut t, P0, "Grizzly Bears", on_top);
        assert_eq!(food_chain(&mut t, one), mana, "on top: {on_top}");
        assert!(t.in_exile("Grizzly Bears") && t.in_exile("Gemrazer"));
    }
    // Chittering Host's mana value is that of both cards' front faces: 2 and 5.
    let mut t = main_phase();
    let host = melded(&mut t, P0, RATS, "Chittering Host");
    assert_eq!(food_chain(&mut t, host), 8);
    // A Clone (mana value 4) that is a copy of Craw Wurm (6).
    let mut t = main_phase();
    let wurm = t.battlefield(P0, "Craw Wurm");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(wurm)]);
    let clone = t.enter(P0, "Clone");
    t.resolve_all();
    assert_eq!(t.g.obj(clone).chars.name, "Craw Wurm");
    assert_eq!(food_chain(&mut t, clone), 7);
    // A face-down Exalted Angel (6) had none.
    let mut t = main_phase();
    let angel = t.battlefield(P0, "Exalted Angel");
    assert!(facedown::turn_face_down(&mut t.g, angel));
    assert_eq!(food_chain(&mut t, angel), 1);
}

#[test]
fn a_payment_planned_with_a_merged_creature_counts_its_mana_value() {
    cr!("605.3a", "601.2g", "731.2b", "731.3c");
    interp!("mana-abilities-planned-with-the-objects-their-costs-take");
    // With Grizzly Bears (mana value 2) on top of Gemrazer (4), Food Chain makes three mana:
    // enough for Centaur Courser ({2}{G}), not for Giant Spider ({3}{G}).
    for (on_top, spider) in [(false, false), (true, true)] {
        let mut t = main_phase();
        t.battlefield(P0, "Food Chain");
        let one = merged(&mut t, P0, "Grizzly Bears", on_top);
        let four = t.hand(P0, "Giant Spider");
        assert_eq!(can_cast(&mut t, P0, four, CastMethod::Normal), spider);
        let three = t.hand(P0, "Centaur Courser");
        assert!(can_cast(&mut t, P0, three, CastMethod::Normal));
        t.cast(P0, three).go();
        assert!(!t.on_battlefield(one));
        t.resolve_all();
        assert_eq!(t.named_on_battlefield("Centaur Courser").len(), 1);
    }
}

// --- "The exiled card" of an ability granted to a token ----------------------------------------

/// The Bat tokens Timothar made, in the order they were made.
fn bats(t: &TestGame) -> Vec<ObjectId> {
    let all = t.g.battlefield.iter().copied();
    let mut v: Vec<ObjectId> = all
        .filter(|o| t.g.obj(*o).chars.name == "Bat Token")
        .collect();
    v.sort();
    v
}

/// `bat` attacks P1 and connects.
fn connects(t: &mut TestGame, bat: ObjectId) {
    t.g.obj_mut(bat).summoning_sick = false;
    t.set_step(P0, Step::BeginningOfCombat);
    t.attack(&[(bat, Entity::Player(P1))], &[]);
    t.resolve_all();
    assert!(!t.on_battlefield(bat), "{}", t.dump_log());
}

#[test]
fn timothars_bat_returns_each_card_of_the_vampire_exiled_for_it() {
    cr!("607.2a", "713.8c", "731.3c");
    ruling!(
        "Timothar, Baron of Bats",
        "The ability of each Bat token you create refers only to the card you exile during the resolution of the ability that created that token."
    );
    ruling!(
        "Fang, Fearless l'Cie",
        "If an effect moves a melded permanent to a new zone and then affects \"that card,\" it affects both cards."
    );
    supported("Timothar, Baron of Bats");
    // "Whenever another nontoken Vampire you control dies, you may pay {1} and exile it. If you
    // do, create a 1/1 black Bat creature token with flying. It gains "When this token deals
    // combat damage to a player, sacrifice it and return the exiled card to the battlefield
    // tapped."": a Vampire merged with a Gemrazer in either order (with Maskwood Nexus, each
    // creature is a Vampire), and a Chittering Host.
    for case in 0..3 {
        let mut t = main_phase();
        t.battlefield(P0, "Timothar, Baron of Bats");
        t.lands(P0, "Swamp", 2);
        let (one, cards) = match case {
            2 => (melded(&mut t, P0, RATS, "Chittering Host"), RATS),
            _ => {
                let one = merged(&mut t, P0, "Vampire Nighthawk", case == 0);
                (one, ["Vampire Nighthawk", "Gemrazer"])
            }
        };
        t.battlefield(P0, "Maskwood Nexus");
        t.answer_yes(P0, true);
        dies(&mut t, one);
        assert!(cards.iter().all(|c| t.in_exile(c)), "{}", t.dump_log());
        // Another Vampire's Bat is about that one's card alone.
        let child = t.battlefield(P0, "Child of Night");
        t.answer_yes(P0, true);
        dies(&mut t, child);
        let v = bats(&t);
        assert_eq!(v.len(), 2, "{}", t.dump_log());
        connects(&mut t, v[0]);
        for c in cards {
            let back = t.named_on_battlefield(c);
            assert_eq!(back.len(), 1, "case {case}: {c}\n{}", t.dump_log());
            assert!(t.g.obj(back[0]).tapped);
        }
        assert!(t.in_exile("Child of Night"));
        connects(&mut t, v[1]);
        assert_eq!(t.named_on_battlefield("Child of Night").len(), 1);
    }
}

// --- An ability a card gives itself ------------------------------------------------------------

/// The live objects named `name` in exile.
fn exiled(t: &TestGame, name: &str) -> Vec<ObjectId> {
    let all = t.g.exile.iter().copied();
    all.filter(|o| t.g.obj(*o).chars.name == name).collect()
}

#[test]
fn each_card_of_a_merged_cosima_gains_the_ability() {
    cr!("731.3c", "201.5b", "400.7");
    ruling!(
        "Cosima, God of the Voyage // The Omenkeel",
        "While the triggered ability Cosima gains is resolving, if you don't put a voyage counter on Cosima, you'll immediately return it to the battlefield and draw cards equal to the number of voyage counters Cosima had on it in exile."
    );
    supported("Cosima, God of the Voyage // The Omenkeel");
    // "At the beginning of your upkeep, you may exile Cosima. If you do, it gains "Whenever a
    // land you control enters, if Cosima is exiled, you may put a voyage counter on it. If you
    // don't, return Cosima to the battlefield with X +1/+1 counters on it and draw X cards,
    // where X is the number of voyage counters on it.""
    let cards = ["Cosima, God of the Voyage", "Gemrazer"];
    for on_top in [true, false] {
        let mut t = TestGame::new(2);
        for _ in 0..4 {
            t.library_top(P0, "Craw Wurm");
        }
        merged(&mut t, P0, cards[0], on_top);
        t.answer_yes(P0, true);
        t.set_step(P0, Step::Untap);
        t.advance_to(P0, Step::Upkeep);
        t.resolve_all();
        let [a, b] = cards.map(|c| exiled(&t, c)[..].to_vec());
        assert_eq!((a.len(), b.len()), (1, 1), "{}", t.dump_log());
        // A land: a counter on each. Another: each returns with a counter, and a card for each.
        t.answer_yes(P0, true).answer_yes(P0, true);
        t.enter(P0, "Forest");
        t.resolve_all();
        for o in [a[0], b[0]] {
            assert_eq!(t.counters(o, "voyage"), 1, "{}", t.dump_log());
        }
        let hand = t.hand_size(P0);
        t.answer_yes(P0, false).answer_yes(P0, false);
        t.enter(P0, "Forest");
        t.resolve_all();
        for c in cards {
            let back = t.named_on_battlefield(c);
            assert_eq!(back.len(), 1, "{c}: {}", t.dump_log());
            assert_eq!(t.counters(back[0], "+1/+1"), 1);
        }
        assert_eq!(t.hand_size(P0), hand + 2);
    }
}

// --- "Exile it and collect evidence" -----------------------------------------------------------

#[test]
fn no_card_exiled_with_lamplight_phoenix_is_evidence() {
    cr!("701.59b", "731.3c");
    ruling!(
        "Lamplight Phoenix",
        "You can't exile Lamplight Phoenix from your graveyard to pay the collect evidence cost of its triggered ability."
    );
    ruling!(
        "Lamplight Phoenix",
        "If you can't exile enough cards to meet or exceed the required mana value, you can't choose to collect evidence at all."
    );
    supported("Lamplight Phoenix");
    // "When this creature dies, you may exile it and collect evidence 4. If you do, return this
    // card to the battlefield tapped.": "it" is each card, so Gemrazer (mana value 4), exiled
    // with the Phoenix, can't be the evidence.
    let cards = ["Lamplight Phoenix", "Gemrazer"];
    for on_top in [true, false] {
        for wurm in [false, true] {
            let mut t = main_phase();
            if wurm {
                t.graveyard(P0, "Craw Wurm");
            }
            let one = merged(&mut t, P0, cards[0], on_top);
            t.answer_yes(P0, true);
            dies(&mut t, one);
            let case = format!("on top {on_top}, wurm {wurm}: {}", t.dump_log());
            for c in cards {
                let back = t.named_on_battlefield(c);
                assert_eq!(back.len(), usize::from(wurm), "{c} {case}");
                assert!(back.iter().all(|o| t.g.obj(*o).tapped), "{c} {case}");
                assert_eq!(t.in_graveyard(P0, c), !wurm, "{c} {case}");
            }
            assert_eq!(t.in_exile("Craw Wurm"), wurm, "{case}");
        }
    }
}

// --- What a cost returned ----------------------------------------------------------------------

#[test]
fn that_land_is_the_one_returned_even_if_its_card_went_to_the_command_zone() {
    cr!("118.11", "608.2h", "903.9b", "903.9c", "731.3");
    ruling!(
        "Wonderscape Sage",
        "Use the subtypes of the returned land as it last existed on the battlefield to determine whether or not you must discard a card."
    );
    supported("Wonderscape Sage");
    // "{T}, Return a land you control to its owner's hand: Draw a card. Then discard a card
    // unless that land had a nonbasic land type." With Ashaya, Soul of the Wild a commander is a
    // Forest, with an everything counter and Omo, Queen of Vesuva also a land of every other
    // type. Its owner puts it into the command zone instead: it was that land all the same.
    for everything in [true, false] {
        for on_top in [None, Some(true), Some(false)] {
            let mut t = main_phase();
            t.g.config.variant = Variant::Commander;
            for c in ["Ashaya, Soul of the Wild", "Omo, Queen of Vesuva"] {
                t.battlefield(P0, c);
            }
            let sage = t.battlefield(P0, "Wonderscape Sage");
            let land = t.battlefield(P0, "Isamaru, Hound of Konda");
            t.g.obj_mut(land).is_commander = true;
            if let Some(on_top) = on_top {
                mutate_with(&mut t, P0, "Gemrazer", land, on_top);
            }
            if everything {
                t.g.add_counters(obj(land), "everything", 1, None);
            }
            t.g.recompute();
            t.library_top(P0, "Craw Wurm");
            let hand = t.hand_size(P0);
            t.answer_choose(P0, &[obj(land)]).answer_yes(P0, true);
            t.activate(P0, sage, 0, &[]).expect("activate");
            t.resolve_all();
            let case = format!("{everything} {on_top:?}: {}", t.dump_log());
            let command = &t.g.command;
            let mut there = command.iter().filter(|o| t.g.obj(**o).is_commander);
            assert!(there.next().is_some(), "{case}");
            // The card drawn, and the other component.
            let more = 1 + usize::from(on_top.is_some());
            let discarded = usize::from(!everything);
            assert_eq!(t.hand_size(P0), hand + more - discarded, "{case}");
            assert_eq!(t.graveyard_size(P0), discarded, "{case}");
        }
    }
}

// --- Face down in exile ------------------------------------------------------------------------

#[test]
fn the_cards_of_a_permanent_exiled_face_down_are_in_one_pile() {
    cr!("406.4", "713.8", "731.3");
    supported("Free-for-All");
    // "When this enchantment enters, exile all creatures face down.": P0, who can't look at
    // them, may then choose only that pile with Wasteland Strangler ("you may put a card an
    // opponent owns from exile into that player's graveyard"), not one of its cards.
    for case in 0..3 {
        let mut t = main_phase();
        t.battlefield(P1, "Craw Wurm");
        let cards = match case {
            2 => {
                melded(&mut t, P1, RATS, "Chittering Host");
                RATS
            }
            _ => {
                merged(&mut t, P1, "Grizzly Bears", case == 0);
                ["Grizzly Bears", "Gemrazer"]
            }
        };
        t.enter(P0, "Free-for-All");
        t.resolve_all();
        for c in cards.into_iter().chain(["Craw Wurm"]) {
            let there: Vec<ObjectId> = (t.g.exile.iter().copied())
                .filter(|o| t.g.obj(*o).card.as_ref().is_some_and(|d| *d.name == *c))
                .collect();
            assert_eq!(there.len(), 1, "{c} {}", t.dump_log());
            assert!(t.g.obj(there[0]).face_down, "{c}");
        }
        let from = t.asked().len();
        t.answer_yes(P0, true);
        t.enter(P0, "Wasteland Strangler");
        t.resolve_all();
        let offered = t.offered_since(from);
        let choices = offered.iter().filter_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates.len()),
            _ => None,
        });
        assert_eq!(choices.collect::<Vec<_>>(), [1], "{case} {offered:?}");
        assert_eq!(t.graveyard_size(P1), 1);
    }
}

// --- Ante --------------------------------------------------------------------------------------

fn ante_game() -> TestGame {
    let config = game::GameConfig {
        ante: true,
        ..Default::default()
    };
    let mut t = TestGame::with_config(2, config);
    t.set_step(P0, Step::PrecombatMain);
    t
}

/// The owners of the cards named `name` in `p`'s graveyard.
fn owners_there(t: &TestGame, p: PlayerId, name: &str) -> Vec<PlayerId> {
    let all = t.g.player(p).graveyard.iter();
    let named = all.filter(|o| t.g.obj(**o).chars.name == name);
    named.map(|o| t.g.obj(*o).owner).collect()
}

#[test]
fn ownership_of_each_card_of_a_merged_permanent_is_exchanged() {
    cr!("407.3", "731.3c", "108.3");
    for card in ["Tempest Efreet", "Timmerian Fiends", "Bronze Tablet"] {
        supported(card);
    }
    // "... Exchange ownership of the revealed card and Tempest Efreet. Put the revealed card
    // into your hand and Tempest Efreet from anywhere into that player's graveyard."
    for on_top in [true, false] {
        let mut t = ante_game();
        let giant = t.hand(P1, "Hill Giant");
        let one = merged(&mut t, P0, "Tempest Efreet", on_top);
        t.answer_yes(P1, false);
        t.activate(P0, one, 0, &[Entity::Player(P1)])
            .expect("activate");
        t.resolve_all();
        assert_eq!(t.g.obj(t.g.current(giant)).owner, P0);
        assert!(t.in_hand(P0, "Hill Giant"));
        for c in ["Tempest Efreet", "Gemrazer"] {
            assert_eq!(owners_there(&t, P1, c), [P1], "{c} {}", t.dump_log());
        }
    }
    // "... exchange ownership of that artifact and this creature. Put the artifact card into
    // your graveyard and this creature from anywhere into that player's graveyard.": an
    // Ornithopter on top of a Gemrazer.
    let mut t = ante_game();
    let thopter = merged(&mut t, P1, "Ornithopter", false);
    let fiends = t.battlefield(P0, "Timmerian Fiends");
    t.lands(P0, "Swamp", 3);
    t.answer_yes(P1, false);
    t.activate(P0, fiends, 0, &[obj(thopter)])
        .expect("activate");
    t.resolve_all();
    for c in ["Ornithopter", "Gemrazer"] {
        assert_eq!(owners_there(&t, P0, c), [P0], "{c} {}", t.dump_log());
    }
    assert_eq!(owners_there(&t, P1, "Timmerian Fiends"), [P1]);
    // "Exile this artifact and target nontoken permanent an opponent owns. ... Otherwise, that
    // player owns this card and you own the other exiled card."
    let mut t = ante_game();
    let bears = merged(&mut t, P1, "Grizzly Bears", true);
    let tablet = t.battlefield(P0, "Bronze Tablet");
    t.g.obj_mut(tablet).tapped = false;
    t.lands(P0, "Island", 4);
    t.answer_yes(P1, false);
    t.activate(P0, tablet, 0, &[obj(bears)]).expect("activate");
    t.resolve_all();
    for (c, p) in [
        ("Grizzly Bears", P0),
        ("Gemrazer", P0),
        ("Bronze Tablet", P1),
    ] {
        let there = exiled(&t, c);
        assert_eq!(there.len(), 1, "{c} {}", t.dump_log());
        assert_eq!(t.g.obj(there[0]).owner, p, "{c}");
    }
}

// --- A reversed action -------------------------------------------------------------------------

/// The cards of `p`'s library, from the bottom: their names.
fn library(t: &TestGame, p: PlayerId) -> Vec<String> {
    let cards = t.g.player(p).library.iter();
    let names = cards.map(|o| t.g.obj(*o).chars.name.to_string());
    names.collect()
}

#[test]
fn a_merged_permanent_shuffled_away_in_a_reversed_action_left_once() {
    cr!("734.1", "731.3", "731.3d", "713.8");
    interp!("illegal-action-reversal-restores-libraries");
    // A Darksteel Colossus on top of a Gemrazer, or the melded Chittering Host, is put into its
    // owner's library in an action that is then reversed: both cards stay there, in the order
    // the attempt gave the library, and each moved there once.
    for case in 0..3 {
        let mut t = main_phase();
        let cards = match case {
            2 => RATS,
            _ => ["Darksteel Colossus", "Gemrazer"],
        };
        let one = match case {
            2 => melded(&mut t, P0, RATS, "Chittering Host"),
            _ => merged(&mut t, P0, "Darksteel Colossus", false),
        };
        let size = t.library_size(P0);
        let before = t.g.clone();
        if case == 0 {
            // "If Darksteel Colossus would be put into a graveyard from anywhere, reveal
            // Darksteel Colossus and shuffle it into its owner's library instead."
            t.g.sacrifice(one, P0);
        } else {
            let to = object::Zone::Library(P0);
            t.g.move_object(one, to, events::MoveCause::Effect, Some(P0));
        }
        let attempt = library(&t, P0);
        assert_eq!(attempt.len(), size + 2, "{}", t.dump_log());
        let events = before.turn_events.len();
        t.g.roll_back(before);
        assert!(!t.on_battlefield(one), "case {case}: {}", t.dump_log());
        assert_eq!(library(&t, P0), attempt, "case {case}");
        t.g.flush_events();
        let moved = t.g.turn_events[events..].iter().filter(|e| {
            matches!(e, events::Event::ZoneChange { to: object::Zone::Library(p), .. } if *p == P0)
        });
        assert_eq!(moved.count(), 2, "case {case}");
        for c in cards {
            assert_eq!(attempt.iter().filter(|n| *n == c).count(), 1, "{c}");
        }
    }
}
