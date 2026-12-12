//! Trinisphere (compiled; was hand-written): `GameRule::MinimumSpellCost` with the
//! condition "as long as ~ is untapped": a minimum total cost of three mana, applied
//! after reductions (CR 601.2f).

use mtg_engine::testing::*;
use mtg_engine::*;

#[test]
fn one_mana_spell_costs_three_while_untapped() {
    cr!("601.2f");
    ruling!(
        "Trinisphere",
        "The mana value of the spell remains unchanged"
    );
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Trinisphere");
    t.lands(P0, "Mountain", 2);
    let bolt = t.hand(P0, "Lightning Bolt");
    assert!(t.cast(P0, bolt).target(P1).try_go().is_err());
    t.lands(P0, "Mountain", 1);
    let bolt = t.g.current(bolt);
    let spell = t.cast(P0, bolt).target(P1).go();
    // The mana value of the spell is unchanged (it's still 1).
    assert_eq!(t.g.mana_value_of(spell), 1);
    t.resolve();
    assert_eq!(t.life(P1), 17);
    // All three lands were tapped to pay {2}{R}.
    let untapped =
        t.g.permanents_controlled_by(P0)
            .into_iter()
            .filter(|&l| !t.g.obj(l).tapped)
            .count();
    assert_eq!(untapped, 0);
}

#[test]
fn no_effect_while_tapped_or_on_expensive_spells() {
    cr!("601.2f");
    let mut t = TestGame::new(2);
    let tri = t.battlefield(P1, "Trinisphere");
    t.g.objects[tri.0 as usize].tapped = true;
    t.g.recompute();
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(P1).go();
    t.resolve();
    assert_eq!(t.life(P1), 17);
    // Untapped: a four-mana spell still costs four.
    t.g.objects[tri.0 as usize].tapped = false;
    t.g.recompute();
    t.lands(P0, "Mountain", 4);
    let giant = t.hand(P0, "Hill Giant");
    t.cast(P0, giant).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Hill Giant").len(), 1);
}

#[test]
fn applies_after_cost_reductions() {
    cr!("601.2f");
    ruling!("Trinisphere", "Finally, apply Trinisphere's effect");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Trinisphere");
    // "Spells cost {1} less to cast": a three-mana spell would cost two.
    t.battlefield(P1, "Helm of Awakening");
    t.lands(P0, "Mountain", 2);
    let ogre = t.hand(P0, "Gray Ogre");
    assert!(t.cast(P0, ogre).try_go().is_err());
    t.lands(P0, "Mountain", 1);
    let ogre = t.g.current(ogre);
    t.cast(P0, ogre).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Gray Ogre").len(), 1);
    // Without Trinisphere, the Helm's reduction alone makes it cost two.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Helm of Awakening");
    t.lands(P0, "Mountain", 2);
    let ogre = t.hand(P0, "Gray Ogre");
    t.cast(P0, ogre).go();
    t.resolve();
    assert_eq!(t.named_on_battlefield("Gray Ogre").len(), 1);
}

#[test]
fn x_counts_as_its_chosen_value() {
    cr!("601.2f", "107.3a");
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Trinisphere");
    // Blaze with X = 3 costs {3}{R}: already more than three mana.
    t.lands(P0, "Mountain", 4);
    let blaze = t.hand(P0, "Blaze");
    t.cast(P0, blaze).x(3).target(P1).go();
    t.resolve();
    assert_eq!(t.life(P1), 17);
    // With X = 1 it would cost {1}{R}: it costs three.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Trinisphere");
    t.lands(P0, "Mountain", 2);
    let blaze = t.hand(P0, "Blaze");
    assert!(t.cast(P0, blaze).x(1).target(P1).try_go().is_err());
    t.lands(P0, "Mountain", 1);
    let blaze = t.g.current(blaze);
    t.cast(P0, blaze).x(1).target(P1).go();
    t.resolve();
    assert_eq!(t.life(P1), 19);
}

/// The untapped permanents `p` controls.
fn untapped(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents_controlled_by(p)
        .into_iter()
        .filter(|&l| !t.g.obj(l).tapped)
        .count()
}

#[test]
fn a_phyrexian_symbol_announced_as_2_life_still_counts_as_one_mana() {
    cr!("601.2b", "601.2f", "107.4f");
    interp!("minimum-total-cost-counts-symbols-before-the-ways-are-applied");
    use mtg_engine::decision::Answer;
    // Gitaxian Probe ({U/P}) with 2 life announced for {U/P} as it's proposed: the minimum
    // counts the symbol as one mana, so the total cost is {2} and 2 life.
    let mut t = TestGame::new(2);
    t.battlefield(P1, "Trinisphere");
    t.lands(P0, "Island", 3);
    let probe = t.hand(P0, "Gitaxian Probe");
    // "How will you pay {U/P}?": either way, {U}, or 2 life.
    t.answer(P0, DecisionKind::Option, Answer::Index(2));
    t.cast(P0, probe).target(P1).go();
    assert_eq!(t.life(P0), 18);
    assert_eq!(untapped(&t, P0), 1);
}
