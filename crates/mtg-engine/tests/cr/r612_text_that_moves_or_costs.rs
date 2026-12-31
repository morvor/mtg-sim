//! Text-changing effects (CR 612, 613.1c) on what an object's text says beyond the battlefield
//! and beyond one object: the costs and conditions of a spell, the text boxes two objects
//! exchange, and an ability that stays the same ability with other words.

use mtg_engine::ability::*;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::*;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The color words as they're offered: white, blue, black, red, green.
const RED: usize = 3;

/// "All instances of [from] in [object]'s text become [to]" (Sleight of Mind, Artificial
/// Evolution).
fn change_word(t: &mut TestGame, object: ObjectId, from: &str, to: &str) {
    let change = Effect::Modify {
        what: Sel::Target(0),
        mods: vec![Modification::ChangeText {
            from: from.into(),
            to: to.into(),
        }],
        duration: Duration::Permanent,
    };
    let mut ctx = mtg_engine::eval::Ctx::new(None, P0);
    ctx.targets = vec![vec![Entity::Object(object)]];
    t.g.exec(&change, &mut ctx);
    t.g.recompute();
}

/// P0's Exchange of Words exchanges the text boxes of the two creatures.
fn exchange(t: &mut TestGame, a: ObjectId, b: ObjectId) -> ObjectId {
    t.answer_targets(P0, &[a.into(), b.into()]);
    let words = t.enter(P0, "Exchange of Words");
    t.resolve_all();
    t.g.recompute();
    words
}

/// P0 controls Swirl the Mists; the word chosen is "red".
fn swirl_red(t: &mut TestGame) {
    t.answer(P0, DecisionKind::Option, Answer::Index(RED));
    t.enter(P0, "Swirl the Mists");
    t.resolve_all();
}

fn protected_from(t: &TestGame, id: ObjectId) -> Vec<String> {
    let c = &t.obj_now(id).chars;
    let from = c.keywords().filter(|k| k.kind == KeywordKind::Protection);
    from.map(|k| format!("{:?}", k.filter)).collect()
}

/// The text box that moves is the one the creature has, with the words another effect gave
/// it, and it keeps them though that effect stays behind.
#[test]
fn an_exchanged_text_box_has_the_words_it_was_changed_to() {
    cr!("612.5", "613.1c", "613.7");
    ruling!(
        "Exchange of Words",
        "each one loses its rules text and replaces it with the rules text the other one had"
    );
    let mut t = TestGame::new(2);
    let knight = t.battlefield(P0, "White Knight");
    let bears = t.battlefield(P0, "Grizzly Bears");
    change_word(&mut t, knight, "black", "red");
    let words = exchange(&mut t, knight, bears);
    assert_eq!(protected_from(&t, bears), ["Some(Color(Red))"]);
    assert!(t.obj_now(bears).chars.has_keyword(KeywordKind::FirstStrike));
    assert!(t.obj_now(knight).chars.abilities.is_empty());
    // A second exchange moves the text box the first one left there.
    let giant = t.battlefield(P0, "Hill Giant");
    exchange(&mut t, bears, giant);
    assert_eq!(protected_from(&t, giant), ["Some(Color(Red))"]);
    assert!(protected_from(&t, bears).is_empty());
    // Without the first exchange, the Knight has its own text, with the change; the second
    // one's text is what it was as that effect began.
    t.g.destroy(words, None);
    t.resolve_all();
    t.g.recompute();
    assert_eq!(protected_from(&t, knight), ["Some(Color(Red))"]);
    assert_eq!(protected_from(&t, giant), ["Some(Color(Red))"]);
}

/// The static abilities of a text box that moved have the timestamp of the effect that moved it
/// (CR 613.7a), later than that of an effect that was there already.
#[test]
fn a_moved_text_box_applies_from_when_it_moved() {
    cr!("613.7a", "612.5", "613.4b");
    let mut t = TestGame::new(2);
    let paladin = t.battlefield(P0, "Timber Paladin");
    let giant = t.battlefield(P0, "Hill Giant");
    let pacifism = t.hand(P0, "Pacifism");
    t.lands(P0, "Plains", 2);
    t.cast(P0, pacifism).target(giant).go();
    t.resolve_all();
    let square_up = t.hand(P0, "Square Up");
    t.lands(P0, "Forest", 2);
    t.cast(P0, square_up).target(giant).go();
    t.resolve_all();
    assert_eq!(t.pt(giant), (4, 4));
    exchange(&mut t, paladin, giant);
    assert_eq!(t.pt(giant), (3, 3), "enchanted by exactly one Aura");
}

/// "[This creature] is all colors" is text, and so is devoid: without it, the color of a
/// creature is that of its mana cost.
#[test]
fn a_text_box_that_defines_the_color_takes_it_along() {
    cr!("612.5", "604.3a", "202.2", "702.114a");
    let mut t = TestGame::new(2);
    let sphinx = t.battlefield(P0, "Sphinx of the Guildpact");
    let drone = t.battlefield(P0, "Slaughter Drone");
    exchange(&mut t, sphinx, drone);
    assert_eq!(t.obj_now(sphinx).chars.colors, ColorSet::NONE);
    assert_eq!(t.obj_now(drone).chars.colors, ColorSet::ALL);
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let drone = t.battlefield(P0, "Slaughter Drone");
    assert_eq!(t.obj_now(drone).chars.colors, ColorSet::NONE);
    exchange(&mut t, bears, drone);
    assert_eq!(t.obj_now(bears).chars.colors, ColorSet::NONE);
    assert_eq!(
        t.obj_now(drone).chars.colors,
        ColorSet::single(Color::Black)
    );
}

/// An ability activated this turn that may be activated only once each turn is spent with other
/// words too: the limit is the object's (CR 602.5b), and it's the same ability.
#[test]
fn once_each_turn_is_once_with_other_words_too() {
    cr!("602.5b", "612.1");
    let mut t = TestGame::new(2);
    let symbiote = t.battlefield(P0, "Wirewood Symbiote");
    let elves = t.battlefield(P0, "Llanowar Elves");
    let goblin = t.battlefield(P0, "Raging Goblin");
    let untaps = [Entity::Object(symbiote)];
    // (Before it's activated, the changed words are what counts.)
    let mut other = t.g.clone();
    std::mem::swap(&mut other, &mut t.g);
    change_word(&mut t, symbiote, "Elf", "Goblin");
    t.activate(P0, symbiote, 0, &untaps).unwrap();
    assert!(t.in_hand(P0, "Raging Goblin"));
    std::mem::swap(&mut other, &mut t.g);
    t.activate(P0, symbiote, 0, &untaps).unwrap();
    t.resolve_all();
    assert!(!t.on_battlefield(elves));
    change_word(&mut t, symbiote, "Elf", "Goblin");
    assert!(t.activate(P0, symbiote, 0, &untaps).is_err());
    assert!(t.on_battlefield(goblin));
    // On the next turn it may be activated again.
    t.advance_to(P1, Step::PrecombatMain);
    t.activate(P0, symbiote, 0, &untaps).unwrap();
    assert!(!t.on_battlefield(goblin));
}

/// A spell's alternative cost is what its text says on the stack (CR 601.2a–b), where Swirl the
/// Mists changes it.
#[test]
fn an_alternative_cost_has_the_words_of_the_spell() {
    cr!("601.2a", "601.2b", "612.1", "118.9");
    ruling!(
        "Swirl the Mists",
        "also affects spells that are cast and permanents that enter after"
    );
    // (The card, what its method is, a card of the printed color, whether it needs a target.)
    for (name, evoke, printed) in [
        ("Contagion", false, "Mind Rot"),
        ("Solitude", true, "Savannah Lions"),
    ] {
        let mut t = TestGame::new(2);
        swirl_red(&mut t);
        let giant = t.battlefield(P1, "Hill Giant");
        let spell = t.hand(P0, name);
        let of_printed_color = t.hand(P0, printed);
        let method = |t: &TestGame| {
            let options = t.g.cast_options(P0, spell);
            let mut ways = options.into_iter().map(|o| o.method);
            ways.find(|m| match m {
                CastMethod::Keyword(k) => evoke && *k == KeywordKind::Evoke,
                CastMethod::Alternative(_) => !evoke,
                _ => false,
            })
            .unwrap()
        };
        let way = method(&t);
        let was = t.g.clone();
        t.answer_targets(P0, &[giant.into()]);
        assert!(t.cast(P0, spell).method(way.clone()).try_go().is_err());
        t.g = was;
        t.clear_answers();
        let red = t.hand(P0, "Shock");
        t.answer_targets(P0, &[giant.into()]);
        t.cast(P0, spell).method(way).go();
        assert!(!t.in_hand(P0, "Shock") && t.in_exile("Shock"), "{name}");
        assert_eq!(t.zone(of_printed_color), Zone::Hand(P0));
        let _ = red;
    }
}

/// "Cast this spell only if you've cast another green spell this turn" is asked of the card as
/// casting it begins and again of the spell, with the words it has there (CR 601.3, 601.2e).
#[test]
fn a_condition_on_casting_has_the_words_of_the_card_and_then_of_the_spell() {
    cr!("601.2e", "601.3", "113.6e", "612.1");
    let castable = |cast: &[&str], swirl: bool| {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", 4);
        t.lands(P0, "Mountain", 1);
        if swirl {
            swirl_red(&mut t);
        }
        let battalion = t.hand(P0, "Talara's Battalion");
        for name in cast {
            let spell = t.hand(P0, name);
            t.cast(P0, spell).go();
            t.resolve_all();
        }
        t.cast(P0, battalion).try_go().is_ok()
    };
    assert!(castable(&["Arbor Elf"], false));
    assert!(!castable(&["Mons's Goblin Raiders"], false));
    assert!(!castable(&["Arbor Elf"], true));
    assert!(!castable(&["Mons's Goblin Raiders"], true));
    assert!(castable(&["Arbor Elf", "Mons's Goblin Raiders"], true));
}

/// "Protection from each color" has no color word, so there's nothing in it to change
/// (CR 612.2, 702.16h).
#[test]
fn each_color_is_no_color_word() {
    cr!("612.2", "702.16h");
    let mut t = TestGame::new(2);
    let angel = t.battlefield(P0, "Iridescent Angel");
    let before = protected_from(&t, angel);
    change_word(&mut t, angel, "white", "blue");
    assert_eq!(protected_from(&t, angel), before);
}

/// The word New Blood puts in the place of another is a word of its text (CR 612.1).
#[test]
fn the_new_word_of_a_text_change_can_be_changed_too() {
    cr!("612.1", "612.2");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Vampire Noble");
    t.battlefield(P0, "Llanowar Elves");
    let bears = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Swamp", 4);
    let blood = t.hand(P0, "New Blood");
    let blood = t.cast(P0, blood).target(bears).go();
    change_word(&mut t, blood, "Vampire", "Elf");
    // (The creature types on it are offered first.)
    t.answer(P0, DecisionKind::Option, Answer::Index(0));
    t.resolve_all();
    let c = &t.obj_now(bears).chars;
    assert_eq!(
        c.subtypes.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
        ["Elf"]
    );
}

/// Color words in what mana was spent, is unspent, or may be spent as (CR 612.2): not the mana
/// symbols.
#[test]
fn color_words_about_mana_change() {
    cr!("612.2", "107.4");
    let mut t = TestGame::new(2);
    // "Adamant — If at least three red mana was spent to cast this spell, ..."
    let paladin = t.hand(P0, "Embereth Paladin");
    t.lands(P0, "Forest", 3);
    t.lands(P0, "Mountain", 1);
    let paladin = t.cast(P0, paladin).go();
    change_word(&mut t, paladin, "red", "green");
    t.resolve_all();
    let paladin = t.named_on_battlefield("Embereth Paladin")[0];
    assert_eq!(t.counters(paladin, "+1/+1"), 1);
    // "Omnath gets +1/+1 for each unspent green mana you have."
    let omnath = t.battlefield(P0, "Omnath, Locus of Mana");
    let ritual = t.hand(P0, "Dark Ritual");
    t.lands(P0, "Swamp", 1);
    t.cast(P0, ritual).go();
    t.resolve();
    t.g.recompute();
    assert_eq!(t.pt(omnath), (1, 1));
    change_word(&mut t, omnath, "green", "black");
    assert_eq!(t.pt(omnath), (4, 4));
    // "You may spend white mana as though it were red mana."
    let glasses = t.battlefield(P0, "Sunglasses of Urza");
    let shock = t.hand(P0, "Shock");
    let was = t.g.clone();
    assert!(t.cast(P0, shock).target(P1).try_go().is_err());
    t.g = was;
    t.clear_answers();
    change_word(&mut t, glasses, "white", "black");
    t.cast(P0, shock).target(P1).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
}
