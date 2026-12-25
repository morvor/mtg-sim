//! Where a spell goes as it resolves, changed for that spell only (CR 608.2n, 614.1a,
//! 611.2f): Soulfire Grand Master, Feather, the Redeemed, Forger's Foundry; and Jade Orb
//! of Dragonkind's counter and hexproof for the spell its mana was spent on (CR 400.7a).

use mtg_engine::decision::{Action, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn assert_supported(names: &[&str]) {
    for n in names {
        let u = card(n).unsupported_text().join(" | ");
        assert!(u.is_empty(), "{n} has unsupported text: {u}");
    }
}

#[test]
fn soulfire_grand_master_returns_the_next_instant_from_hand_to_hand() {
    cr!("611.2f", "608.2n", "614.1a");
    assert_supported(&["Soulfire Grand Master"]);
    let mut t = TestGame::new(2);
    let sgm = t.battlefield(P0, "Soulfire Grand Master");
    t.lands(P0, "Mountain", 6);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.activate(P0, sgm, 0, &[]).unwrap();
    t.resolve_all();
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert!(t.in_hand(P0, "Lightning Bolt"));
    // Only the next one.
    let bolt = t.g.player(P0).hand[0];
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Lightning Bolt"));
}

#[test]
fn soulfire_grand_master_not_for_a_spell_cast_from_the_graveyard() {
    cr!("611.2f");
    let mut t = TestGame::new(2);
    let sgm = t.battlefield(P0, "Soulfire Grand Master");
    t.lands(P0, "Mountain", 6);
    t.lands(P0, "Island", 1);
    t.activate(P0, sgm, 0, &[]).unwrap();
    t.resolve_all();
    // Flashback (from the graveyard): exiled as usual.
    let think = t.graveyard(P0, "Think Twice");
    t.cast(P0, think)
        .method(mtg_engine::object::CastMethod::Keyword(
            KeywordKind::Flashback,
        ))
        .go();
    t.resolve_all();
    assert!(t.in_exile("Think Twice"));
    // That spell didn't use it up: the next instant cast from the hand returns to it.
    t.lands(P0, "Mountain", 1);
    let bolt = t.hand(P0, "Lightning Bolt");
    t.cast(P0, bolt).target(Entity::Player(P1)).go();
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    assert!(t.in_hand(P0, "Lightning Bolt"));
}

#[test]
fn feather_exiles_the_spell_and_returns_it_at_the_end_step() {
    cr!("608.2n", "603.7a");
    assert_supported(&["Feather, the Redeemed"]);
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Feather, the Redeemed");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 1);
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(bears).go();
    t.resolve_all();
    assert_eq!(t.pt(bears), (5, 5));
    assert!(t.in_exile("Giant Growth"));
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_hand(P0, "Giant Growth"));
    // Targeting an opponent's creature: no trigger.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Feather, the Redeemed");
    let theirs = t.battlefield(P1, "Grizzly Bears");
    t.lands(P0, "Forest", 1);
    let growth = t.hand(P0, "Giant Growth");
    t.cast(P0, growth).target(theirs).go();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Giant Growth"));
}

#[test]
fn forgers_foundry_exiles_the_spell_its_mana_paid_for() {
    cr!("106.6", "608.2n", "607.2a");
    assert_supported(&["Forger's Foundry"]);
    let mut t = TestGame::new(2);
    let ff = t.battlefield(P0, "Forger's Foundry");
    t.activate(P0, ff, 0, &[]).unwrap();
    let opt = t.hand(P0, "Opt");
    t.library_top(P0, "Island");
    t.library_top(P0, "Island");
    t.answer_yes(P0, true);
    t.cast(P0, opt).go();
    t.resolve_all();
    assert!(t.in_exile("Opt"));
    // Its second ability casts it from exile.
    t.g.objects[ff.0 as usize].tapped = false;
    t.lands(P0, "Island", 5);
    t.library_top(P0, "Island");
    let exiled = t.g.current(opt);
    t.answer_choose(P0, &[Entity::Object(exiled)]);
    t.answer_yes(P0, true);
    t.activate(P0, ff, 1, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Opt"));
}

#[test]
fn jade_orb_dragon_enters_with_a_counter_and_hexproof() {
    cr!("106.6", "614.1c", "400.7a");
    assert_supported(&["Jade Orb of Dragonkind"]);
    let mut t = TestGame::new(2);
    let orb = t.battlefield(P0, "Jade Orb of Dragonkind");
    t.lands(P0, "Mountain", 5);
    t.activate(P0, orb, 0, &[]).unwrap();
    let dragon = t.hand(P0, "Shivan Dragon");
    t.cast(P0, dragon).go();
    t.resolve_all();
    let d = t.named_on_battlefield("Shivan Dragon")[0];
    assert_eq!(t.counters(d, "+1/+1"), 1);
    assert!(t.obj_now(d).has_keyword(KeywordKind::Hexproof));
    let _ = Zone::Exile;
}

/// How the options of the last choice among replacement effects begin.
fn offered(t: &TestGame) -> Vec<String> {
    let choice = t.asked().iter().rev().find_map(|(_, d)| match d {
        Decision::ChooseReplacement { options } => Some(options.clone()),
        _ => None,
    });
    let first = |o: &String| o.split([':', ',']).next().unwrap_or_default().to_string();
    choice.unwrap_or_default().iter().map(first).collect()
}

/// P0 casts `card` from their hand (as `half`, if given) with `others` on the battlefield,
/// targeting `target`, and picks the `pick`th of the effects that would send it elsewhere than
/// to their graveyard.
fn resolved_with(
    others: &[&str],
    card: &str,
    half: Option<CastMethod>,
    pick: usize,
    target: &dyn Fn(&mut TestGame) -> Entity,
) -> TestGame {
    let mut t = TestGame::new(2);
    for o in others {
        t.battlefield(P0, o);
    }
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Island", 1);
    t.lands(P0, "Mountain", 4);
    let target = target(&mut t);
    let spell = t.hand(P0, card);
    let cast = t.cast(P0, spell).target(target);
    match half {
        Some(half) => cast.method(half).go(),
        None => cast.go(),
    };
    t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
    t.resolve_all();
    t
}

#[test]
fn only_the_effect_its_controller_chooses_applies_to_an_adventure_spell() {
    cr!("616.1", "614.1a", "702.88a", "716.3d");
    ruling!(
        "Maestros Ascendancy",
        "it's exiled as it resolves with the replacement effect created by the Adventure rules and you may cast the creature card from exile later"
    );
    ruling!(
        "Cast Through Time",
        "If a replacement effect would cause a spell with rebound that you cast from your hand to be put somewhere else instead of your graveyard"
    );
    // Bonecrusher Giant's Stomp ({1}{R}: "... Stomp deals 2 damage to any target.").
    let giant = "Bonecrusher Giant";
    let stomp = |others: &[&str], pick| {
        let half = Some(CastMethod::Half(1));
        resolved_with(others, giant, half, pick, &|_| P1.into())
    };
    // Rebound's ability triggers in its controller's next upkeep.
    let rebounds = |t: &mut TestGame| {
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        t.stack_len()
    };
    let castable = |t: &mut TestGame| {
        let card = t.g.find_in_zone(Zone::Exile, giant)[0];
        t.g.turn.priority = Some(P0);
        let actions = t.g.legal_actions(P0);
        let is_it = |a: &Action| matches!(a, Action::Cast { card: c, .. } if *c == card);
        actions.iter().any(is_it)
    };
    let mut t = stomp(&["Cast Through Time"], 0);
    assert_eq!(offered(&t), ["Adventure", "Rebound"]);
    assert!(castable(&mut t));
    assert_eq!(rebounds(&mut t), 0);
    let mut t = stomp(&["Cast Through Time"], 1);
    assert!(!castable(&mut t));
    assert_eq!(rebounds(&mut t), 1);
    // "Exile it instead": for good.
    let mut t = stomp(&["Rest in Peace"], 0);
    assert_eq!(offered(&t), ["Adventure", "Rest in Peace"]);
    assert!(castable(&mut t));
    let mut t = stomp(&["Rest in Peace"], 1);
    assert!(!castable(&mut t));
    // "Put that card into your hand instead of into your graveyard as it resolves."
    for (pick, hand) in [(0, false), (1, true)] {
        let mut t = TestGame::new(2);
        let master = t.battlefield(P0, "Soulfire Grand Master");
        t.lands(P0, "Mountain", 6);
        t.activate(P0, master, 0, &[]).unwrap();
        t.resolve_all();
        let card = t.hand(P0, giant);
        t.cast(P0, card).method(CastMethod::Half(1)).target(P1).go();
        t.answer(P0, DecisionKind::Replacement, Answer::Index(pick));
        t.resolve_all();
        assert_eq!(t.in_hand(P0, giant), hand);
        assert_eq!(t.in_exile(giant), !hand);
    }
}

#[test]
fn only_the_effect_its_controller_chooses_applies_to_an_omen_spell() {
    cr!("616.1", "702.88a", "721.3d");
    // Dirgur Island Dragon's Skimming Strike ({1}{U}: "Tap up to one target creature. Draw a
    // card.").
    let dragon = "Dirgur Island Dragon";
    for (pick, exiled) in [(0, false), (1, true)] {
        let others = ["Cast Through Time"];
        let half = Some(CastMethod::Half(1));
        let bears = |t: &mut TestGame| t.battlefield(P1, "Grizzly Bears").into();
        let t = resolved_with(&others, dragon, half, pick, &bears);
        assert_eq!(offered(&t), ["Omen", "Rebound"]);
        assert_eq!(t.in_exile(dragon), exiled);
        assert_eq!(
            t.g.find_in_zone(Zone::Library(P0), dragon).len(),
            usize::from(!exiled)
        );
    }
}

#[test]
fn only_the_effect_its_controller_chooses_applies_to_a_spell_that_would_rebound() {
    cr!("616.1", "614.1a", "702.88a");
    ruling!(
        "Feather, the Redeemed",
        "If another replacement effect instructs you to exile an instant or sorcery spell, such as that of Dreadhorde Arcanist or the flashback keyword, you may choose to apply Feather's replacement effect first."
    );
    for (pick, returns) in [(0, false), (1, true)] {
        let others = ["Feather, the Redeemed", "Cast Through Time"];
        let bears = |t: &mut TestGame| t.battlefield(P0, "Grizzly Bears").into();
        let mut t = resolved_with(&others, "Giant Growth", None, pick, &bears);
        assert_eq!(offered(&t), ["Rebound", "Exile it instead"]);
        assert!(t.in_exile("Giant Growth"));
        t.advance_to(P0, Step::End);
        t.resolve_all();
        assert_eq!(t.in_hand(P0, "Giant Growth"), returns);
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::Upkeep);
        t.settle();
        assert_eq!(t.stack_len(), usize::from(!returns));
    }
}
