//! Notes on Marvel Super Heroes (item rulings-notes-1): permanents that become copies
//! (Absorbing Man, The Mind Stone), copies of abilities on the stack (Echo, Scientist Supreme
//! of A.I.M.) and of spells with additional costs (Fin Fang Foom, Loki Laufeyson, Cosmic
//! Crucible).

use crate::r_notes1_common::*;
use crate::r_p021_common::{dress, has_subtype};
use crate::r_s01_common::{supported, tokens};
use crate::r_s02_common::{create_token, destroy};
use crate::r_s04_common::cycle;
use crate::r_s05_common::enter;
use crate::r_s06_common::{activate_containing, attach_new, has_kw};
use crate::r_s25_common::{abilities_from, spell_copies, targets_of};
use crate::r_s26_common::modes_on_stack;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Decision;
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

// --- Absorbing Man -------------------------------------------------------------------------

const MAN: &str = "Absorbing Man";

/// P0's Absorbing Man; P0's first main phase begins and his ability triggers, targeting
/// `target`. It hasn't resolved.
fn absorbing(t: &mut TestGame, target: ObjectId) -> ObjectId {
    supported(MAN);
    let man = t.battlefield(P0, MAN);
    t.set_step(P0, Step::Draw);
    t.answer_targets(P0, &[e(target)]);
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert_eq!(abilities(t), vec![(man, vec![e(target)])]);
    man
}

/// "... except his name is Absorbing Man, he's a legendary 4/4 Human Villain creature in
/// addition to his other types, and he has vigilance", with no counters and nothing attached.
fn still_himself(t: &TestGame, man: ObjectId) {
    let o = t.obj_now(man);
    assert_eq!(o.chars.name, MAN);
    assert_eq!(t.pt(man), (4, 4));
    assert!(o.chars.supertypes.contains(Supertype::Legendary));
    assert!(o.is(CardType::Creature));
    assert!(has_subtype(t, man, "Human") && has_subtype(t, man, "Villain"));
    assert!(has_kw(t, man, KeywordKind::Vigilance));
    assert!(crate::r_s26_common::fresh(t, man));
}

fn printed_abilities(t: &TestGame, id: ObjectId) -> Vec<String> {
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .map(|a| a.text.to_string())
        .collect()
}

#[test]
fn absorbing_man_copies_what_is_printed_and_not_what_happened_to_it() {
    cr!("707.2", "707.9b", "707.9d", "613.2a");
    release_note!("Absorbing Man", "a7097a0e");
    // P1's Juggernaut ({4} 5/3), dressed up: tapped, equipped, with counters, +3/+3 and green
    // and blue until end of turn.
    let mut t = TestGame::new(2);
    let jug = t.battlefield(P1, "Juggernaut");
    let plain = printed_abilities(&t, jug);
    let man = absorbing(&mut t, jug);
    dress(&mut t, P1, jug);
    assert_eq!(t.pt(jug), (12, 8));
    t.resolve();
    still_himself(&t, man);
    let o = t.obj_now(man);
    assert!(o.is(CardType::Artifact) && has_subtype(&t, man, "Juggernaut"));
    // Juggernaut's mana cost, so colorless; Juggernaut's abilities instead of his own.
    assert!(o.chars.colors.is_colorless());
    assert_eq!(t.g.mana_value_of(man), 4);
    let texts = printed_abilities(&t, man);
    assert!(plain.iter().all(|a| texts.contains(a)));
    assert!(!texts.iter().any(|a| a.contains("first main phase")));
    // A land that an effect made a 2/2 creature until end of turn: he copies the land.
    let mut t = TestGame::new(2);
    let forest = t.battlefield(P1, "Forest");
    let man = absorbing(&mut t, forest);
    crate::r_p021_common::animate_land(&mut t, forest);
    t.resolve();
    still_himself(&t, man);
    assert!(t.obj_now(man).is(CardType::Land) && has_subtype(&t, man, "Forest"));
    assert!(t.obj_now(man).chars.colors.is_colorless());
    let from = mana_left(&t, P0);
    t.activate(P0, man, 0, &[]).unwrap();
    assert_eq!(mana_left(&t, P0), from + 1);
    // His own state is untouched by the copy: +1/+1 counters and being tapped stay.
    let mut t = TestGame::new(2);
    let ring = t.battlefield(P1, "Sol Ring");
    let man = absorbing(&mut t, ring);
    grow(&mut t, P0, man, 2);
    t.g.tap(man);
    t.resolve();
    assert_eq!(t.pt(man), (6, 6));
    assert!(tapped(&t, man) && !tapped(&t, ring));
    // "Until your next turn": in P1's turn he still is one, in P0's next he is himself again
    // (and his ability triggers anew).
    t.advance_to(P1, Step::End);
    assert!(t.obj_now(man).is(CardType::Artifact));
    t.advance_to(P0, Step::Upkeep);
    assert!(!t.obj_now(man).is(CardType::Artifact));
    t.advance_to(P0, Step::PrecombatMain);
    t.settle();
    assert_eq!(abilities_from(&t, man).len(), 1);
}

#[test]
fn absorbing_man_copies_a_token_as_it_was_created_and_a_copy_as_what_it_copies() {
    cr!("707.2", "111.3", "707.2b", "707.9a");
    release_note!("Absorbing Man", "335c62e0");
    release_note!("Absorbing Man", "1f63a880");
    // A Treasure token ("{T}, Sacrifice this token: Add one mana of any color."), tapped.
    let mut t = TestGame::new(2);
    let treasure = create_token(&mut t, P1, "Treasure");
    let man = absorbing(&mut t, treasure);
    t.g.tap(treasure);
    t.resolve();
    still_himself(&t, man);
    let o = t.obj_now(man);
    assert!(o.is(CardType::Artifact) && has_subtype(&t, man, "Treasure"));
    assert!(o.chars.colors.is_colorless() && !o.is_token());
    t.activate(P0, man, 0, &[]).unwrap();
    assert!(t.in_graveyard(P0, MAN));
    // A 3/3 Doombot token (a colorless Robot Villain artifact creature named Doombot) that has
    // +1/+1 counters: its power and toughness are his, 4/4.
    let mut t = TestGame::new(2);
    enter(&mut t, P1, "Doctor Doom");
    t.resolve_all();
    let bot = tokens(&t, P1)[0];
    let man = absorbing(&mut t, bot);
    grow(&mut t, P1, bot, 3);
    t.resolve();
    still_himself(&t, man);
    assert!(has_subtype(&t, man, "Robot"));
    // Sculpting Steel that entered as a copy of Sol Ring: he has Sol Ring's ability, not
    // Sculpting Steel's.
    let mut t = TestGame::new(2);
    let ring = t.battlefield(P1, "Sol Ring");
    let steel = crate::r_p017_common::enter_copying(&mut t, P1, "Sculpting Steel", Some(ring));
    let man = absorbing(&mut t, steel);
    t.resolve();
    still_himself(&t, man);
    assert_eq!(t.g.mana_value_of(man), 1);
    assert_eq!(
        printed_abilities(&t, man)[0],
        printed_abilities(&t, ring)[0]
    );
    assert!(!printed_abilities(&t, man)
        .iter()
        .any(|a| a.contains("copy")));
    // Thespian's Stage that became a copy of a Forest "except it has this ability": he is a
    // Forest with that ability, as the copy is.
    let mut t = TestGame::new(2);
    let forest = t.battlefield(P1, "Forest");
    let stage = t.battlefield(P1, "Thespian's Stage");
    rich(&mut t, P1);
    t.answer_targets(P1, &[e(forest)]);
    activate_containing(&mut t, P1, stage, "becomes a copy").unwrap();
    t.resolve_all();
    let man = absorbing(&mut t, stage);
    t.resolve();
    still_himself(&t, man);
    assert!(has_subtype(&t, man, "Forest"));
    assert!(printed_abilities(&t, man)
        .iter()
        .any(|a| a.contains("becomes a copy")));
}

#[test]
fn absorbing_man_neither_enters_nor_leaves_as_he_changes() {
    cr!("707.4", "603.6a", "603.6c");
    release_note!("Absorbing Man", "3c6f8491");
    // Ichor Wellspring: "When this artifact enters or is put into a graveyard from the
    // battlefield, draw a card." Soul Warden sees no creature enter.
    let mut t = TestGame::new(2);
    let well = t.battlefield(P1, "Ichor Wellspring");
    t.battlefield(P0, "Soul Warden");
    let man = absorbing(&mut t, well);
    let hand = t.hand_size(P0);
    t.resolve();
    assert!(t.g.stack.is_empty());
    assert_eq!(t.g.current(man), man);
    assert_eq!((t.hand_size(P0), t.life(P0)), (hand, 20));
    // Nor as he stops being a copy.
    t.advance_to(P0, Step::Upkeep);
    t.settle();
    assert!(t.g.stack.is_empty());
    assert!(!t.obj_now(man).is(CardType::Artifact));
    assert_eq!(t.life(P0), 20);
    // While he is one, dying triggers the ability he has then.
    let mut t = TestGame::new(2);
    let well = t.battlefield(P1, "Ichor Wellspring");
    let man = absorbing(&mut t, well);
    t.resolve();
    let hand = t.hand_size(P0);
    destroy(&mut t, man);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 1);
}

#[test]
fn absorbing_man_stays_as_he_is_without_a_legal_target() {
    cr!("608.2b");
    release_note!("Absorbing Man", "1adbfea3");
    let mut t = TestGame::new(2);
    let ring = t.battlefield(P1, "Sol Ring");
    let man = absorbing(&mut t, ring);
    let before = printed_abilities(&t, man);
    destroy(&mut t, ring);
    t.resolve();
    assert!(t.g.stack.is_empty());
    still_himself(&t, man);
    assert_eq!(printed_abilities(&t, man), before);
    assert_eq!(t.g.mana_value_of(man), 3);
    assert!(!t.obj_now(man).is(CardType::Artifact));
}

// --- The Mind Stone ------------------------------------------------------------------------

const STONE: &str = "The Mind Stone";

/// Whether the object has the ability after The Mind Stone's ∞ now.
fn flickers(t: &TestGame, id: ObjectId) -> bool {
    has_step_trigger(t, id, "beginning of your end step")
}

fn has_step_trigger(t: &TestGame, id: ObjectId, when: &str) -> bool {
    t.obj_now(id).chars.abilities.iter().any(|a| {
        matches!(a.kind, AbilityKind::Triggered(_)) && a.text.to_lowercase().contains(when)
    })
}

fn harness(t: &mut TestGame, p: PlayerId, stone: ObjectId) {
    rich(t, p);
    t.g.objects[stone.0 as usize].tapped = false;
    activate_containing(t, p, stone, "Harness").unwrap();
    t.resolve_all();
}

#[test]
fn the_mind_stone_has_its_infinity_ability_only_once_harnessed_and_on_the_battlefield() {
    cr!("702.186b", "701.64a", "701.64b");
    release_note!("The Mind Stone", "1d5eb60b");
    supported(STONE);
    let mut t = TestGame::new(2);
    let stone = t.battlefield(P0, STONE);
    // A new Bears each time: the ability exiles it and returns it, a new object.
    let bears = t.battlefield(P0, "Grizzly Bears");
    assert!(!flickers(&t, stone));
    t.advance_to(P0, Step::End);
    t.settle();
    assert!(t.g.stack.is_empty());
    t.advance_to(P1, Step::PrecombatMain);
    harness(&mut t, P0, stone);
    assert!(flickers(&t, stone));
    t.advance_to(P0, Step::End);
    t.answer_targets(P0, &[e(bears)]);
    t.resolve_all();
    assert_ne!(t.g.current(bears), bears);
    assert!(t.on_battlefield(bears));
    // In another zone it hasn't the ability, harnessed before or not; back again, it is a new,
    // unharnessed permanent.
    for zone in [Zone::Graveyard(P0), Zone::Hand(P0), Zone::Exile] {
        crate::r_s05_common::move_to(&mut t, stone, zone);
        assert!(!flickers(&t, stone), "{zone:?}");
    }
    crate::r_s05_common::move_to(&mut t, stone, Zone::Battlefield);
    assert!(!flickers(&t, stone));
}

#[test]
fn being_harnessed_isnt_copied_and_stays_while_the_stone_is_something_else() {
    cr!("701.64b", "707.2", "702.186b");
    release_note!("The Mind Stone", "c630012f");
    let mut t = TestGame::new(2);
    let stone = t.battlefield(P0, STONE);
    harness(&mut t, P0, stone);
    // P1's Sculpting Steel copies it: a Mind Stone to be harnessed by itself.
    let copy = crate::r_p017_common::enter_copying(&mut t, P1, "Sculpting Steel", Some(stone));
    assert_eq!(t.obj_now(copy).chars.name, STONE);
    assert!(!flickers(&t, copy) && flickers(&t, stone));
    harness(&mut t, P1, copy);
    assert!(flickers(&t, copy));
    // So is a Sol Ring that becomes a copy of it where it is (Saheeli, below).
    let mut t = TestGame::new(2);
    let stone = t.battlefield(P0, STONE);
    harness(&mut t, P0, stone);
    let ring = t.battlefield(P0, "Sol Ring");
    t.battlefield(P0, "Mirror Gallery");
    let saheeli = t.battlefield(P0, "Saheeli, Sublime Artificer");
    t.answer_targets(P0, &[e(ring)]);
    t.answer_targets(P0, &[e(stone)]);
    activate_containing(&mut t, P0, saheeli, "becomes a copy").unwrap();
    t.resolve_all();
    assert_eq!(t.obj_now(ring).chars.name, STONE);
    assert!(!flickers(&t, ring) && flickers(&t, stone));
    harness(&mut t, P0, ring);
    assert!(flickers(&t, ring));
    // Saheeli: "−2: Target artifact you control becomes a copy of another target artifact or
    // creature you control until end of turn". As a Sol Ring it has no ∞ ability; as The Soul
    // Stone, which nobody harnessed, it has that one's at once, being harnessed itself.
    for (other, soul) in [("Sol Ring", false), ("The Soul Stone", true)] {
        let mut t = TestGame::new(2);
        let stone = t.battlefield(P0, STONE);
        harness(&mut t, P0, stone);
        let other = t.battlefield(P0, other);
        if soul {
            // "The 'legend rule' doesn't apply."
            t.battlefield(P0, "Mirror Gallery");
        }
        let saheeli = t.battlefield(P0, "Saheeli, Sublime Artificer");
        t.answer_targets(P0, &[e(stone)]);
        t.answer_targets(P0, &[e(other)]);
        activate_containing(&mut t, P0, saheeli, "becomes a copy").unwrap();
        t.resolve_all();
        assert_eq!(t.obj_now(stone).chars.name, t.obj_now(other).chars.name);
        assert!(!flickers(&t, stone));
        let returns = |id| has_step_trigger(&t, id, "beginning of your upkeep");
        assert_eq!(returns(stone), soul);
        assert!(!returns(other));
        // The effect ends: harnessed all along.
        t.advance_to(P1, Step::Upkeep);
        assert_eq!(t.obj_now(stone).chars.name, STONE);
        assert!(flickers(&t, stone));
    }
}

// --- Echo and Scientist Supreme --------------------------------------------------------------

/// P0's `copier` copies the ability `what` on the stack, keeping its targets; the copy is on
/// the stack above it.
fn copy_ability(t: &mut TestGame, copier: ObjectId, what: ObjectId) -> ObjectId {
    rich(t, P0);
    t.answer_yes(P0, false);
    t.answer_targets(P0, &[e(what)]);
    activate_containing(t, P0, copier, "Copy target").unwrap();
    t.answer_yes(P0, false);
    t.resolve();
    t.clear_answers();
    let top = *t.g.stack.last().unwrap();
    assert_ne!(top, what);
    top
}

/// The abilities P0's `copier` could target now.
fn copyable(t: &mut TestGame, copier: ObjectId) -> Vec<Entity> {
    crate::r_s04_common::ability_targets(t, copier, 0)
}

const ECHO: &str = "Echo, Perceptive Prodigy";
const SUPREME: &str = "Scientist Supreme of A.I.M.";

#[test]
fn echos_copy_is_one_more_instance_of_the_ability_from_the_same_source() {
    cr!("707.10", "707.10b", "113.7a");
    release_note!("Echo, Perceptive Prodigy", "67e74fd0");
    release_note!("Echo, Perceptive Prodigy", "ff8833ce");
    release_note!("Echo, Perceptive Prodigy", "14e2fa30");
    supported(ECHO);
    // Prodigal Sorcerer ("{T}: This creature deals 1 damage to any target") with Basilisk
    // Collar (deathtouch and lifelink): the copy's damage is the Sorcerer's too, even once it
    // is gone.
    for gone in [false, true] {
        let mut t = TestGame::new(2);
        let echo = t.battlefield(P0, ECHO);
        let sorcerer = t.battlefield(P0, "Prodigal Sorcerer");
        attach_new(&mut t, P0, "Basilisk Collar", sorcerer);
        let wurm = t.battlefield(P1, "Craw Wurm");
        let own = |t: &TestGame, id| t.obj_now(id).chars.abilities.len();
        let had = (own(&t, echo), own(&t, sorcerer));
        let ping = t.activate(P0, sorcerer, 0, &[e(wurm)]).unwrap().unwrap();
        let copy = copy_ability(&mut t, echo, ping);
        assert_eq!(
            abilities(&t),
            vec![(sorcerer, vec![e(wurm)]), (sorcerer, vec![e(wurm)])]
        );
        // Only the stack has it: no permanent gained an ability.
        assert_eq!((own(&t, echo), own(&t, sorcerer)), had);
        if gone {
            destroy(&mut t, sorcerer);
        }
        t.resolve();
        assert!(!t.g.is_live(copy) && t.g.is_live(ping));
        assert!(!t.on_battlefield(wurm));
        assert_eq!(t.life(P0), 21);
        let sources: Vec<ObjectId> = t
            .turn_events
            .iter()
            .filter_map(|ev| match ev {
                Event::Damage { source, .. } => Some(*source),
                _ => None,
            })
            .collect();
        assert_eq!(sources, vec![sorcerer]);
    }
    // An ability with no targets, activated or triggered: Archivist's "{T}: Draw a card."; Bold
    // Biochemist's power-up ability, twice as many counters and cards though it may be activated
    // only once; Elvish Visionary's "When this creature enters, draw a card."
    let mut t = TestGame::new(2);
    let echo = t.battlefield(P0, ECHO);
    let archivist = t.battlefield(P0, "Archivist");
    let draw = t.activate(P0, archivist, 0, &[]).unwrap().unwrap();
    let hand = t.hand_size(P0);
    copy_ability(&mut t, echo, draw);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 2);
    let mut t = TestGame::new(2);
    let echo = t.battlefield(P0, ECHO);
    let chemist = old(&mut t, P0, "Bold Biochemist");
    rich(&mut t, P0);
    let power = t.activate(P0, chemist, 0, &[]).unwrap().unwrap();
    let hand = t.hand_size(P0);
    copy_ability(&mut t, echo, power);
    t.resolve_all();
    assert_eq!((t.hand_size(P0), plus1(&t, chemist)), (hand + 4, 2));
    let mut t = TestGame::new(2);
    let echo = t.battlefield(P0, ECHO);
    enter(&mut t, P0, "Elvish Visionary");
    let trigger = *t.g.stack.last().unwrap();
    let hand = t.hand_size(P0);
    copy_ability(&mut t, echo, trigger);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 2);
}

#[test]
fn a_creature_source_can_be_a_card_or_a_spell() {
    cr!("109.2c", "113.7", "702.29a");
    release_note!("Echo, Perceptive Prodigy", "655ff7eb");
    // Cycling a creature card, and a card that isn't one.
    let mut t = TestGame::new(2);
    let echo = t.battlefield(P0, ECHO);
    let hierarch = t.hand(P0, "Greater Sandwurm");
    let vengeance = t.hand(P0, "Akroma's Vengeance");
    rich(&mut t, P0);
    let creature = cycle(&mut t, P0, hierarch, 0).unwrap().unwrap();
    let sorcery = cycle(&mut t, P0, vengeance, 0).unwrap().unwrap();
    let can = copyable(&mut t, echo);
    assert!(can.contains(&e(creature)) && !can.contains(&e(sorcery)));
    let hand = t.hand_size(P0);
    copy_ability(&mut t, echo, creature);
    t.resolve_all();
    assert_eq!(t.hand_size(P0), hand + 3);
    // A creature spell: Desolation Twin, "When you cast this spell, create a 10/10 colorless
    // Eldrazi creature token." It is countered meanwhile; its ability is still a creature
    // card's.
    for countered in [false, true] {
        let mut t = TestGame::new(2);
        let echo = t.battlefield(P0, ECHO);
        let twin = cast_rich(&mut t, P0, "Desolation Twin", &[]);
        t.settle();
        let trigger = *t.g.stack.last().unwrap();
        assert_ne!(trigger, twin);
        if countered {
            t.g.counter(twin, None);
            t.settle();
        }
        assert!(copyable(&mut t, echo).contains(&e(trigger)));
        copy_ability(&mut t, echo, trigger);
        t.resolve_all();
        assert_eq!(tokens(&t, P0).len(), 2);
    }
    // A creature that died: Festering Goblin's "When this creature dies".
    let mut t = TestGame::new(2);
    let echo = t.battlefield(P0, ECHO);
    let wurm = t.battlefield(P1, "Craw Wurm");
    let goblin = t.battlefield(P0, "Festering Goblin");
    t.answer_targets(P0, &[e(wurm)]);
    destroy(&mut t, goblin);
    let trigger = *t.g.stack.last().unwrap();
    assert!(copyable(&mut t, echo).contains(&e(trigger)));
    copy_ability(&mut t, echo, trigger);
    t.resolve_all();
    assert_eq!(t.pt(wurm), (4, 2));
}

#[test]
fn copies_of_a_linked_ability_are_linked_to_the_same_second_ability() {
    cr!("607.2a", "707.10b", "607.3");
    release_note!("Echo, Perceptive Prodigy", "c987aa69");
    // Hoarding Dragon: "When this creature enters, you may search your library for an artifact
    // card, exile it, then shuffle." "When this creature dies, you may put the exiled card
    // into its owner's hand."
    let mut t = TestGame::new(2);
    let echo = t.battlefield(P0, ECHO);
    let cards = [
        t.library_top(P0, "Sol Ring"),
        t.library_top(P0, "Mind Stone"),
        t.library_top(P0, "Juggernaut"),
    ];
    let dragon = enter(&mut t, P0, "Hoarding Dragon");
    let trigger = *t.g.stack.last().unwrap();
    copy_ability(&mut t, echo, trigger);
    for c in &cards[..2] {
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[e(*c)]);
        t.resolve();
        assert_eq!(t.zone(*c), Zone::Exile, "{}", t.dump_log());
    }
    assert!(t.g.stack.is_empty());
    destroy(&mut t, dragon);
    t.answer_yes(P0, true);
    t.resolve_all();
    assert!(t.in_hand(P0, "Sol Ring") && t.in_hand(P0, "Mind Stone"));
    assert!(!t.in_hand(P0, "Juggernaut"));
}

#[test]
fn a_copied_ability_wasnt_activated_and_didnt_trigger_additional_times() {
    cr!("707.10", "603.2d");
    release_note!("Echo, Perceptive Prodigy", "d1265dbc");
    release_note!("Scientist Supreme of A.I.M.", "d1265dbc");
    release_note!("Echo, Perceptive Prodigy", "35a8b444");
    release_note!("Scientist Supreme of A.I.M.", "35a8b444");
    // Rings of Brighthearth: "Whenever you activate an ability, if it isn't a mana ability, you
    // may pay {2}." Echo copies the Sorcerer's ability (a creature), Scientist Supreme the Rod
    // of Ruin's (an artifact).
    for (copier, source) in [(ECHO, "Prodigal Sorcerer"), (SUPREME, "Rod of Ruin")] {
        supported(copier);
        let mut t = TestGame::new(2);
        let copier_id = t.battlefield(P0, copier);
        let rings = t.battlefield(P0, "Rings of Brighthearth");
        let source = t.battlefield(P0, source);
        rich(&mut t, P0);
        let ping = t.activate(P0, source, 0, &[P1.into()]).unwrap().unwrap();
        t.settle();
        assert_eq!(waiting(&t, rings), 1);
        t.answer_yes(P0, false);
        t.resolve();
        t.answer_targets(P0, &[e(ping)]);
        activate_containing(&mut t, P0, copier_id, "Copy target").unwrap();
        t.settle();
        assert_eq!(waiting(&t, rings), 1);
        t.answer_yes(P0, false);
        t.resolve();
        assert_eq!(waiting(&t, rings), 0);
        // The copy arrives: nothing was activated.
        t.answer_yes(P0, false);
        t.resolve();
        assert_eq!(waiting(&t, source), 2, "{copier}");
        assert_eq!(waiting(&t, rings), 0, "{copier}");
        t.resolve_all();
        assert_eq!(t.life(P1), 18);
    }
    // Panharmonicon: "If an artifact or creature entering causes a triggered ability of a
    // permanent you control to trigger, that ability triggers an additional time." Twice, and
    // the copy is one more, not two.
    for (copier, enters) in [(ECHO, "Elvish Visionary"), (SUPREME, "Ichor Wellspring")] {
        let mut t = TestGame::new(2);
        let copier_id = t.battlefield(P0, copier);
        t.battlefield(P0, "Panharmonicon");
        let hand = t.hand_size(P0);
        let source = enter(&mut t, P0, enters);
        assert_eq!(waiting(&t, source), 2);
        let trigger = *t.g.stack.last().unwrap();
        copy_ability(&mut t, copier_id, trigger);
        assert_eq!(waiting(&t, source), 3, "{copier}");
        t.resolve_all();
        assert_eq!(t.hand_size(P0), hand + 3, "{copier}");
    }
}

// --- Copies of spells ------------------------------------------------------------------------

#[test]
fn a_copy_was_paid_for_as_the_spell_was() {
    cr!("707.10", "707.2", "702.194b");
    release_note!("Fin Fang Foom", "68f376bf");
    release_note!("Loki Laufeyson", "68f376bf");
    release_note!("Cosmic Crucible", "68f376bf");
    // HULK SMASH! ({1}{R}, teamwork 4): "Choose one. If this spell was cast using teamwork,
    // choose both instead. • Destroy target noncreature artifact. • Target creature you control
    // deals damage equal to its power to target creature an opponent controls."
    for copier in ["Fin Fang Foom", "Loki Laufeyson", "Cosmic Crucible"] {
        supported(copier);
        for teamwork in [true, false] {
            let mut t = TestGame::new(2);
            let by = t.battlefield(P0, copier);
            let wurm = t.battlefield(P0, "Craw Wurm");
            let team = [
                t.battlefield(P0, "Air Elemental"),
                t.battlefield(P0, "Hill Giant"),
            ];
            let rings = [
                t.battlefield(P1, "Sol Ring"),
                t.battlefield(P1, "Mind Stone"),
            ];
            let theirs = [
                t.battlefield(P1, "Grizzly Bears"),
                t.battlefield(P1, "Hill Giant"),
            ];
            rich(&mut t, P0);
            if copier == "Loki Laufeyson" {
                activate_containing(&mut t, P0, by, "next cast").unwrap();
                t.resolve();
            }
            let smash = t.hand(P0, "HULK SMASH!");
            t.answer_choose(P0, &[e(team[0])]);
            let mut cast = t.cast(P0, smash).kicked(teamwork);
            cast = if teamwork {
                cast.modes(&[0, 1])
                    .target(rings[0])
                    .target(wurm)
                    .target(theirs[0])
            } else {
                cast.modes(&[0]).target(rings[0])
            };
            let spell = cast.go();
            t.clear_answers();
            t.settle();
            assert_eq!(tapped(&t, team[0]), teamwork);
            assert_eq!(waiting(&t, by), 1, "{copier}");
            let from = t.asked().len();
            // "You may copy it" (Cosmic Crucible), then new targets for the copy.
            if copier == "Cosmic Crucible" {
                t.answer_yes(P0, true);
            }
            t.answer_yes(P0, true);
            t.answer_targets(P0, &[e(rings[1])]);
            if teamwork {
                t.answer_targets(P0, &[e(wurm)]);
                t.answer_targets(P0, &[e(theirs[1])]);
            }
            t.resolve();
            let copies = spell_copies(&t);
            assert_eq!(copies.len(), 1, "{copier}");
            assert_eq!(
                modes_on_stack(&t, copies[0]),
                modes_on_stack(&t, spell),
                "{copier}"
            );
            assert_eq!(
                targets_of(&t, copies[0]).len(),
                if teamwork { 3 } else { 1 }
            );
            assert!(!tapped(&t, team[1]) && !tapped(&t, wurm));
            assert!(!t
                .offered_since(from)
                .iter()
                .any(|(_, d)| matches!(d, Decision::OptionalCost { .. })));
            t.resolve_all();
            assert!(rings.iter().all(|r| !t.on_battlefield(*r)), "{copier}");
            for c in theirs {
                assert_eq!(t.on_battlefield(c), !teamwork, "{copier}");
            }
        }
        // Beast Mode ({1}{G}, teamwork 1) looks at it as it resolves: "Target creature gets
        // +2/+2 and gains trample until end of turn. Also put a +1/+1 counter on that creature
        // if this spell was cast using teamwork." Both do, or neither.
        for teamwork in [true, false] {
            let mut t = TestGame::new(2);
            let by = t.battlefield(P0, copier);
            let jug = t.battlefield(P0, "Juggernaut");
            let team = t.battlefield(P0, "Hill Giant");
            rich(&mut t, P0);
            if copier == "Loki Laufeyson" {
                activate_containing(&mut t, P0, by, "next cast").unwrap();
                t.resolve();
            }
            let beast = t.hand(P0, "Beast Mode");
            t.answer_choose(P0, &[e(team)]);
            t.cast(P0, beast).kicked(teamwork).target(jug).go();
            t.clear_answers();
            t.settle();
            assert_eq!(waiting(&t, by), 1, "{copier}");
            if copier == "Cosmic Crucible" {
                t.answer_yes(P0, true);
            }
            t.answer_yes(P0, false);
            t.resolve();
            assert_eq!(spell_copies(&t).len(), 1, "{copier}");
            t.resolve();
            assert_eq!(plus1(&t, jug), u32::from(teamwork), "{copier}: the copy");
            t.resolve_all();
            assert_eq!(plus1(&t, jug), 2 * u32::from(teamwork), "{copier}");
            let n = 4 + 2 * i32::from(teamwork);
            assert_eq!(t.pt(jug), (5 + n, 3 + n), "{copier}");
        }
    }
}

#[test]
fn fin_fang_foom_triggers_once_however_many_artifacts_and_lands_are_targeted() {
    cr!("603.2c", "115.3");
    release_note!("Fin Fang Foom", "6349d3b4");
    // Decimate targets an artifact and a land (and a creature and an enchantment); Seeds of
    // Strength targets one creature three times: an artifact creature, then one that isn't.
    let mut t = TestGame::new(2);
    let foom = t.battlefield(P0, "Fin Fang Foom");
    let all = [
        t.battlefield(P1, "Sol Ring"),
        t.battlefield(P1, "Grizzly Bears"),
        t.battlefield(P1, "Glorious Anthem"),
        t.battlefield(P1, "Forest"),
    ];
    cast_rich(&mut t, P0, "Decimate", &all.map(e));
    t.settle();
    assert_eq!(waiting(&t, foom), 1);
    t.answer_yes(P0, false);
    t.resolve();
    assert_eq!((spell_copies(&t).len(), plus1(&t, foom)), (1, 2));
    // Its copy isn't cast.
    assert_eq!(waiting(&t, foom), 0);
    for (creature, triggers) in [("Juggernaut", 1), ("Grizzly Bears", 0)] {
        let mut t = TestGame::new(2);
        let foom = t.battlefield(P0, "Fin Fang Foom");
        let c = t.battlefield(P0, creature);
        cast_rich(&mut t, P0, "Seeds of Strength", &[e(c); 3]);
        t.settle();
        assert_eq!(waiting(&t, foom), triggers, "{creature}");
        t.answer_yes(P0, false);
        let power = t.pt(c).0;
        t.resolve_all();
        assert_eq!(t.pt(c).0, power + 3 * (1 + triggers as i32), "{creature}");
        assert_eq!(plus1(&t, foom), 2 * triggers as u32, "{creature}");
    }
}

#[test]
fn loki_compares_with_his_power_as_the_spell_is_cast() {
    cr!("603.2", "603.7b", "608.2h");
    release_note!("Loki Laufeyson", "d66111d7");
    supported("Loki Laufeyson");
    // Loki is 2/1. Divination has mana value 3: copied once he has a +1/+1 counter as it is
    // cast, whenever he got it; not if he lost it before, or got it only afterwards.
    #[derive(Clone, Copy, PartialEq, Debug)]
    enum Case {
        Small,
        Grown,
        GrownThenDied,
        DiedSmall,
        Shrunk,
        GrownLate,
    }
    use Case::*;
    for (case, copied) in [
        (Small, false),
        (Grown, true),
        (GrownThenDied, true),
        (DiedSmall, false),
        (Shrunk, false),
        (GrownLate, false),
    ] {
        let mut t = TestGame::new(2);
        let loki = t.battlefield(P0, "Loki Laufeyson");
        if case == Shrunk {
            grow(&mut t, P0, loki, 1);
        }
        rich(&mut t, P0);
        activate_containing(&mut t, P0, loki, "next cast").unwrap();
        t.resolve();
        match case {
            Grown => grow(&mut t, P0, loki, 1),
            GrownThenDied => {
                grow(&mut t, P0, loki, 1);
                destroy(&mut t, loki);
            }
            DiedSmall => destroy(&mut t, loki),
            Shrunk => {
                t.g.objects[loki.0 as usize].counters.clear();
                t.g.dirty = true;
                t.g.recompute();
                assert_eq!(t.pt(loki), (2, 1));
            }
            Small | GrownLate => {}
        }
        cast_rich(&mut t, P0, "Divination", &[]);
        if case == GrownLate {
            grow(&mut t, P0, loki, 1);
        }
        t.settle();
        let hand = t.hand_size(P0);
        t.resolve_all();
        let drew = t.hand_size(P0) - hand;
        assert_eq!(drew, if copied { 4 } else { 2 }, "{case:?}");
        // A spell that wasn't one leaves the ability waiting for the next: Opt (1).
        if !copied {
            cast_rich(&mut t, P0, "Opt", &[]);
            t.settle();
            assert_eq!(t.stack_len(), 2, "{case:?}");
        }
    }
}
