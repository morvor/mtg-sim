//! CR 109.2, 903.3d: how the targets of spells and abilities are described. "A spell that
//! targets a creature" and "whenever a creature you control becomes the target of a spell"
//! name a card type (or a subtype, or a commander you control) but no zone, and don't say
//! "card" or "spell": they mean a permanent, not a creature card in a graveyard or a creature
//! spell on the stack.

use mtg_engine::decision::Decision;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

fn obj(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// `p` casts a new `name`, paid with `lands`, at `target` (if any).
fn casts(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    lands: &[&str],
    target: Option<ObjectId>,
) -> ObjectId {
    for l in lands {
        t.battlefield(p, l);
    }
    let c = t.hand(p, name);
    let cast = t.cast(p, c);
    match target {
        Some(x) => cast.target(obj(x)).go(),
        None => cast.go(),
    }
}

/// How many abilities trigger as `actor` targets a `creature` of `owner`'s while P0 controls
/// `watcher`: the permanent (with Shock), the spell (with Essence Scatter) and the card in
/// the graveyard (with Cemetery Reaper's ability, or Raise Dead if `actor` is `owner`).
fn triggers(watcher: &str, creature: &str, owner: PlayerId, actor: PlayerId) -> [usize; 3] {
    let game = || {
        let mut t = TestGame::new(2);
        t.set_step(owner, Step::PrecombatMain);
        t.battlefield(P0, watcher);
        t
    };
    let mut t = game();
    let x = t.battlefield(owner, creature);
    casts(&mut t, actor, "Shock", &["Mountain"], Some(x));
    t.settle();
    let permanent = t.stack_len() - 1;

    let mut t = game();
    let lands = ["Forest", "Mountain", "Wastes", "Wastes"];
    let x = casts(&mut t, owner, creature, &lands, None);
    casts(
        &mut t,
        actor,
        "Essence Scatter",
        &["Island", "Wastes"],
        Some(x),
    );
    t.settle();
    let spell = t.stack_len() - 2;

    let mut t = game();
    let x = t.graveyard(owner, creature);
    if actor == owner {
        casts(&mut t, actor, "Raise Dead", &["Swamp"], Some(x));
    } else {
        let reaper = t.battlefield(actor, "Cemetery Reaper");
        t.lands(actor, "Swamp", 3);
        t.activate(actor, reaper, 0, &[obj(x)])
            .expect("a card in a graveyard");
    }
    t.settle();
    [permanent, spell, t.stack_len() - 1]
}

#[test]
fn a_creature_that_becomes_the_target_is_a_permanent() {
    cr!("109.2", "603.2");
    let bears = "Grizzly Bears";
    // "Whenever a creature becomes the target of a spell or ability, ..."
    assert_eq!(triggers("Horobi, Death's Wail", bears, P0, P1), [1, 0, 0]);
    assert_eq!(triggers("Horobi, Death's Wail", bears, P1, P1), [1, 0, 0]);
    // "Whenever a creature you control becomes the target of a spell, ..."
    let gargos = "Gargos, Vicious Watcher";
    assert_eq!(triggers(gargos, bears, P0, P0), [1, 0, 0]);
    // "Whenever a creature you control becomes the target of a spell or ability an opponent
    // controls, ..."
    assert_eq!(triggers("Shapers' Sanctuary", bears, P0, P1), [1, 0, 0]);
    // "Whenever a creature an opponent controls becomes the target of a spell or ability you
    // control, ..."
    assert_eq!(triggers("Willbreaker", bears, P1, P0), [1, 0, 0]);
    // "Whenever a Dragon you control becomes the target of a spell or ability an opponent
    // controls, ..."
    let hatchling = "Dragon Hatchling";
    assert_eq!(
        triggers("Thunderbreak Regent", hatchling, P0, P1),
        [1, 0, 0]
    );
    // This one names spells too: "Whenever a creature you control or a creature spell you
    // control becomes the target of a spell or ability an opponent controls, ..."
    assert_eq!(triggers("Surrak, Elusive Hunter", bears, P0, P1), [1, 1, 0]);
}

/// A creature that became the target of a spell and was then sacrificed to pay its cost was a
/// permanent when it did.
#[test]
fn a_target_sacrificed_as_a_cost_was_a_permanent() {
    cr!("109.2", "601.2c", "601.2h");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Gargos, Vicious Watcher");
    let bears = t.battlefield(P0, "Grizzly Bears");
    // "As an additional cost to cast this spell, sacrifice a creature. Destroy target creature."
    t.answer_choose(P0, &[obj(bears)]);
    casts(&mut t, P0, "Bone Splinters", &["Swamp"], Some(bears));
    assert!(!t.on_battlefield(bears));
    t.settle();
    assert_eq!(t.stack_len(), 2);
}

/// "Counter target spell that targets a creature."
#[test]
fn a_spell_that_targets_a_creature_targets_a_permanent() {
    cr!("109.2", "115.9b");
    let mut t = TestGame::new(2);
    let bears = t.battlefield(P0, "Grizzly Bears");
    let card = t.graveyard(P1, "Grizzly Bears");
    let lands = ["Forest", "Wastes"];
    let spell = casts(&mut t, P0, "Grizzly Bears", &lands, None);
    let lands = ["Island", "Wastes"];
    casts(&mut t, P1, "Essence Scatter", &lands, Some(spell));
    // "Return target creature card from your graveyard to the battlefield ..."
    let lands = ["Swamp", "Wastes", "Wastes", "Wastes"];
    casts(&mut t, P1, "Makeshift Mannequin", &lands, Some(card));
    let shock = casts(&mut t, P1, "Shock", &["Mountain"], Some(bears));
    casts(&mut t, P0, "Intervene", &["Island"], Some(shock));
    let offered = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseTargets { candidates, .. } if p == P0 => Some(candidates),
            _ => None,
        })
        .expect("Intervene's target");
    assert_eq!(offered, [obj(shock)]);
}

/// Costs that depend on what a spell targets: "Spells your opponents cast that target a
/// Merfolk you control cost {2} more to cast" and "... that target one or more commanders you
/// control cost {3} more to cast".
#[test]
fn a_tax_on_targeting_merfolk_or_commanders_is_about_permanents() {
    cr!("109.2", "903.3d", "601.2f");
    let cards = [
        ("Kopala, Warden of Waves", "Merfolk of the Pearl Trident", 2),
        ("Esior, Wardwing Familiar", "Grizzly Bears", 3),
    ];
    for (taxing, name, tax) in cards {
        let mut t = TestGame::new(2);
        t.battlefield(P0, taxing);
        let crown = |t: &mut TestGame, id: ObjectId| {
            t.g.obj_mut(id).is_commander = true;
            t.g.recompute();
        };
        // The spell: P1 pays {1}{U} for Essence Scatter.
        t.battlefield(P0, "Forest");
        t.battlefield(P0, "Island");
        let c = t.hand(P0, name);
        crown(&mut t, c);
        let spell = t.cast(P0, c).go();
        assert!(t.obj(spell).is_commander);
        casts(
            &mut t,
            P1,
            "Essence Scatter",
            &["Island", "Wastes"],
            Some(spell),
        );
        t.resolve_all();
        assert!(!t.on_battlefield(spell), "{taxing}: countered");
        // The card: "Abilities your opponents activate that target a Merfolk you control cost
        // {2} more to activate."
        if taxing == "Kopala, Warden of Waves" {
            let card = t.g.current(spell);
            assert_eq!(t.zone(card), Zone::Graveyard(P0));
            let reaper = t.battlefield(P1, "Cemetery Reaper");
            t.lands(P1, "Swamp", 3);
            t.activate(P1, reaper, 0, &[obj(card)])
                .expect("{2}{B}, {T}");
            t.resolve_all();
        }
        // The permanent: {R} isn't enough for Shock, but {R} and the tax are.
        let x = t.battlefield(P0, name);
        crown(&mut t, x);
        t.battlefield(P1, "Mountain");
        let shock = t.hand(P1, "Shock");
        assert!(
            t.cast(P1, shock).target(obj(x)).try_go().is_err(),
            "{taxing}"
        );
        t.clear_answers();
        t.lands(P1, "Wastes", tax);
        t.cast(P1, shock).target(obj(x)).go();
        let untapped = |t: &TestGame| {
            t.g.battlefield
                .iter()
                .map(|o| t.obj(*o))
                .filter(|o| o.controller == P1 && o.is(CardType::Land) && !o.tapped)
                .count()
        };
        assert_eq!(untapped(&t), 0, "{taxing}: every land is tapped");
    }
}

/// "The first activated ability you activate during your turn that targets a creature you
/// control costs {2} less to activate. Whenever one or more creatures you control become the
/// target of an activated ability, draw a card."
#[test]
fn professor_hojo_counts_creatures_not_creature_cards() {
    cr!("109.2", "602.2b");
    let mut t = TestGame::new(2);
    t.battlefield(P0, "Professor Hojo");
    let reaper = t.battlefield(P0, "Cemetery Reaper");
    let card = t.graveyard(P0, "Grizzly Bears");
    let bears = t.battlefield(P0, "Grizzly Bears");
    let warden = t.battlefield(P0, "Ghost Warden");
    t.lands(P0, "Swamp", 3);
    t.activate(P0, reaper, 0, &[obj(card)])
        .expect("{2}{B}, {T}");
    t.settle();
    assert_eq!(t.stack_len(), 1);
    let tapped = |t: &TestGame| t.g.battlefield.iter().filter(|o| t.obj(**o).tapped).count();
    assert_eq!(tapped(&t), 4, "the full {{2}}{{B}}");
    // "{T}: Target creature gets +1/+1 until end of turn."
    t.activate(P0, warden, 0, &[obj(bears)]).expect("{T}");
    t.settle();
    assert_eq!(t.stack_len(), 3);
}

/// Battlefield Thaumaturge: "Each instant and sorcery spell you cast costs {1} less to cast for
/// each creature it targets."
#[test]
fn thaumaturge_counts_creatures_not_creature_cards_or_spells() {
    cr!("109.2", "601.2f");
    let mut t = TestGame::new(2);
    t.set_step(P1, Step::PrecombatMain);
    t.battlefield(P0, "Battlefield Thaumaturge");
    let bears = t.battlefield(P1, "Grizzly Bears");
    let card = t.graveyard(P0, "Grizzly Bears");
    let lands = ["Forest", "Wastes"];
    let spell = casts(&mut t, P1, "Grizzly Bears", &lands, None);
    // How many of twelve lands P0 taps to cast `name` at `target`.
    let paid = |t: &mut TestGame, name: &str, target: ObjectId| {
        let mut lands = t.lands(P0, "Swamp", 6);
        lands.extend(t.lands(P0, "Island", 6));
        casts(t, P0, name, &[], Some(target));
        let n = lands.iter().filter(|l| t.obj(**l).tapped).count();
        for l in lands {
            t.g.obj_mut(l).tapped = true;
        }
        n
    };
    // Murder {1}{B}{B}: "Destroy target creature."
    assert_eq!(paid(&mut t, "Murder", bears), 2);
    // Cancel {1}{U}{U}: "Counter target spell."
    assert_eq!(paid(&mut t, "Cancel", spell), 3);
    // Makeshift Mannequin {3}{B}: "Return target creature card from your graveyard to the
    // battlefield ..."
    assert_eq!(paid(&mut t, "Makeshift Mannequin", card), 4);
}
