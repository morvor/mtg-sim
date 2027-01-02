//! (c) Hand-built stress boards: the boards of the reference's own tests
//! (`crates/mtg-layers-ref/tests`), recreated in the engine with real cards.

use super::{Opts, Tally};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;

type Build = fn(&mut TestGame);

fn choose_type(t: &mut TestGame, id: ObjectId, ty: &str) {
    t.g.objects[id.0 as usize].choices.creature_type = Some(ty.into());
    t.g.dirty = true;
}

/// A Saproling token (Life and Limb's subtype).
fn saproling(t: &mut TestGame, p: PlayerId) -> ObjectId {
    let def = mtg_engine::card::CardDb::global()
        .token("Saproling")
        .expect("Saproling token");
    let id = t.place_def(p, def, mtg_engine::object::Zone::Battlefield);
    t.g.objects[id.0 as usize].kind = mtg_engine::object::ObjKind::Token;
    id
}

/// Bludgeon Brawl with only the part "is an Equipment": the equip ability it also grants has
/// a number computed for each artifact, which isn't exported.
fn brawl_types(t: &mut TestGame, p: PlayerId) -> ObjectId {
    use mtg_engine::ability::*;
    let mut def = (*mtg_engine::card::card("Bludgeon Brawl")).clone();
    for a in &mut def.faces[0].chars.abilities {
        let mut kind = a.kind.clone();
        if let AbilityKind::Static(StaticAbility {
            effect: StaticEffect::Continuous { mods, .. },
            ..
        }) = &mut kind
        {
            mods.retain(|m| matches!(m, Modification::SetSubtypes(_)));
        }
        *a = AbilityDef::new(kind, &a.text);
    }
    t.custom(p, def, mtg_engine::object::Zone::Battlefield)
}

fn choose_color(t: &mut TestGame, id: ObjectId, c: Color) {
    t.g.objects[id.0 as usize].choices.color = Some(c);
    t.g.dirty = true;
}

fn attach(t: &mut TestGame, aura: ObjectId, to: ObjectId) {
    t.g.attach(aura, Entity::Object(to));
    t.g.dirty = true;
}

/// Crews `vehicle` with a new Hill Giant of player `p`'s.
fn crew(t: &mut TestGame, p: PlayerId, vehicle: ObjectId) {
    let giant = t.battlefield(p, "Hill Giant");
    t.answer_choose(p, &[Entity::Object(giant)]);
    let abilities = t.obj_now(vehicle).chars.abilities.clone();
    let crew = abilities
        .iter()
        .filter(|a| matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_)))
        .position(|a| a.text.starts_with("Crew"))
        .expect("a crew ability");
    t.activate(p, vehicle, crew, &[]).expect("crewed");
    t.resolve_all();
}

/// Casts `card` from hand (with enough lands), targeting `targets`, and resolves it.
fn cast_at(t: &mut TestGame, p: PlayerId, name: &str, land: &str, n: usize, targets: &[ObjectId]) {
    t.lands(p, land, n);
    let c = t.hand(p, name);
    let mut b = t.cast(p, c);
    for x in targets {
        b = b.target(*x);
    }
    b.go();
    t.resolve_all();
}

/// P0's Mirage Mirror becomes a copy of `what` until end of turn.
fn mirror_becomes(t: &mut TestGame, mirror: ObjectId, what: ObjectId) {
    t.lands(P0, "Wastes", 2);
    t.activate(P0, mirror, 0, &[Entity::Object(what)])
        .expect("Mirage Mirror's ability");
    t.resolve_all();
    assert!(t.obj_now(mirror).copiable_changes.is_some());
}

/// The boards: (label, builder).
pub fn boards() -> Vec<(&'static str, Build)> {
    vec![
        ("Opalescence then Humility", |t| {
            t.battlefield(P0, "Opalescence");
            t.battlefield(P0, "Humility");
            t.battlefield(P1, "Grizzly Bears");
        }),
        ("Humility then Opalescence", |t| {
            t.battlefield(P0, "Humility");
            t.battlefield(P0, "Opalescence");
            t.battlefield(P1, "Grizzly Bears");
        }),
        ("Opalescence twice and Humility", |t| {
            t.battlefield(P0, "Opalescence");
            t.battlefield(P0, "Humility");
            t.battlefield(P1, "Opalescence");
        }),
        ("Blood Moon then Urborg", |t| {
            t.battlefield(P0, "Blood Moon");
            t.battlefield(P0, "Urborg, Tomb of Yawgmoth");
            t.battlefield(P1, "Forest");
        }),
        ("Urborg then Blood Moon", |t| {
            t.battlefield(P0, "Urborg, Tomb of Yawgmoth");
            t.battlefield(P0, "Blood Moon");
            t.battlefield(P1, "Forest");
        }),
        ("Magus of the Moon and Humility", |t| {
            t.battlefield(P0, "Magus of the Moon");
            t.battlefield(P0, "Humility");
            t.battlefield(P1, "Gavony Township");
        }),
        ("Mycosynth Lattice and March of the Machines", |t| {
            t.battlefield(P0, "March of the Machines");
            t.battlefield(P0, "Mycosynth Lattice");
            t.battlefield(P1, "Forest");
            t.battlefield(P1, "Glorious Anthem");
        }),
        ("Life and Limb and Blood Moon", |t| {
            t.battlefield(P0, "Life and Limb");
            t.battlefield(P0, "Blood Moon");
            t.battlefield(P1, "Dryad Arbor");
            t.battlefield(P1, "Forest");
            t.battlefield(P1, "Gavony Township");
        }),
        ("Blood Moon and Life and Limb", |t| {
            t.battlefield(P0, "Blood Moon");
            t.battlefield(P0, "Life and Limb");
            t.battlefield(P1, "Dryad Arbor");
            t.battlefield(P1, "Gavony Township");
        }),
        ("Conspiracy and March of the Machines", |t| {
            let c = t.battlefield(P0, "Conspiracy");
            choose_type(t, c, "Elf");
            t.battlefield(P0, "March of the Machines");
            t.battlefield(P0, "Ornithopter");
            t.battlefield(P1, "Grizzly Bears");
            t.hand(P0, "Llanowar Elves");
        }),
        ("Humility and Glorious Anthem", |t| {
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P0, "Humility");
            t.battlefield(P0, "Grizzly Bears");
        }),
        ("Humility and a lord", |t| {
            t.battlefield(P0, "Humility");
            t.battlefield(P0, "Goblin King");
            t.battlefield(P0, "Goblin Piker");
        }),
        ("Painter's Servant", |t| {
            let s = t.battlefield(P0, "Painter's Servant");
            choose_color(t, s, Color::Blue);
            t.battlefield(P1, "Grizzly Bears");
            t.hand(P1, "Lightning Bolt");
            t.graveyard(P0, "Forest");
        }),
        ("Darksteel Mutation", |t| {
            let b = t.battlefield(P1, "Serra Angel");
            let m = t.battlefield(P0, "Darksteel Mutation");
            attach(t, m, b);
        }),
        ("Ensoul Artifact", |t| {
            let a = t.battlefield(P0, "Ornithopter");
            let m = t.battlefield(P0, "Ensoul Artifact");
            attach(t, m, a);
            t.battlefield(P0, "Glorious Anthem");
        }),
        ("Lignify on Dauntless Dourbark", |t| {
            let b = t.battlefield(P0, "Dauntless Dourbark");
            t.battlefield(P0, "Forest");
            let m = t.battlefield(P1, "Lignify");
            attach(t, m, b);
        }),
        ("Volrath's Shapeshifter", |t| {
            t.battlefield(P0, "Volrath's Shapeshifter");
            t.graveyard(P0, "Serra Angel");
        }),
        ("Volrath's Shapeshifter on Dryad Arbor", |t| {
            t.battlefield(P0, "Volrath's Shapeshifter");
            t.graveyard(P0, "Dryad Arbor");
        }),
        // (The one in the graveyard says that it has its own text.)
        ("Volrath's Shapeshifter on another one", |t| {
            t.battlefield(P0, "Volrath's Shapeshifter");
            t.graveyard(P0, "Volrath's Shapeshifter");
        }),
        // "As long as this creature is untapped, it gets +0/+2": about the Shapeshifter
        // that has the card's text (CR 612.6), not about the card in the graveyard.
        ("Volrath's Shapeshifter on Castle Raptors", |t| {
            t.battlefield(P0, "Volrath's Shapeshifter");
            t.graveyard(P0, "Castle Raptors");
        }),
        ("a tapped Volrath's Shapeshifter on Castle Raptors", |t| {
            let s = t.battlefield(P0, "Volrath's Shapeshifter");
            t.g.objects[s.0 as usize].tapped = true;
            t.graveyard(P0, "Castle Raptors");
        }),
        (
            "two Volrath's Shapeshifters, one tapped, on Castle Raptors",
            |t| {
                t.battlefield(P0, "Volrath's Shapeshifter");
                let s = t.battlefield(P0, "Volrath's Shapeshifter");
                t.g.objects[s.0 as usize].tapped = true;
                t.graveyard(P0, "Castle Raptors");
            },
        ),
        // "This creature gets +1/+1 for each oil counter on it."
        (
            "Volrath's Shapeshifter with oil counters on Trawler Drake",
            |t| {
                let s = t.battlefield(P0, "Volrath's Shapeshifter");
                t.g.add_counters(Entity::Object(s), "oil", 2, None);
                t.graveyard(P0, "Trawler Drake");
            },
        ),
        // "This creature gets +2/+2 for each Aura attached to it."
        (
            "an enchanted Volrath's Shapeshifter on Graceblade Artisan",
            |t| {
                let s = t.battlefield(P0, "Volrath's Shapeshifter");
                let a = t.battlefield(P0, "Holy Strength");
                attach(t, a, s);
                t.graveyard(P0, "Graceblade Artisan");
            },
        ),
        // A characteristic-defining ability functions in the graveyard too (CR 604.3).
        ("Volrath's Shapeshifter on Nightmare", |t| {
            t.lands(P0, "Swamp", 3);
            t.battlefield(P0, "Volrath's Shapeshifter");
            t.graveyard(P0, "Nightmare");
        }),
        (
            "Angry Mob and Gaea's Liege under an older Godhead of Awe",
            |t| {
                t.lands(P1, "Swamp", 2);
                t.lands(P0, "Forest", 3);
                t.battlefield(P1, "Godhead of Awe");
                t.battlefield(P0, "Angry Mob");
                t.battlefield(P0, "Gaea's Liege");
                t.graveyard(P0, "Angry Mob");
                t.hand(P0, "Gaea's Liege");
                t.graveyard(P1, "Angry Mob");
            },
        ),
        ("Bludgeon Brawl and other artifact types", |t| {
            t.battlefield(P0, "Buried Treasure");
            t.battlefield(P0, "The Underworld Cookbook");
            t.battlefield(P0, "Smuggler's Copter");
            t.battlefield(P0, "Darksteel Garrison");
            t.battlefield(P0, "Great Furnace");
            brawl_types(t, P1);
        }),
        ("Bludgeon Brawl under Mycosynth Lattice", |t| {
            t.battlefield(P0, "Forest");
            t.battlefield(P0, "Bitterblossom");
            brawl_types(t, P1);
            t.battlefield(P1, "Mycosynth Lattice");
        }),
        ("Bludgeon Brawl and Dan Lewis", |t| {
            t.battlefield(P0, "Buried Treasure");
            brawl_types(t, P0);
            t.battlefield(P0, "Dan Lewis");
        }),
        ("Bludgeon Brawl and Gemcutter Buccaneer", |t| {
            t.battlefield(P0, "Buried Treasure");
            t.battlefield(P0, "Gemcutter Buccaneer");
            brawl_types(t, P0);
        }),
        ("Tarmogoyf", |t| {
            t.battlefield(P0, "Tarmogoyf");
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P1, "Dryad Arbor");
            t.graveyard(P1, "Ornithopter");
        }),
        ("Maskwood Nexus", |t| {
            t.battlefield(P0, "Maskwood Nexus");
            t.battlefield(P0, "Grizzly Bears");
            t.hand(P0, "Llanowar Elves");
            t.graveyard(P0, "Ornithopter");
            t.battlefield(P1, "Grizzly Bears");
        }),
        ("Dryad Arbor and Humility", |t| {
            t.battlefield(P0, "Dryad Arbor");
            t.battlefield(P0, "Humility");
        }),
        ("Song of the Dryads on a creature", |t| {
            let b = t.battlefield(P1, "Serra Angel");
            let s = t.battlefield(P0, "Song of the Dryads");
            attach(t, s, b);
        }),
        ("Starfield of Nyx and Song of the Dryads", |t| {
            t.battlefield(P0, "Starfield of Nyx");
            let s = t.battlefield(P0, "Song of the Dryads");
            let st = t.named_on_battlefield("Starfield of Nyx")[0];
            attach(t, s, st);
            t.battlefield(P0, "Glorious Anthem");
            t.battlefield(P0, "Underworld Dreams");
        }),
        ("Colossus Hammer", |t| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let h = t.battlefield(P0, "Colossus Hammer");
            attach(t, h, b);
        }),
        ("Turn to Frog", |t| {
            let b = t.battlefield(P1, "Serra Angel");
            cast_at(t, P0, "Turn to Frog", "Island", 2, &[b]);
        }),
        ("Turn to Frog on a God", |t| {
            // Devotion to white 5: Heliod is a creature.
            let b = t.battlefield(P1, "Heliod, God of the Sun");
            t.battlefield(P1, "Glorious Anthem");
            t.battlefield(P1, "Glorious Anthem");
            cast_at(t, P0, "Turn to Frog", "Island", 2, &[b]);
        }),
        ("Mirrorweave", |t| {
            let b = t.battlefield(P1, "Serra Angel");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Goblin King");
            cast_at(t, P0, "Mirrorweave", "Plains", 6, &[b]);
        }),
        ("Sleight of Mind on Painter's Servant", |t| {
            let s = t.battlefield(P0, "Painter's Servant");
            choose_color(t, s, Color::Blue);
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P0, "Circle of Protection: Red");
            let c = t.named_on_battlefield("Circle of Protection: Red")[0];
            t.answer_choose(P0, &[]);
            cast_at(t, P0, "Sleight of Mind", "Island", 1, &[c]);
        }),
        ("Artificial Evolution on a lord", |t| {
            let k = t.battlefield(P0, "Goblin King");
            t.battlefield(P0, "Goblin Piker");
            t.battlefield(P0, "Llanowar Elves");
            cast_at(t, P0, "Artificial Evolution", "Island", 1, &[k]);
        }),
        ("Giant Growth then Humility", |t| {
            let b = t.battlefield(P0, "Grizzly Bears");
            cast_at(t, P0, "Giant Growth", "Forest", 1, &[b]);
            t.battlefield(P1, "Humility");
        }),
        ("Twisted Image under Humility", |t| {
            t.battlefield(P1, "Humility");
            let b = t.battlefield(P0, "Wall of Omens");
            cast_at(t, P0, "Twisted Image", "Island", 1, &[b]);
        }),
        ("Clone of a lord", |t| {
            t.battlefield(P1, "Goblin King");
            t.battlefield(P0, "Goblin Piker");
            t.lands(P0, "Island", 4);
            let c = t.hand(P0, "Clone");
            let k = t.named_on_battlefield("Goblin King")[0];
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(k)]);
            t.cast(P0, c).go();
            t.resolve_all();
        }),
        ("Quicksilver Gargantuan", |t| {
            let a = t.battlefield(P1, "Serra Angel");
            t.lands(P0, "Island", 7);
            let c = t.hand(P0, "Quicksilver Gargantuan");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[Entity::Object(a)]);
            t.cast(P0, c).go();
            t.resolve_all();
        }),
        ("Control Magic", |t| {
            let b = t.battlefield(P1, "Goblin King");
            t.battlefield(P1, "Goblin Piker");
            t.battlefield(P0, "Goblin Piker");
            cast_at(t, P0, "Control Magic", "Island", 4, &[b]);
        }),
        ("Leyline of Sanctity animated", |t| {
            t.battlefield(P0, "Leyline of Sanctity");
            t.battlefield(P0, "Opalescence");
            t.battlefield(P1, "Humility");
        }),
        ("Arcane Adaptation", |t| {
            let a = t.battlefield(P0, "Arcane Adaptation");
            choose_type(t, a, "Goblin");
            t.battlefield(P0, "Grizzly Bears");
            t.hand(P0, "Serra Angel");
            t.battlefield(P0, "Goblin King");
        }),
        ("Changeling under Humility", |t| {
            t.battlefield(P0, "Humility");
            t.battlefield(P0, "Changeling Outcast");
            t.battlefield(P0, "Goblin King");
        }),
        ("Devoid and Painter's Servant", |t| {
            let s = t.battlefield(P0, "Painter's Servant");
            choose_color(t, s, Color::Red);
            t.battlefield(P0, "Eldrazi Devastator");
            t.battlefield(P0, "Forest");
        }),
        (
            "a face-down creature under Glorious Anthem and a color effect",
            |t| {
                t.battlefield(P0, "Glorious Anthem");
                t.lands(P0, "Swamp", 3);
                let d = t.hand(P0, "Grinning Demon");
                t.cast(P0, d)
                    .method(mtg_engine::object::CastMethod::FaceDown(
                        mtg_engine::keywords::KeywordKind::Morph,
                    ))
                    .go();
                t.resolve_all();
                t.battlefield(P1, "Painter's Servant");
            },
        ),
        ("Rune of Flight on a creature and on an Equipment", |t| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let r = t.battlefield(P0, "Rune of Flight");
            attach(t, r, b);
            let h = t.battlefield(P0, "Colossus Hammer");
            let b2 = t.battlefield(P0, "Hill Giant");
            attach(t, h, b2);
            let r2 = t.battlefield(P0, "Rune of Flight");
            attach(t, r2, h);
        }),
        // The reference README's debatable readings (nversion-layers-2 report).
        (
            "reading 5b: a dependency loop waits for an effect outside it",
            |t| {
                t.battlefield(P0, "Life and Limb");
                t.battlefield(P0, "Blood Moon");
                t.battlefield(P0, "Prismatic Omen");
                t.battlefield(P0, "Tropical Island");
                t.battlefield(P0, "Gavony Township");
                saproling(t, P1);
            },
        ),
        (
            "reading 5a: a dependent effect waits, not jumping ahead",
            |t| {
                let arbor = t.battlefield(P0, "Dryad Arbor");
                t.battlefield(P0, "Prismatic Omen");
                let l = t.battlefield(P1, "Lignify");
                attach(t, l, arbor);
                t.battlefield(P0, "Plains");
                t.battlefield(P0, "Life and Limb");
            },
        ),
        ("reading 11: a removed creature type and Opalescence", |t| {
            t.battlefield(P0, "Heliod, God of the Sun");
            t.battlefield(P0, "Opalescence");
        }),
        (
            "reading 11: every creature type given to a noncreature",
            |t| {
                // The Axe was attached while Heliod's devotion made it a creature (the Axe's
                // timestamp is earlier than Opalescence's); Opalescence keeps it a creature.
                let h = t.battlefield(P0, "Heliod, God of the Sun");
                let a = t.battlefield(P0, "Amorphous Axe");
                t.g.objects[a.0 as usize].attached_to = Some(Entity::Object(h));
                t.battlefield(P0, "Opalescence");
            },
        ),
        (
            "reading 11: a creature land made an Angel, animated again",
            |t| {
                // Archangel Elspeth's "It becomes an Angel in addition to its other types" has
                // no duration; the second animation is later, and "becomes a 3/3 green Ape
                // creature .... It's still a land." keeps the type (Mishra's Factory's "artifact
                // creature" would replace it, CR 205.1b).
                let village = t.battlefield(P0, "Treetop Village");
                let elspeth = t.battlefield(P0, "Archangel Elspeth");
                t.lands(P0, "Forest", 2);
                t.set_step(P0, Step::PrecombatMain);
                t.activate(P0, village, 1, &[]).expect("animated");
                t.resolve_all();
                t.activate(P0, elspeth, 1, &[Entity::Object(village)])
                    .expect("Elspeth's second ability");
                t.resolve_all();
                t.advance_to(P1, Step::PrecombatMain);
                t.lands(P0, "Forest", 2);
                t.activate(P0, village, 1, &[]).expect("animated again");
                t.resolve_all();
            },
        ),
        (
            "a Vehicle returned as a noncreature, never a Zombie, crewed again",
            |t| {
                t.battlefield(P0, "Grave Betrayal");
                let copter = t.battlefield(P1, "Smuggler's Copter");
                crew(t, P1, copter);
                t.g.destroy(copter, None);
                t.resolve_all();
                t.advance_to(P0, Step::End);
                t.resolve_all();
                let copter = t.g.current(copter);
                crew(t, P0, copter);
            },
        ),
        (
            "a planeswalker returned, never a Zombie, made a creature",
            |t| {
                let grist = t.graveyard(P0, "Grist, the Hunger Tide");
                cast_at(t, P0, "Rise from the Grave", "Swamp", 5, &[grist]);
                let grist = t.g.current(grist);
                let luxior = t.battlefield(P0, "Luxior, Giada's Gift");
                t.lands(P0, "Swamp", 1);
                let equip_planeswalker = 0;
                t.activate(P0, luxior, equip_planeswalker, &[Entity::Object(grist)])
                    .expect("equipped");
                t.resolve_all();
            },
        ),
        (
            "reading 11: a God returned as a Zombie, animated by Opalescence",
            |t| {
                // Heliod is a creature as he enters, and a Zombie; Opalescence, later, makes him
                // a creature again once his controller's devotion is too low.
                let knights: Vec<_> = (0..4)
                    .map(|_| t.battlefield(P0, "Benalish Knight"))
                    .collect();
                let god = t.graveyard(P0, "Heliod, God of the Sun");
                cast_at(t, P0, "Rise from the Grave", "Swamp", 5, &[god]);
                for k in knights {
                    t.g.destroy(k, None);
                }
                t.settle();
                t.battlefield(P0, "Opalescence");
            },
        ),
        (
            "reading 11: a land that has changeling as a copy, animated",
            |t| {
                // Dominion Infiltration's token ("a copy of that creature, except it has
                // changeling") of an animated Treetop Village is a land that "{1}{G}: This land
                // becomes a 3/3 green Ape creature ..." makes a creature later.
                let village = t.battlefield(P1, "Treetop Village");
                t.lands(P1, "Forest", 2);
                t.activate(P1, village, 1, &[]).expect("animated");
                t.resolve_all();
                t.lands(P0, "Mountain", 4);
                let s = t.hand(P0, "Dominion Infiltration");
                t.cast(P0, s).x(1).target(village).go();
                t.resolve_all();
                let copy = t.g.permanents().find(|o| o.is_token()).map(|o| o.id);
                t.lands(P0, "Forest", 2);
                t.activate(P0, copy.expect("the token"), 1, &[])
                    .expect("animated");
                t.resolve_all();
            },
        ),
        ("Glorious Anthem and counters", |t| {
            let b = t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Glorious Anthem");
            t.g.objects[b.0 as usize].counters.insert("+1/+1".into(), 2);
            t.g.dirty = true;
        }),
        // nversion-layers-3: a copy exception giving new creature types doesn't copy
        // changeling (CR 707.9d), whose keyword the export marks as the characteristic-
        // defining ability it is.
        ("Hashaton's token copy of Changeling Outcast", |t| {
            t.lands(P0, "Island", 3);
            t.battlefield(P0, "Hashaton, Scarab's Fist");
            let outcast = t.hand(P0, "Changeling Outcast");
            t.answer_yes(P0, true);
            t.g.discard(P0, outcast, None);
            t.resolve_all();
        }),
        // nversion-layers-3 review: a double-faced token copy's exceptions (CR 707.8a),
        // exported as a copy effect of the token's own values, override the copied card's
        // characteristic-defining P/T ability (CR 707.9d; Soul Separator's ruling of
        // 2025-01-24 names Sage of Ancient Lore).
        (
            "Soul Separator's Spirit copy of Sage of Ancient Lore",
            |t| {
                let sep = t.battlefield(P0, "Soul Separator");
                let sage = t.graveyard(P0, "Sage of Ancient Lore // Werewolf of Ancient Hunger");
                for _ in 0..3 {
                    t.hand(P0, "Island");
                }
                t.lands(P0, "Island", 5);
                t.activate(P0, sep, 0, &[Entity::Object(sage)])
                    .expect("Soul Separator's ability");
                t.resolve_all();
            },
        ),
        // nversion-layers-3 review: a static copy effect's copied abilities are the copy's own
        // (CR 707.2c, 613.2a): Metamorphic Alteration on a tapped Giant Tortoise, copying it
        // (seed 9017 of the random games: the export made the copied "+0/+3 as long as it's
        // untapped" about the untapped Aura).
        (
            "Metamorphic Alteration copying the tapped creature it enchants",
            |t| {
                let tortoise = t.battlefield(P0, "Giant Tortoise");
                t.answer_choose(P0, &[Entity::Object(tortoise)]);
                cast_at(t, P0, "Metamorphic Alteration", "Island", 2, &[tortoise]);
                let tortoise = t.g.current(tortoise);
                t.g.objects[tortoise.0 as usize].tapped = true;
                t.g.dirty = true;
            },
        ),
        // nversion-layers-3 review: Sword of the Squeak's "for each creature you control with
        // base power or toughness 1" (CR 208.4b): a Giant Growth doesn't change a base power.
        ("Sword of the Squeak and base power or toughness 1", |t| {
            let bear = t.battlefield(P0, "Grizzly Bears");
            let sword = t.battlefield(P0, "Sword of the Squeak");
            attach(t, sword, bear);
            let goblin = t.battlefield(P0, "Raging Goblin");
            t.battlefield(P0, "Memnite");
            t.battlefield(P0, "Hill Giant");
            cast_at(t, P0, "Giant Growth", "Forest", 1, &[goblin]);
        }),
        // nversion-layers-3: Necrotic Ooze with activated abilities in graveyards (CR 113.10)
        // and Mirror Box's "same name as that creature" (CR 201.2a).
        ("Necrotic Ooze and Mirror Box", |t| {
            t.battlefield(P0, "Necrotic Ooze");
            t.graveyard(P0, "Cudgel Troll");
            t.graveyard(P1, "Wall of Omens");
            t.battlefield(P0, "Mirror Box");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P0, "Grizzly Bears");
        }),
        // diff-triage-2: creature types the CR of 2026-11-06 added to 205.3m, which the
        // reference's list lacked (the first nightly run's seeds 1000482 and 1000212).
        (
            "Mistform Dreamer made an Android, then an Ocampa (205.1a)",
            |t| {
                let m = t.battlefield(P0, "Mistform Dreamer");
                t.lands(P0, "Island", 2);
                for ty in ["Android", "Ocampa"] {
                    let i = subtype_lists().creature.iter().position(|s| s == ty);
                    let i = i.expect("a creature type");
                    t.answer(
                        P0,
                        DecisionKind::Option,
                        mtg_engine::decision::Answer::Index(i),
                    );
                    t.activate(P0, m, 0, &[])
                        .expect("Mistform Dreamer's ability");
                    t.resolve();
                }
            },
        ),
        // engine-fixes-dec25-1: a token copy of a double-faced artifact that's a creature only by
        // Ensoul Artifact, "except it's 1/1", has no power and toughness to copy (208.3; the
        // nightly run's seed 4000861, with Toralf's Hammer and Echoing Assault).
        ("Endless Evil on an animated Treasure Map", |t| {
            let map = t.battlefield(P0, "Treasure Map // Treasure Cove");
            let ensoul = t.battlefield(P0, "Ensoul Artifact");
            attach(t, ensoul, map);
            let evil = t.battlefield(P0, "Endless Evil");
            attach(t, evil, map);
            t.set_step(P0, Step::Untap);
            t.advance_to(P0, Step::Upkeep);
            t.resolve_all();
            assert_eq!(t.named_on_battlefield("Treasure Map").len(), 2);
        }),
        // Its review: a 1/1 red Balloon copy of a token copy that's a 4/4 Construct in addition to
        // its other types, both of a double-faced artifact (707.3, 707.8a). Both tokens are
        // sacrificed at the next end step, so all of it happens in one turn.
        ("The Jolly Balloon Man on Mishra's Warform", |t| {
            let map = t.battlefield(P0, "Treasure Map // Treasure Cove");
            t.battlefield(P0, "Mishra, Eminent One");
            let balloon_man = t.battlefield(P0, "The Jolly Balloon Man");
            t.answer_targets(P0, &[Entity::Object(map)]);
            t.set_step(P0, Step::PrecombatMain);
            t.advance_to(P0, Step::BeginningOfCombat);
            t.resolve_all();
            let warform = t.named_on_battlefield("Mishra's Warform")[0];
            t.advance_to(P0, Step::PostcombatMain);
            t.lands(P0, "Wastes", 1);
            t.activate(P0, balloon_man, 0, &[Entity::Object(warform)])
                .expect("The Jolly Balloon Man's ability");
            t.resolve_all();
            assert_eq!(t.named_on_battlefield("Mishra's Warform").len(), 2);
        }),
        // rulesguru-rg08: "lands with the chosen name", with two names chosen (607.2d).
        ("Petrified Hamlet and the names Yarok had it choose", |t| {
            t.battlefield(P0, "Yarok, the Desecrated");
            for name in ["Tropical Island", "Mutavault"] {
                t.answer(
                    P0,
                    DecisionKind::Name,
                    mtg_engine::decision::Answer::Text(name.into()),
                );
                t.battlefield(P1, name);
            }
            t.battlefield(P1, "Tundra");
            t.enter(P0, "Petrified Hamlet");
            t.resolve_all();
        }),
        (
            "Etchings of the Chosen for El-Aurians and a changeling (702.73a)",
            |t| {
                t.battlefield(P0, "Woodland Changeling");
                t.battlefield(P0, "Grizzly Bears");
                let e = t.battlefield(P0, "Etchings of the Chosen");
                choose_type(t, e, "El-Aurian");
            },
        ),
        // deep-review-jan1-a: the static abilities a permanent has because of a copy effect are as
        // new as that effect (CR 613.7a; `copied-static-ability-timestamped-from-the-copy-effect`).
        // An effect of a permanent that entered in between would be the later one otherwise:
        // flying (613.9's example), base power and toughness, land types.
        (
            "Mirage Mirror becomes Levitation after Gravity Sphere",
            |t| {
                let mirror = t.battlefield(P0, "Mirage Mirror");
                t.battlefield(P0, "Grizzly Bears");
                t.battlefield(P1, "Hill Giant");
                let levitation = t.battlefield(P1, "Levitation");
                t.battlefield(P1, "Gravity Sphere");
                mirror_becomes(t, mirror, levitation);
            },
        ),
        ("Mirage Mirror becomes Kudo after Godhead of Awe", |t| {
            let mirror = t.battlefield(P0, "Mirage Mirror");
            t.battlefield(P0, "Serra Angel");
            let kudo = t.battlefield(P1, "Kudo, King Among Bears");
            t.battlefield(P1, "Godhead of Awe");
            mirror_becomes(t, mirror, kudo);
        }),
        (
            "Mirage Mirror becomes Blood Moon after Prismatic Omen",
            |t| {
                let mirror = t.battlefield(P0, "Mirage Mirror");
                t.battlefield(P0, "Ancient Tomb");
                let moon = t.battlefield(P1, "Blood Moon");
                t.battlefield(P0, "Prismatic Omen");
                mirror_becomes(t, mirror, moon);
            },
        ),
        // Rune of Flight's "Equipped creature has flying." and the Hammer's "loses flying" keep
        // their order as both get the new timestamp of the Mirror, attached last.
        (
            "Rune of Flight on a Mirror that becomes Colossus Hammer",
            |t| {
                let mirror = t.battlefield(P0, "Mirage Mirror");
                let bears = t.battlefield(P0, "Grizzly Bears");
                let hammer = t.battlefield(P1, "Colossus Hammer");
                let rune = t.battlefield(P0, "Rune of Flight");
                attach(t, rune, mirror);
                mirror_becomes(t, mirror, hammer);
                attach(t, mirror, bears);
            },
        ),
        (
            "Mirage Mirror becomes Colossus Hammer, then Rune of Flight",
            |t| {
                let mirror = t.battlefield(P0, "Mirage Mirror");
                let bears = t.battlefield(P0, "Grizzly Bears");
                let hammer = t.battlefield(P1, "Colossus Hammer");
                mirror_becomes(t, mirror, hammer);
                let rune = t.battlefield(P0, "Rune of Flight");
                attach(t, rune, mirror);
                attach(t, mirror, bears);
            },
        ),
        // A static ability's copy effect has the Aura's timestamp, a copied full-text ability
        // (612.6) the copy effect's.
        (
            "Metamorphic Alteration copying Godhead of Awe after Kudo",
            |t| {
                let godhead = t.battlefield(P1, "Godhead of Awe");
                let bears = t.battlefield(P0, "Grizzly Bears");
                t.battlefield(P0, "Serra Angel");
                t.battlefield(P1, "Kudo, King Among Bears");
                t.answer_choose(P0, &[Entity::Object(godhead)]);
                cast_at(t, P0, "Metamorphic Alteration", "Island", 2, &[bears]);
            },
        ),
        (
            "Mirage Mirror becomes Volrath's Shapeshifter after Kudo",
            |t| {
                let mirror = t.battlefield(P0, "Mirage Mirror");
                t.battlefield(P0, "Serra Angel");
                let shapeshifter = t.battlefield(P1, "Volrath's Shapeshifter");
                t.battlefield(P1, "Kudo, King Among Bears");
                t.graveyard(P0, "Godhead of Awe");
                mirror_becomes(t, mirror, shapeshifter);
            },
        ),
    ]
}

fn one(label: &str, build: Build, t_out: &mut Tally, opts: &Opts) {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut t = TestGame::new(2);
        build(&mut t);
        if t.g.dirty {
            t.g.recompute();
        }
        mtg_engine::layers_export::export(&t.g)
    }));
    match r {
        Err(_) => t_out.error(&format!("board failed to build or export: {label}")),
        // Every stress board is exportable: one that isn't any more is a regression.
        Ok(Err(reason)) => t_out.error(&format!("not exported: {reason} ({label})")),
        Ok(Ok(x)) => t_out.record(label, &x.state, &x.observed, opts),
    }
}

pub fn run(opts: &Opts) -> Tally {
    let mut t = Tally::default();
    for (label, build) in boards() {
        one(label, build, &mut t, opts);
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every stress board is exported and the engine agrees with the reference on it, except
    /// where a registered reading explains the difference (the nversion-layers-2 report).
    /// Runs in a few seconds (card loading); the long runs are `mtg-tools layers-diff`.
    #[test]
    fn stress_boards_export() {
        let opts = Opts {
            show: 0,
            dump: None,
            quiet: true,
            dump_all: false,
            show_known: false,
        };
        let t = run(&opts);
        assert!(t.errors.is_empty(), "{:?}", t.errors);
        assert!(t.skipped.is_empty(), "{:?}", t.skipped);
        assert_eq!(t.compared, boards().len());
        assert_eq!(t.disagreed, 0, "{:?}", t.groups.keys().collect::<Vec<_>>());
        // The disagreements registered readings explain (the report's table).
        assert_eq!(
            t.readings.keys().map(String::as_str).collect::<Vec<_>>(),
            ["subtype-gained-only-if-it-corresponds-as-the-effect-begins"]
        );
    }
}
