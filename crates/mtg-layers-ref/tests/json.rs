//! The JSON input format: the README example file, and round trips.

mod common;
use common::*;
use mtg_data::cr;
use mtg_layers_ref::{compute_json, from_json, Error};

const EXAMPLE: &str = include_str!("fixtures/example.json");

#[test]
fn example_file_computes() {
    cr!("613.1", "613.6", "305.7", "611.2c", "707.2", "708.2a");
    let state = from_json(EXAMPLE).expect("example parses");
    let out = compute(&state).expect("example is valid");
    let opal = out.o("opal");
    assert!(!opal.is(Creature));
    assert!(opal.has_ability("Opalescence"));
    let humility = out.o("humility");
    assert!(humility.is(Creature) && humility.abilities.is_empty());
    assert_eq!(humility.pt(), Some((1, 1)));
    assert_eq!(humility.colors, vec![Black]);
    // Blood Moon is animated and loses its ability in layer 6, after its layer-4 effect
    // applied: Urborg is still a Mountain.
    let moon = out.o("moon");
    assert!(moon.is(Creature) && moon.abilities.is_empty());
    let urborg = out.o("urborg");
    assert_eq!(urborg.subtypes, vec!["Mountain".to_string()]);
    assert_eq!(urborg.ability_names(), vec!["{T}: Add {R}."]);
    assert_eq!(urborg.controller, Some(1));
    assert_eq!(out.o("bear").pt(), Some((5, 5)));
    let clone = out.o("clone");
    assert_eq!(clone.name.as_deref(), Some("Grizzly Bears"));
    assert_eq!(clone.pt(), Some((1, 1)));
    assert_eq!(clone.colors, vec![Black]);
    let demon = out.o("demon");
    assert_eq!((demon.name.clone(), demon.pt()), (None, Some((1, 1))));
    // JSON in, JSON out.
    let json = compute_json(EXAMPLE).expect("computes");
    let back: ComputedState = serde_json::from_str(&json).expect("output parses");
    assert_eq!(back, out);
}

fn kitchen_sink() -> GameState {
    let mut face_down = perm("fd", 9, grinning_demon()).face_down();
    face_down.face_down_characteristics =
        Some(Characteristics::card("", "", &[Creature]).with_pt(2, 2));
    face_down.face_down_characteristics.as_mut().unwrap().name = None;
    let mut flipped = perm("flip", 10, jushi_apprentice());
    flipped.flipped = true;
    flipped.phased_out = true;
    GameState {
        players: vec![0, 1],
        objects: vec![
            perm("conspiracy", 1, conspiracy()).with_choice("creature_type", "Elf"),
            perm("ps", 2, painters_servant()).with_choice("color", "red"),
            perm("starfield", 3, starfield_of_nyx()),
            perm("vs", 4, volraths_shapeshifter("top")),
            card_in("top", Zone::Graveyard, craw_wurm()),
            perm("goyf", 5, tarmogoyf()).with_counter_at("+1/+1", 2, 7),
            perm("cm", 6, control_magic())
                .attached_to("goyf")
                .controlled_by(1),
            perm("moritte", 7, moritte()),
            perm("leyline", 8, leyline_of_sanctity()),
            face_down,
            flipped,
        ],
        effects: vec![
            eff_all(
                "all",
                20,
                creatures(),
                vec![Modification::modify_pt(1, 0), Modification::SwitchPt],
            ),
            copy_eff("m-copy", 7, "moritte", "goyf", moritte_exceptions()),
            copy_eff("q", 21, "fd", "goyf", quicksilver_exceptions()),
            text_swap("hack", 22, "goyf", Word::Color(Green), Word::Color(Blue)),
            eff(
                "misc",
                23,
                &["goyf"],
                vec![
                    Modification::SetName("Goyf".into()),
                    Modification::RemoveSupertypes(vec![Legendary]),
                    Modification::AddSupertypes(vec![Snow]),
                    Modification::RemoveSubtypes(vec![SubtypeRef::lit("Elf")]),
                    Modification::LoseAllCreatureTypes,
                    Modification::CantHave(vec!["Flying".into()]),
                    Modification::Control(PlayerRef::Player(0)),
                ],
            ),
            ContinuousEffect {
                id: "static".into(),
                source: Some("ps".into()),
                controller: 0,
                timestamp: 2,
                duration: None,
                kind: EffectKind::Static,
                source_ability: Some("As this creature enters, choose a color.".into()),
                cda: false,
                affects: Affects::Players(PlayerSet::Opponents),
                mods: vec![Modification::PlayerAddAbilities(vec!["Shroud".into()])],
            },
        ],
    }
}

#[test]
fn state_round_trips_through_json() {
    cr!("613.1");
    let state = kitchen_sink();
    let json = serde_json::to_string_pretty(&state).expect("serializes");
    let back = from_json(&json).expect("parses");
    assert_eq!(back, state);
    let out = compute(&state).expect("valid");
    let out2 = compute(&back).expect("valid");
    assert_eq!(out, out2);
    let out_json = serde_json::to_string(&out).expect("serializes");
    let out_back: ComputedState = serde_json::from_str(&out_json).expect("parses");
    assert_eq!(out_back, out);
    // A few results, so the round trip is exercised on a nontrivial computation.
    assert_eq!(out.player(1).unwrap().abilities, vec!["Shroud".to_string()]);
    assert_eq!(out.o("vs").name.as_deref(), Some("Craw Wurm"));
    assert_eq!(out.o("goyf").name.as_deref(), Some("Goyf"));
    assert_eq!(out.o("goyf").controller, Some(0));
}

#[test]
fn invalid_inputs_are_errors() {
    let mut s = kitchen_sink();
    s.objects.push(perm("ps", 99, sol_ring()));
    assert_eq!(compute(&s), Err(Error::DuplicateObjectId("ps".into())));
    let mut s = kitchen_sink();
    s.effects
        .push(eff("ghost", 30, &["nobody"], vec![Modification::SwitchPt]));
    assert!(matches!(compute(&s), Err(Error::UnknownObject { .. })));
    assert!(matches!(from_json("{\"objects\": 3}"), Err(Error::Json(_))));
    // References inside abilities to missing objects are tolerated (the effect does nothing).
    let out = run(
        vec![perm("vs", 1, volraths_shapeshifter("missing"))],
        vec![],
    );
    assert_eq!(out.o("vs").name.as_deref(), Some("Volrath's Shapeshifter"));
}
