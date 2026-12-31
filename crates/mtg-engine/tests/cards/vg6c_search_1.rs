//! Structure-coverage tests (item `verified-gap-6`): "when this enters, [you may] search your
//! library for ...", each alone keeping a round-trip card from being verified. Each case puts
//! cards that match and cards that don't into the library and checks exactly which could be
//! found and how many, finding the most, finding none, declining, where the cards went, tapped
//! or not, whether they were revealed, and that P0 alone shuffled.

use super::vg6c_common::*;

#[test]
fn cards_go_to_the_hand() {
    cr!("603.6a", "701.23a", "701.23b", "701.23e", "701.24a");
    cases(&[
        // "When Lo and Li enter, search your library for a Lesson or Noble card, reveal it, put it
        // into your hand, then shuffle."
        ("Lo and Li, Twin Tutors", |_, n| {
            cr!("702.73a", "308.2");
            let h = Hunt {
                yes: &[
                    "Containment Breach",
                    "Crib Swap",
                    "The Emperor of Palamecia",
                ],
                no: &["Grizzly Bears", "Divination", "Forest"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, false, h);
        }),
        // "When this artifact enters, search your library for a basic Forest, Island, or Mountain
        // card, reveal it, put it into your hand, then shuffle."
        ("Temur Monument", |_, n| {
            let h = Hunt {
                yes: &["Forest", "Snow-Covered Island", "Mountain"],
                no: &["Plains", "Swamp", "Wastes", "Tropical Island"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, false, h);
        }),
        // "When this Spacecraft enters, search your library for a basic Plains card, reveal it,
        // put it into your hand, then shuffle."
        ("Oberth-Class Starship", |_, n| {
            let h = Hunt {
                yes: &["Plains", "Snow-Covered Plains"],
                no: &["Island", "Tundra", "Wastes", "Savannah Lions"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, false, h);
        }),
        // "When this artifact enters, search your library for a basic Plains card, reveal it, put
        // it into your hand, then shuffle. You gain 2 life."
        ("Clay-Fired Bricks // Cosmium Kiln", |_, n| {
            let h = Hunt {
                yes: &["Plains", "Snow-Covered Plains"],
                no: &["Island", "Tundra", "Wastes", "Savannah Lions"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            let t = enter_seek(n, false, h);
            life_is(&t, &[28, 20, 20]);
        }),
        // "When this artifact enters, search your library for a basic Plains, Swamp, or Forest
        // card, reveal it, put it into your hand, then shuffle."
        ("Abzan Monument", |_, n| {
            let h = Hunt {
                yes: &["Plains", "Snow-Covered Swamp", "Forest"],
                no: &["Island", "Mountain", "Wastes", "Savannah"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, false, h);
        }),
        // "Dynastic Advisor — When this creature enters, search your library for a basic Swamp
        // card, reveal it, put it into your hand, then shuffle."
        ("Plasmancer", |_, n| {
            let h = Hunt {
                yes: &["Swamp", "Snow-Covered Swamp"],
                no: &["Island", "Badlands", "Wastes", "Scathe Zombies"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, false, h);
        }),
        // "When Sun-Spider enters, search your library for an Aura or Equipment card, reveal it,
        // put it into your hand, then shuffle."
        ("Sun-Spider, Nimble Webber", |_, n| {
            let h = Hunt {
                yes: &["Pacifism", "Bonesplitter", "Rancor"],
                no: &["Sol Ring", "Intangible Virtue", "Grizzly Bears"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, false, h);
        }),
        // "When this artifact enters, search your library for up to two basic Plains cards, reveal
        // them, put them into your hand, then shuffle."
        ("Archaeomancer's Map", |_, n| {
            let h = Hunt {
                yes: &["Plains", "Snow-Covered Plains", "Plains", "Plains"],
                no: &["Island", "Tundra", "Wastes", "Savannah Lions"],
                n: (0, 2),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, false, h);
        }),
        // "When this creature enters, you may search your library for a creature card with
        // defender, reveal it, put it into your hand, then shuffle."
        ("Shield-Wall Sentinel", |_, n| {
            let h = Hunt {
                yes: &["Wall of Stone", "Gleaming Barrier"],
                no: &["Grizzly Bears", "Sol Ring", "Forest"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
            finds_itself(n, true, Put::Hand, true);
        }),
        // "When this creature enters, you may search your library for a creature card with mana
        // value 6 or greater, reveal it, put it into your hand, then shuffle."
        ("Fierce Empath", |_, n| {
            cr!("202.3");
            ruling!(
                "Fierce Empath",
                "X is 0 for the purpose of determining its mana value"
            );
            let h = Hunt {
                yes: &["Craw Wurm", "Platinum Angel"],
                no: &["Redwood Treefolk", "Plague Wind", "Endless One"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for a legendary card, reveal it,
        // put it into your hand, then shuffle."
        ("Thalia's Lancers", |_, n| {
            let h = Hunt {
                yes: &[
                    "Isamaru, Hound of Konda",
                    "Flagstones of Trokair",
                    "Jace Beleren",
                    "Karn's Temporal Sundering",
                ],
                no: &["Grizzly Bears", "Sol Ring", "Forest"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When Caradora enters, you may search your library for a Mount or Vehicle card, reveal
        // it, put it into your hand, then shuffle."
        ("Caradora, Heart of Alacria", |_, n| {
            let h = Hunt {
                yes: &["Gloryheath Lynx", "TARDIS", "Colossal Plow"],
                no: &["Badlands", "Memnite", "Grizzly Bears"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When Djeru enters, you may search your library for a planeswalker card, reveal it, put
        // it into your hand, then shuffle."
        ("Djeru, With Eyes Open", |_, n| {
            let h = Hunt {
                yes: &["Jace Beleren", "Vraska, Relic Seeker"],
                no: &["Vraska's Conquistador", "Sol Ring", "Forest"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for a Swamp card, reveal it, put
        // it into your hand, then shuffle."
        ("Liliana's Shade", |_, n| {
            let h = Hunt {
                yes: &["Swamp", "Badlands"],
                no: &["Island", "Tropical Island", "Wastes", "Scathe Zombies"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for an artifact card with mana
        // value 6 or greater, reveal it, put it into your hand, then shuffle."
        ("Treasure Mage", |_, n| {
            cr!("202.3");
            ruling!("Treasure Mage", "X is considered to be 0");
            let h = Hunt {
                yes: &["Wurmcoil Engine", "Sphinx of the Steel Wind"],
                no: &["Gilded Lotus", "Craw Wurm", "Chalice of the Void"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for an Aura or Shrine card,
        // reveal it, put it into your hand, then shuffle."
        ("Shrine Steward", |_, n| {
            let h = Hunt {
                yes: &[
                    "Pacifism",
                    "Unflinching Courage",
                    "Sanctum of Tranquil Light",
                ],
                no: &["Intangible Virtue", "Bonesplitter", "Grizzly Bears"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for an Equipment card, reveal
        // it, put it into your hand, then shuffle."
        ("Stoneforge Mystic", |_, n| {
            let h = Hunt {
                yes: &["Bonesplitter", "Behemoth Sledge", "Runed Crown"],
                no: &["Sol Ring", "TARDIS", "Pacifism"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for an Equipment or Vehicle
        // card, reveal it, put it into your hand, then shuffle."
        ("Deadeye Quartermaster", |_, n| {
            let h = Hunt {
                yes: &["Bonesplitter", "War Balloon", "TARDIS"],
                no: &["Sol Ring", "Memnite", "Pacifism"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for an instant or sorcery card
        // with mana value 1, reveal it, put it into your hand, then shuffle."
        ("Micromancer", |_, n| {
            cr!("202.3");
            ruling!("Micromancer", "X is considered to be 0");
            let h = Hunt {
                yes: &["Shock", "Make Your Mark", "Lava Spike", "Blaze"],
                no: &["Night's Whisper", "Evermind", "Savannah Lions", "Sol Ring"],
                n: (0, 1),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for up to two artifact,
        // creature, and/or enchantment cards with mana value 1 or less, reveal them, put them into
        // your hand, then shuffle."
        ("Brightglass Gearhulk", |_, n| {
            cr!("202.3");
            let h = Hunt {
                yes: &[
                    "Dryad Arbor",
                    "Endless One",
                    "Savannah Lions",
                    "Sol Ring",
                    "Sanctum of Tranquil Light",
                ],
                no: &["Grizzly Bears", "Pacifism", "Shock", "Forest"],
                n: (0, 2),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for up to two creature cards
        // with power 2 or less, reveal them, put them into your hand, then shuffle."
        ("Calmwater Mentor", |_, n| {
            let h = Hunt {
                yes: &[
                    "Grizzly Bears",
                    "Wall of Stone",
                    "Memnite",
                    "Indomitable Ancients",
                ],
                no: &["Hill Giant", "TARDIS", "Shock"],
                n: (0, 2),
                put: Put::Hand,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
    ]);
}

#[test]
fn cards_go_elsewhere() {
    cr!("603.6a", "701.23a", "701.23b", "701.23e", "701.24a");
    cases(&[
        // "When this creature enters, search your library for a Forest card, put that card onto
        // the battlefield, then shuffle."
        ("Wood Elves", |_, n| {
            cr!("110.2a");
            ruling!(
                "Wood Elves",
                "you don't have to find the card if you don't want to"
            );
            let h = Hunt {
                yes: &["Dryad Arbor", "Tropical Island", "Forest"],
                no: &["Island", "Karplusan Forest", "Grizzly Bears"],
                n: (0, 1),
                put: Put::Field,
                reveal: false,
            };
            enter_seek(n, false, h);
        }),
        // "When this creature enters, search your library for a basic land card or Cave card, put
        // it onto the battlefield tapped, then shuffle."
        ("Scampering Surveyor", |_, n| {
            cr!("110.2a");
            let h = Hunt {
                yes: &["Hidden Courtyard", "Forest", "Wastes"],
                no: &["Tropical Island", "Karplusan Forest", "Grizzly Bears"],
                n: (0, 1),
                put: Put::Tapped,
                reveal: false,
            };
            enter_seek(n, false, h);
        }),
        // "When this creature enters, search your library for up to three artifact cards, put them
        // into your graveyard, then shuffle."
        ("Disciples of Gix", |_, n| {
            let h = Hunt {
                yes: &[
                    "Memnite",
                    "Sol Ring",
                    "Swooping Lookout",
                    "TARDIS",
                    "Ornithopter",
                ],
                no: &["Grizzly Bears", "Forest", "Shock"],
                n: (0, 3),
                put: Put::Yard,
                reveal: false,
            };
            enter_seek(n, false, h);
        }),
        // "When this creature enters, you may search your library for a basic Forest or Island
        // card, put it onto the battlefield, then shuffle."
        ("Quandrix Cultivator", |_, n| {
            cr!("110.2a");
            let h = Hunt {
                yes: &["Forest", "Snow-Covered Island"],
                no: &["Tropical Island", "Mountain", "Wastes", "Grizzly Bears"],
                n: (0, 1),
                put: Put::Field,
                reveal: false,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for a basic land card or a
        // Desert card, reveal it, then shuffle and put it on top."
        ("Silver Deputy", |_, n| {
            cr!("701.24b");
            let h = Hunt {
                yes: &["Forest", "Wastes", "Sunscorched Desert"],
                no: &["Tropical Island", "Desert Twister", "Grizzly Bears"],
                n: (0, 1),
                put: Put::Top,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for a card with flashback or
        // disturb, put it into your graveyard, then shuffle."
        ("Phantom Carriage", |_, n| {
            let h = Hunt {
                yes: &[
                    "Think Twice",
                    "Angelfire Ignition",
                    "Lunarch Veteran",
                    "Strike It Rich",
                ],
                no: &["Divination", "Proven Combatant", "Grizzly Bears"],
                n: (0, 1),
                put: Put::Yard,
                reveal: false,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for a creature card with
        // eternalize or embalm, put that card into your graveyard, then shuffle."
        ("Vizier of the Anointed", |_, n| {
            let h = Hunt {
                yes: &["Angel of Sanctions", "Aven Wind Guide", "Proven Combatant"],
                no: &["Embalmed Brawler", "Lunarch Veteran", "Think Twice"],
                n: (0, 1),
                put: Put::Yard,
                reveal: false,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for a creature card, put that
        // card into your graveyard, then shuffle."
        ("Corpse Connoisseur", |_, n| {
            let h = Hunt {
                yes: &["Grizzly Bears", "Dryad Arbor", "Memnite"],
                no: &["TARDIS", "Forest", "Shock"],
                n: (0, 1),
                put: Put::Yard,
                reveal: false,
            };
            enter_seek(n, true, h);
            finds_itself(n, true, Put::Yard, false);
        }),
        // "When this creature enters, you may search your library for a Forest card, put that card
        // onto the battlefield, then shuffle."
        ("Silverglade Elemental", |_, n| {
            cr!("110.2a");
            ruling!(
                "Silverglade Elemental",
                "you don’t have to find the card if you don’t want to"
            );
            let h = Hunt {
                yes: &["Dryad Arbor", "Forest", "Tropical Island"],
                no: &["Island", "Karplusan Forest", "Grizzly Bears"],
                n: (0, 1),
                put: Put::Field,
                reveal: false,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for a Plains card, put it onto
        // the battlefield tapped, then shuffle."
        ("Kor Cartographer", |_, n| {
            cr!("110.2a");
            let h = Hunt {
                yes: &["Plains", "Tundra"],
                no: &["Island", "Caves of Koilos", "Savannah Lions"],
                n: (0, 1),
                put: Put::Tapped,
                reveal: false,
            };
            enter_seek(n, true, h);
        }),
        // "When this creature enters, you may search your library for a Treefolk or Forest card,
        // reveal it, then shuffle and put that card on top."
        ("Treefolk Harbinger", |_, n| {
            cr!("701.24b", "702.73a");
            let h = Hunt {
                yes: &["Rowan Treefolk", "Crib Swap", "Tropical Island", "Forest"],
                no: &["Island", "Karplusan Forest", "Grizzly Bears"],
                n: (0, 1),
                put: Put::Top,
                reveal: true,
            };
            enter_seek(n, true, h);
            finds_itself(n, true, Put::Top, true);
        }),
        // "When this creature enters, you may search your library for an artifact card, put it
        // into your graveyard, then shuffle."
        ("Goblin Engineer", |_, n| {
            let h = Hunt {
                yes: &["Memnite", "Swooping Lookout", "Sol Ring"],
                no: &["Grizzly Bears", "Intangible Virtue", "Forest"],
                n: (0, 1),
                put: Put::Yard,
                reveal: false,
            };
            enter_seek(n, true, h);
        }),
        // "Divine Intervention — When this creature enters, you may search your library for an
        // enchantment card, reveal it, then shuffle and put that card on top."
        ("Moon-Blessed Cleric", |_, n| {
            cr!("701.24b");
            let h = Hunt {
                yes: &["Pacifism", "Sterling Grove", "Sanctum of Tranquil Light"],
                no: &["Sol Ring", "Grizzly Bears", "Shock"],
                n: (0, 1),
                put: Put::Top,
                reveal: true,
            };
            enter_seek(n, true, h);
        }),
        // "When Godo enters, you may search your library for an Equipment card, put it onto the
        // battlefield, then shuffle."
        ("Godo, Bandit Warlord", |_, n| {
            cr!("110.2a");
            let h = Hunt {
                yes: &["Bonesplitter", "Behemoth Sledge", "Thinking Cap"],
                no: &["Sol Ring", "TARDIS", "Pacifism"],
                n: (0, 1),
                put: Put::Field,
                reveal: false,
            };
            enter_seek(n, true, h);
        }),
        // "When Iname enters, you may search your library for any number of Spirit cards, put them
        // into your graveyard, then shuffle."
        ("Iname, Death Aspect", |_, n| {
            cr!("702.73a");
            let h = Hunt {
                yes: &[
                    "Wandering Ones",
                    "Crib Swap",
                    "Empyrean Eagle",
                    "Thief of Hope",
                    "Kodama of the West Tree",
                ],
                no: &["Grizzly Bears", "Reach Through Mists", "Forest"],
                n: (0, u32::MAX),
                put: Put::Yard,
                reveal: false,
            };
            enter_seek(n, true, h);
            finds_itself(n, true, Put::Yard, false);
        }),
        // "When this creature enters, you gain 2 life. You may search your library for a basic
        // land card, reveal it, then shuffle and put that card on top."
        ("Old Thrush", |_, n| {
            cr!("701.24b");
            let h = Hunt {
                yes: &["Forest", "Wastes"],
                no: &["Tropical Island", "Grizzly Bears"],
                n: (0, 1),
                put: Put::Top,
                reveal: true,
            };
            let t = enter_seek(n, true, h);
            life_is(&t, &[30, 20, 20]);
        }),
    ]);
}
