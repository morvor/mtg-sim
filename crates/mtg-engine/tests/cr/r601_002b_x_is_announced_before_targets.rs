//! CR 601.2b–c, 602.2b: X is announced before the targets are chosen, so a spell or ability
//! can be cast or activated if some value of X that its controller could announce, and pay
//! for, leaves it with legal targets ("target creature with power X or less", "target spell
//! with mana value X"). The actions offered count on one X for everything that depends on
//! it: what the text allows it to be, the effects that prohibit casting the spell, the
//! targets and the cost.

use crate::r601_audit_common::*;
use mtg_engine::decision::Action;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// `P0`'s main phase with `spell` in hand and `n` lands called `land`, `P1` controlling
/// `permanent`: the board, the spell and the permanent.
fn board(spell: &str, land: &str, n: usize, permanent: &str) -> (TestGame, ObjectId, ObjectId) {
    supported(spell);
    let mut t = TestGame::new(2);
    let target = t.battlefield(P1, permanent);
    t.lands(P0, land, n);
    t.set_step(P0, Step::PrecombatMain);
    let card = t.hand(P0, spell);
    (t, card, target)
}

/// Whether `p` is offered the `index`th activated ability of `source`.
fn can_activate(t: &mut TestGame, p: PlayerId, source: ObjectId, index: usize) -> bool {
    t.g.turn.priority = Some(p);
    let activated = |a: &&ability::Ability| matches!(a.kind, ability::AbilityKind::Activated(_));
    let uid =
        t.g.obj(source)
            .chars
            .abilities
            .iter()
            .filter(activated)
            .nth(index)
            .unwrap()
            .uid;
    t.g.legal_actions(p).contains(&Action::Activate {
        source,
        ability: uid,
    })
}

#[test]
fn a_spell_is_offered_if_an_x_it_can_pay_for_gives_it_a_target() {
    cr!("601.2b", "601.2c", "107.3a", "202.3");
    interp!("castability-is-optimistic");
    // The least number of lands with which the spell has a legal target.
    for (spell, land, permanent, least) in [
        // Repeal, {X}{U}: "Return target nonland permanent with mana value X to its owner's
        // hand." Grizzly Bears has mana value 2, Hill Giant 4 and Ornithopter 0.
        ("Repeal", "Island", "Grizzly Bears", 3),
        ("Repeal", "Island", "Hill Giant", 5),
        ("Repeal", "Island", "Ornithopter", 1),
        // Killing Glare, {X}{B}: "Destroy target creature with power X or less."
        ("Killing Glare", "Swamp", "Grizzly Bears", 3),
        ("Killing Glare", "Swamp", "Craw Wurm", 7),
        // Gang Up, {X}{B}, is the same with assist; P1 has no mana to help with.
        ("Gang Up", "Swamp", "Grizzly Bears", 3),
        // Entrancing Melody, {X}{U}{U}: "Gain control of target creature with mana value X."
        ("Entrancing Melody", "Island", "Grizzly Bears", 4),
    ] {
        for lands in least - 1..=least + 1 {
            let (mut t, card, _) = board(spell, land, lands, permanent);
            assert_eq!(
                can_cast(&mut t, P0, card, CastMethod::Normal),
                lands >= least,
                "{spell} with {lands} lands, {permanent}"
            );
        }
        // Offered, it can be cast with every default choice.
        let (mut t, card, target) = board(spell, land, least, permanent);
        t.cast_with(P0, card, &[]).unwrap();
        t.resolve_all();
        assert!(
            !t.g.is_live(target) || t.g.obj(target).controller == P0,
            "{spell}"
        );
    }
}

/// Cost reductions let X exceed the mana available: with three Sapphire Medallions ("Blue
/// spells you cast cost {1} less to cast."), Entrancing Melody ({X}{U}{U}, "Gain control of
/// target creature with mana value X.") costs {1}{U}{U} with X = 4.
#[test]
fn an_x_above_the_mana_available_counts_if_reductions_pay_for_it() {
    cr!("601.2b", "601.2c", "601.2f");
    supported("Sapphire Medallion");
    for (islands, offered) in [(2, false), (3, true)] {
        let (mut t, card, giant) = board("Entrancing Melody", "Island", islands, "Hill Giant");
        for _ in 0..3 {
            t.battlefield(P0, "Sapphire Medallion");
        }
        assert_eq!(can_cast(&mut t, P0, card, CastMethod::Normal), offered);
        assert_eq!(t.cast_with(P0, card, &[]).is_ok(), offered);
        t.resolve_all();
        assert_eq!(t.g.obj(giant).controller == P0, offered);
    }
}

#[test]
fn a_counterspell_for_a_spell_with_mana_value_x_is_offered() {
    cr!("601.2b", "601.2c", "202.3e");
    ruling!(
        "Spell Blast",
        "if you wish to counter Volcanic Geyser (a spell with mana cost {X}{R}{R}) whose X is 7, you'll need to choose 9 for Spell Blast's X and pay {9}{U}"
    );
    supported("Spell Blast");
    // Spell Blast, {X}{U}: "Counter target spell with mana value X."
    for (islands, offered) in [(9, false), (10, true)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", islands);
        t.lands(P1, "Mountain", 9);
        t.set_step(P1, Step::PrecombatMain);
        let geyser = t.hand(P1, "Volcanic Geyser");
        let geyser = t.cast(P1, geyser).x(7).target(P0).go();
        let blast = t.hand(P0, "Spell Blast");
        assert_eq!(can_cast(&mut t, P0, blast, CastMethod::Normal), offered);
        if offered {
            t.cast(P0, blast).x(9).target(geyser).go();
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Volcanic Geyser"));
            assert_eq!(t.life(P0), 20);
        }
    }
}

#[test]
fn a_mode_whose_target_depends_on_x_counts_for_the_values_that_can_be_paid() {
    cr!("601.2b", "601.2c", "700.2a");
    supported("Confront the Past");
    // Confront the Past, {X}{B}: "Choose one — Return target planeswalker card with mana value
    // X or less from your graveyard to the battlefield; or remove twice X loyalty counters
    // from target planeswalker an opponent controls." Only the first has a target: Liliana
    // Vess, with mana value 5.
    for (swamps, offered) in [(5, false), (6, true)] {
        let mut t = TestGame::new(2);
        t.graveyard(P0, "Liliana Vess");
        t.lands(P0, "Swamp", swamps);
        t.set_step(P0, Step::PrecombatMain);
        let card = t.hand(P0, "Confront the Past");
        assert_eq!(can_cast(&mut t, P0, card, CastMethod::Normal), offered);
        if offered {
            t.cast_with(P0, card, &[]).unwrap();
            t.resolve_all();
            assert_eq!(t.named_on_battlefield("Liliana Vess").len(), 1);
        }
    }
}

#[test]
fn a_spell_cast_without_paying_its_mana_cost_has_only_the_targets_of_x_0() {
    cr!("107.3b", "601.2b", "601.2c");
    ruling!(
        "Omniscience",
        "If a spell has {X} in its mana cost, you must choose 0 as the value of X when casting it without paying its mana cost."
    );
    supported("Omniscience");
    // Omniscience: "You may cast spells from your hand without paying their mana costs." The
    // Bears (mana value 2) can't be Repeal's target then, whatever mana P0 has; Ornithopter
    // (0) can.
    let (mut t, card, _) = board("Repeal", "Island", 5, "Grizzly Bears");
    t.battlefield(P0, "Omniscience");
    assert!(!can_cast(&mut t, P0, card, CastMethod::Free));
    assert!(can_cast(&mut t, P0, card, CastMethod::Normal));
    let (mut t, card, _) = board("Repeal", "Island", 0, "Ornithopter");
    t.battlefield(P0, "Omniscience");
    assert!(can_cast(&mut t, P0, card, CastMethod::Free));
}

/// CR 107.3b, too, for a spell that also has an X in an additional cost (Bond of Agony's "As an
/// additional cost to cast this spell, pay X life."): the X of its mana cost, which isn't
/// paid, must be 0. No card has such a cost and a target that depends on X, so this is a
/// custom sorcery with Bond of Agony's cost and Killing Glare's effect.
#[test]
fn an_additional_cost_with_x_doesnt_lift_the_x_of_an_unpaid_mana_cost() {
    use mtg_engine::card::{CardDef, Layout};
    use mtg_engine::oracle::{compile, CompileContext};
    cr!("107.3b", "601.2b", "601.2c");
    let text = "As an additional cost to cast this spell, pay X life.\n\
                Destroy target creature with power X or less.";
    let tl = TypeLine::parse("Sorcery");
    let compiled = compile(
        text,
        &CompileContext {
            card_name: "Bond of Glares",
            full_name: "Bond of Glares",
            type_line: &tl,
            layout: Layout::Normal,
            face_index: 0,
            keywords: &[],
            power: None,
            toughness: None,
        },
    );
    assert!(
        compiled.unsupported.is_empty(),
        "{:?}",
        compiled.unsupported
    );
    let bond = CardDef::custom(object::Characteristics {
        name: "Bond of Glares".into(),
        mana_cost: mana::ManaCost::parse("{X}{B}"),
        card_types: tl.card_types,
        abilities: compiled.abilities,
        rules_text: std::sync::Arc::from(text),
        ..Default::default()
    });
    for (creature, free) in [("Grizzly Bears", false), ("Ornithopter", true)] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Omniscience");
        let target = t.battlefield(P1, creature);
        t.lands(P0, "Swamp", 3);
        t.set_step(P0, Step::PrecombatMain);
        let card = t.custom(P0, bond.clone(), object::Zone::Hand(P0));
        assert_eq!(can_cast(&mut t, P0, card, CastMethod::Free), free);
        // For its mana cost, X = 2 costs {2}{B} and 2 life.
        assert!(can_cast(&mut t, P0, card, CastMethod::Normal), "{creature}");
        t.cast(P0, card).x(2).target(target).go();
        t.resolve_all();
        assert!(!t.g.is_live(target));
        assert_eq!(t.life(P0), 18);
    }
}

/// "X can't be 0": the spell isn't offered to a player who could pay for no other X.
#[test]
fn a_spell_whose_x_cant_be_0_needs_the_mana_for_another_x() {
    cr!("107.3a", "601.2b", "601.2h");
    interp!("castability-is-optimistic");
    // Mind Grind, {X}{U}{B}: "... X can't be 0."
    supported("Mind Grind");
    for (swamps, offered) in [(1, false), (2, true)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Island", 1);
        t.lands(P0, "Swamp", swamps);
        t.set_step(P0, Step::PrecombatMain);
        let card = t.hand(P0, "Mind Grind");
        assert_eq!(can_cast(&mut t, P0, card, CastMethod::Normal), offered);
        assert_eq!(t.cast_with(P0, card, &[]).is_ok(), offered);
    }
    // Light Up the Night: "Flashback—{3}{R}, Remove X loyalty counters from among
    // planeswalkers you control. If you cast this spell this way, X can't be 0."
    supported("Light Up the Night");
    let flashback = CastMethod::Keyword(KeywordKind::Flashback);
    for walker in [false, true] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Mountain", 4);
        if walker {
            t.battlefield(P0, "Liliana Vess");
        }
        t.set_step(P0, Step::PrecombatMain);
        let card = t.graveyard(P0, "Light Up the Night");
        assert_eq!(can_cast(&mut t, P0, card, flashback.clone()), walker);
        assert_eq!(t.g.cast_spell(P0, card, flashback.clone()).is_ok(), walker);
    }
}

/// An X the spell's text defines is that value whatever is paid for it: with less mana than
/// it takes the spell isn't offered, and it can be cast without paying its mana cost.
#[test]
fn an_x_the_text_defines_is_the_only_one() {
    cr!("107.3b", "107.3c", "601.2b", "601.2h");
    ruling!(
        "Spoils of War",
        "X is set as you cast the spell to be exactly the number of appropriate cards in an opponent’s graveyard."
    );
    supported("Spoils of War");
    // Spoils of War, {X}{B}: "X is the number of artifact and/or creature cards in an
    // opponent's graveyard as you cast this spell. Distribute X +1/+1 counters among any
    // number of target creatures."
    let board = |swamps: usize| {
        let (mut t, card, bears) = board("Spoils of War", "Swamp", swamps, "Grizzly Bears");
        for _ in 0..3 {
            t.graveyard(P1, "Hill Giant");
        }
        (t, card, bears)
    };
    for swamps in [1, 3, 4] {
        let (mut t, card, bears) = board(swamps);
        assert_eq!(
            can_cast(&mut t, P0, card, CastMethod::Normal),
            swamps == 4,
            "{swamps} Swamps"
        );
        assert_eq!(t.cast(P0, card).target(bears).try_go().is_ok(), swamps == 4);
    }
    let (mut t, card, bears) = board(0);
    t.battlefield(P0, "Omniscience");
    assert!(can_cast(&mut t, P0, card, CastMethod::Free));
    let spell = t.cast(P0, card).method(CastMethod::Free).target(bears).go();
    assert_eq!(x_of(&t, spell), Some(3));
    t.resolve();
    assert_eq!(t.counters(bears, counters::PLUS1), 3);
}

/// Void Winnower: "Your opponents can't cast spells with even mana values." Rolling Thunder
/// ({X}{R}{R}) has mana value 2 with X = 0, so it takes the mana for X = 1.
#[test]
fn a_prohibited_x_isnt_one_the_spell_can_be_offered_for() {
    cr!("601.3a", "202.3e", "601.2b");
    ruling!(
        "Void Winnower",
        "For spells with {X} in their mana costs, use the value chosen for X to determine if the spell's mana value is even or not."
    );
    for (mountains, offered) in [(2, false), (3, true)] {
        let (mut t, card, _) = board("Rolling Thunder", "Mountain", mountains, "Void Winnower");
        assert_eq!(can_cast(&mut t, P0, card, CastMethod::Normal), offered);
        assert_eq!(t.cast_with(P0, card, &[]).is_ok(), offered);
    }
}

#[test]
fn an_ability_is_offered_if_the_x_that_gives_it_a_target_can_be_paid() {
    cr!("602.2b", "601.2b", "601.2c", "107.3a");
    interp!("default-numbers");
    ruling!(
        "Gorilla Shaman",
        "The cost to destroy a noncreature artifact with mana value 2 is {2} + {2} + {1} = {5}."
    );
    supported("Gorilla Shaman");
    // Gorilla Shaman, {X}{X}{1}: "Destroy target noncreature artifact with mana value X."
    // Mind Stone has mana value 2.
    for mountains in 1..=6 {
        let mut t = TestGame::new(2);
        let shaman = t.battlefield(P0, "Gorilla Shaman");
        let stone = t.battlefield(P1, "Mind Stone");
        t.lands(P0, "Mountain", mountains);
        t.set_step(P0, Step::PrecombatMain);
        let offered = mountains >= 5;
        assert_eq!(can_activate(&mut t, P0, shaman, 0), offered, "{mountains}");
        assert_eq!(t.activate(P0, shaman, 0, &[]).is_ok(), offered);
        t.resolve_all();
        assert_eq!(t.g.is_live(stone), !offered);
    }
    // Lazav, the Multifarious, {X}: "Lazav becomes a copy of target creature card in your
    // graveyard with mana value X ...". Training Grounds makes X = 6 cost {4}.
    supported("Lazav, the Multifarious");
    for (islands, offered) in [(3, false), (4, true)] {
        let mut t = TestGame::new(2);
        let lazav = t.battlefield(P0, "Lazav, the Multifarious");
        t.battlefield(P0, "Training Grounds");
        t.graveyard(P0, "Craw Wurm");
        t.lands(P0, "Island", islands);
        t.set_step(P0, Step::PrecombatMain);
        assert_eq!(can_activate(&mut t, P0, lazav, 0), offered);
        assert_eq!(t.activate(P0, lazav, 0, &[]).is_ok(), offered);
    }
}

#[test]
fn an_ability_pays_for_the_x_of_its_target_with_what_it_has() {
    cr!("602.2b", "601.2c", "107.3a", "606.6");
    interp!("castability-is-optimistic");
    ruling!(
        "Kozilek, the Great Distortion",
        "You can't activate the ability unless you can match the mana value of a spell on the stack to that of a card in your hand."
    );
    // Kozilek: "Discard a card with mana value X: Counter target spell with mana value X."
    supported("Kozilek, the Great Distortion");
    for (in_hand, offered) in [("Hill Giant", false), ("Mind Stone", true)] {
        let mut t = TestGame::new(2);
        let kozilek = t.battlefield(P0, "Kozilek, the Great Distortion");
        t.hand(P0, in_hand);
        t.lands(P1, "Forest", 2);
        t.set_step(P1, Step::PrecombatMain);
        let bears = t.hand(P1, "Grizzly Bears");
        t.cast(P1, bears).go();
        assert_eq!(can_activate(&mut t, P0, kozilek, 0), offered, "{in_hand}");
        assert_eq!(t.activate(P0, kozilek, 0, &[]).is_ok(), offered);
        t.resolve_all();
        assert_eq!(
            t.named_on_battlefield("Grizzly Bears").len(),
            usize::from(!offered)
        );
    }
    // Sidisi, {T}, Sacrifice a creature you control with mana value X other than Sidisi:
    // "Return target creature card with mana value X plus 1 from your graveyard to the
    // battlefield." With Elvish Visionary (2) to sacrifice, Llanowar Elves (1) isn't a target.
    supported("Sidisi, Regent of the Mire");
    for (creature, offered) in [("Llanowar Elves", false), ("Gray Ogre", true)] {
        let mut t = TestGame::new(2);
        let sidisi = t.battlefield(P0, "Sidisi, Regent of the Mire");
        t.battlefield(P0, "Elvish Visionary");
        t.graveyard(P0, creature);
        t.set_step(P0, Step::PrecombatMain);
        assert_eq!(can_activate(&mut t, P0, sidisi, 0), offered, "{creature}");
        assert_eq!(t.activate(P0, sidisi, 0, &[]).is_ok(), offered);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(creature).len(), usize::from(offered));
        assert_eq!(
            t.named_on_battlefield("Elvish Visionary").len(),
            usize::from(!offered)
        );
    }
    // Sorin, −X: "Return target creature card with mana value X from your graveyard to the
    // battlefield." He has four loyalty counters, whatever mana P0 has.
    supported("Sorin, Vengeful Bloodlord");
    for (creature, offered) in [("Serra Angel", false), ("Hill Giant", true)] {
        let mut t = TestGame::new(2);
        let sorin = t.battlefield(P0, "Sorin, Vengeful Bloodlord");
        assert_eq!(t.counters(sorin, counters::LOYALTY), 4);
        t.graveyard(P0, creature);
        t.lands(P0, "Swamp", 5);
        t.set_step(P0, Step::PrecombatMain);
        assert_eq!(can_activate(&mut t, P0, sorin, 1), offered, "{creature}");
        assert_eq!(t.activate(P0, sorin, 1, &[]).is_ok(), offered);
        t.resolve_all();
        assert_eq!(t.named_on_battlefield(creature).len(), usize::from(offered));
    }
}
