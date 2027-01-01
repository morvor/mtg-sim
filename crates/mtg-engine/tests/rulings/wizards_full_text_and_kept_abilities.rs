//! Abilities a permanent has from a card or permanent somewhere else, and their limits and choices:
//! Volrath's Shapeshifter, Koh, the Face Stealer, copies and exchanged text boxes. What Wizards'
//! rules team answered on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p023_common::enter_copying;
use crate::r_p108_common::obj;
use crate::r_s01_common::supported;
use crate::r_s02_common::{can_cast, destroy};
use crate::r_s06_common::activate_containing;
use crate::wizards_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::events::MoveCause;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

const SHAPESHIFTER: &str = "Volrath's Shapeshifter";

/// Whether P0 can activate Wall of Roots's ability ("Put a -0/-1 counter on this creature: Add {G}.
/// Activate only once each turn.") of `id` now, doing so.
fn use_roots(t: &mut TestGame, id: ObjectId) -> bool {
    activate_containing(t, P0, id, "Add {G}").is_ok()
}

/// P0 pays {2} for the Shapeshifter to discard `card`.
fn discard(t: &mut TestGame, id: ObjectId, card: ObjectId) {
    rich(t, P0);
    t.answer_choose(P0, &[obj(card)]);
    activate_containing(t, P0, id, "Discard a card").unwrap();
    t.resolve_all();
    t.recompute();
    assert_eq!(t.g.player(P0).graveyard.last(), Some(&t.g.current(card)));
}

/// https://bsky.app/profile/wotcjess.bsky.social/post/3me2xekzf6c2i (Jess Dunks, Feb 4, 2026): another
/// Wall of Roots on top, or the same one after it was on the battlefield and died: "those are
/// different objects and it should have those abilities", new ones, not yet activated this turn.
#[test]
fn volraths_shapeshifter_has_new_abilities_from_another_object() {
    cr!("602.5c", "612.6", "400.7");
    interp!("full-text-of-another-card-gives-new-abilities");
    supported(SHAPESHIFTER);
    supported("Wall of Roots");
    // Another card.
    let mut t = game_of(2);
    let s = t.battlefield(P0, SHAPESHIFTER);
    t.graveyard(P0, "Wall of Roots");
    t.recompute();
    assert!(use_roots(&mut t, s));
    assert!(!use_roots(&mut t, s));
    let second = t.hand(P0, "Wall of Roots");
    discard(&mut t, s, second);
    assert!(use_roots(&mut t, s));
    assert!(!use_roots(&mut t, s));
    assert_eq!((t.counters(s, "-0/-1"), t.pt(s)), (2, (0, 3)));
    // The same card, a new object. (With a card beneath it, so that the Shapeshifter, with its
    // -0/-1 counter, survives while the Wall is gone.)
    let mut t = game_of(2);
    let s = t.battlefield(P0, SHAPESHIFTER);
    t.graveyard(P0, "Grizzly Bears");
    let wall = t.graveyard(P0, "Wall of Roots");
    t.recompute();
    assert!(use_roots(&mut t, s));
    t.g.move_object(wall, Zone::Battlefield, MoveCause::Effect, None);
    t.settle();
    destroy(&mut t, wall);
    assert!(t.in_graveyard(P0, "Wall of Roots"));
    t.recompute();
    assert!(use_roots(&mut t, s));
    assert!(!use_roots(&mut t, s));
}

/// The same card on top again, after another one: the post and
/// https://bsky.app/profile/wotcjess.bsky.social/post/3me3fl3nu4c23 (Feb 5, 2026) leave it open ("I
/// don't think the rules cover very well whether that's the "same ability" or a new ability"). The
/// engine treats it as the same one.
#[test]
fn volraths_shapeshifter_has_the_same_abilities_from_the_same_object_again() {
    cr!("602.5c", "612.6");
    interp!("full-text-of-another-card-gives-new-abilities");
    let mut t = game_of(2);
    let s = t.battlefield(P0, SHAPESHIFTER);
    t.graveyard(P0, "Wall of Roots");
    t.recompute();
    assert!(use_roots(&mut t, s));
    let bears = t.graveyard(P0, "Grizzly Bears");
    t.recompute();
    assert_eq!(t.obj_now(s).chars.name, "Grizzly Bears");
    t.g.exile_object(bears, None);
    t.recompute();
    assert_eq!(t.obj_now(s).chars.name, "Wall of Roots");
    assert!(!use_roots(&mut t, s));
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3lbcom5m5wv2m (Matt Tabak, Nov 19, 2024): it
/// entered with a Meddling Mage ("As this creature enters, choose a nonland card name. Spells with the
/// chosen name can't be cast.") on top, and a name was chosen; with another Mage on top, "no card was
/// named for the new instance". (With the first one on top again the name holds, as the same card's
/// abilities are the same.)
#[test]
fn volraths_shapeshifter_has_no_name_chosen_for_another_meddling_mage() {
    cr!("607.2d", "607.5a", "612.6");
    interp!("full-text-of-another-card-gives-new-abilities");
    supported("Meddling Mage");
    let mut t = game_of(2);
    t.graveyard(P0, "Meddling Mage");
    let name = Answer::Text("Lightning Bolt".into());
    t.answer(P0, DecisionKind::Name, name);
    let s = t.enter(P0, SHAPESHIFTER);
    t.settle();
    assert_eq!(t.obj_now(s).chars.name, "Meddling Mage");
    rich(&mut t, P1);
    let bolt = t.hand(P1, "Lightning Bolt");
    let castable = |t: &mut TestGame| can_cast(t, P1, bolt, CastMethod::Normal);
    assert!(!castable(&mut t));
    let second = t.hand(P0, "Meddling Mage");
    discard(&mut t, s, second);
    assert_eq!(t.obj_now(s).chars.name, "Meddling Mage");
    assert!(castable(&mut t));
    let second = t.g.current(second);
    t.g.exile_object(second, None);
    assert!(!castable(&mut t));
}

/// https://bsky.app/profile/wotcjess.bsky.social/post/3mge3xtoa6s26 (Jess Dunks, Mar 6, 2026): with
/// Unstable Shapeshifter ("Whenever another creature enters, this creature becomes a copy of that
/// creature, except it has this ability.") on top it becomes a copy of what enters. Copy effects are
/// applied before text-changing ones, so it has no ability left that looks at the graveyard.
#[test]
fn volraths_shapeshifter_that_has_become_a_copy_no_longer_looks_at_the_graveyard() {
    cr!("612.6", "613.1a", "613.1c", "707.2");
    supported("Unstable Shapeshifter");
    let mut t = game_of(2);
    let s = t.battlefield(P0, SHAPESHIFTER);
    t.graveyard(P0, "Unstable Shapeshifter");
    t.recompute();
    assert_eq!(t.obj_now(s).chars.name, "Unstable Shapeshifter");
    for (enters, top, pt) in [
        ("Hill Giant", "Serra Angel", (3, 3)),
        ("Grizzly Bears", "Wall of Roots", (2, 2)),
    ] {
        t.enter(P1, enters);
        t.resolve_all();
        assert_eq!((t.obj_now(s).chars.name.as_str(), t.pt(s)), (enters, pt));
        t.graveyard(P0, top);
        t.recompute();
        assert_eq!((t.obj_now(s).chars.name.as_str(), t.pt(s)), (enters, pt));
        assert_eq!(t.obj_now(s).chars.abilities.len(), 1);
    }
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3mbiu3prtms2f (Matt Tabak, Jan 3, 2026), on Search
/// for Survivors ("Reorder your graveyard at random. An opponent chooses a card at random in your
/// graveyard. If it's a creature card, put it onto the battlefield. ..."): "You just have to track what
/// card ends up where." The cards are the objects they were, so a Wall of Roots whose ability has been
/// used this turn is told from another one.
#[test]
fn cards_reordered_at_random_are_the_objects_they_were() {
    cr!("602.5c", "612.6", "400.7");
    interp!("full-text-of-another-card-gives-new-abilities");
    supported("Search for Survivors");
    let mut seen = [false; 2];
    for seed in 0..40 {
        let mut t = game_of(2);
        t.g.rng = ChaCha8Rng::seed_from_u64(seed);
        // (So that the Shapeshifter survives with its -0/-1 counters.)
        t.battlefield(P0, "Glorious Anthem");
        let s = t.battlefield(P0, SHAPESHIFTER);
        let walls = [(); 3].map(|_| t.graveyard(P0, "Wall of Roots"));
        t.recompute();
        assert!(use_roots(&mut t, s));
        rich(&mut t, P0);
        let search = t.hand(P0, "Search for Survivors");
        t.cast(P0, search).go();
        t.resolve_all();
        let search = t.g.current(search);
        t.g.exile_object(search, None);
        t.recompute();
        let graveyard = t.g.player(P0).graveyard.clone();
        assert!(graveyard.len() == 2 && graveyard.iter().all(|c| walls.contains(c)));
        let used = graveyard[1] == walls[2];
        assert_eq!(use_roots(&mut t, s), !used, "seed {seed}");
        seen[usize::from(used)] = true;
    }
    assert_eq!(seen, [true; 2]);
}

/// A permanent's choices are its abilities' own. Mirrorweave ("Each other creature becomes a copy of
/// target nonlegendary creature until end of turn.") gives a Meddling Mage the abilities of another:
/// no name was chosen for them, whatever it chose itself. A Clone that entered as a copy of one has
/// the name chosen for it, until it becomes a copy of another as well.
#[test]
fn a_meddling_mage_that_becomes_a_copy_of_another_has_no_chosen_name() {
    cr!("607.2d", "607.5", "607.5a", "707.2");
    ruling!(
        "Clone",
        "Any \"as [this creature] enters\" or \"[this creature] enters with\" abilities of the chosen creature will also work."
    );
    supported("Meddling Mage");
    supported("Mirrorweave");
    let mut t = game_of(2);
    let mut mages = Vec::new();
    for (p, name) in [(P0, "Shock"), (P1, "Lightning Bolt")] {
        t.answer(p, DecisionKind::Name, Answer::Text(name.into()));
        let mage = t.enter(p, "Meddling Mage");
        t.settle();
        mages.push(t.g.current(mage));
    }
    t.answer(P1, DecisionKind::Name, Answer::Text("Opt".into()));
    let clone = enter_copying(&mut t, P1, "Clone", mages[0]);
    assert_eq!(t.obj(clone).chars.name, "Meddling Mage");
    let cards = ["Shock", "Lightning Bolt", "Opt"].map(|n| t.hand(P0, n));
    let castable = |t: &mut TestGame| {
        rich(t, P0);
        cards.map(|c| can_cast(t, P0, c, CastMethod::Normal))
    };
    assert_eq!(castable(&mut t), [false; 3]);
    let weave = t.hand(P0, "Mirrorweave");
    t.cast(P0, weave).targets(&[obj(mages[0])]).go();
    t.resolve_all();
    assert_eq!(castable(&mut t), [false, true, true]);
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert_eq!(castable(&mut t), [false; 3]);
}

/// What a copy of a permanent bars is what was chosen for it as it entered (CR 707.5), whatever was
/// chosen for the original: for every card that says by a choice which spells can't be cast, or whose
/// abilities can't be activated. Alhammarret, High Arbiter's controller names one of the cards that
/// the opponents reveal: here there are none for P0's, and two for P1's.
#[test]
fn a_copy_bars_what_was_chosen_as_it_entered() {
    cr!("607.2d", "707.5", "614.12a");
    let name = |n: &str| Some((DecisionKind::Name, Answer::Text(n.into())));
    let option = |i| Some((DecisionKind::Option, Answer::Index(i)));
    let number = |n| Some((DecisionKind::Number, Answer::Number(n)));
    let names = || (name("Divination"), name("Shock"));
    for (original, copier, (first, second)) in [
        ("Meddling Mage", "Clone", names()),
        ("Council of the Absolute", "Clone", names()),
        ("Voidstone Gargoyle", "Clone", names()),
        ("Alhammarret, High Arbiter", "Clone", (None, option(1))),
        ("Nevermore", "Copy Enchantment", names()),
        ("Gideon's Intervention", "Copy Enchantment", names()),
        // Blue and red; mana values 3 and 1; sorcery and instant.
        ("Iona, Shield of Emeria", "Clone", (option(1), option(3))),
        ("Sanctum Prelate", "Clone", (number(3), number(1))),
        ("Archon of Valor's Reach", "Clone", (option(3), option(2))),
    ] {
        supported(original);
        let mut t = game_of(2);
        let cards = ["Divination", "Shock"].map(|n| t.hand(P0, n));
        if let Some((kind, answer)) = first {
            t.answer(P0, kind, answer);
        }
        let first = t.enter(P0, original);
        t.settle();
        if let Some((kind, answer)) = second {
            t.answer(P1, kind, answer);
        }
        let copy = enter_copying(&mut t, P1, copier, first);
        assert_eq!(t.obj(copy).chars.name, original);
        destroy(&mut t, first);
        rich(&mut t, P0);
        let castable = cards.map(|c| can_cast(&mut t, P0, c, CastMethod::Normal));
        assert_eq!(castable, [true, false], "{original}");
    }
    for (original, copier) in [
        ("Voidstone Gargoyle", "Clone"),
        ("Phyrexian Revoker", "Clone"),
        ("Pithing Needle", "Sculpting Steel"),
        ("Sorcerous Spyglass", "Sculpting Steel"),
        ("Disruptor Flute", "Sculpting Steel"),
        ("Petrified Hamlet", "Vesuva"),
    ] {
        supported(original);
        let land = original == "Petrified Hamlet";
        // "{T}: This creature deals 1 damage to any target." and "{1}: This land becomes a 2/2 Assembly-Worker
        // artifact creature until end of turn. ..."
        let (named, ability) = match land {
            true => ("Mishra's Factory", "becomes a 2/2"),
            false => ("Prodigal Sorcerer", "deals 1 damage"),
        };
        let mut t = game_of(2);
        let theirs = t.battlefield(P0, named);
        for (p, n) in [(P0, if land { "Island" } else { "Opt" }), (P1, named)] {
            t.answer(p, DecisionKind::Name, Answer::Text(n.into()));
        }
        let first = t.enter(P0, original);
        t.resolve_all();
        let copy = enter_copying(&mut t, P1, copier, first);
        t.resolve_all();
        assert_eq!(t.obj(copy).chars.name, original);
        destroy(&mut t, first);
        let usable = |t: &mut TestGame| {
            rich(t, P0);
            t.answer_targets(P0, &[pl(P1)]);
            activate_containing(t, P0, theirs, ability).is_ok()
        };
        assert!(!usable(&mut t), "{original}");
        destroy(&mut t, copy);
        assert!(usable(&mut t), "{original}");
    }
}

/// Haktos the Unscarred ("As Haktos enters, choose 2, 3, or 4 at random. Haktos has protection from each
/// mana value other than the chosen number."): a copy of him, and Volrath's Shapeshifter that enters
/// with him on top of the graveyard, goes by the number chosen for it.
#[test]
fn a_copy_of_haktos_has_protection_by_its_own_number() {
    cr!("607.2d", "707.5", "612.6");
    ruling!(
        "Haktos the Unscarred",
        "Haktos has protection from each possible mana value other than the chosen value"
    );
    const HAKTOS: &str = "Haktos the Unscarred";
    supported(HAKTOS);
    for copier in ["Clone", SHAPESHIFTER] {
        let mut numbers = std::collections::BTreeSet::new();
        for seed in 0..20 {
            let mut t = game_of(2);
            t.g.rng = ChaCha8Rng::seed_from_u64(seed);
            let it = if copier == "Clone" {
                let original = t.enter(P1, HAKTOS);
                t.settle();
                enter_copying(&mut t, P0, copier, original)
            } else {
                t.graveyard(P0, HAKTOS);
                let it = t.enter(P0, copier);
                t.settle();
                t.g.current(it)
            };
            assert_eq!(t.obj(it).chars.name, HAKTOS);
            let n = t.obj(it).choices.number.unwrap();
            for (source, mana_value) in [
                ("Shock", 1),
                ("Terminate", 2),
                ("Murder", 3),
                ("Snuff Out", 4),
            ] {
                let source = t.hand(P1, source);
                let protected = t.g.protected_from(it, source);
                assert_eq!(protected, mana_value != n, "{copier} {n} {mana_value}");
            }
            numbers.insert(n);
        }
        assert_eq!(numbers.into_iter().collect::<Vec<_>>(), [2, 3, 4]);
    }
}

/// The same with "can't attack": Teferi's Moat ("As this enchantment enters, choose a color.
/// Creatures of the chosen color without flying can't attack you."), a creature because of
/// Opalescence. What attacks is a copy of the first Moat, a white and blue creature, too.
#[test]
fn teferis_moat_that_becomes_a_copy_of_another_has_no_chosen_color() {
    cr!("607.2d", "607.5a", "707.2");
    supported("Teferi's Moat");
    for weave in [false, true] {
        let mut t = game_of(2);
        t.battlefield(P0, "Opalescence");
        let mut moats = Vec::new();
        for (p, color) in [(P0, 3), (P1, 0)] {
            t.answer(p, DecisionKind::Option, Answer::Index(color));
            let moat = t.enter(p, "Teferi's Moat");
            t.settle();
            moats.push(t.g.current(moat));
        }
        assert_eq!(t.obj(moats[1]).choices.color, Some(Color::White));
        let lions = t.battlefield(P0, "Savannah Lions");
        if weave {
            rich(&mut t, P0);
            let weave = t.hand(P0, "Mirrorweave");
            t.cast(P0, weave).targets(&[obj(moats[0])]).go();
            t.resolve_all();
            assert_eq!(t.obj(lions).chars.name, "Teferi's Moat");
        }
        t.g.recompute();
        assert!(t.obj(lions).chars.colors.contains(Color::White));
        assert_eq!(t.g.can_attack_target(lions, pl(P1)), weave);
    }
}

/// The same for the two that say what can't attack or doesn't untap: a Copy Enchantment that entered as
/// a copy of Teferi's Moat, or of An-Zerrin Ruins ("As this enchantment enters, choose a creature type.
/// Creatures of the chosen type don't untap during their controllers' untap steps.").
#[test]
fn a_copy_of_teferis_moat_or_an_zerrin_ruins_goes_by_its_own_choice() {
    cr!("607.2d", "707.5", "502.3", "508.1c");
    let creature_type = |t: &str| {
        let types = &subtype_lists().creature;
        types.iter().position(|x| x == t).unwrap()
    };
    // Blue and white; Giant and Cat (Savannah Lions).
    for (original, first, second) in [
        ("Teferi's Moat", 1, 0),
        (
            "An-Zerrin Ruins",
            creature_type("Giant"),
            creature_type("Cat"),
        ),
    ] {
        supported(original);
        let mut t = game_of(2);
        let lions = t.battlefield(P0, "Savannah Lions");
        let giant = t.battlefield(P0, "Hill Giant");
        t.answer(P0, DecisionKind::Option, Answer::Index(first));
        let first = t.enter(P0, original);
        t.settle();
        t.answer(P1, DecisionKind::Option, Answer::Index(second));
        let copy = enter_copying(&mut t, P1, "Copy Enchantment", first);
        assert_eq!(t.obj(copy).chars.name, original);
        destroy(&mut t, first);
        let free = if original == "Teferi's Moat" {
            [lions, giant].map(|c| t.g.can_attack_target(c, pl(P1)))
        } else {
            for c in [lions, giant] {
                t.g.tap(c);
            }
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::Upkeep);
            [lions, giant].map(|c| !t.obj(c).tapped)
        };
        assert_eq!(free, [false, true], "{original}");
    }
}

/// Exchange of Words ("... exchange the text boxes of those creatures.") gives each of two creatures
/// the other's abilities, as acquired from it, though they read the same as its own: no name was
/// chosen for a Meddling Mage's, and a Wall of Roots may use the one it got though both have been
/// used this turn. With the exchange over each has its own again.
#[test]
fn an_exchanged_text_box_gives_abilities_nothing_was_chosen_for() {
    cr!("602.5c", "607.5", "607.5a", "612.5");
    interp!("full-text-of-another-card-gives-new-abilities");
    supported("Exchange of Words");
    let exchange = |t: &mut TestGame, a: ObjectId, b: ObjectId| {
        t.answer_targets(P0, &[obj(a), obj(b)]);
        let words = t.enter(P0, "Exchange of Words");
        t.resolve_all();
        t.recompute();
        words
    };
    let mut t = game_of(2);
    let mut mages = Vec::new();
    for (p, name) in [(P0, "Shock"), (P1, "Lightning Bolt")] {
        t.answer(p, DecisionKind::Name, Answer::Text(name.into()));
        let mage = t.enter(p, "Meddling Mage");
        t.settle();
        mages.push(t.g.current(mage));
    }
    let cards = ["Shock", "Lightning Bolt"].map(|n| t.hand(P0, n));
    let castable = |t: &mut TestGame| {
        rich(t, P0);
        cards.map(|c| can_cast(t, P0, c, CastMethod::Normal))
    };
    assert_eq!(castable(&mut t), [false, false]);
    let words = exchange(&mut t, mages[0], mages[1]);
    assert_eq!(castable(&mut t), [true, true]);
    destroy(&mut t, words);
    assert_eq!(castable(&mut t), [false, false]);

    let mut t = game_of(2);
    let walls = [(); 2].map(|_| t.battlefield(P0, "Wall of Roots"));
    for w in walls {
        assert!(use_roots(&mut t, w) && !use_roots(&mut t, w));
    }
    let words = exchange(&mut t, walls[0], walls[1]);
    for w in walls {
        assert!(use_roots(&mut t, w) && !use_roots(&mut t, w));
        assert_eq!(t.counters(w, "-0/-1"), 2);
    }
    destroy(&mut t, words);
    assert!(!use_roots(&mut t, walls[0]) && !use_roots(&mut t, walls[1]));
}

/// Koh, the Face Stealer ("Pay 1 life: Choose a creature card exiled with Koh. Koh has all activated
/// and triggered abilities of the last chosen card.") with the cards named exiled.
fn koh(exiled: &[&str]) -> (TestGame, ObjectId, Vec<ObjectId>) {
    supported("Koh, the Face Stealer");
    let mut t = game_of(2);
    let koh = t.battlefield(P0, "Koh, the Face Stealer");
    let mut cards = Vec::new();
    for name in exiled {
        supported(name);
        let c = t.battlefield(P1, name);
        t.answer_yes(P0, true);
        t.g.destroy(c, None);
        t.resolve_all();
        let c = t.g.current(c);
        assert_eq!(t.zone(c), Zone::Exile);
        cards.push(c);
    }
    rich(&mut t, P0);
    (t, koh, cards)
}

fn choose_face(t: &mut TestGame, koh: ObjectId, card: ObjectId) {
    t.answer_choose(P0, &[obj(card)]);
    activate_containing(t, P0, koh, "Choose a creature card exiled").unwrap();
    t.resolve_all();
    t.recompute();
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m6kieomwks2b (Matt Tabak, Nov 26, 2025):
/// "choosing the same creature doesn't give you new instances of abilities, even if you choose a
/// different creature in between."
#[test]
fn koh_choosing_a_card_again_has_the_same_abilities() {
    cr!("602.5c", "702.177a");
    interp!("abilities-of-a-card-chosen-again-are-the-same");
    let (mut t, koh, cards) = koh(&["Greenbelt Guardian", "Grizzly Bears"]);
    // "Exhaust — {3}{G}: Put three +1/+1 counters on this creature."
    let exhaust = |t: &mut TestGame| {
        let ok = activate_containing(t, P0, koh, "three +1/+1 counters").is_ok();
        t.resolve_all();
        ok
    };
    choose_face(&mut t, koh, cards[0]);
    assert!(exhaust(&mut t));
    assert!(!exhaust(&mut t));
    choose_face(&mut t, koh, cards[1]);
    choose_face(&mut t, koh, cards[0]);
    assert!(!exhaust(&mut t));
    assert_eq!(t.counters(koh, "+1/+1"), 3);
}

/// https://bsky.app/profile/wotcmatt.bsky.social/post/3m5wbgvfgkk2z (Matt Tabak, Nov 18, 2025): two
/// cards of the same name have two abilities ("Activate only during your turn and only once each
/// turn."), each usable once.
#[test]
fn koh_has_the_ability_of_each_of_two_cards_with_one_name() {
    cr!("602.5c");
    interp!("abilities-of-a-card-chosen-again-are-the-same");
    let (mut t, koh, cards) = koh(&["Vivi Ornitier", "Vivi Ornitier"]);
    for (i, usable) in [(0, true), (1, true), (0, false), (1, false)] {
        choose_face(&mut t, koh, cards[i]);
        let r = activate_containing(&mut t, P0, koh, "Add X mana");
        assert_eq!(r.is_ok(), usable, "card {i}");
    }
    // Next turn each once more.
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    assert!(activate_containing(&mut t, P0, koh, "Add X mana").is_ok());
}
