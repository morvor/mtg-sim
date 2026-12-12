//! Cases built from the rulings of layer-heavy cards (the rulings are quoted with `ruling!`).
//! Humility, Opalescence, Blood Moon, Urborg, Magus of the Moon, Mycosynth Lattice, Life and
//! Limb, Starfield of Nyx and Conspiracy's dependency cases are in `dependencies.rs`.

mod common;
use common::*;
use mtg_data::{cr, ruling};

// ----- Painter's Servant -----

fn servant(id: &str, ts: u64, color: &str) -> Object {
    perm(id, ts, painters_servant()).with_choice("color", color)
}

#[test]
fn painters_servant_adds_a_color() {
    ruling!(
        "Painter's Servant",
        "This ability doesn't overwrite any previous colors. Rather, it adds another color"
    );
    ruling!("Painter's Servant", "If something affected by Painter's Servant is normally colorless, it will simply be the new color");
    cr!("105.3", "613.1e");
    let out = run(
        vec![
            servant("ps", 1, "blue"),
            perm("bear", 2, grizzly_bears()),
            perm("ring", 3, sol_ring()),
        ],
        vec![],
    );
    assert_eq!(out.o("bear").colors, vec![Blue, Green]);
    assert_eq!(out.o("ring").colors, vec![Blue]);
}

#[test]
fn painters_servant_is_overwritten_by_later_color_setting() {
    ruling!("Painter's Servant", "casting Cerulean Wisps on a creature will turn it blue, regardless of the color chosen for Painter's Servant");
    cr!("613.7", "613.1e");
    let out = run(
        vec![servant("ps", 1, "red"), perm("bear", 2, grizzly_bears())],
        vec![eff(
            "wisps",
            10,
            &["bear"],
            vec![Modification::set_colors(&[Blue])],
        )
        .until_end_of_turn()],
    );
    assert_eq!(out.o("bear").colors, vec![Blue]);
    // Mycosynth Lattice and Painter's Servant: the later timestamp wins.
    let out = run(
        vec![
            servant("ps", 1, "red"),
            perm("lattice", 2, mycosynth_lattice()),
            perm("bear", 3, grizzly_bears()),
        ],
        vec![],
    );
    assert!(out.o("bear").colors.is_empty());
    let out = run(
        vec![
            perm("lattice", 1, mycosynth_lattice()),
            servant("ps", 2, "red"),
            perm("bear", 3, grizzly_bears()),
        ],
        vec![],
    );
    assert_eq!(out.o("bear").colors, vec![Red]);
}

#[test]
fn painters_servant_affects_every_zone() {
    ruling!("Painter's Servant", "This ability affects every card in every game zone, all tokens on the battlefield, and all spell copies on the stack");
    ruling!(
        "Painter's Servant",
        "The effects of multiple Painter's Servants are cumulative"
    );
    cr!("611.3a", "613.1e");
    let mut token = perm("token", 3, saproling_token());
    token.token = true;
    let mut opp_card = card_in("opp-hand", Zone::Hand, grizzly_bears());
    opp_card.owner = 1;
    let out = run(
        vec![
            servant("ps1", 1, "red"),
            servant("ps2", 2, "white"),
            token,
            card_in("hand", Zone::Hand, grizzly_bears()),
            card_in("gy", Zone::Graveyard, sol_ring()),
            card_in("lib", Zone::Library, sol_ring()),
            card_in("exile", Zone::Exile, sol_ring()),
            card_in("spell", Zone::Stack, emerald_charm()),
            opp_card,
        ],
        vec![],
    );
    for id in ["token", "hand", "spell", "opp-hand"] {
        let c = &out.o(id).colors;
        assert!(
            c.contains(&Red) && c.contains(&White) && c.contains(&Green),
            "{id}: {c:?}"
        );
    }
    for id in ["gy", "lib", "exile"] {
        assert_eq!(out.o(id).colors, vec![White, Red], "{id}");
    }
}

// ----- Darksteel Mutation -----

fn mutation_on(target: &str, ts: u64) -> Object {
    perm("mutation", ts, darksteel_mutation()).attached_to(target)
}

#[test]
fn darksteel_mutation_types() {
    ruling!("Darksteel Mutation", "The enchanted creature will be only an artifact and a creature, not any other card types. It will be only an Insect");
    ruling!(
        "Darksteel Mutation",
        "If it had any other artifact subtypes (such as Equipment), it will retain those"
    );
    ruling!(
        "Darksteel Mutation",
        "The creature will keep any supertypes it previously had"
    );
    ruling!(
        "Darksteel Mutation",
        "Darksteel Mutation doesn't affect the enchanted creature's colors"
    );
    cr!("205.1a", "613.1d");
    let satyr = Characteristics::creature("Boon Satyr", "{1}{G}{G}", &["Satyr", "Archer"], 4, 2)
        .with_types(&[Enchantment, Creature])
        .with_ability(kw("Flash"));
    let out = run(
        vec![perm("satyr", 1, satyr), mutation_on("satyr", 2)],
        vec![],
    );
    let s = out.o("satyr");
    assert_eq!(s.card_types, vec![Artifact, Creature]);
    assert_eq!(s.subtypes, vec!["Insect".to_string()]);
    assert_eq!(s.colors, vec![Green]);
    assert_eq!(s.ability_names(), vec!["Indestructible"]);
    assert_eq!(s.pt(), Some((0, 1)));

    let blades =
        Characteristics::creature("Lizard Blades", "{1}{R}", &["Equipment", "Lizard"], 1, 1)
            .with_types(&[Artifact, Creature])
            .with_ability(kw("Double strike"));
    let sanctum = Characteristics::card("Sanctum of Stone Fangs", "{1}{B}", &[Enchantment])
        .with_supertypes(&[Legendary])
        .with_subtypes(&["Shrine"]);
    let out = run(
        vec![
            perm("blades", 1, blades),
            perm("opal", 2, opalescence()),
            perm("sanctum", 3, sanctum),
            mutation_on("blades", 4),
            perm("mutation2", 5, darksteel_mutation()).attached_to("sanctum"),
        ],
        vec![],
    );
    let b = out.o("blades");
    assert!(b.has_subtype("Equipment") && b.has_subtype("Insect") && !b.has_subtype("Lizard"));
    let s = out.o("sanctum");
    assert_eq!(s.card_types, vec![Artifact, Creature]);
    assert_eq!(s.subtypes, vec!["Insect".to_string()]);
    assert!(s.has_supertype(Legendary));
}

#[test]
fn darksteel_mutation_power_toughness() {
    ruling!("Darksteel Mutation", "Darksteel Mutation overwrites any previous effects that set the enchanted creature's power or toughness to a specific value");
    ruling!(
        "Darksteel Mutation",
        "as well as any characteristic-defining abilities that define power and/or toughness"
    );
    ruling!(
        "Darksteel Mutation",
        "It also won't overwrite the effect of counters"
    );
    cr!("613.4a", "613.4b", "613.4c");
    let out = run(
        vec![
            perm("goyf", 1, tarmogoyf()).with_counter("+1/+1", 2),
            card_in("gy", Zone::Graveyard, grizzly_bears()),
            perm(
                "anthem",
                2,
                Characteristics::card("Glorious Anthem", "{1}{W}{W}", &[Enchantment]).with_ability(
                    Ability::static_(
                        "Creatures you control get +1/+1.",
                        EffectSpec::new(
                            Affects::matching(Filter::and(vec![creatures(), you_control()])),
                            vec![Modification::modify_pt(1, 1)],
                        ),
                    ),
                ),
            ),
            mutation_on("goyf", 10),
        ],
        vec![
            eff("set-before", 5, &["goyf"], vec![Modification::set_pt(9, 9)]),
            giant_growth("growth", 6, "goyf"),
        ],
    );
    // 0/1, +2/+2 counters, +1/+1 anthem, +3/+3 Giant Growth.
    assert_eq!(out.o("goyf").pt(), Some((6, 7)));
    let out = run(
        vec![perm("bear", 1, grizzly_bears()), mutation_on("bear", 10)],
        vec![eff(
            "set-after",
            15,
            &["bear"],
            vec![Modification::set_pt(3, 3)],
        )],
    );
    assert_eq!(out.o("bear").pt(), Some((3, 3)));
}

#[test]
fn darksteel_mutation_abilities() {
    ruling!("Darksteel Mutation", "Darksteel Mutation causes the enchanted creature to lose all abilities except indestructible at the time it becomes enchanted. Any abilities the creature gains after that point will work normally");
    cr!("613.1f", "613.7a");
    let out = run(
        vec![perm("angel", 1, serra_angel()), mutation_on("angel", 10)],
        vec![
            eff(
                "before",
                5,
                &["angel"],
                vec![Modification::add_keywords(&["Lifelink"])],
            ),
            eff(
                "after",
                15,
                &["angel"],
                vec![Modification::add_keywords(&["Haste"])],
            ),
        ],
    );
    assert_eq!(
        out.o("angel").ability_names(),
        vec!["Indestructible", "Haste"]
    );
}

// ----- Mirrorweave -----

fn mirrorweave(ts: u64, target: &str) -> ContinuousEffect {
    eff_all(
        "mirrorweave",
        ts,
        Filter::and(vec![creatures(), Filter::not(Filter::id(target))]),
        vec![Modification::copy_of(target)],
    )
    .until_end_of_turn()
}

#[test]
fn mirrorweave_copies_printed_values_only() {
    ruling!("Mirrorweave", "Each other creature copies the printed values of the targeted creature, plus any copy effects that have been applied to that creature");
    ruling!("Mirrorweave", "Noncopy effects that have already applied to the other creatures will continue to apply to them");
    cr!("707.2", "707.4", "611.2c");
    let out = run(
        vec![
            perm("bears", 1, grizzly_bears()).with_counter("+1/+1", 3),
            perm("wurm", 2, craw_wurm()).with_counter("+1/+1", 1),
            perm("ogre", 3, gray_ogre()),
        ],
        vec![
            eff(
                "bears-white",
                4,
                &["bears"],
                vec![Modification::set_colors(&[White])],
            ),
            giant_growth("growth", 5, "ogre"),
            mirrorweave(10, "bears"),
        ],
    );
    let w = out.o("wurm");
    assert_eq!(w.name.as_deref(), Some("Grizzly Bears"));
    assert_eq!(w.colors, vec![Green]);
    assert_eq!(w.pt(), Some((3, 3)));
    let o = out.o("ogre");
    assert_eq!(o.name.as_deref(), Some("Grizzly Bears"));
    assert_eq!(o.pt(), Some((5, 5)));
    assert_eq!(out.o("bears").pt(), Some((5, 5)));
    assert_eq!(out.o("bears").colors, vec![White]);
}

#[test]
fn mirrorweave_on_a_copy_and_on_a_token() {
    ruling!(
        "Mirrorweave",
        "if you target a Cemetery Puca that’s copying a Grizzly Bears"
    );
    ruling!("Mirrorweave", "Those creatures don’t become tokens");
    cr!("707.3", "707.2");
    let mut token = perm("token", 2, saproling_token());
    token.token = true;
    let out = run(
        vec![
            perm("bears", 1, grizzly_bears()),
            perm("puca", 3, cemetery_puca()),
            perm("ogre", 4, gray_ogre()),
        ],
        vec![
            copy_eff("puca-copy", 5, "puca", "bears", puca_exceptions()),
            mirrorweave(10, "puca"),
        ],
    );
    let o = out.o("ogre");
    assert_eq!(o.name.as_deref(), Some("Grizzly Bears"));
    assert!(o.has_ability(PUCA_TRIGGER));
    let out = run(
        vec![token, perm("ogre", 4, gray_ogre())],
        vec![mirrorweave(10, "token")],
    );
    let o = out.o("ogre");
    assert_eq!(o.name.as_deref(), Some("Saproling Token"));
    assert_eq!(o.pt(), Some((1, 1)));
}

#[test]
fn mirrorweave_on_an_animated_mutavault() {
    ruling!(
        "Mirrorweave",
        "Each other creature will become an unanimated Mutavault"
    );
    cr!("707.2", "611.2c");
    let out = run(
        vec![
            perm("vault", 1, mutavault()),
            perm("bears", 2, grizzly_bears()),
        ],
        vec![
            mutavault_effect("animate", 5, "vault"),
            mirrorweave(10, "vault"),
        ],
    );
    let b = out.o("bears");
    assert_eq!(b.name.as_deref(), Some("Mutavault"));
    assert_eq!(b.card_types, vec![Land]);
    assert_eq!(b.pt(), None);
    assert!(out.o("vault").is(Creature));
}

// ----- Volrath's Shapeshifter -----

#[test]
fn volraths_shapeshifter_has_the_full_text_of_a_creature_card() {
    ruling!("Volrath's Shapeshifter", "this card uses the listed characteristics, including color and any other types. But, this card keeps the granted ability");
    ruling!(
        "Volrath's Shapeshifter",
        "then it's just a 0/1 blue creature"
    );
    ruling!(
        "Volrath's Shapeshifter",
        "The ability that sets its characteristics is a text-changing effect"
    );
    cr!("612.6", "613.1c");
    let out = run(
        vec![
            perm("vs", 1, volraths_shapeshifter("top")),
            card_in("top", Zone::Graveyard, craw_wurm()),
        ],
        vec![],
    );
    let v = out.o("vs");
    assert_eq!(v.name.as_deref(), Some("Craw Wurm"));
    assert_eq!(v.mana_cost.as_deref(), Some("{4}{G}{G}"));
    assert_eq!(v.colors, vec![Green]);
    assert_eq!(v.subtypes, vec!["Wurm".to_string()]);
    assert_eq!(v.pt(), Some((6, 4)));
    assert_eq!(v.ability_names(), vec!["{2}: Discard a card."]);
    // Text-changing is layer 3: its copiable values are still its own.
    assert_eq!(v.copiable.name.as_deref(), Some("Volrath's Shapeshifter"));
    let out = run(
        vec![
            perm("vs", 1, volraths_shapeshifter("top")),
            card_in("top", Zone::Graveyard, sol_ring()),
        ],
        vec![],
    );
    let v = out.o("vs");
    assert_eq!(v.name.as_deref(), Some("Volrath's Shapeshifter"));
    assert_eq!(v.colors, vec![Blue]);
    assert_eq!(v.pt(), Some((0, 1)));
}

#[test]
fn a_copy_of_volraths_shapeshifter_has_the_shapeshifting_ability() {
    ruling!(
        "Volrath's Shapeshifter",
        "A copy of a Volrath's Shapeshifter will have the shapeshifting ability"
    );
    cr!("707.2", "612.6");
    let out = run(
        vec![
            perm("vs", 1, volraths_shapeshifter("top")),
            card_in("top", Zone::Graveyard, craw_wurm()),
            perm("clone", 5, clone_card()),
        ],
        vec![copy_eff(
            "clone-copy",
            5,
            "clone",
            "vs",
            CopyExceptions::default(),
        )],
    );
    let c = out.o("clone");
    // It copied the printed Shapeshifter, not the Craw Wurm text...
    assert_eq!(c.copiable.name.as_deref(), Some("Volrath's Shapeshifter"));
    assert!(c.copiable.abilities.len() == 2);
    // ...and its copied ability then gives it the Wurm's full text too.
    assert_eq!(c.name.as_deref(), Some("Craw Wurm"));
}

#[test]
fn volraths_shapeshifter_with_another_on_top_of_the_graveyard() {
    ruling!(
        "Volrath's Shapeshifter",
        "this card keeps the granted ability in addition to those from the card being copied"
    );
    cr!("612.6", "613.1c");
    // The full text of the other Shapeshifter includes the "full text" ability itself; having
    // it again changes nothing, and the computation doesn't keep re-applying it.
    let out = run(
        vec![
            perm("vs", 1, volraths_shapeshifter("top")),
            card_in("top", Zone::Graveyard, volraths_shapeshifter("top")),
        ],
        vec![],
    );
    let v = out.o("vs");
    assert_eq!(v.name.as_deref(), Some("Volrath's Shapeshifter"));
    assert_eq!(v.pt(), Some((0, 1)));
    assert_eq!(
        v.ability_names()
            .iter()
            .filter(|n| **n == "{2}: Discard a card.")
            .count(),
        2
    );
    assert!(out.applied_in("3").len() <= 2);
}

// ----- Ensoul Artifact, March of the Machines, Chimeric Staff -----

#[test]
fn ensoul_artifact_power_toughness() {
    ruling!(
        "Ensoul Artifact",
        "will apply to the creature no matter when they started to take effect"
    );
    ruling!("Ensoul Artifact", "This overwrites any previous effects that set the creature's base power and toughness to specific values");
    cr!("613.4b", "613.4c", "613.4d");
    let out = run(
        vec![
            perm("jugg", 1, juggernaut()).with_counter("+1/+1", 1),
            perm("ensoul", 10, ensoul_artifact()).attached_to("jugg"),
        ],
        vec![
            eff("set-before", 5, &["jugg"], vec![Modification::set_pt(1, 1)]),
            eff("titanic", 6, &["jugg"], vec![Modification::modify_pt(4, 4)]),
        ],
    );
    assert_eq!(out.o("jugg").pt(), Some((10, 10)));
    let out = run(
        vec![
            perm("jugg", 1, juggernaut()),
            perm("ensoul", 10, ensoul_artifact()).attached_to("jugg"),
        ],
        vec![
            eff("set-after", 15, &["jugg"], vec![Modification::set_pt(1, 1)]),
            eff("switch", 3, &["jugg"], vec![Modification::SwitchPt]),
            eff("plus", 4, &["jugg"], vec![Modification::modify_pt(2, 0)]),
        ],
    );
    assert_eq!(out.o("jugg").pt(), Some((1, 3)));
}

#[test]
fn ensoul_artifact_keeps_types() {
    ruling!(
        "Ensoul Artifact",
        "The artifact retains any types, subtypes, or supertypes it has"
    );
    cr!("205.1b");
    let out = run(
        vec![
            perm("hammer", 1, colossus_hammer()),
            perm("ensoul", 2, ensoul_artifact()).attached_to("hammer"),
        ],
        vec![],
    );
    let h = out.o("hammer");
    assert_eq!(h.card_types, vec![Artifact, Creature]);
    assert!(h.has_subtype("Equipment"));
    assert_eq!(h.pt(), Some((5, 5)));
}

#[test]
fn march_of_the_machines_and_chimeric_staff() {
    ruling!(
        "March of the Machines",
        "Chimeric Staff is a 4/4 creature while March of the Machines is on the battlefield"
    );
    cr!("613.4b", "613.7b");
    let out = run(
        vec![
            perm("march", 1, march_of_the_machines()),
            perm("staff", 2, chimeric_staff()),
        ],
        vec![],
    );
    assert_eq!(out.o("staff").pt(), Some((4, 4)));
    let out = run(
        vec![
            perm("march", 1, march_of_the_machines()),
            perm("staff", 2, chimeric_staff()),
        ],
        vec![chimeric_staff_effect("x5", 10, "staff", 5)],
    );
    assert_eq!(out.o("staff").pt(), Some((5, 5)));
    assert!(out.o("staff").has_subtype("Construct"));
}

#[test]
fn chimeric_staff_reactivated() {
    ruling!("Chimeric Staff", "If you then activate the ability with {4}, you will apply the \"4/4\" effect before the -1/-1 effect, so the end result will be a 3/3");
    cr!("613.4b", "613.4c");
    let out = run(
        vec![perm("staff", 1, chimeric_staff())],
        vec![
            chimeric_staff_effect("x3", 10, "staff", 3),
            eff(
                "minus",
                11,
                &["staff"],
                vec![Modification::modify_pt(-1, -1)],
            ),
        ],
    );
    assert_eq!(out.o("staff").pt(), Some((2, 2)));
    let out = run(
        vec![perm("staff", 1, chimeric_staff())],
        vec![
            chimeric_staff_effect("x3", 10, "staff", 3),
            eff(
                "minus",
                11,
                &["staff"],
                vec![Modification::modify_pt(-1, -1)],
            ),
            chimeric_staff_effect("x4", 12, "staff", 4),
        ],
    );
    assert_eq!(out.o("staff").pt(), Some((3, 3)));
}

// ----- Conspiracy, Arcane Adaptation -----

#[test]
fn conspiracy_does_not_change_text() {
    ruling!(
        "Conspiracy",
        "It does not replace any use of creature types in card text"
    );
    cr!("612.1", "613.1d");
    let out = run(
        vec![
            perm("conspiracy", 1, conspiracy()).with_choice("creature_type", "Elf"),
            perm("king", 2, goblin_king()),
            perm("goblin", 3, raging_goblin()),
        ],
        vec![],
    );
    // Goblin King still says "Goblins", and nothing is a Goblin any more.
    assert_eq!(out.o("king").subtypes, vec!["Elf".to_string()]);
    assert_eq!(out.o("goblin").subtypes, vec!["Elf".to_string()]);
    assert_eq!(out.o("goblin").pt(), Some((1, 1)));
    assert!(!out.o("goblin").has_ability("Mountainwalk"));
}

#[test]
fn arcane_adaptation_applies_to_cards_and_spells() {
    cr!("613.1d", "611.3a");
    // Its Oracle text's reach: creatures you control, creature spells you control and
    // creature cards you own elsewhere (its rulings are about replacement effects and
    // choosing the type, which this crate doesn't model).
    let mut opp_bear = perm("opp-bear", 4, grizzly_bears());
    opp_bear.owner = 1;
    let mut opp_hand = card_in("opp-hand", Zone::Hand, grizzly_bears());
    opp_hand.owner = 1;
    let out = run(
        vec![
            perm("aa", 1, arcane_adaptation()).with_choice("creature_type", "Merfolk"),
            perm("bear", 2, grizzly_bears()),
            card_in("spell", Zone::Stack, grizzly_bears()),
            card_in("hand", Zone::Hand, gray_ogre()),
            card_in("gy", Zone::Graveyard, craw_wurm()),
            opp_bear,
            opp_hand,
            card_in("ring", Zone::Hand, sol_ring()),
        ],
        vec![],
    );
    for id in ["bear", "spell", "hand", "gy"] {
        assert!(out.o(id).has_subtype("Merfolk"), "{id}");
    }
    assert!(out.o("bear").has_subtype("Bear"));
    for id in ["opp-bear", "opp-hand", "ring"] {
        assert!(!out.o(id).has_subtype("Merfolk"), "{id}");
    }
}

// ----- Urborg -----

#[test]
fn urborg_only_on_the_battlefield() {
    ruling!(
        "Urborg, Tomb of Yawgmoth",
        "Urborg, Tomb of Yawgmoth isn't a Swamp while it's not on the battlefield"
    );
    ruling!(
        "Urborg, Tomb of Yawgmoth",
        "Land cards not on the battlefield aren't Swamps while Urborg is on the battlefield"
    );
    ruling!(
        "Urborg, Tomb of Yawgmoth",
        "Any land that's a Swamp has the ability"
    );
    cr!("611.3b", "305.6");
    let out = run(
        vec![
            card_in("urborg-hand", Zone::Hand, urborg()),
            perm("forest", 1, forest()),
        ],
        vec![],
    );
    assert!(!out.o("urborg-hand").has_subtype("Swamp"));
    assert!(!out.o("forest").has_subtype("Swamp"));
    let out = run(
        vec![
            perm("urborg", 1, urborg()),
            card_in("gy-forest", Zone::Graveyard, forest()),
            perm("forest", 2, forest()),
        ],
        vec![],
    );
    assert!(out.o("urborg").has_subtype("Swamp"));
    assert!(!out.o("gy-forest").has_subtype("Swamp"));
    let f = out.o("forest");
    assert!(f.has_subtype("Swamp") && f.has_subtype("Forest") && f.has_supertype(Basic));
    assert!(f.has_ability("{T}: Add {B}."));
}

// ----- Clone, Quicksilver Gargantuan, Vesuvan Doppelganger, Unstable Shapeshifter -----

#[test]
fn clone_copies_only_the_printed_values() {
    ruling!("Clone", "It doesn't copy whether that creature is tapped or untapped, whether it has any counters on it or Auras and Equipment attached to it, or any non-copy effects");
    ruling!("Clone", "If the copied creature is copying something else (for example, if the copied creature is an Evil Twin), then Clone enters as whatever that creature copied");
    ruling!("Clone", "If the copied creature is a token, Clone copies the original characteristics of that token");
    cr!("707.2", "707.3");
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears()).with_counter("+1/+1", 2),
            perm("aura", 2, ensoul_artifact()).attached_to("bear"),
            perm("clone", 10, clone_card()),
        ],
        vec![
            eff(
                "bear-red",
                3,
                &["bear"],
                vec![
                    Modification::set_colors(&[Red]),
                    Modification::add_keywords(&["Flying"]),
                ],
            ),
            copy_eff("clone-copy", 10, "clone", "bear", CopyExceptions::default()),
        ],
    );
    let c = out.o("clone");
    assert_eq!(c.pt(), Some((2, 2)));
    assert_eq!(c.colors, vec![Green]);
    assert!(c.abilities.is_empty());
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears()),
            perm("puca", 2, cemetery_puca()),
            perm("clone", 10, clone_card()),
        ],
        vec![
            copy_eff("puca-copy", 3, "puca", "bear", puca_exceptions()),
            copy_eff("clone-copy", 10, "clone", "puca", CopyExceptions::default()),
        ],
    );
    let c = out.o("clone");
    assert_eq!(c.name.as_deref(), Some("Grizzly Bears"));
    assert!(c.has_ability(PUCA_TRIGGER));
    let mut token = perm("token", 1, saproling_token());
    token.token = true;
    let out = run(
        vec![token, perm("clone", 10, clone_card())],
        vec![
            eff("pump", 2, &["token"], vec![Modification::modify_pt(2, 2)]),
            copy_eff(
                "clone-copy",
                10,
                "clone",
                "token",
                CopyExceptions::default(),
            ),
        ],
    );
    assert_eq!(out.o("clone").name.as_deref(), Some("Saproling Token"));
    assert_eq!(out.o("clone").pt(), Some((1, 1)));
}

#[test]
fn quicksilver_gargantuan_rulings() {
    ruling!("Quicksilver Gargantuan", "If the chosen creature has a characteristic-defining ability that sets its power and/or toughness, that ability will not be copied");
    ruling!(
        "Quicksilver Gargantuan",
        "it will not have the characteristics of power or toughness at all, so it won't be 7/7"
    );
    cr!("707.9d", "208.3");
    let out = run(
        vec![
            perm("goyf", 1, tarmogoyf()),
            card_in("gy", Zone::Graveyard, grizzly_bears()),
            perm("qg", 10, quicksilver_gargantuan()),
        ],
        vec![copy_eff(
            "qg-copy",
            10,
            "qg",
            "goyf",
            quicksilver_exceptions(),
        )],
    );
    assert_eq!(out.o("qg").pt(), Some((7, 7)));
    assert!(!out.o("qg").abilities.iter().any(|a| !a.effects.is_empty()));
    let out = run(
        vec![
            perm("vault", 1, mutavault()),
            perm("qg", 10, quicksilver_gargantuan()),
        ],
        vec![
            mutavault_effect("animate", 5, "vault"),
            copy_eff("qg-copy", 10, "qg", "vault", quicksilver_exceptions()),
        ],
    );
    assert_eq!(out.o("qg").card_types, vec![Land]);
    assert_eq!(out.o("qg").pt(), None);
    // If it later becomes a creature, the animating effect decides its power and toughness.
    let out = run(
        vec![
            perm("vault", 1, mutavault()),
            perm("qg", 10, quicksilver_gargantuan()),
        ],
        vec![
            mutavault_effect("animate", 5, "vault"),
            copy_eff("qg-copy", 10, "qg", "vault", quicksilver_exceptions()),
            mutavault_effect("animate-qg", 12, "qg"),
        ],
    );
    assert_eq!(out.o("qg").pt(), Some((2, 2)));
}

#[test]
fn vesuvan_doppelganger_rulings() {
    ruling!("Vesuvan Doppelganger", "Vesuvan Doppelganger copies a face-down creature, it becomes a face-up 2/2 blue creature with no name and no abilities other than the one it gives itself");
    ruling!("Vesuvan Doppelganger", "Vesuvan Doppelganger copies the mana cost of the creature it's copying but doesn't copy its color");
    ruling!("Vesuvan Doppelganger", "When it takes on the characteristics of the other card, it is no longer of creature type Shapeshifter");
    ruling!("Vesuvan Doppelganger", "will copy Vesuvan Doppelganger's color, and will gain Vesuvan Doppelganger's triggered ability");
    cr!("707.9c", "707.9a", "708.2a");
    let out = run(
        vec![
            perm("demon", 1, grinning_demon()).face_down(),
            perm("vesuvan", 5, vesuvan_doppelganger()),
        ],
        vec![copy_eff(
            "v-copy",
            5,
            "vesuvan",
            "demon",
            vesuvan_exceptions(),
        )],
    );
    let v = out.o("vesuvan");
    assert!(!v.face_down);
    assert_eq!((v.name.clone(), v.pt()), (None, Some((2, 2))));
    assert_eq!(v.colors, vec![Blue]);
    assert_eq!(v.ability_names(), vec![VESUVAN_TRIGGER]);
    let out = run(
        vec![
            perm("wurm", 1, craw_wurm()),
            perm("vesuvan", 5, vesuvan_doppelganger()),
        ],
        vec![copy_eff(
            "v-copy",
            5,
            "vesuvan",
            "wurm",
            vesuvan_exceptions(),
        )],
    );
    let v = out.o("vesuvan");
    assert_eq!(v.mana_cost.as_deref(), Some("{4}{G}{G}"));
    assert_eq!(v.colors, vec![Blue]);
    assert!(!v.has_subtype("Shapeshifter") && v.has_subtype("Wurm"));
    // A Clone copying the Doppelganger: a Craw Wurm, blue, with the upkeep ability.
    let out = run(
        vec![
            perm("wurm", 1, craw_wurm()),
            perm("vesuvan", 5, vesuvan_doppelganger()),
            perm("clone", 8, clone_card()),
        ],
        vec![
            copy_eff("v-copy", 5, "vesuvan", "wurm", vesuvan_exceptions()),
            copy_eff("c-copy", 8, "clone", "vesuvan", CopyExceptions::default()),
        ],
    );
    let c = out.o("clone");
    assert_eq!(c.name.as_deref(), Some("Craw Wurm"));
    assert_eq!(c.colors, vec![Blue]);
    assert_eq!(c.pt(), Some((6, 4)));
    assert_eq!(c.ability_names(), vec![VESUVAN_TRIGGER]);
}

#[test]
fn vesuvan_doppelganger_keeps_text_changes() {
    ruling!("Vesuvan Doppelganger", "When changing forms, any text changes that exist on the Doppelganger are applied to the new text, if appropriate");
    ruling!("Sleight of Mind", "You can’t Sleight proper nouns (i.e. card names). This means that you can’t affect a “Black Vise”");
    cr!("612.2", "613.1c", "707.4");
    let out = run(
        vec![
            perm("knight", 1, white_knight()),
            perm("vise", 2, Characteristics::card("Black Vise", "{1}", &[Artifact]).with_ability(kw("At the beginning of the chosen player's upkeep, this artifact deals X damage to that player, where X is the number of cards in their hand minus 4."))),
            perm("vesuvan", 3, vesuvan_doppelganger()),
        ],
        vec![
            text_swap("sleight", 4, "vesuvan", Word::Color(Black), Word::Color(Red)),
            text_swap("sleight-vise", 5, "vise", Word::Color(Black), Word::Color(Red)),
            copy_eff("v-copy", 10, "vesuvan", "knight", vesuvan_exceptions()),
        ],
    );
    assert!(out.o("vesuvan").has_ability("Protection from red"));
    assert!(out.o("knight").has_ability("Protection from black"));
    assert_eq!(out.o("vise").name.as_deref(), Some("Black Vise"));
}

#[test]
fn unstable_shapeshifter_rulings() {
    ruling!("Unstable Shapeshifter", "it will be removed by any effects that would remove abilities regardless of when the effect was created");
    ruling!("Unstable Shapeshifter", "If the creature has power/toughness that is continuously recalculated, so does this copy of it");
    cr!("707.9a", "613.1f", "604.3a");
    let out = run(
        vec![
            perm("humility", 1, humility()),
            perm("uss", 2, unstable_shapeshifter()),
            perm("bear", 10, grizzly_bears()),
        ],
        vec![copy_eff(
            "uss-copy",
            10,
            "uss",
            "bear",
            unstable_exceptions(),
        )],
    );
    assert!(out.o("uss").abilities.is_empty());
    let out = run(
        vec![
            perm("uss", 2, unstable_shapeshifter()),
            perm("goyf", 10, tarmogoyf()),
            card_in("gy1", Zone::Graveyard, grizzly_bears()),
            card_in("gy2", Zone::Graveyard, sol_ring()),
            card_in("gy3", Zone::Graveyard, forest()),
        ],
        vec![copy_eff(
            "uss-copy",
            10,
            "uss",
            "goyf",
            unstable_exceptions(),
        )],
    );
    assert_eq!(out.o("uss").pt(), Some((3, 4)));
}

#[test]
fn cemetery_puca_keeps_its_own_counters() {
    ruling!("Cemetery Puca", "It also won’t copy counters on the creature (it’ll just retain the counters it already has)");
    cr!("707.2", "122.1a");
    let out = run(
        vec![
            perm("wurm", 1, craw_wurm()).with_counter("+1/+1", 3),
            perm("puca", 2, cemetery_puca()).with_counter("-1/-1", 1),
        ],
        vec![copy_eff("puca-copy", 10, "puca", "wurm", puca_exceptions())],
    );
    assert_eq!(out.o("puca").pt(), Some((5, 3)));
}

// ----- text-changing effects -----

#[test]
fn magical_hack_on_urborg_and_a_land() {
    ruling!(
        "Magical Hack",
        "It can be used to change a land’s type from one basic land type to another"
    );
    ruling!("Magical Hack", "Alters all occurrences of the chosen word in the text box and the type line of the given card");
    cr!("612.1", "612.2", "613.1c", "305.6");
    let out = run(
        vec![
            perm("urborg", 1, urborg()),
            perm("forest", 2, forest()),
            perm("ruins", 3, svogthos()),
        ],
        vec![
            text_swap(
                "hack-urborg",
                10,
                "urborg",
                subtype_word("Swamp"),
                subtype_word("Island"),
            ),
            text_swap(
                "hack-forest",
                11,
                "forest",
                subtype_word("Forest"),
                subtype_word("Mountain"),
            ),
        ],
    );
    let f = out.o("forest");
    assert!(
        f.has_subtype("Mountain")
            && f.has_subtype("Island")
            && !f.has_subtype("Forest")
            && !f.has_subtype("Swamp")
    );
    assert!(f.has_ability("{T}: Add {R}.") && f.has_ability("{T}: Add {U}."));
    assert_eq!(f.name.as_deref(), Some("Forest"));
    assert!(out.o("ruins").has_subtype("Island"));
    // Only the word changes (articles aren't rewritten).
    assert_eq!(
        out.o("urborg").abilities[0].name,
        "Each land is a Island in addition to its other land types."
    );
}

#[test]
fn text_changes_dont_touch_names_or_granted_abilities() {
    ruling!("Magical Hack", "It only changes what is printed on the card (or set on a token when it was created or set by a copy effect). It will not change any effects that are on the permanent");
    ruling!(
        "Magical Hack",
        "You can’t change proper nouns (i.e. card names) such as “Island Fish Jasconius”"
    );
    cr!("612.2", "612.3");
    let fish = Characteristics::creature("Island Fish Jasconius", "{4}{U}{U}{U}", &["Fish"], 6, 8)
        .with_ability(kw("This creature doesn't untap during your untap step."))
        .with_ability(kw(
            "This creature can't attack unless defending player controls an Island.",
        ))
        .with_ability(kw("When you control no Islands, sacrifice this creature."));
    let islandwalk_aura = Characteristics::card("Walking Aura", "{U}", &[Enchantment])
        .with_subtypes(&["Aura"])
        .with_ability(Ability::static_(
            "Enchanted creature has islandwalk.",
            EffectSpec::new(
                Affects::Attached,
                vec![Modification::add_keywords(&["Islandwalk"])],
            ),
        ));
    let out = run(
        vec![
            perm("fish", 1, fish),
            perm("aura", 2, islandwalk_aura).attached_to("fish"),
        ],
        vec![text_swap(
            "hack",
            10,
            "fish",
            subtype_word("Island"),
            subtype_word("Swamp"),
        )],
    );
    let f = out.o("fish");
    assert_eq!(f.name.as_deref(), Some("Island Fish Jasconius"));
    assert!(f.has_ability("When you control no Swamps, sacrifice this creature."));
    assert!(f.has_ability("This creature can't attack unless defending player controls an Swamp."));
    // The granted ability isn't the creature's text.
    assert!(f.has_ability("Islandwalk") && !f.has_ability("Swampwalk"));
    // Hacking the Aura itself changes what it grants.
    let fish2 = Characteristics::creature("Island Fish Jasconius", "{4}{U}{U}{U}", &["Fish"], 6, 8);
    let aura2 = Characteristics::card("Walking Aura", "{B}", &[Enchantment])
        .with_subtypes(&["Aura"])
        .with_ability(Ability::static_(
            "Enchanted creature has swampwalk.",
            EffectSpec::new(
                Affects::Attached,
                vec![Modification::add_keywords(&["Swampwalk"])],
            ),
        ));
    let out = run(
        vec![
            perm("fish", 1, fish2),
            perm("aura", 2, aura2).attached_to("fish"),
        ],
        vec![text_swap(
            "hack",
            10,
            "aura",
            subtype_word("Swamp"),
            subtype_word("Island"),
        )],
    );
    assert!(out.o("fish").has_ability("Islandwalk"));
}

#[test]
fn artificial_evolution_doesnt_change_a_set_creature_type() {
    ruling!("Artificial Evolution", "If a creature's creature type has been changed by a spell or ability, changing the card's text won't affect or alter the new creature type");
    cr!("612.1", "613.1c", "613.1d");
    let out = run(
        vec![perm("goblin", 1, raging_goblin())],
        vec![
            eff(
                "to-elf",
                5,
                &["goblin"],
                vec![Modification::set_subtypes(&["Elf"])],
            ),
            text_swap(
                "evo1",
                10,
                "goblin",
                subtype_word("Goblin"),
                subtype_word("Dwarf"),
            ),
            text_swap(
                "evo2",
                11,
                "goblin",
                subtype_word("Elf"),
                subtype_word("Dwarf"),
            ),
        ],
    );
    assert_eq!(out.o("goblin").subtypes, vec!["Elf".to_string()]);
    // Without the type-setting effect, the type line is changed.
    let out = run(
        vec![perm("goblin", 1, raging_goblin())],
        vec![text_swap(
            "evo1",
            10,
            "goblin",
            subtype_word("Goblin"),
            subtype_word("Dwarf"),
        )],
    );
    assert!(out.o("goblin").has_subtype("Dwarf") && !out.o("goblin").has_subtype("Goblin"));
}

#[test]
fn dryad_arbor_color_indicator_isnt_text() {
    ruling!(
        "Dryad Arbor",
        "This color indicator can't be affected by text-changing effects"
    );
    cr!("612.2", "204.1");
    let out = run(
        vec![perm("arbor", 1, dryad_arbor())],
        vec![text_swap(
            "sleight",
            10,
            "arbor",
            Word::Color(Green),
            Word::Color(Blue),
        )],
    );
    assert_eq!(out.o("arbor").colors, vec![Green]);
    let out = run(
        vec![perm("arbor", 1, dryad_arbor())],
        vec![eff(
            "blue",
            10,
            &["arbor"],
            vec![Modification::set_colors(&[Blue])],
        )],
    );
    assert_eq!(out.o("arbor").colors, vec![Blue]);
}

// ----- Lignify, Turn to Frog -----

#[test]
fn lignify_rulings() {
    ruling!("Lignify", "If the enchanted creature has a characteristic-defining ability that specifies its color, that ability will still have its effect");
    ruling!(
        "Lignify",
        "or that specify its creature types (such as changeling does)"
    );
    ruling!("Lignify", "If a previous effect switched the creature's power and toughness, that effect still applies");
    ruling!("Lignify", "Any abilities granted to the creature after Lignify entered the battlefield will work normally");
    cr!("613.3", "613.1f", "613.4d", "613.7f");
    let colorful = Characteristics::creature("Colorful", "{4}", &["Shapeshifter"], 3, 3)
        .with_ability(changeling())
        .with_ability(Ability::static_(
            "This creature is all colors.",
            EffectSpec::cda(vec![Modification::set_colors(&Color::ALL)]),
        ));
    // The creature turned face up after Lignify became attached, so its timestamp is the
    // later one (613.7f): changeling still applies before Lignify's "is a Treefolk" because
    // characteristic-defining abilities apply first (613.3).
    let out = run(
        vec![
            perm("c", 20, colorful),
            perm("lignify", 10, lignify()).attached_to("c"),
        ],
        vec![
            eff("switch", 5, &["c"], vec![Modification::SwitchPt]),
            eff(
                "before",
                6,
                &["c"],
                vec![Modification::add_keywords(&["Flying"])],
            ),
            eff(
                "after",
                15,
                &["c"],
                vec![Modification::add_keywords(&["Trample"])],
            ),
        ],
    );
    let c = out.o("c");
    assert_eq!(c.colors, Color::ALL.to_vec());
    assert_eq!(c.subtypes, vec!["Treefolk".to_string()]);
    assert!(!c.all_creature_types);
    assert_eq!(c.pt(), Some((4, 0)));
    assert_eq!(c.ability_names(), vec!["Trample"]);
}

#[test]
fn turn_to_frog_rulings() {
    ruling!("Turn to Frog", "The creature will lose all other colors and creature types, but it will retain any other card types");
    ruling!("Turn to Frog", "If the affected creature gains an ability after Turn to Frog resolves, it will keep that ability");
    ruling!("Turn to Frog", "The way continuous effects work, the God’s type-changing ability is applied before the effect that removes that ability is applied");
    cr!("613.1d", "613.1f");
    let frog = |ts: u64, target: &str| {
        eff(
            "frog",
            ts,
            &[target],
            vec![
                Modification::RemoveAllAbilities,
                Modification::set_colors(&[Blue]),
                Modification::set_subtypes(&["Frog"]),
                Modification::set_pt(1, 1),
            ],
        )
        .until_end_of_turn()
    };
    let out = run(
        vec![perm("jugg", 1, juggernaut())],
        vec![
            frog(10, "jugg"),
            eff(
                "later",
                11,
                &["jugg"],
                vec![Modification::add_keywords(&["Haste"])],
            ),
        ],
    );
    let j = out.o("jugg");
    assert_eq!(j.card_types, vec![Artifact, Creature]);
    assert_eq!(j.subtypes, vec!["Frog".to_string()]);
    assert_eq!(j.colors, vec![Blue]);
    assert_eq!(j.ability_names(), vec!["Haste"]);
    let heliod = |devotion_below_five: bool| {
        Characteristics::creature("Heliod, God of the Sun", "{3}{W}", &["God"], 5, 6)
            .with_types(&[Enchantment, Creature])
            .with_supertypes(&[Legendary])
            .with_ability(kw("Indestructible"))
            .with_ability(Ability::static_(
                "As long as your devotion to white is less than five, Heliod isn't a creature.",
                EffectSpec::new(
                    Affects::Source,
                    vec![Modification::RemoveCardTypes(vec![Creature])],
                )
                .when(Condition::Const(devotion_below_five)),
            ))
    };
    let out = run(
        vec![perm("heliod", 1, heliod(false))],
        vec![frog(10, "heliod")],
    );
    let h = out.o("heliod");
    assert_eq!(h.card_types, vec![Creature, Enchantment]);
    assert_eq!(h.pt(), Some((1, 1)));
    assert!(h.abilities.is_empty() && h.has_supertype(Legendary));
    let out = run(
        vec![perm("heliod", 1, heliod(true))],
        vec![frog(10, "heliod")],
    );
    let h = out.o("heliod");
    assert_eq!(h.card_types, vec![Enchantment]);
    assert_eq!(h.colors, vec![Blue]);
    assert!(h.abilities.is_empty() && h.has_supertype(Legendary));
    assert_eq!(h.pt(), None);
}

// ----- Colossus Hammer -----

#[test]
fn colossus_hammer_rulings() {
    ruling!("Colossus Hammer", "If the equipped creature gains flying after Colossus Hammer became attached to it, it will keep flying");
    ruling!(
        "Colossus Hammer",
        "that condition becoming true will not cause that creature to gain flying"
    );
    cr!("613.7", "613.7a");
    let out = run(
        vec![
            perm("bear", 1, grizzly_bears()),
            perm("hammer", 5, colossus_hammer()).attached_to("bear"),
        ],
        vec![eff(
            "wings",
            9,
            &["bear"],
            vec![Modification::add_keywords(&["Flying"])],
        )],
    );
    assert!(out.o("bear").has_ability("Flying"));
    assert_eq!(out.o("bear").pt(), Some((12, 12)));
    let attacker = Characteristics::creature("Sky Raider", "{1}{U}", &["Bird"], 1, 1).with_ability(
        Ability::static_(
            "This creature has flying as long as it's attacking.",
            EffectSpec::new(
                Affects::Source,
                vec![Modification::add_keywords(&["Flying"])],
            )
            .when(Condition::Const(true)),
        ),
    );
    let out = run(
        vec![
            perm("raider", 1, attacker),
            perm("hammer", 5, colossus_hammer()).attached_to("raider"),
        ],
        vec![],
    );
    assert!(!out.o("raider").has_ability("Flying"));
}

// ----- Tarmogoyf -----

#[test]
fn tarmogoyf_counts_in_every_zone() {
    ruling!("Tarmogoyf", "The ability that defines Tarmogoyf's power and toughness works in all zones, not just the battlefield. If Tarmogoyf is in your graveyard, it will count itself");
    ruling!(
        "Tarmogoyf",
        "If the only card in all graveyards is a single artifact creature, Tarmogoyf will be 2/3"
    );
    cr!("604.3", "208.2a", "613.4a");
    let out = run(vec![card_in("goyf", Zone::Graveyard, tarmogoyf())], vec![]);
    assert_eq!(out.o("goyf").pt(), Some((1, 2)));
    let out = run(
        vec![
            perm("goyf", 1, tarmogoyf()),
            card_in("jugg", Zone::Graveyard, juggernaut()),
        ],
        vec![],
    );
    assert_eq!(out.o("goyf").pt(), Some((2, 3)));
}

/// Found by the differential harness (nversion-layers-2): a P/T copy exception gave power
/// and toughness to the copiable values of a copy that isn't a creature, so an effect that
/// later made it a creature without setting them (crewing) left it 7/7.
#[test]
fn a_pt_copy_exception_gives_nothing_to_a_noncreature_copy() {
    ruling!(
        "Mindlink Mech",
        "This is because a copy effect can't set the power and toughness of a permanent if being a creature isn't part of that permanent's copiable characteristics."
    );
    ruling!(
        "Quicksilver Gargantuan",
        "it will not have the characteristics of power or toughness at all, so it won't be 7/7"
    );
    cr!("707.9b", "208.3", "208.5");
    let out = run(
        vec![
            perm("vault", 1, mutavault()),
            perm("qg", 10, quicksilver_gargantuan()),
        ],
        vec![
            mutavault_effect("animate", 5, "vault"),
            copy_eff("qg-copy", 10, "qg", "vault", quicksilver_exceptions()),
            eff(
                "crewed",
                12,
                &["qg"],
                vec![Modification::add_types(&[Artifact, Creature], &[])],
            ),
        ],
    );
    let qg = out.o("qg");
    assert_eq!((qg.copiable.power, qg.copiable.toughness), (None, None));
    assert_eq!(qg.pt(), Some((0, 0)));
}

/// Found by the differential harness (nversion-layers-2): an "in addition" subtype exception
/// gave a creature type to a copy that isn't a creature (CR 205.3d).
#[test]
fn a_subtype_copy_exception_gives_nothing_to_a_copy_without_the_card_type() {
    ruling!(
        "Glasspool Mimic // Glasspool Shore",
        "If Glasspool Mimic isn't a creature, most likely because it copied a creature that was only temporarily a creature, it won't be a Shapeshifter Rogue, even if it becomes a creature later."
    );
    cr!("205.3d", "707.9b");
    let mimic = Characteristics::creature(
        "Glasspool Mimic",
        "{2}{U}",
        &["Shapeshifter", "Rogue"],
        0,
        0,
    );
    let except = CopyExceptions {
        add_types: Some(TypeAdd {
            subtypes: vec![SubtypeRef::lit("Shapeshifter"), SubtypeRef::lit("Rogue")],
            ..Default::default()
        }),
        ..Default::default()
    };
    let out = run(
        vec![perm("vault", 1, mutavault()), perm("mimic", 10, mimic)],
        vec![
            mutavault_effect("animate", 5, "vault"),
            copy_eff("mimic-copy", 10, "mimic", "vault", except),
            mutavault_effect("animate-mimic", 12, "mimic"),
        ],
    );
    let m = out.o("mimic");
    assert!(m.is(Creature));
    assert!(
        !m.subtypes
            .iter()
            .any(|s| s == "Shapeshifter" || s == "Rogue"),
        "{:?}",
        m.subtypes
    );
    assert!(m.copiable.subtypes.is_empty());
}
