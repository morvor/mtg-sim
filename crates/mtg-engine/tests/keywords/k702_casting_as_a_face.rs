//! Cards with several faces or halves cast through a keyword that lets a card be cast some
//! other way (warp, rebound, madness, plot, mayhem, airbend, miracle): each face or half may
//! be cast, judged by its own characteristics (CR 709.3a, 716.3a, 601.3e). And costs with
//! {X} that such a keyword reduces.

use crate::common_k702_140_152::*;
use crate::common_k702_168_177::*;
use mtg_engine::decision::{Answer, Decision, SpecialAction};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::kwa::bending::AIRBEND_METHOD;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

fn found(t: &TestGame, zone: Zone, name: &str) -> ObjectId {
    let v = t.g.find_in_zone(zone, name);
    *v.first().unwrap_or_else(|| panic!("no {name} in {zone:?}"))
}

/// The name of the spell on top of the stack.
fn top_spell(t: &TestGame) -> String {
    t.g.stack
        .last()
        .map(|s| t.g.obj(*s).chars.name.to_string())
        .unwrap_or_default()
}

/// Queues the answer that picks option `i` of the next question between ways or faces.
fn option(t: &mut TestGame, p: PlayerId, i: usize) {
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

fn untapped(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.chars.is_land() && !o.tapped)
        .count()
}

/// The questions asked whose text begins with `start`.
fn questions(t: &TestGame, start: &str) -> usize {
    t.asked()
        .iter()
        .filter(|(_, d)| matches!(d, Decision::YesNo { prompt, .. } if prompt.starts_with(start)))
        .count()
}

#[test]
fn an_airbent_modal_double_faced_card_can_be_cast_as_either_face() {
    cr!("701.65a", "601.3e");
    // Valki, God of Lies ({1}{B}) // Tibalt, Cosmic Impostor ({5}{B}{R}).
    for (face, name) in [(0, "Valki, God of Lies"), (1, "Tibalt, Cosmic Impostor")] {
        let mut t = TestGame::new(2);
        let valki = t.battlefield(P0, "Valki, God of Lies");
        t.lands(P0, "Plains", 5);
        let lesson = t.hand(P0, "Airbending Lesson");
        t.cast(P0, lesson).target(valki).go();
        t.resolve_all();
        let card = found(&t, Zone::Exile, "Valki, God of Lies");
        option(&mut t, P0, face);
        t.cast(P0, card)
            .method(CastMethod::Alternative(AIRBEND_METHOD))
            .go();
        assert_eq!(top_spell(&t), name);
        assert_eq!(untapped(&t, P0), 0, "{{2}} for either");
    }
}

#[test]
fn a_plotted_adventurer_card_can_be_cast_as_its_adventure() {
    cr!("702.170d", "716.3a");
    // Bramble Familiar ({1}{G}) // Fetch Quest ({5}{G}{G} sorcery): its mana value is 2.
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 1);
    t.lands(P0, "Plains", 1);
    t.lands(P0, "Island", 1);
    let joins = t.hand(P0, "Kellan Joins Up");
    let familiar = t.hand(P0, "Bramble Familiar");
    t.cast(P0, joins).go();
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[familiar.into()]);
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let card = found(&t, Zone::Exile, "Bramble Familiar");
    option(&mut t, P0, 1);
    t.cast(P0, card)
        .method(CastMethod::Keyword(KeywordKind::Plot))
        .go();
    assert_eq!(top_spell(&t), "Fetch Quest");
    t.resolve();
    // It went on an adventure (716.3d).
    assert!(t.in_exile("Bramble Familiar"));
}

#[test]
fn a_warped_adventurer_card_can_be_cast_from_exile_as_its_adventure() {
    cr!("702.185a", "716.3a");
    // "Artifact cards and red creature cards in your hand have warp {2}{R}."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tannuk, Steadfast Second");
    t.lands(P0, "Mountain", 3);
    let giant = t.hand(P0, "Bonecrusher Giant");
    t.cast(P0, giant)
        .method(CastMethod::Keyword(KeywordKind::Warp))
        .go();
    t.resolve_all();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let card = found(&t, Zone::Exile, "Bonecrusher Giant");
    let stomp = cast_methods_now(&mut t, P0, card)
        .into_iter()
        .find(|m| matches!(m, CastMethod::Half(_)))
        .expect("Stomp can be cast");
    t.cast(P0, card).method(stomp).target(P1).go();
    assert_eq!(top_spell(&t), "Stomp");
    assert_eq!(untapped(&t, P0), 1);
}

#[test]
fn a_rebounding_split_card_can_be_cast_as_either_half() {
    cr!("702.88a", "709.3a");
    ruling!(
        "Cast Through Time",
        "If you want to cast a card this way, you do so as part of the resolution of its delayed triggered ability."
    );
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Cast Through Time");
    t.lands(P0, "Mountain", 2);
    let ring = t.battlefield(P1, "Sol Ring");
    let anthem = t.battlefield(P1, "Glorious Anthem");
    // Wear destroys an artifact now, and Tear an enchantment as the card rebounds.
    let wear = t.hand(P0, "Wear // Tear");
    let half = cast_methods_now(&mut t, P0, wear)
        .into_iter()
        .next()
        .expect("Wear can be cast");
    t.cast(P0, wear).method(half).target(ring).go();
    assert_eq!(top_spell(&t), "Wear");
    t.resolve_all();
    assert!(!t.on_battlefield(ring));
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::Upkeep);
    t.answer_yes(P0, true);
    option(&mut t, P0, 1);
    t.answer_targets(P0, &[anthem.into()]);
    t.resolve_all();
    assert!(!t.on_battlefield(anthem));
}

#[test]
fn each_miracle_ability_is_revealed_for_and_triggers_on_its_own() {
    cr!("702.94a", "121.9", "607.2h");
    interp!("reveal-as-drawn-for-each-ability");
    // Terminus has miracle {W}, and Lorehold gives it miracle {2}.
    // Revealed for the second only: cast for {2}, with no white mana around.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lorehold, the Historian");
    t.lands(P0, "Mountain", 2);
    t.library_top(P0, "Terminus");
    t.answer_yes(P0, false);
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    t.g.draw_cards(P0, 1);
    t.settle();
    assert_eq!(questions(&t, "Reveal Terminus"), 2);
    assert_eq!(triggers_on_stack(&t, "Miracle"), 1);
    t.resolve();
    assert_eq!(top_spell(&t), "Terminus");
    assert_eq!(untapped(&t, P0), 0);
    // For both: two triggers. Cast through one, the card has left the hand for the other.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lorehold, the Historian");
    t.lands(P0, "Plains", 5);
    t.library_top(P0, "Terminus");
    for _ in 0..4 {
        t.answer_yes(P0, true);
    }
    t.g.draw_cards(P0, 1);
    t.settle();
    assert_eq!(triggers_on_stack(&t, "Miracle"), 2);
    t.resolve();
    assert_eq!(top_spell(&t), "Terminus");
    let left = untapped(&t, P0);
    t.resolve_all();
    assert_eq!(untapped(&t, P0), left);
    assert_eq!(t.g.find_in_zone(Zone::Graveyard(P0), "Terminus").len(), 1);
}

#[test]
fn a_split_card_given_miracle_can_be_cast_as_either_half() {
    cr!("702.94a", "709.3a");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Lorehold, the Historian");
    t.lands(P0, "Mountain", 2);
    let anthem = t.battlefield(P1, "Glorious Anthem");
    t.library_top(P0, "Wear // Tear");
    t.answer_yes(P0, true);
    t.answer_yes(P0, true);
    option(&mut t, P0, 1);
    t.answer_targets(P0, &[anthem.into()]);
    t.g.draw_cards(P0, 1);
    t.resolve_all();
    // Tear, for the miracle cost {2} rather than {W}.
    assert!(!t.on_battlefield(anthem), "{}", t.dump_log());
    assert_eq!(untapped(&t, P0), 0);
}

/// Draws `card` for its miracle ability, given by `giver`, which leaves the battlefield with
/// the trigger on the stack if `gone`; `half` is chosen to be cast, targeting `targets`.
fn cast_for_miracle(
    giver: &str,
    gone: bool,
    card: &str,
    half: usize,
    lands: &str,
    targets: &dyn Fn(&mut TestGame) -> Vec<ObjectId>,
) -> TestGame {
    let mut t = TestGame::new(2);
    let giver = t.battlefield(P0, giver);
    t.lands(P0, lands, 6);
    let targets = targets(&mut t);
    t.library_top(P0, card);
    t.answer_yes(P0, true);
    t.g.draw_cards(P0, 1);
    t.settle();
    assert_eq!(triggers_on_stack(&t, "Miracle"), 1);
    if gone {
        t.g.move_object(giver, Zone::Graveyard(P0), MoveCause::Effect, None);
        t.g.recompute();
    }
    t.answer_yes(P0, true);
    option(&mut t, P0, half);
    for x in targets {
        t.answer_targets(P0, &[x.into()]);
    }
    t.resolve();
    t
}

#[test]
fn a_miracle_ability_outlives_what_gave_it() {
    cr!("113.7a", "702.94a", "709.3a");
    // The trigger is on the stack as Lorehold leaves: Tear for {2} all the same.
    let anthem = |t: &mut TestGame| vec![t.battlefield(P1, "Glorious Anthem")];
    let lorehold = "Lorehold, the Historian";
    let mut t = cast_for_miracle(lorehold, true, "Wear // Tear", 1, "Mountain", &anthem);
    assert_eq!(top_spell(&t), "Tear");
    assert_eq!(untapped(&t, P0), 4);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Glorious Anthem"));
}

#[test]
fn a_miracle_cost_reduced_from_the_mana_cost_is_that_of_the_half_cast() {
    cr!("113.7a", "118.7a", "702.94a", "709.3a");
    // Aminatou: "Each enchantment card in your hand has miracle. Its miracle cost is equal
    // to its mana cost reduced by {4}." Unholy Annex {2}{B} // Ritual Chamber {3}{B}{B}.
    let room = "Unholy Annex // Ritual Chamber";
    let aminatou = "Aminatou, Veil Piercer";
    for (half, name, cost) in [(0, "Unholy Annex", 1), (1, "Ritual Chamber", 2)] {
        for gone in [false, true] {
            let t = cast_for_miracle(aminatou, gone, room, half, "Swamp", &|_| vec![]);
            assert_eq!(top_spell(&t), name);
            assert_eq!(6 - untapped(&t, P0), cost, "{name}");
        }
    }
}

#[test]
fn a_split_card_with_fuse_given_miracle_can_be_cast_fused() {
    cr!("702.94a", "702.102a", "702.102d");
    // Both halves of Wear // Tear for the one miracle cost, {2}.
    let both = |t: &mut TestGame| {
        let ring = t.battlefield(P1, "Sol Ring");
        vec![ring, t.battlefield(P1, "Glorious Anthem")]
    };
    let lorehold = "Lorehold, the Historian";
    let mut t = cast_for_miracle(lorehold, false, "Wear // Tear", 2, "Mountain", &both);
    assert_eq!(untapped(&t, P0), 4);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Sol Ring"));
    assert!(t.in_graveyard(P1, "Glorious Anthem"));
}

#[test]
fn an_emblem_may_give_a_card_a_way_to_be_cast_as_its_adventure() {
    cr!("114.4", "601.3e", "716.3a");
    // "You get an emblem with 'Instant and sorcery cards in your graveyard have retrace.'"
    // Bonecrusher Giant is a creature card there, but Stomp is an instant.
    let mut t = TestGame::new(2);
    let wrenn = t.battlefield(P0, "Wrenn and Six");
    t.g.add_counters(wrenn.into(), "loyalty", 4, None);
    t.g.recompute();
    t.activate(P0, wrenn, 2, &[]).unwrap();
    t.resolve_all();
    let giant = t.graveyard(P0, "Bonecrusher Giant");
    t.lands(P0, "Mountain", 3);
    let mountain = t.hand(P0, "Mountain");
    let retrace = CastMethod::Keyword(KeywordKind::Retrace);
    assert_eq!(cast_methods_now(&mut t, P0, giant), vec![retrace.clone()]);
    t.cast(P0, giant).method(retrace).target(P1).go();
    assert_eq!(top_spell(&t), "Stomp");
    assert!(!t.g.is_live(mountain));
    t.resolve_all();
    assert_eq!(t.life(P1), 18);
}

#[test]
fn a_card_declined_for_madness_may_be_cast_with_mayhem() {
    cr!("702.35c", "400.7k", "702.187b");
    // Green Goblin: "Spells you cast from your graveyard cost {2} less to cast." "Each
    // nonland card in your graveyard has mayhem. The mayhem cost is equal to its mana cost."
    let mayhem = CastMethod::Keyword(KeywordKind::Mayhem);
    let start = || {
        let mut t = TestGame::new(2);
        let osborn = t.battlefield(P0, "Norman Osborn // Green Goblin");
        dfc::transform(&mut t.g, osborn);
        t.g.recompute();
        assert_eq!(t.g.obj(osborn).chars.name, "Green Goblin");
        let imp = t.battlefield(P0, "Putrid Imp");
        t.lands(P0, "Mountain", 3);
        let temper = t.hand(P0, "Fiery Temper");
        t.answer_choose(P0, &[temper.into()]);
        t.activate(P0, imp, 0, &[]).unwrap();
        t.settle();
        t
    };
    // Not cast with madness: put into the graveyard, still the card discarded this turn.
    let mut t = start();
    t.answer_yes(P0, false);
    t.resolve_all();
    let card = found(&t, Zone::Graveyard(P0), "Fiery Temper");
    t.cast(P0, card).method(mayhem.clone()).target(P1).go();
    assert_eq!(untapped(&t, P0), 1);
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    // Cast with madness: the card in the graveyard afterward is another object.
    let mut t = start();
    t.answer_yes(P0, true);
    t.answer_targets(P0, &[P1.into()]);
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
    let card = found(&t, Zone::Graveyard(P0), "Fiery Temper");
    assert!(!cast_methods_now(&mut t, P0, card).contains(&mayhem));
}

#[test]
fn a_discarded_card_another_effect_moved_from_exile_isnt_found() {
    cr!("400.7k", "702.35c");
    interp!("madness-card-found-only-where-its-ability-put-it");
    // Pitchstone Wall: "Whenever you discard a card, you may sacrifice this creature. If you
    // do, return the discarded card from your graveyard to your hand." Its ability resolves
    // after the madness ability, which finds nothing to move: another effect put the card
    // into the graveyard before.
    for moved_before in [false, true] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Pitchstone Wall");
        let imp = t.battlefield(P0, "Putrid Imp");
        let temper = t.hand(P0, "Fiery Temper");
        t.answer_choose(P0, &[temper.into()]);
        t.answer(P0, DecisionKind::Order, Answer::Indices(vec![0, 1]));
        t.activate(P0, imp, 0, &[]).unwrap();
        t.settle();
        assert_eq!(triggers_on_stack(&t, "Madness"), 1);
        if moved_before {
            let card = found(&t, Zone::Exile, "Fiery Temper");
            t.g.move_object(card, Zone::Graveyard(P0), MoveCause::Effect, None);
        } else {
            t.answer_yes(P0, false);
        }
        t.answer_yes(P0, true);
        t.resolve_all();
        assert!(t.named_on_battlefield("Pitchstone Wall").is_empty());
        assert_eq!(t.in_hand(P0, "Fiery Temper"), !moved_before);
    }
}

#[test]
fn a_reduced_foretell_cost_with_x_takes_the_reduction_from_x_too() {
    cr!("107.4b", "601.2f", "702.143a");
    // "Each nonland card in your hand without foretell has foretell. Its foretell cost is
    // equal to its mana cost reduced by {2}." Rolling Thunder: {X}{R}{R}, X damage divided.
    // X is 3: {3}{R}{R} less {2} is {1}{R}{R}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dream Devourer");
    t.lands(P0, "Mountain", 3);
    let thunder = t.hand(P0, "Rolling Thunder");
    add_mana(&mut t, P0, ManaType::C, 2);
    take_special(&mut t, P0, SpecialAction::Foretell { card: thunder }).unwrap();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let card = t.g.current(thunder);
    t.cast(P0, card)
        .method(CastMethod::Keyword(KeywordKind::Foretell))
        .x(3)
        .target(P1)
        .go();
    assert_eq!(untapped(&t, P0), 0);
    t.resolve_all();
    assert_eq!(t.life(P1), 17);
}

#[test]
fn an_effect_that_makes_scavenging_cheaper_reduces_a_cost_equal_to_the_mana_cost() {
    cr!("118.7", "702.97a");
    // Varolz: "The scavenge cost is equal to its mana cost." Embalmer's Tools: "Activated
    // abilities of creature cards in your graveyard cost {1} less to activate."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Varolz, the Scar-Striped");
    t.battlefield(P0, "Embalmer's Tools");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 1);
    let dead = t.graveyard(P0, "Grizzly Bears");
    t.g.recompute();
    let uid = ability_uid(&mut t, dead, "Scavenge");
    assert!(activatable(&mut t, P0, dead, uid));
    t.answer_targets(P0, &[bears.into()]);
    activate_uid(&mut t, P0, dead, uid).unwrap();
    assert_eq!(untapped(&t, P0), 0);
    t.resolve_all();
    assert_eq!(t.pt(bears), (4, 4));
}

#[test]
fn an_aura_spell_is_one_as_its_bestowed() {
    cr!("601.3e", "702.103a");
    // "You may cast Aura spells with enchant creature as though they had flash."
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.battlefield(P0, "Rootwater Shaman");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Forest", 4);
    let dryad = t.hand(P0, "Leafcrown Dryad");
    t.g.turn.priority = Some(P0);
    let ways = cast_methods_now(&mut t, P0, dryad);
    assert_eq!(ways, vec![CastMethod::Keyword(KeywordKind::Bestow)]);
    t.cast(P0, dryad).method(ways[0].clone()).target(bears).go();
    t.resolve_all();
    assert_eq!(t.pt(bears), (4, 4));
}
