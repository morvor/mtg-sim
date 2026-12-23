//! roundtrip-pairs-4 (docs/agents/items/roundtrip-pairs-4.md): untriaged round-trip
//! mismatches from the long tail (the two-card clusters).

use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Puts the real Aura or Equipment `name` onto the battlefield under `p`'s control attached
/// to `to`.
fn attach_new(t: &mut TestGame, p: PlayerId, name: &str, to: ObjectId) -> ObjectId {
    let id = t.battlefield(p, name);
    assert!(
        t.g.attach(id, Entity::Object(to)),
        "{name} couldn't be attached"
    );
    t.g.recompute();
    id
}

#[test]
fn seven_dwarves_counts_creatures_named_seven_dwarves_not_ones_sharing_another_name() {
    cr!("201.2", "201.2a", "201.5");
    // "~ gets +1/+1 for each other creature named ~ you control." The creatures named
    // Seven Dwarves, not the ones with the same name as this one: with Spy Kit ("has all
    // names of nonlegendary creature cards") it has Grizzly Bears' name too, but Grizzly
    // Bears isn't named Seven Dwarves.
    let mut t = TestGame::new(2);
    let dwarves = t.battlefield(P0, "Seven Dwarves");
    t.battlefield(P0, "Grizzly Bears");
    attach_new(&mut t, P0, "Spy Kit", dwarves);
    assert_eq!(t.pt(dwarves), (3, 3), "Spy Kit's +1/+1 only");
    // Another Seven Dwarves counts.
    t.battlefield(P0, "Seven Dwarves");
    t.g.recompute();
    assert_eq!(t.pt(dwarves), (4, 4));
}

#[test]
fn lake_of_the_dead_sacrifices_a_swamp_without_asking() {
    cr!("614.1c", "614.12", "608.2c");
    ruling!("Lake of the Dead", "You have to sacrifice a swamp");
    ruling!(
        "Scorched Ruins",
        "If you don't sacrifice the lands, Scorched Ruins never enters"
    );
    // "If ~ would enter, sacrifice a Swamp instead. If you do, put ~ onto the battlefield.
    // If you don't, put it into its owner's graveyard." An instruction, not an offer
    // (Mox Diamond's "you may discard a land card instead" is one): with a Swamp, it's
    // sacrificed and Lake of the Dead enters whatever the player would answer.
    let mut t = TestGame::new(2);
    t.lands(P0, "Swamp", 1);
    let lake = t.hand(P0, "Lake of the Dead");
    t.answer_yes(P0, false);
    t.play_land(P0, lake).unwrap();
    t.settle();
    assert_eq!(t.named_on_battlefield("Lake of the Dead").len(), 1);
    assert!(t.in_graveyard(P0, "Swamp"));
    // Without a Swamp, it never enters.
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 1);
    let lake = t.hand(P0, "Lake of the Dead");
    t.play_land(P0, lake).unwrap();
    t.settle();
    assert!(t.in_graveyard(P0, "Lake of the Dead"));
    assert_eq!(t.named_on_battlefield("Forest").len(), 1);
}

#[test]
fn lotus_vale_with_one_untapped_land_never_enters_and_the_land_stays() {
    cr!("118.3", "118.12", "614.12");
    interp!("enter-sacrifice-instead-partial");
    ruling!(
        "Hecatomb",
        "If you have less than 4 creatures, you do not partially sacrifice."
    );
    ruling!(
        "Egon, God of Death // Throne of Death",
        "If there's only one card in your graveyard, you won't exile it."
    );
    // "Sacrifice two untapped lands instead. If you do, ...": a cost, paid in full or not at
    // all. With only one untapped land, only ~ goes to the graveyard.
    for name in ["Lotus Vale", "Scorched Ruins"] {
        let mut t = TestGame::new(2);
        let forests = t.lands(P0, "Forest", 2);
        t.g.tap(forests[0]);
        let vale = t.hand(P0, name);
        let from = t.asked().len();
        t.play_land(P0, vale).unwrap();
        t.settle();
        assert!(t.in_graveyard(P0, name));
        assert_eq!(t.named_on_battlefield("Forest"), forests);
        assert!(
            !t.asked()[from..]
                .iter()
                .any(|(_, d)| matches!(d, mtg_engine::decision::Decision::ChooseEntities { .. })),
            "{name}: nothing to choose"
        );
    }
}

#[test]
fn lotus_vale_and_scorched_ruins_entering_together_with_three_lands() {
    cr!("118.3", "118.12", "614.13a");
    interp!("enter-sacrifice-instead-partial");
    // Three untapped lands: two are sacrificed for one of them, and the other goes to the
    // graveyard without the third. One land: both go to the graveyard, and the land stays.
    for (lands, entered) in [(3, 1), (1, 0), (4, 2)] {
        let mut t = TestGame::new(2);
        t.lands(P0, "Forest", lands);
        for n in ["Lotus Vale", "Scorched Ruins"] {
            t.graveyard(P0, n);
        }
        let reclaim = t.hand(P0, "Splendid Reclamation");
        t.g.player_mut(P0)
            .mana_pool
            .add_type(mtg_engine::mana::ManaType::G, 4);
        t.cast(P0, reclaim).go();
        t.resolve_all();
        let there = ["Lotus Vale", "Scorched Ruins"]
            .iter()
            .filter(|n| !t.named_on_battlefield(n).is_empty())
            .count();
        assert_eq!(there, entered, "{lands} lands: {}", t.dump_log());
        assert_eq!(
            t.named_on_battlefield("Forest").len(),
            lands - 2 * entered,
            "{lands} lands"
        );
    }
}

#[test]
fn a_land_that_cant_be_sacrificed_isnt_one_of_lotus_vales_two() {
    cr!("118.3", "701.21a", "614.12");
    interp!("enter-sacrifice-instead-partial");
    ruling!(
        "Assault Suit",
        "You also can't sacrifice it to pay a cost that requires you to sacrifice a creature."
    );
    // Dryad Arbor (a land creature) equipped with Assault Suit ("... can't be sacrificed."):
    // with one Forest there aren't two lands to sacrifice; with two, both go.
    for (forests, entered) in [(1, 0), (2, 1)] {
        let mut t = TestGame::new(2);
        let arbor = t.battlefield(P0, "Dryad Arbor");
        let suit = t.battlefield(P0, "Assault Suit");
        assert!(t.g.attach(suit, Entity::Object(arbor)));
        t.g.recompute();
        t.lands(P0, "Forest", forests);
        let vale = t.hand(P0, "Lotus Vale");
        t.play_land(P0, vale).unwrap();
        t.settle();
        assert_eq!(t.named_on_battlefield("Lotus Vale").len(), entered);
        assert_eq!(t.in_graveyard(P0, "Lotus Vale"), entered == 0);
        assert_eq!(
            t.named_on_battlefield("Forest").len(),
            forests - 2 * entered
        );
        assert!(t.on_battlefield(arbor));
    }
}

#[test]
fn a_land_that_enters_on_other_conditions_isnt_rendered_as_lotus_vale() {
    cr!("118.3", "118.12");
    interp!("enter-sacrifice-instead-partial");
    use mtg_engine::ability::*;
    use mtg_engine::oracle::render::{render_ability, FaceInfo};
    // Compiled, "sacrifice two untapped lands instead" is "if two untapped lands can be
    // sacrificed, sacrifice them ...; otherwise put ~ into its owner's graveyard". One that
    // checks for another number, or does something else otherwise, is another ability, and the
    // renderer mustn't put it into the same words.
    let vale = card("Lotus Vale");
    let ability = &vale.faces[0].chars.abilities[0];
    let render = |change: &dyn Fn(&mut Effect)| {
        let mut a = AbilityDef::clone(ability);
        let AbilityKind::Static(StaticAbility {
            effect:
                StaticEffect::Replacement(ReplacementDef {
                    action: ReplacementAction::Instead(e),
                    ..
                }),
            ..
        }) = &mut a.kind
        else {
            panic!("{ability:?}");
        };
        change(e);
        render_ability(&a.into(), &FaceInfo::default())
    };
    let vales = render(&|_| {});
    assert!(vales.is_ok(), "{vales:?}");
    let one = render(&|e| match e {
        Effect::If {
            cond: Condition::Compare(_, _, n),
            ..
        } => *n = Value::c(1),
        _ => panic!("{e:?}"),
    });
    assert_ne!(one, vales);
    let stays = render(&|e| match e {
        Effect::If { otherwise, .. } => **otherwise = Effect::Noop,
        _ => panic!("{e:?}"),
    });
    assert_ne!(stays, vales);
}

#[test]
fn vesuva_entering_as_lotus_vale_sacrifices_two_lands_or_none() {
    cr!("614.12", "707.5", "118.3");
    interp!("enter-sacrifice-instead-partial");
    // "You may have this land enter tapped as a copy of any land on the battlefield." As the
    // copy, it has Lotus Vale's replacement effect: with fewer than two other untapped lands,
    // it goes to the graveyard and nothing is sacrificed.
    for forests in [1, 2, 3] {
        let mut t = TestGame::new(2);
        let vale = t.battlefield(P1, "Lotus Vale");
        t.lands(P0, "Forest", forests);
        let vesuva = t.hand(P0, "Vesuva");
        t.answer_yes(P0, true);
        t.answer_choose(P0, &[Entity::Object(vale)]);
        t.play_land(P0, vesuva).unwrap();
        t.settle();
        let entered = usize::from(forests >= 2);
        let vales = t.named_on_battlefield("Lotus Vale").len();
        assert_eq!(vales, 1 + entered, "{forests}: {}", t.dump_log());
        assert_eq!(t.in_graveyard(P0, "Vesuva"), entered == 0, "{forests}");
        assert_eq!(
            t.named_on_battlefield("Forest").len(),
            forests - 2 * entered,
            "{forests}"
        );
    }
}

#[test]
fn crackdown_construct_ignores_abilities_of_cards_in_hand() {
    cr!("109.2", "602.1", "702.29a");
    ruling!(
        "Crackdown Construct",
        "doesn't trigger if you activate an ability of an artifact or creature card not on the battlefield"
    );
    // "Whenever you activate an ability of an artifact or creature that isn't a mana
    // ability, ~ gets +1/+1 until end of turn": of an artifact or creature permanent
    // (CR 109.2), not a creature card's cycling from a hand.
    let mut t = TestGame::new(2);
    let construct = t.battlefield(P0, "Crackdown Construct");
    t.lands(P0, "Forest", 3);
    t.library_top(P0, "Island");
    let tusker = t.hand(P0, "Krosan Tusker");
    t.activate(P0, tusker, 0, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Krosan Tusker"), "cycled");
    assert_eq!(t.pt(construct), (2, 2));
    // A creature's ability on the battlefield.
    let sorcerer = t.battlefield(P0, "Prodigal Sorcerer");
    t.g.recompute();
    t.activate(P0, sorcerer, 0, &[Entity::Player(P1)]).unwrap();
    t.resolve_all();
    assert_eq!(t.life(P1), 19);
    assert_eq!(t.pt(construct), (3, 3));
}

#[test]
fn rivalry_needs_more_lands_than_each_other_player() {
    cr!("103.1", "603.2");
    // "At the beginning of each player's upkeep, if that player controls more lands than
    // each other player, ~ deals 2 damage to them." (Compiled as "no other player
    // controls at least as many lands".) In a three-player game, more lands than one
    // opponent isn't enough.
    for (p1, p2, life) in [(3, 5, 20), (5, 5, 20), (6, 5, 18)] {
        let mut t = TestGame::new(3);
        t.battlefield(P0, "Rivalry");
        t.lands(P1, "Forest", p1);
        t.lands(P2, "Forest", p2);
        t.advance_to(P1, Step::Draw);
        t.resolve_all();
        assert_eq!(t.life(P1), life, "{p1} lands against {p2}");
    }
}

#[test]
fn shapeshifters_marrow_becomes_a_copy_of_the_revealed_creature_card() {
    cr!("707.2", "608.2c");
    // "At the beginning of each opponent's upkeep, that player reveals the top card of
    // their library. If it's a creature card, the player puts the card into their
    // graveyard and ~ becomes a copy of that card." The card is the one now in the
    // graveyard (CR 400.7).
    let mut t = TestGame::new(2);
    let marrow = t.battlefield(P0, "Shapeshifter's Marrow");
    t.library_top(P1, "Island");
    t.library_top(P1, "Grizzly Bears");
    t.advance_to(P1, Step::Draw);
    t.resolve_all();
    assert!(t.in_graveyard(P1, "Grizzly Bears"));
    let m = t.obj_now(marrow);
    assert_eq!(m.chars.name.as_str(), "Grizzly Bears");
    assert_eq!(t.pt(marrow), (2, 2));
}

#[test]
fn kambal_copies_each_of_the_tokens_that_entered() {
    cr!("111.10", "603.2c", "707.2");
    // "Whenever one or more tokens your opponents control enter, for each of them, create
    // a tapped token that's a copy of it."
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kambal, Profiteering Mayor");
    t.set_step(P1, Step::PrecombatMain);
    t.lands(P1, "Plains", 2);
    let alarm = t.hand(P1, "Raise the Alarm");
    t.cast(P1, alarm).go();
    t.resolve_all();
    let copies: Vec<_> =
        t.g.permanents()
            .filter(|o| o.controller == P0 && o.is_token())
            .map(|o| (o.chars.name.to_string(), o.tapped))
            .collect();
    assert_eq!(copies.len(), 2, "{copies:?}");
    assert!(
        copies
            .iter()
            .all(|(n, tapped)| n == "Soldier Token" && *tapped),
        "{copies:?}"
    );
    // Its other ability: those tokens entered under P0's control, once.
    assert_eq!((t.life(P0), t.life(P1)), (21, 19));
}

#[test]
fn healing_grace_prevents_three_damage_in_all() {
    cr!("615.7", "609.7a");
    // "Prevent the next 3 damage that would be dealt to any target this turn by a source
    // of your choice. You gain 3 life.": a shield of 3, used up as it prevents.
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    t.lands(P0, "Plains", 1);
    let grace = t.hand(P0, "Healing Grace");
    t.answer_choose(P0, &[Entity::Object(giant)]);
    t.cast(P0, grace).target(P0).go();
    t.resolve_all();
    assert_eq!(t.life(P0), 23);
    t.g.deal_damage(giant, Entity::Player(P0), 2, false);
    t.settle();
    assert_eq!(t.life(P0), 23);
    t.g.deal_damage(giant, Entity::Player(P0), 2, false);
    t.settle();
    assert_eq!(t.life(P0), 22);
}

#[test]
fn tanazir_quandrix_sets_base_power_and_toughness_once() {
    cr!("608.2h", "613.4b");
    // "Whenever ~ attacks, you may have the base power and toughness of other creatures
    // you control become equal to ~'s power and toughness until end of turn." The numbers
    // are determined as the ability resolves: Tanazir growing later doesn't change them.
    let mut t = TestGame::new(2);
    let tanazir = t.battlefield(P0, "Tanazir Quandrix");
    let bears = t.battlefield(P0, "Grizzly Bears");
    t.set_step(P0, Step::PrecombatMain);
    t.answer_yes(P0, true);
    t.attack(&[(tanazir, Entity::Player(P1))], &[]);
    assert_eq!(t.pt(bears), (4, 4));
    t.g.add_counters(Entity::Object(tanazir), "+1/+1", 2, None);
    t.g.recompute();
    assert_eq!(t.pt(tanazir), (6, 6));
    assert_eq!(t.pt(bears), (4, 4));
}

#[test]
fn kurkesh_ignores_an_artifact_cards_cycling() {
    cr!("109.2", "602.1", "702.29a");
    // "Whenever you activate an ability of an artifact, if it isn't a mana ability, you
    // may pay {R}. If you do, copy that ability.": of an artifact permanent, not an
    // artifact card's cycling from a hand.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kurkesh, Onakke Ancient");
    t.lands(P0, "Mountain", 3);
    t.library_top(P0, "Island");
    t.library_top(P0, "Island");
    let crystal = t.hand(P0, "Raugrin Crystal");
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.activate(P0, crystal, 1, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Raugrin Crystal"), "cycled");
    // One card drawn: the cycling wasn't copied.
    assert_eq!(t.hand_size(P0), hand);
    // An artifact's ability on the battlefield is still copied.
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Kurkesh, Onakke Ancient");
    let stone = t.battlefield(P0, "Mind Stone");
    t.lands(P0, "Mountain", 2);
    t.library_top(P0, "Island");
    t.library_top(P0, "Island");
    let hand = t.hand_size(P0);
    t.answer_yes(P0, true);
    t.activate(P0, stone, 1, &[]).unwrap();
    t.resolve_all();
    assert!(t.in_graveyard(P0, "Mind Stone"));
    assert_eq!(t.hand_size(P0), hand + 2, "the ability and its copy");
}
