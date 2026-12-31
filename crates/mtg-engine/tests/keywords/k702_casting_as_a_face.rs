//! Cards with several faces or halves cast through a keyword that lets a card be cast some
//! other way (warp, rebound, madness, plot, mayhem, airbend, miracle): each face or half may
//! be cast, judged by its own characteristics (CR 709.3a, 716.3a, 601.3e), and a prototype
//! card as a prototyped spell (CR 719.3). And costs with {X} that such a keyword reduces.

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
        t.lands(P0, "Mountain", 1);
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

/// What a prototype card is on the battlefield, by its power and toughness: Blitz Automaton
/// ({7}, 6/4 or prototype {2}{R}, 3/2) or Frogmyr Enforcer ({7}, 4/4 or prototype {3}{R}, 2/2).
fn size(t: &TestGame, name: &str) -> (i32, i32) {
    t.pt(found(t, Zone::Battlefield, name))
}

#[test]
fn a_card_given_escape_can_be_cast_prototyped() {
    cr!("719.3", "719.3a", "702.138a", "118.9");
    ruling!(
        "Blitz Automaton",
        "Casting a prototyped spell isn't the same as casting it for an alternative cost, and an alternative cost may be applied to a spell cast this way."
    );
    // Underworld Breach: "Each nonland card in your graveyard has escape. The escape cost is
    // equal to the card's mana cost plus exile three other cards from your graveyard."
    let escape = CastMethod::Keyword(KeywordKind::Escape);
    let start = |lands| {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Underworld Breach");
        t.lands(P0, "Mountain", lands);
        for _ in 0..3 {
            t.graveyard(P0, "Forest");
        }
        let card = t.graveyard(P0, "Blitz Automaton");
        (t, card)
    };
    for (way, lands, pt) in [(0, 7, (6, 4)), (1, 7, (3, 2)), (1, 3, (3, 2))] {
        let (mut t, card) = start(lands);
        option(&mut t, P0, way);
        t.cast(P0, card).method(escape.clone()).go();
        assert_eq!(untapped(&t, P0), if way == 0 { 0 } else { lands - 3 });
        assert_eq!(t.g.player(P0).graveyard.len(), 0);
        t.resolve_all();
        assert_eq!(size(&t, "Blitz Automaton"), pt);
    }
    // With less than {2}{R}, neither.
    let (mut t, card) = start(2);
    assert_eq!(cast_methods_now(&mut t, P0, card), vec![]);
}

#[test]
fn a_cost_equal_to_the_mana_cost_is_the_prototypes_of_a_card_cast_prototyped() {
    cr!("719.3a", "702.187b", "702.143a", "702.35a");
    // Green Goblin: "Spells you cast from your graveyard cost {2} less to cast." "Each
    // nonland card in your graveyard has mayhem. The mayhem cost is equal to its mana cost."
    let mut t = TestGame::new(2);
    let osborn = t.battlefield(P0, "Norman Osborn // Green Goblin");
    dfc::transform(&mut t.g, osborn);
    let imp = t.battlefield(P0, "Putrid Imp");
    t.lands(P0, "Mountain", 1);
    let automaton = t.hand(P0, "Blitz Automaton");
    t.answer_choose(P0, &[automaton.into()]);
    t.activate(P0, imp, 0, &[]).unwrap();
    t.resolve_all();
    let card = found(&t, Zone::Graveyard(P0), "Blitz Automaton");
    option(&mut t, P0, 1);
    t.cast(P0, card)
        .method(CastMethod::Keyword(KeywordKind::Mayhem))
        .go();
    t.resolve_all();
    assert_eq!(size(&t, "Blitz Automaton"), (3, 2));
    // Dream Devourer: "Each nonland card in your hand without foretell has foretell. Its
    // foretell cost is equal to its mana cost reduced by {2}."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Dream Devourer");
    let automaton = t.hand(P0, "Blitz Automaton");
    add_mana(&mut t, P0, ManaType::C, 2);
    take_special(&mut t, P0, SpecialAction::Foretell { card: automaton }).unwrap();
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    t.lands(P0, "Mountain", 1);
    let card = t.g.current(automaton);
    option(&mut t, P0, 1);
    t.cast(P0, card)
        .method(CastMethod::Keyword(KeywordKind::Foretell))
        .go();
    t.resolve_all();
    assert_eq!(size(&t, "Blitz Automaton"), (3, 2));
    // Falkenrath Gorger: "Each Vampire creature card you own that isn't on the battlefield has
    // madness. The madness cost is equal to its mana cost." (Maskwood Nexus makes it one.)
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Maskwood Nexus");
    t.battlefield(P0, "Falkenrath Gorger");
    let imp = t.battlefield(P0, "Putrid Imp");
    t.lands(P0, "Mountain", 3);
    let automaton = t.hand(P0, "Blitz Automaton");
    t.answer_choose(P0, &[automaton.into()]);
    t.answer_yes(P0, true);
    option(&mut t, P0, 1);
    t.activate(P0, imp, 0, &[]).unwrap();
    t.resolve_all();
    assert_eq!(size(&t, "Blitz Automaton"), (3, 2));
    assert_eq!(untapped(&t, P0), 0);
}

#[test]
fn a_card_that_may_be_cast_from_exile_can_be_cast_prototyped() {
    cr!("719.3", "702.185a", "702.170d");
    // Tannuk: "Artifact cards and red creature cards in your hand have warp {2}{R}."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Tannuk, Steadfast Second");
    t.lands(P0, "Mountain", 3);
    let automaton = t.hand(P0, "Blitz Automaton");
    option(&mut t, P0, 0);
    t.cast(P0, automaton)
        .method(CastMethod::Keyword(KeywordKind::Warp))
        .go();
    t.resolve_all();
    assert_eq!(size(&t, "Blitz Automaton"), (6, 4));
    t.advance_to(P1, Step::Upkeep);
    t.advance_to(P0, Step::PrecombatMain);
    let card = found(&t, Zone::Exile, "Blitz Automaton");
    let prototyped = CastMethod::Keyword(KeywordKind::Prototype);
    assert_eq!(cast_methods_now(&mut t, P0, card), vec![prototyped.clone()]);
    t.cast(P0, card).method(prototyped).go();
    t.resolve_all();
    assert_eq!(size(&t, "Blitz Automaton"), (3, 2));
    // Make Your Own Luck: "Look at the top three cards of your library. You may exile a
    // nonland card from among them. If you do, it becomes plotted."
    for (way, pt) in [(0, (6, 4)), (1, (3, 2))] {
        let mut t = TestGame::new(2);
        let automaton = t.library_top(P0, "Blitz Automaton");
        for (land, n) in [("Forest", 1), ("Island", 4)] {
            t.lands(P0, land, n);
        }
        let luck = t.hand(P0, "Make Your Own Luck");
        t.answer_choose(P0, &[automaton.into()]);
        t.cast(P0, luck).go();
        t.resolve_all();
        t.advance_to(P1, Step::Upkeep);
        t.advance_to(P0, Step::PrecombatMain);
        let card = found(&t, Zone::Exile, "Blitz Automaton");
        option(&mut t, P0, way);
        t.cast(P0, card)
            .method(CastMethod::Keyword(KeywordKind::Plot))
            .go();
        t.resolve_all();
        assert_eq!(size(&t, "Blitz Automaton"), pt);
    }
}

#[test]
fn an_ability_given_to_spells_by_mana_value_sees_the_prototypes() {
    cr!("719.3a", "601.3e", "702.152a");
    ruling!(
        "Frogmyr Enforcer",
        "When casting a prototyped spell, use only its prototype characteristics to determine whether it's legal to cast it."
    );
    // Henzie: "Each creature spell you cast with mana value 4 or greater has blitz. The blitz
    // cost is equal to its mana cost." The prototype's mana value is 4, or 3 for Blitz
    // Automaton.
    let blitz = CastMethod::Keyword(KeywordKind::Blitz);
    for (name, lands, offered) in [
        ("Frogmyr Enforcer", 4, true),
        ("Blitz Automaton", 4, false),
        ("Blitz Automaton", 7, true),
    ] {
        let mut t = TestGame::new(2);
        t.battlefield(P0, "Henzie \"Toolbox\" Torre");
        t.lands(P0, "Mountain", lands);
        let card = t.hand(P0, name);
        let ways = cast_methods_now(&mut t, P0, card);
        assert_eq!(ways.contains(&blitz), offered, "{name} with {lands} lands");
    }
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Henzie \"Toolbox\" Torre");
    t.lands(P0, "Mountain", 4);
    let enforcer = t.hand(P0, "Frogmyr Enforcer");
    option(&mut t, P0, 1);
    t.cast(P0, enforcer).method(blitz).go();
    t.resolve_all();
    assert_eq!(size(&t, "Frogmyr Enforcer"), (2, 2));
    // "Sacrifice it at the beginning of the next end step."
    t.advance_to(P0, Step::End);
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Frogmyr Enforcer"));
}

#[test]
fn a_prototype_card_given_retrace_emerge_or_miracle_can_be_cast_prototyped() {
    cr!("719.3", "719.3a", "702.81a", "702.119a", "702.94a");
    let prototyped = |t: &TestGame| size(t, "Blitz Automaton") == (3, 2);
    // Six: "During your turn, nonland permanent cards in your graveyard have retrace."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Six");
    t.lands(P0, "Mountain", 3);
    t.hand(P0, "Forest");
    let card = t.graveyard(P0, "Blitz Automaton");
    let retrace = CastMethod::Keyword(KeywordKind::Retrace);
    assert_eq!(cast_methods_now(&mut t, P0, card), vec![retrace.clone()]);
    option(&mut t, P0, 1);
    t.cast(P0, card).method(retrace).go();
    t.resolve_all();
    assert!(prototyped(&t));
    assert!(t.in_graveyard(P0, "Forest"));
    // Herigast: "Each creature spell you cast has emerge. The emerge cost is equal to its mana
    // cost." With Grizzly Bears sacrificed, {2}{R} less {2}.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Herigast, Erupting Nullkite");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.lands(P0, "Mountain", 1);
    let card = t.hand(P0, "Blitz Automaton");
    option(&mut t, P0, 1);
    t.answer_choose(P0, &[bears.into()]);
    t.cast(P0, card)
        .method(CastMethod::Keyword(KeywordKind::Emerge))
        .go();
    t.resolve_all();
    assert!(prototyped(&t));
    assert_eq!(untapped(&t, P0), 0);
    assert!(t.in_graveyard(P0, "Grizzly Bears"));
    // Molecule Man: "Nonland cards in your hand have miracle {0}."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Molecule Man");
    t.library_top(P0, "Blitz Automaton");
    t.g.recompute();
    t.answer_yes(P0, true);
    t.g.draw_cards(P0, 1);
    t.settle();
    assert_eq!(triggers_on_stack(&t, "Miracle"), 1);
    t.answer_yes(P0, true);
    option(&mut t, P0, 1);
    t.resolve_all();
    assert!(prototyped(&t));
}

#[test]
fn a_prototyped_spell_keeps_the_ability_only_the_prototype_had() {
    cr!("400.7g", "719.3a", "702.185a");
    // No card gives one only to what a prototype card is when it's prototyped, so here is one
    // that does: half of Tannuk, Steadfast Second's ability. Blitz Automaton, {7}, isn't red;
    // its prototype, {2}{R}, is.
    let mut t = TestGame::new(2);
    let half_tannuk = crate::common_k702_011_017::custom_card(
        "Half Tannuk",
        "Enchantment",
        None,
        "Red creature cards in your hand have warp {2}{R}.",
    );
    t.custom(P0, half_tannuk, Zone::Battlefield);
    t.lands(P0, "Mountain", 3);
    let automaton = t.hand(P0, "Blitz Automaton");
    let warp = CastMethod::Keyword(KeywordKind::Warp);
    let prototyped = CastMethod::Keyword(KeywordKind::Prototype);
    assert_eq!(
        cast_methods_now(&mut t, P0, automaton),
        vec![prototyped, warp.clone()]
    );
    t.cast(P0, automaton).method(warp).go();
    t.resolve_all();
    assert_eq!(size(&t, "Blitz Automaton"), (3, 2));
    // "Exile it at the beginning of the next end step, then you may cast it from exile on a
    // later turn."
    t.advance_to(P0, Step::End);
    t.resolve_all();
    found(&t, Zone::Exile, "Blitz Automaton");
}
