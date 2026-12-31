//! CR 106.3: what produced a mana is what its source was as it made it, whatever has become
//! of that object by the time the mana is spent (`mana_provenance.rs`).

use mtg_engine::testing::*;
use mtg_engine::*;

fn supported(names: &[&str]) {
    for n in names {
        let c = card(n);
        let text = c.unsupported_text();
        assert!(text.is_empty(), "{n}: {text:?}");
    }
}

fn pool(t: &TestGame, p: PlayerId) -> usize {
    t.g.player(p).mana_pool.mana.len()
}

/// `p` activates the first mana ability of the permanent.
fn tap(t: &mut TestGame, p: PlayerId, id: ObjectId) {
    t.activate(p, id, 0, &[]).unwrap();
}

#[test]
fn a_face_down_creatures_mana_is_a_creatures_once_its_turned_face_up() {
    cr!("106.3", "708.2a", "608.2i");
    interp!("mana-keeps-what-its-source-was");
    ruling!(
        "Myr Superion",
        "can be cast only with mana produced by the abilities of one or more creatures on the battlefield"
    );
    supported(&["Zoetic Cavern", "Cryptolith Rite", "Break Open"]);
    let mut t = TestGame::new(2);
    t.lands(P0, "Forest", 3);
    let cavern = t.hand(P0, "Zoetic Cavern");
    t.cast(P0, cavern)
        .method(object::CastMethod::FaceDown(keywords::KeywordKind::Morph))
        .go();
    t.resolve_all();
    let cavern = t.g.current(cavern);
    t.g.objects[cavern.0 as usize].summoning_sick = false;
    t.battlefield(P0, "Cryptolith Rite");
    let elves = t.battlefield(P0, "Llanowar Elves");
    tap(&mut t, P0, cavern);
    tap(&mut t, P0, elves);
    assert_eq!(pool(&t, P0), 2);
    // The opponent turns the Cavern face up: a land that isn't a creature.
    t.lands(P1, "Mountain", 2);
    let open = t.hand(P1, "Break Open");
    t.cast(P1, open).target(cavern).go();
    t.resolve_all();
    assert!(!t.obj_now(cavern).face_down);
    assert!(!t.obj_now(cavern).is_creature());
    assert_eq!(pool(&t, P0), 2);
    let myr = t.hand(P0, "Myr Superion");
    let r = t.cast(P0, myr).try_go();
    assert!(r.is_ok(), "{r:?}");
    assert_eq!(pool(&t, P0), 0);
}

#[test]
fn mana_of_swamps_that_were_creatures_or_become_ones() {
    cr!("106.3", "608.2i");
    interp!("mana-keeps-what-its-source-was");
    supported(&["Kormus Bell", "Myr Superion", "Shatter"]);
    // Tapped as creatures, lands only once Kormus Bell is destroyed: a creature's mana.
    let mut t = TestGame::new(2);
    let bell = t.battlefield(P0, "Kormus Bell");
    let swamps = t.lands(P0, "Swamp", 2);
    for s in &swamps {
        tap(&mut t, P0, *s);
    }
    t.lands(P1, "Mountain", 2);
    let shatter = t.hand(P1, "Shatter");
    t.cast(P1, shatter).target(bell).go();
    t.resolve_all();
    assert!(!t.obj_now(swamps[0]).is_creature());
    let myr = t.hand(P0, "Myr Superion");
    assert!(t.cast(P0, myr).try_go().is_ok());
    // Tapped as lands, creatures by the time the mana is spent: not a creature's mana.
    let mut t = TestGame::new(2);
    let swamps = t.lands(P0, "Swamp", 2);
    for s in &swamps {
        tap(&mut t, P0, *s);
    }
    t.enter(P0, "Kormus Bell");
    assert!(t.obj_now(swamps[0]).is_creature());
    assert_eq!(pool(&t, P0), 2);
    let myr = t.hand(P0, "Myr Superion");
    assert!(t.cast(P0, myr).try_go().is_err());
}

#[test]
fn a_spell_remembers_what_made_the_mana_spent_on_it() {
    cr!("106.3", "603.4", "608.2i", "109.2");
    interp!("mana-keeps-what-its-source-was");
    supported(&["Inga and Esika", "Kormus Bell", "Elvish Spirit Guide"]);
    // "Whenever you cast a creature spell, if three or more mana from creatures was spent to
    // cast it, draw a card."
    let drawn = |bell_first: bool| {
        let mut t = TestGame::new(2);
        for _ in 0..3 {
            t.library_top(P0, "Island");
        }
        t.battlefield(P0, "Inga and Esika");
        let bell = bell_first.then(|| t.battlefield(P0, "Kormus Bell"));
        let swamps = t.lands(P0, "Swamp", 3);
        for s in &swamps {
            tap(&mut t, P0, *s);
        }
        match bell {
            Some(b) => {
                t.g.destroy(b, None);
            }
            None => {
                t.enter(P0, "Kormus Bell");
            }
        }
        t.g.recompute();
        t.settle();
        let ghoul = t.hand(P0, "Warpath Ghoul");
        let hand = t.hand_size(P0);
        t.cast(P0, ghoul).go();
        t.resolve_all();
        t.hand_size(P0) + 1 - hand
    };
    assert_eq!(drawn(true), 1);
    assert_eq!(drawn(false), 0);
    // Elvish Spirit Guide isn't a creature in the hand, but a creature card.
    for (guide, n) in [(false, 1), (true, 0)] {
        let mut t = TestGame::new(2);
        t.library_top(P0, "Island");
        t.battlefield(P0, "Inga and Esika");
        t.battlefield(P0, "Llanowar Elves");
        t.battlefield(P0, "Fyndhorn Elves");
        if guide {
            let g = t.hand(P0, "Elvish Spirit Guide");
            t.activate(P0, g, 0, &[]).unwrap();
        } else {
            t.battlefield(P0, "Elvish Mystic");
        }
        let elephant = t.hand(P0, "Trained Armodon");
        let hand = t.hand_size(P0);
        // {1}{G}{G}.
        t.cast(P0, elephant).go();
        t.resolve_all();
        assert_eq!(t.hand_size(P0) + 1 - hand, n, "guide: {guide}");
    }
}

#[test]
fn the_source_of_an_ability_on_the_stack_is_judged_as_it_adds_the_mana() {
    cr!("106.3", "113.7a", "608.2h");
    interp!("mana-keeps-what-its-source-was");
    supported(&["Deathrite Shaman", "Song of the Dryads"]);
    // Deathrite Shaman's first ability has a target, so it uses the stack (CR 605.1a). It's no
    // creature any more as it resolves.
    let castable = |song: bool| {
        let mut t = TestGame::new(2);
        let shaman = t.battlefield(P0, "Deathrite Shaman");
        let elves = t.battlefield(P0, "Llanowar Elves");
        let land = t.graveyard(P1, "Island");
        t.activate(P0, shaman, 0, &[Entity::Object(land)]).unwrap();
        if song {
            let aura = t.battlefield(P1, "Song of the Dryads");
            t.g.attach(aura, Entity::Object(shaman));
            t.g.recompute();
            assert!(!t.obj_now(shaman).is_creature());
        }
        t.resolve();
        assert_eq!(pool(&t, P0), 1);
        // (Free again, it's a creature as the mana is spent.)
        if song {
            let aura = t.named_on_battlefield("Song of the Dryads")[0];
            t.g.destroy(aura, None);
            t.g.recompute();
            assert!(t.obj_now(shaman).is_creature());
        }
        tap(&mut t, P0, elves);
        let myr = t.hand(P0, "Myr Superion");
        t.cast(P0, myr).try_go().is_ok()
    };
    assert!(castable(false));
    assert!(!castable(true));
}

#[test]
fn a_source_its_own_ability_changed_is_what_it_is_as_it_makes_the_mana() {
    cr!("106.3", "601.2h", "605.3b");
    interp!("mana-keeps-what-its-source-was");
    supported(&["Ashnod's Altar", "March of the Machines", "Myr Superion"]);
    // March of the Machines makes Ashnod's Altar a creature, and Opalescence makes March one:
    // sacrificed for the mana, it leaves the Altar an artifact as that adds {C}{C}.
    let castable = |victim: &str| {
        let mut t = TestGame::new(2);
        let altar = t.battlefield(P0, "Ashnod's Altar");
        let march = t.battlefield(P0, "March of the Machines");
        t.battlefield(P0, "Opalescence");
        let bears = t.battlefield(P0, "Grizzly Bears");
        t.g.recompute();
        assert!(t.obj_now(altar).is_creature() && t.obj_now(march).is_creature());
        let v = if victim == "March" { march } else { bears };
        t.answer_choose(P0, &[Entity::Object(v)]);
        t.activate(P0, altar, 0, &[]).unwrap();
        assert!(!t.on_battlefield(v));
        assert_eq!(pool(&t, P0), 2);
        let myr = t.hand(P0, "Myr Superion");
        t.cast(P0, myr).try_go().is_ok()
    };
    assert!(castable("Bears"));
    assert!(!castable("March"));
}

#[test]
fn snow_mana_was_made_by_a_source_that_was_snow_then() {
    cr!("106.3", "107.4h");
    interp!("mana-keeps-what-its-source-was");
    supported(&["Arcum's Weathervane", "Icehide Golem"]);
    // Icehide Golem costs {S}. Arcum's Weathervane: "{2}, {T}: Target snow land is no longer
    // snow." and "{2}, {T}: Target nonsnow basic land becomes snow."
    let castable = |land: &str, i: usize| {
        let mut t = TestGame::new(2);
        let forest = t.battlefield(P0, land);
        let vane = t.battlefield(P1, "Arcum's Weathervane");
        t.lands(P1, "Wastes", 2);
        tap(&mut t, P0, forest);
        t.activate(P1, vane, i, &[Entity::Object(forest)]).unwrap();
        t.resolve_all();
        let snow = t
            .obj_now(forest)
            .chars
            .has_supertype(types::Supertype::Snow);
        assert_eq!(snow, i == 1);
        let golem = t.hand(P0, "Icehide Golem");
        t.cast(P0, golem).try_go().is_ok()
    };
    assert!(castable("Snow-Covered Forest", 0));
    assert!(!castable("Forest", 1));
}
