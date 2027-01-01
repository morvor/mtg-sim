//! Caged Sun and the abilities of lands that aren't mana abilities (register
//! `caged-sun-hears-abilities-that-arent-mana-abilities`). Part of what came up in going through the
//! answers of Wizards' rules team on Bluesky (`docs/wizards-answers/index.tsv`).

use crate::r_p108_common::obj;
use crate::r_s01_common::supported;
use crate::r_s02_common::destroy;
use crate::r_s04_common::add_mana;
use crate::r_s06_common::activate_containing;
use crate::r_s11_common::turn_face_up;
use crate::wizards_common::*;
use mtg_engine::decision::Answer;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// The options of "one mana of any color" in order.
const COLORS: [Color; 5] = [
    Color::White,
    Color::Blue,
    Color::Black,
    Color::Red,
    Color::Green,
];

/// A game with `p`'s Caged Sun ("As this artifact enters, choose a color. ... Whenever a land's
/// ability causes you to add one or more mana of the chosen color, add an additional one mana of that
/// color."), green chosen.
fn caged_sun(p: PlayerId) -> TestGame {
    supported("Caged Sun");
    let mut t = game_of(2);
    let sun = t.battlefield(p, "Caged Sun");
    t.g.objects[sun.0 as usize].choices.color = Some(Color::Green);
    t.recompute();
    t
}

/// P0's next choice of a color of mana.
fn choose_color(t: &mut TestGame, c: Color) {
    let i = COLORS.iter().position(|x| *x == c).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
}

fn of_type(t: &TestGame, p: PlayerId, ty: ManaType) -> usize {
    t.g.player(p).mana_pool.count(ty)
}

/// Crumbling Vestige ("When this land enters, add one mana of any color."): that ability uses the
/// stack (CR 605.5a), the Sun's doesn't.
#[test]
fn caged_sun_adds_mana_for_a_lands_enters_ability() {
    cr!("605.1b", "605.4a", "605.5a");
    interp!("caged-sun-hears-abilities-that-arent-mana-abilities");
    supported("Crumbling Vestige");
    for (sun, color, pool) in [
        (P0, Color::Green, (2, 0)),
        (P0, Color::Red, (0, 1)),
        // Another player's Caged Sun: "causes you to add".
        (P1, Color::Green, (1, 0)),
    ] {
        let mut t = caged_sun(sun);
        choose_color(&mut t, color);
        t.enter(P0, "Crumbling Vestige");
        t.settle();
        assert_eq!((t.stack_len(), mana(&t, P0)), (1, 0));
        t.resolve();
        assert_eq!(t.stack_len(), 0, "{}", t.dump_log());
        let got = (of_type(&t, P0, ManaType::G), of_type(&t, P0, ManaType::R));
        assert_eq!(got, pool, "{}", t.dump_log());
        assert_eq!((mana(&t, P0), mana(&t, P1)), (pool.0 + pool.1, 0));
    }
}

/// Branch of Vitu-Ghazi ("When this land is turned face up, add two mana of any one color. Until end
/// of turn, you don't lose this mana as steps and phases end."): one more mana, which is lost.
#[test]
fn caged_sun_adds_one_mana_for_two_made_at_once() {
    cr!("605.1b", "500.5", "603.2c");
    interp!("caged-sun-hears-abilities-that-arent-mana-abilities");
    supported("Branch of Vitu-Ghazi");
    let mut t = caged_sun(P0);
    add_mana(&mut t, P0, ManaType::C, 3);
    let card = t.hand(P0, "Branch of Vitu-Ghazi");
    let spell = t
        .cast(P0, card)
        .method(CastMethod::FaceDown(KeywordKind::Disguise))
        .go();
    t.resolve_all();
    let branch = t.g.current(spell);
    add_mana(&mut t, P0, ManaType::C, 3);
    choose_color(&mut t, Color::Green);
    assert!(turn_face_up(&mut t, P0, branch));
    t.settle();
    assert_eq!(t.stack_len(), 1);
    t.resolve();
    assert_eq!(t.stack_len(), 0);
    assert_eq!((of_type(&t, P0, ManaType::G), mana(&t, P0)), (3, 3));
    t.advance_to(P0, Step::BeginningOfCombat);
    assert_eq!((of_type(&t, P0, ManaType::G), mana(&t, P0)), (2, 2));
}

/// Deathrite Shaman's first ability ("{T}: Exile target land card from a graveyard. Add one mana of
/// any color.") has a target, so it isn't a mana ability (CR 605.1a); with Ashaya, Soul of the Wild
/// ("Nontoken creatures you control are Forest lands ...") it's a land's ability.
#[test]
fn caged_sun_adds_mana_for_a_lands_activated_ability_with_a_target() {
    cr!("605.1a", "605.1b", "605.5b");
    interp!("caged-sun-hears-abilities-that-arent-mana-abilities");
    supported("Deathrite Shaman");
    for ashaya in [false, true] {
        let mut t = caged_sun(P0);
        if ashaya {
            t.battlefield(P0, "Ashaya, Soul of the Wild");
        }
        let shaman = t.battlefield(P0, "Deathrite Shaman");
        let island = t.graveyard(P1, "Island");
        t.answer_targets(P0, &[obj(island)]);
        choose_color(&mut t, Color::Green);
        activate_containing(&mut t, P0, shaman, "Exile target land card").unwrap();
        t.resolve();
        assert_eq!(t.stack_len(), 0);
        let n = if ashaya { 2 } else { 1 };
        assert_eq!((of_type(&t, P0, ManaType::G), mana(&t, P0)), (n, n));
    }
}

/// Each of two Suns adds one mana, once: neither hears the other, which is no land. And it doesn't
/// matter that the land is gone as its ability resolves.
#[test]
fn each_caged_sun_adds_one_mana_once() {
    cr!("605.1b", "605.4a", "603.2c", "113.7a");
    interp!("caged-sun-hears-abilities-that-arent-mana-abilities");
    for suns in [1, 2] {
        let mut t = caged_sun(P0);
        if suns == 2 {
            let sun = t.battlefield(P0, "Caged Sun");
            t.g.objects[sun.0 as usize].choices.color = Some(Color::Green);
            t.recompute();
        }
        let forest = t.battlefield(P0, "Forest");
        t.activate(P0, forest, 0, &[]).unwrap();
        assert_eq!(
            (of_type(&t, P0, ManaType::G), mana(&t, P0)),
            (1 + suns, 1 + suns)
        );
        no_mana(&mut t, P0);
        choose_color(&mut t, Color::Green);
        let vestige = t.enter(P0, "Crumbling Vestige");
        t.settle();
        assert_eq!(t.stack_len(), 1);
        destroy(&mut t, vestige);
        assert!(!t.on_battlefield(vestige));
        t.resolve();
        assert_eq!(t.stack_len(), 0);
        assert_eq!(
            (of_type(&t, P0, ManaType::G), mana(&t, P0)),
            (1 + suns, 1 + suns)
        );
    }
}

/// Archway Commons ("When this land enters, sacrifice it unless you pay {1}."): the mana of a Forest
/// tapped to pay as that ability resolves is the Forest's ability's doing, and not the Commons's too.
#[test]
fn mana_made_to_pay_for_a_lands_ability_is_counted_once() {
    cr!("605.1b", "605.3a", "118.12a");
    interp!("caged-sun-hears-abilities-that-arent-mana-abilities");
    supported("Archway Commons");
    let mut t = caged_sun(P0);
    t.battlefield(P0, "Forest");
    t.answer_yes(P0, true);
    let commons = t.enter(P0, "Archway Commons");
    t.settle();
    assert_eq!((t.stack_len(), mana(&t, P0)), (1, 0));
    t.resolve();
    assert!(t.on_battlefield(commons));
    // {G} of the Forest and {G} of the Sun, one of them spent.
    assert_eq!((of_type(&t, P0, ManaType::G), mana(&t, P0)), (1, 1));
}

/// The mana of triggered mana abilities of other permanents isn't a land's: Wild Growth ("Whenever
/// enchanted land is tapped for mana, its controller adds an additional {G}.") and the Sun add one
/// each.
#[test]
fn caged_sun_adds_nothing_for_mana_of_wild_growth() {
    cr!("605.1b", "605.4a");
    ruling!(
        "Caged Sun",
        "An ability that triggers from the resolution of an activated mana ability is also a mana ability"
    );
    supported("Wild Growth");
    let mut t = caged_sun(P0);
    let forest = t.battlefield(P0, "Forest");
    let growth = t.battlefield(P0, "Wild Growth");
    assert!(t.g.attach(growth, obj(forest)));
    t.recompute();
    t.activate(P0, forest, 0, &[]).unwrap();
    assert_eq!((of_type(&t, P0, ManaType::G), mana(&t, P0)), (3, 3));
}
