//! Structure-coverage tests (item `verified-gap-1`, half B): families of removal,
//! counterspell, mass-removal, mass-tap and anthem spells whose structures differ only in
//! their filters, each structure alone keeping a round-trip card from being verified. Each
//! row names its card, a permanent (or spell) its filter accepts and one it rejects, and
//! checks what happens to each.

use super::vg1b_common::*;
use mtg_engine::card::card;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// What a targeted spell does to its target.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fate {
    /// Put into its owner's graveyard (destroyed, or dealt lethal damage).
    Graveyard,
    Exiled,
    Hand,
}

/// A spell with one target: a permanent of P1's its filter accepts and one it rejects.
struct Targeted {
    card: &'static str,
    legal: &'static str,
    illegal: Option<&'static str>,
    fate: Fate,
}

const fn tg(
    card: &'static str,
    legal: &'static str,
    illegal: Option<&'static str>,
    fate: Fate,
) -> Targeted {
    Targeted {
        card,
        legal,
        illegal,
        fate,
    }
}

/// Casts each row's spell at its legal target: the rejected permanent isn't offered, and
/// the target meets its fate while the other stays.
fn targeted(rs: &[Targeted]) {
    rows(
        rs,
        |r| r.card,
        |r| {
            supported(r.card);
            let mut t = TestGame::new(2);
            let legal = t.battlefield(P1, r.legal);
            let illegal = r.illegal.map(|n| t.battlefield(P1, n));
            let c = pay(&mut t, P0, r.card);
            t.cast(P0, c).target(legal).go();
            let ch = target_choices(&t, P0).pop().unwrap();
            assert!(ch.contains(&obj(legal)), "{} is a legal target", r.legal);
            if let Some(i) = illegal {
                assert!(!ch.contains(&obj(i)), "{} isn't", r.illegal.unwrap());
            }
            t.resolve_all();
            let z = match r.fate {
                Fate::Graveyard => Zone::Graveyard(P1),
                Fate::Exiled => Zone::Exile,
                Fate::Hand => Zone::Hand(P1),
            };
            assert_eq!(t.zone(legal), z);
            if let Some(i) = illegal {
                assert!(t.on_battlefield(i));
            }
        },
    );
}

#[test]
fn destroy_target_permanent_of_a_kind() {
    cr!("701.8a", "115.1", "608.2b");
    use Fate::Graveyard as G;
    targeted(&[
        tg("Make Your Move", "Craw Wurm", Some("Grizzly Bears"), G),
        tg("Molten Frame", "Ornithopter", Some("Sol Ring"), G),
        tg("Human Frailty", "Elite Vanguard", Some("Grizzly Bears"), G),
        tg("Desecration Plague", "Forest", Some("Grizzly Bears"), G),
        tg("Saltblast", "Grizzly Bears", Some("Savannah Lions"), G),
        tg("Fracture", "Ajani Goldmane", Some("Grizzly Bears"), G),
        tg("Crush", "Sol Ring", Some("Ornithopter"), G),
        tg("Repel Calamity", "Craw Wurm", Some("Grizzly Bears"), G),
        tg(
            "Hero's Demise",
            "Isamaru, Hound of Konda",
            Some("Grizzly Bears"),
            G,
        ),
        tg("Easy Prey", "Grizzly Bears", Some("Hill Giant"), G),
        tg("Bramblecrush", "Sol Ring", Some("Grizzly Bears"), G),
        tg("Clear a Path", "Wall of Stone", Some("Grizzly Bears"), G),
        tg("Dark Betrayal", "Walking Corpse", Some("Grizzly Bears"), G),
        tg("Wallop", "Wind Drake", Some("Serra Angel"), G),
        tg(
            "Victim of Night",
            "Grizzly Bears",
            Some("Walking Corpse"),
            G,
        ),
        tg("Rend Spirit", "Kami of the Hunt", Some("Grizzly Bears"), G),
        tg("Reach of Shadows", "Grizzly Bears", Some("Ornithopter"), G),
        tg("Defenestrate", "Grizzly Bears", Some("Serra Angel"), G),
        tg(
            "Shoot the Sheriff",
            "Grizzly Bears",
            Some("Nezumi Linkbreaker"),
            G,
        ),
        tg("Strangling Soot", "Grizzly Bears", Some("Craw Wurm"), G),
        tg("Atraxa's Fall", "Serra Angel", Some("Grizzly Bears"), G),
        tg(
            "Urgent Exorcism",
            "Glorious Anthem",
            Some("Grizzly Bears"),
            G,
        ),
        tg("Bedevil", "Ajani Goldmane", Some("Glorious Anthem"), G),
    ]);
}

#[test]
fn destroy_target_untapped_creature() {
    cr!("701.8a", "115.1");
    // Asphyxiate: "Destroy target untapped creature."
    supported("Asphyxiate");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Grizzly Bears");
    let tapped = t.battlefield(P1, "Hill Giant");
    t.g.tap(tapped);
    let c = pay(&mut t, P0, "Asphyxiate");
    t.cast(P0, c).target(a).go();
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(tapped)));
    t.resolve_all();
    assert!(!t.on_battlefield(a));
}

#[test]
fn statue_destroys_an_artifact_creature_or_enchantment() {
    cr!("701.8a", "709.3");
    // Status // Statue: Statue: "Destroy target artifact, creature, or enchantment."
    supported("Status // Statue");
    let mut t = TestGame::new(2);
    let anthem = t.battlefield(P1, "Glorious Anthem");
    let land = t.battlefield(P1, "Forest");
    t.lands(P0, "Swamp", 3);
    t.lands(P0, "Forest", 1);
    let c = t.hand(P0, "Status // Statue");
    t.cast(P0, c)
        .method(CastMethod::Half(1))
        .target(anthem)
        .go();
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(land)));
    t.resolve_all();
    assert!(!t.on_battlefield(anthem));
}

#[test]
fn exile_target_permanent_of_a_kind() {
    cr!("701.13a", "115.1", "608.2b");
    use Fate::Exiled as E;
    targeted(&[
        tg("Epic Downfall", "Hill Giant", Some("Grizzly Bears"), E),
        tg("Shoot Down", "Serra Angel", Some("Grizzly Bears"), E),
        tg("Pillar of Light", "Craw Wurm", Some("Grizzly Bears"), E),
        tg("Scour from Existence", "Forest", None, E),
        tg(
            "Kin-Tree Severance",
            "Glorious Anthem",
            Some("Grizzly Bears"),
            E,
        ),
        tg("Vanishing Verse", "Grizzly Bears", Some("Ornithopter"), E),
        tg("Celestial Purge", "Hill Giant", Some("Grizzly Bears"), E),
        tg("Gravkill", "Grizzly Bears", Some("Sol Ring"), E),
        tg(
            "Glare of Heresy",
            "Savannah Lions",
            Some("Grizzly Bears"),
            E,
        ),
        tg("Caustic Rain", "Forest", Some("Grizzly Bears"), E),
        tg("Isolate", "Llanowar Elves", Some("Grizzly Bears"), E),
        tg("Exorcise", "Sol Ring", Some("Grizzly Bears"), E),
        tg("Topple", "Craw Wurm", Some("Grizzly Bears"), E),
    ]);
}

#[test]
fn exile_target_creature_then_proliferate() {
    cr!("701.13a", "701.34a");
    // Wanderer's Strike: "Exile target creature, then proliferate."
    supported("Wanderer's Strike");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    let mine = with_p1p1(&mut t, P0, "Grizzly Bears", 1);
    t.answer_choose(P0, &[obj(mine)]);
    cast_resolve(&mut t, P0, "Wanderer's Strike", &[obj(giant)]);
    assert_eq!(t.zone(giant), Zone::Exile);
    assert_eq!(t.counters(mine, "+1/+1"), 2);
}

#[test]
fn return_target_permanent_of_a_kind_to_hand() {
    cr!("115.1", "608.2b");
    use Fate::Hand as H;
    targeted(&[
        tg("Into Thin Air", "Sol Ring", Some("Grizzly Bears"), H),
        tg("Stern Dismissal", "Glorious Anthem", Some("Forest"), H),
        tg("Bounce Off", "Smuggler's Copter", Some("Sol Ring"), H),
    ]);
}

#[test]
fn damage_to_target_creature_of_a_kind() {
    cr!("120.3e", "115.1", "704.5g");
    // Rending Volley: "~ deals 4 damage to target white or blue creature."
    targeted(&[tg(
        "Rending Volley",
        "Savannah Lions",
        Some("Grizzly Bears"),
        Fate::Graveyard,
    )]);
    // Iron Verdict: "~ deals 5 damage to target tapped creature."
    supported("Iron Verdict");
    let mut t = TestGame::new(2);
    let a = t.battlefield(P1, "Craw Wurm");
    let b = t.battlefield(P1, "Hill Giant");
    t.g.tap(a);
    let c = pay(&mut t, P0, "Iron Verdict");
    t.cast(P0, c).target(a).go();
    assert!(!target_choices(&t, P0).pop().unwrap().contains(&obj(b)));
    t.resolve_all();
    assert!(!t.on_battlefield(a));
}

#[test]
fn damage_to_a_creature_or_planeswalker_and_more() {
    cr!("120.3e", "120.3a", "119.3");
    // Unleash Shell: "~ deals 5 damage to target creature or planeswalker and 2 damage to
    // that permanent's controller."
    supported("Unleash Shell");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Unleash Shell", &[obj(giant)]);
    assert!(!t.on_battlefield(giant));
    assert_eq!((t.life(P0), t.life(P1)), (20, 18));
    // Defibrillating Current: "~ deals 4 damage to target creature or planeswalker and you
    // gain 2 life."
    supported("Defibrillating Current");
    let mut t = TestGame::new(2);
    let giant = t.battlefield(P1, "Hill Giant");
    cast_resolve(&mut t, P0, "Defibrillating Current", &[obj(giant)]);
    assert!(!t.on_battlefield(giant));
    assert_eq!((t.life(P0), t.life(P1)), (22, 20));
    // Mjölnir's Might: "~ deals 4 damage to target player. Exile the top card of your
    // library. Until the end of your next turn, you may play that card."
    supported("Mjölnir's Might");
    let mut t = TestGame::new(2);
    let top = t.library_top(P0, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Mjölnir's Might", &[Entity::Player(P1)]);
    assert_eq!(t.life(P1), 16);
    assert_eq!(t.zone(top), Zone::Exile);
    // P0 may play it in its next turn ...
    let id = t.g.current(top);
    next_turn(&mut t);
    t.advance_to(P0, Step::PrecombatMain);
    t.lands(P0, "Forest", 2);
    t.cast(P0, id).go();
    t.resolve_all();
    assert_eq!(
        t.named_on_battlefield("Grizzly Bears").len(),
        1,
        "cast from exile in P0's next turn"
    );
    // ... but not after that turn.
    let mut t = TestGame::new(2);
    let top = t.library_top(P0, "Grizzly Bears");
    cast_resolve(&mut t, P0, "Mjölnir's Might", &[Entity::Player(P1)]);
    let id = t.g.current(top);
    for _ in 0..2 {
        next_turn(&mut t);
        t.advance_to(P0, Step::PrecombatMain);
    }
    t.lands(P0, "Forest", 2);
    assert!(
        t.cast(P0, id).try_go().is_err(),
        "the permission ended with P0's next turn"
    );
    assert_eq!(t.zone(id), Zone::Exile);
}

// ---------------------------------------------------------------------------
// Counterspells
// ---------------------------------------------------------------------------

/// P1 casts `name` (Lightning Bolt aims at P0) during its main phase; returns the spell.
fn p1_spell(t: &mut TestGame, name: &str) -> ObjectId {
    t.set_step(P1, Step::PrecombatMain);
    let c = pay(t, P1, name);
    if name == "Lightning Bolt" {
        t.answer_targets(P1, &[Entity::Player(P0)]);
    }
    t.cast(P1, c).go()
}

#[test]
fn counter_target_spell_of_a_kind() {
    cr!("701.6a", "115.1", "608.2b");
    // (counterspell, a spell it can counter, a spell it can't)
    rows(
        &[
            ("Mystic Denial", "Grizzly Bears", "Lightning Bolt"),
            ("Annul", "Sol Ring", "Lightning Bolt"),
            ("Disdainful Stroke", "Hill Giant", "Lightning Bolt"),
            ("Stern Scolding", "Grizzly Bears", "Lightning Bolt"),
            ("Frazzle", "Lightning Bolt", "Opt"),
            ("Muddle the Mixture", "Lightning Bolt", "Grizzly Bears"),
            ("Gainsay", "Opt", "Lightning Bolt"),
            ("Hisoka's Defiance", "Kami of the Hunt", "Lightning Bolt"),
            ("Ceremonious Rejection", "Sol Ring", "Lightning Bolt"),
            ("Precise Redaction", "Walking Corpse", "Lightning Bolt"),
            ("Nullify", "Grizzly Bears", "Lightning Bolt"),
            ("Spell Pierce", "Lightning Bolt", "Grizzly Bears"),
            ("Revolutionary Rebuff", "Lightning Bolt", "Sol Ring"),
        ],
        |r| r.0,
        |&(name, right, wrong)| {
            supported(name);
            let mut t = TestGame::new(2);
            // A non-instant spell first: it needs an empty stack.
            let instant = |n: &str| card(n).front().chars.is(CardType::Instant);
            let (spell, other) = if instant(right) {
                let o = p1_spell(&mut t, wrong);
                (p1_spell(&mut t, right), o)
            } else {
                let s = p1_spell(&mut t, right);
                (s, p1_spell(&mut t, wrong))
            };
            let c = pay(&mut t, P0, name);
            t.cast(P0, c).target(spell).go();
            let ch = target_choices(&t, P0).pop().unwrap();
            assert!(ch.contains(&obj(spell)), "the {right}");
            assert!(!ch.contains(&obj(other)), "not the {wrong}");
            t.resolve();
            assert!(t.in_graveyard(P1, right), "the {right} was countered");
            assert_eq!(
                t.zone(other),
                Zone::Stack,
                "the {wrong} is still on the stack"
            );
        },
    );
}

#[test]
fn counter_target_creature_spell_with_power_or_toughness_two_or_less() {
    cr!("701.6a", "115.1");
    // Stern Scolding: "Counter target creature spell with power or toughness 2 or less."
    // A 3/3 isn't a legal target; a 0/8 is (its power), as is a 2/2.
    supported("Stern Scolding");
    for (name, legal) in [
        ("Hill Giant", false),
        ("Wall of Stone", true),
        ("Grizzly Bears", true),
    ] {
        let mut t = TestGame::new(2);
        let s = p1_spell(&mut t, name);
        let c = pay(&mut t, P0, "Stern Scolding");
        let cast = t.cast(P0, c).target(s).try_go();
        assert_eq!(cast.is_ok(), legal, "{name}");
        if legal {
            t.resolve();
            assert!(t.in_graveyard(P1, name), "{name} was countered");
        }
    }
}

#[test]
fn counter_target_spell_then_proliferate() {
    cr!("701.6a", "701.34a");
    // Fuel for the Cause: "Counter target spell, then proliferate."
    supported("Fuel for the Cause");
    let mut t = TestGame::new(2);
    let mine = with_p1p1(&mut t, P0, "Grizzly Bears", 1);
    let bolt = p1_spell(&mut t, "Lightning Bolt");
    t.answer_choose(P0, &[obj(mine)]);
    cast_resolve(&mut t, P0, "Fuel for the Cause", &[obj(bolt)]);
    assert!(t.in_graveyard(P1, "Lightning Bolt"));
    assert_eq!(t.life(P0), 20);
    assert_eq!(t.counters(mine, "+1/+1"), 2);
}

// ---------------------------------------------------------------------------
// "Destroy all ..."
// ---------------------------------------------------------------------------

/// A mass-removal spell: the permanents it destroys and those it leaves (controller,
/// name), whether the destroyed ones are tapped first, and its target player, if any.
struct Wipe {
    card: &'static str,
    dies: &'static [(PlayerId, &'static str)],
    stays: &'static [(PlayerId, &'static str)],
    tapped: bool,
    target: Option<PlayerId>,
}

const fn wipe(
    card: &'static str,
    dies: &'static [(PlayerId, &'static str)],
    stays: &'static [(PlayerId, &'static str)],
) -> Wipe {
    Wipe {
        card,
        dies,
        stays,
        tapped: false,
        target: None,
    }
}

#[test]
fn destroy_all_permanents_of_a_kind() {
    cr!("701.8a", "608.2");
    let w = &[
        wipe(
            "Soulscour",
            &[
                (P1, "Grizzly Bears"),
                (P1, "Glorious Anthem"),
                (P1, "Forest"),
            ],
            &[(P1, "Sol Ring"), (P1, "Ornithopter")],
        ),
        wipe(
            "Flashfires",
            &[(P1, "Plains")],
            &[(P1, "Forest"), (P1, "Grizzly Bears")],
        ),
        wipe("Ruination", &[(P1, "Bayou")], &[(P1, "Forest")]),
        wipe(
            "Whirlwind",
            &[(P1, "Serra Angel"), (P0, "Wind Drake")],
            &[(P1, "Grizzly Bears")],
        ),
        wipe(
            "Acid Rain",
            &[(P1, "Forest"), (P1, "Bayou")],
            &[(P1, "Plains")],
        ),
        wipe(
            "Tivadar's Crusade",
            &[(P1, "Goblin Piker"), (P0, "Raging Goblin")],
            &[(P1, "Grizzly Bears")],
        ),
        wipe(
            "Extinguish All Hope",
            &[(P1, "Grizzly Bears")],
            &[(P1, "Archetype of Endurance"), (P1, "Glorious Anthem")],
        ),
        wipe(
            "Citywide Bust",
            &[(P1, "Craw Wurm")],
            &[(P1, "Grizzly Bears")],
        ),
        wipe(
            "Devastation",
            &[(P1, "Grizzly Bears"), (P1, "Forest")],
            &[(P1, "Sol Ring"), (P1, "Glorious Anthem")],
        ),
        wipe(
            "Anarchy",
            &[(P1, "Savannah Lions"), (P1, "Glorious Anthem")],
            &[(P1, "Grizzly Bears")],
        ),
        Wipe {
            tapped: true,
            ..wipe(
                "Guan Yu's 1,000-Li March",
                &[(P1, "Grizzly Bears")],
                &[(P1, "Hill Giant")],
            )
        },
        wipe(
            "Ruinous Ultimatum",
            &[(P1, "Grizzly Bears"), (P1, "Sol Ring")],
            &[(P1, "Forest"), (P0, "Grizzly Bears")],
        ),
        wipe(
            "In Garruk's Wake",
            &[(P1, "Grizzly Bears"), (P1, "Ajani Goldmane")],
            &[(P0, "Grizzly Bears"), (P0, "Ajani Goldmane")],
        ),
        Wipe {
            target: Some(P1),
            ..wipe(
                "Primeval Light",
                &[(P1, "Glorious Anthem")],
                &[(P0, "Glorious Anthem")],
            )
        },
    ];
    rows(
        w,
        |r| r.card,
        |r| {
            supported(r.card);
            let mut t = TestGame::new(2);
            let dies: Vec<_> = r.dies.iter().map(|(p, n)| t.battlefield(*p, n)).collect();
            let stays: Vec<_> = r.stays.iter().map(|(p, n)| t.battlefield(*p, n)).collect();
            if r.tapped {
                for d in &dies {
                    t.g.tap(*d);
                }
            }
            let targets: Vec<Entity> = r.target.map(Entity::Player).into_iter().collect();
            cast_resolve(&mut t, P0, r.card, &targets);
            for (d, (_, n)) in dies.iter().zip(r.dies) {
                assert!(!t.on_battlefield(*d), "{n} destroyed");
            }
            for (s, (_, n)) in stays.iter().zip(r.stays) {
                assert!(t.on_battlefield(*s), "{n} stays");
            }
        },
    );
}

#[test]
fn destroy_all_auras_or_all_non_aura_enchantments() {
    cr!("701.8a", "303.4");
    // Serene Heart: "Destroy all Auras." / Tranquil Domain: "Destroy all non-Aura
    // enchantments."
    rows(
        &[("Serene Heart", true), ("Tranquil Domain", false)],
        |r| r.0,
        |&(name, auras)| {
            supported(name);
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P1, "Grizzly Bears");
            let aura = t.battlefield(P0, "Pacifism");
            t.g.attach(aura, Entity::Object(bears));
            let anthem = t.battlefield(P1, "Glorious Anthem");
            cast_resolve(&mut t, P0, name, &[]);
            assert_eq!(t.on_battlefield(aura), !auras);
            assert_eq!(t.on_battlefield(anthem), auras);
            assert!(t.on_battlefield(bears));
        },
    );
}

// ---------------------------------------------------------------------------
// "Tap all ...", "All creatures get ...", "Other colorless creatures ..."
// ---------------------------------------------------------------------------

#[test]
fn tap_all_permanents_of_a_kind() {
    cr!("701.26a", "608.2");
    // Metal Fatigue: "Tap all artifacts." / Deluge: "Tap all creatures without flying." /
    // Riptide: "Tap all blue creatures."
    rows(
        &[
            ("Metal Fatigue", "Sol Ring", "Grizzly Bears"),
            ("Deluge", "Grizzly Bears", "Wind Drake"),
            ("Riptide", "Wind Drake", "Grizzly Bears"),
        ],
        |r| r.0,
        |&(name, tapped, untapped)| {
            supported(name);
            let mut t = TestGame::new(2);
            let a = t.battlefield(P1, tapped);
            let b = t.battlefield(P1, untapped);
            let mine = t.battlefield(P0, tapped);
            cast_resolve(&mut t, P0, name, &[]);
            assert!(t.obj_now(a).tapped && t.obj_now(mine).tapped, "{tapped}");
            assert!(!t.obj_now(b).tapped, "{untapped}");
        },
    );
}

#[test]
fn all_creatures_get_a_pt_change_until_end_of_turn() {
    cr!("611.2c", "613.4c");
    // Magnify: "All creatures get +1/+1 until end of turn." / Rollick of Abandon: "All
    // creatures get +2/-2 until end of turn."
    rows(
        &[("Magnify", (4, 4)), ("Rollick of Abandon", (5, 1))],
        |r| r.0,
        |&(name, pt)| {
            supported(name);
            let mut t = TestGame::new(2);
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            let base = t.pt(a);
            let delta = (pt.0 - 3, pt.1 - 3);
            cast_resolve(&mut t, P0, name, &[]);
            assert_eq!(t.pt(a), (base.0 + delta.0, base.1 + delta.1));
            assert_eq!(t.pt(b), t.pt(a));
            next_turn(&mut t);
            assert_eq!(t.pt(a), base);
        },
    );
}

#[test]
fn other_colorless_creatures_you_control_get_a_bonus() {
    cr!("604.2", "613.4c", "105.2c");
    // Ruination Guide: "Other colorless creatures you control get +1/+0." / Tide Drifter:
    // "... +0/+1." / It That Heralds the End: "... +1/+1."
    rows(
        &[
            ("Ruination Guide", (1, 0)),
            ("Tide Drifter", (0, 1)),
            ("It That Heralds the End", (1, 1)),
        ],
        |r| r.0,
        |&(name, (p, q))| {
            supported(name);
            let mut t = TestGame::new(2);
            let c = t.battlefield(P0, name);
            let base = t.pt(c);
            let thopter = t.battlefield(P0, "Ornithopter");
            let bears = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Ornithopter");
            assert_eq!(t.pt(thopter), (p, 2 + q));
            assert_eq!(t.pt(c), base, "other");
            assert_eq!(t.pt(bears), (2, 2), "green");
            assert_eq!(t.pt(theirs), (0, 2), "you control");
        },
    );
}
