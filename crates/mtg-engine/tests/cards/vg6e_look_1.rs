//! verified-gap-6 (chunk 3): triggered abilities that look at or reveal the top cards of a
//! library, first part: permanents that enter or die. Each case has every kind of card that
//! the text names among the cards looked at, and cards that differ from those in one quality;
//! a card that matches always lies just below the ones looked at.

use super::vg6e_common::*;

/// "Look at the top `n` cards of your library. Put `k` of them into your hand and the rest
/// `rest`": nothing is revealed, and P0 must take them.
const fn must_take(n: usize, k: u32, rest: Rest) -> Look<'static> {
    Look {
        take: (k, k),
        show: Show::None,
        rest,
        ..may_take(n)
    }
}

#[test]
fn vg6e_look_when_it_dies() {
    cases(&[
        // "When this creature dies, look at the top five cards of your library. You may reveal
        // a creature card from among them and put it into your hand. Put the rest on the
        // bottom of your library in a random order."
        ("Brazen Upstart", |t, n| {
            let yes = ["Grizzly Bears", "Dryad Arbor", "Memnite"];
            let no = [
                "Forest",
                "Smuggler's Copter",
                "Tarfire",
                "Shock",
                "Sol Ring",
            ];
            die_looks(t, n, may_take(5), &yes, &no);
        }),
        // "... You may reveal a creature card with power 2 or less ..."
        ("Living Phone", |t, n| {
            let yes = ["Ornithopter", "Wall of Stone", "Mirran Crusader"];
            let no = [
                "Hill Giant",
                "Watchwolf",
                "Shambling Shell",
                "Forest",
                "Wurmwall Sweeper",
            ];
            die_looks(t, n, may_take(5), &yes, &no);
        }),
        // "When Bucky Barnes dies, look at the top four cards of your library. You may reveal
        // an Equipment, Hero, or Soldier card ..."
        ("Bucky Barnes, Eager Ally", |t, n| {
            let yes = [
                "Bonesplitter",
                "Amateur Hero",
                "Elite Vanguard",
                "Woodland Changeling",
            ];
            let no = [
                "Hero of Bladehold",
                "Sol Ring",
                "Isamaru, Hound of Konda",
                "Shock",
            ];
            die_looks(t, n, may_take(4), &yes, &no);
        }),
        // "When this creature dies, look at the top six cards of your library. You may reveal a
        // land or legendary Turtle card ..."
        ("Definitely Not a Turtle", |t, n| {
            let yes = [
                "Forest",
                "Donatello, Turtle Techie",
                "Evolving Wilds",
                "Archelos, Lagoon Mystic",
            ];
            let no = [
                "Horned Turtle",
                "Isamaru, Hound of Konda",
                "Turtle Power!",
                "Woodland Changeling",
                "Rampant Growth",
            ];
            die_looks(t, n, may_take(6), &yes, &no);
        }),
    ]);
}

#[test]
fn vg6e_look_enters_top_five() {
    cases(&[
        // "When this creature enters, look at the top five cards of your library. You may
        // reveal a card with a kicker ability from among them and put it into your hand. Put
        // the rest on the bottom of your library in a random order."
        ("Coralhelm Chronicler", |t, n| {
            cr!("702.33c");
            ruling!("Coralhelm Chronicler", "includes the multikicker variant");
            let yes = [
                "Vines of Vastwood",
                "Everflowing Chalice",
                "Vineshaper Prodigy",
            ];
            let no = [
                "Hallar, the Firefletcher",
                "Rift Bolt",
                "Grizzly Bears",
                "Forest",
                "Shock",
            ];
            enter_looks(t, n, may_take(5), &yes, &no);
        }),
        // "... You may reveal a creature or enchantment card ... If you didn't put a card into
        // your hand this way, you gain 4 life."
        ("Blossom Prancer", |t, n| {
            let l = Look {
                or: &["P0 life +4"],
                ..may_take(5)
            };
            let yes = [
                "Grizzly Bears",
                "Glorious Anthem",
                "Memnite",
                "Courser of Kruphix",
            ];
            let no = [
                "Forest",
                "Smuggler's Copter",
                "Jace Beleren",
                "Shock",
                "Divination",
            ];
            enter_looks(t, n, l, &yes, &no);
        }),
        // "... You may reveal a green card ..."
        ("Skalla Wolf", |t, n| {
            let yes = [
                "Grizzly Bears",
                "Watchwolf",
                "Rampant Growth",
                "Dryad Arbor",
            ];
            let no = [
                "Forest",
                "Memnite",
                "Savannah Lions",
                "Divination",
                "Mogg Fanatic",
            ];
            enter_looks(t, n, may_take(5), &yes, &no);
        }),
        // "... You may reveal a land card or a card with {X} in its mana cost ..."
        ("Paradox Surveyor", |t, n| {
            let yes = ["Forest", "Blaze", "Hangarback Walker", "Evolving Wilds"];
            let no = [
                "Crypt Rats",
                "Ancestral Vision",
                "Memnite",
                "Shock",
                "Grizzly Bears",
            ];
            enter_looks(t, n, may_take(5), &yes, &no);
        }),
        // "... You may reveal a land or double-faced card ..."
        ("Overgrown Pest", |t, n| {
            cr!("712.1");
            let yes = [
                "Forest",
                "Delver of Secrets",
                "Kazandu Mammoth",
                "Kaslem's Stonetree",
            ];
            let no = [
                "Fire // Ice",
                "Bonecrusher Giant",
                "Gisela, the Broken Blade",
                "Akki Lavarunner",
                "Grizzly Bears",
            ];
            enter_looks(t, n, may_take(5), &yes, &no);
        }),
        // "... You may reveal a Spacecraft card ... If you didn't put a card into your hand this
        // way, put a +1/+1 counter on this creature."
        ("Pulsar Squadron Ace", |t, n| {
            let l = Look {
                or: &["Pulsar Squadron Ace@0 +1/+1=1", "Pulsar Squadron Ace@0 2/3"],
                ..may_take(5)
            };
            let yes = ["Wurmwall Sweeper", "Galvanizing Sawship"];
            let no = [
                "Smuggler's Copter",
                "Sol Ring",
                "Grizzly Bears",
                "Forest",
                "Shock",
            ];
            enter_looks(t, n, l, &yes, &no);
            // Another creature gets no counter, and it none if it isn't there any more.
            let bear = t.battlefield(P0, "Grizzly Bears");
            let c = came(t, n);
            moves_only(t, c, Zone::Hand(P0));
            res1(t, &[]);
            assert_eq!(n1(t, bear), 0);
        }),
        // "... You may reveal an Elf, Warrior, or Tyvar card ..."
        ("Harald, King of Skemfar", |t, n| {
            let yes = [
                "Llanowar Elves",
                "Goblin Piker",
                "Tyvar Kell",
                "Eyeblight's Ending",
                "Woodland Changeling",
            ];
            let no = [
                "Jace Beleren",
                "Grizzly Bears",
                "Forest",
                "Shock",
                "Elite Vanguard",
            ];
            enter_looks(t, n, may_take(5), &yes, &no);
        }),
    ]);
}

#[test]
fn vg6e_look_enters_top_four() {
    cases(&[
        // "When this creature enters, look at the top four cards of your library. Put one of
        // them into your hand and the rest on the bottom of your library in a random order."
        ("Interdisciplinary Mascot", |t, n| {
            let l = must_take(4, 1, Rest::Random);
            let yes = ["Forest", "Grizzly Bears", "Shock", "Sol Ring", "Divination"];
            enter_looks(t, n, l, &yes, &[]);
        }),
        // "When this artifact enters, look at the top four cards of your library. Put two of
        // them into your hand and the rest into your graveyard. You lose 2 life."
        ("Polygraph Orb", |t, n| {
            let l = Look {
                then: &["P0 life -2"],
                ..must_take(4, 2, Rest::Yard)
            };
            let yes = ["Forest", "Grizzly Bears", "Shock", "Sol Ring", "Divination"];
            enter_looks(t, n, l, &yes, &[]);
        }),
        // "... You may reveal a creature card with power 2 or less from among them and put it
        // into your hand. Put the rest on the bottom of your library in a random order."
        ("Militia Bugler", |t, n| {
            let yes = ["Ornithopter", "Wall of Stone", "Mirran Crusader"];
            let no = [
                "Hill Giant",
                "Shambling Shell",
                "Forest",
                "Wurmwall Sweeper",
            ];
            enter_looks(t, n, may_take(4), &yes, &no);
        }),
        // "... You may reveal a creature or enchantment card ..."
        ("Sumala Woodshaper", |t, n| {
            let yes = ["Grizzly Bears", "Glorious Anthem", "Memnite"];
            let no = ["Forest", "Smuggler's Copter", "Jace Beleren", "Shock"];
            enter_looks(t, n, may_take(4), &yes, &no);
        }),
        // "... You may reveal a creature or land card from among them and put it on top of your
        // library. Put the rest on the bottom of your library in a random order."
        ("Silhana Wayfinder", |t, n| {
            let l = Look {
                to: To::Top,
                ..may_take(4)
            };
            let yes = ["Grizzly Bears", "Forest", "Memnite", "Dryad Arbor"];
            let no = [
                "Glorious Anthem",
                "Smuggler's Copter",
                "Jace Beleren",
                "Shock",
            ];
            enter_looks(t, n, l, &yes, &no);
        }),
        // "... You may reveal a Dwarf or Equipment card ..."
        ("Dáin's Company", |t, n| {
            let yes = ["Dwarven Trader", "Bonesplitter", "Woodland Changeling"];
            let no = ["Goblin Piker", "Sol Ring", "Pacifism", "Forest"];
            enter_looks(t, n, may_take(4), &yes, &no);
        }),
        // "... You may reveal a Goblin, Swamp, or Mountain card ..."
        ("Eclipsed Boggart", |t, n| {
            let yes = [
                "Mogg Fanatic",
                "Swamp",
                "Mountain",
                "Tarfire",
                "Overgrown Tomb",
            ];
            let no = ["Forest", "Island", "Plains", "Llanowar Elves"];
            enter_looks(t, n, may_take(4), &yes, &no);
        }),
        // "... You may reveal a Human card from among them and put it into your hand. Put the
        // rest on the bottom of your library in any order."
        ("Courageous Outrider", |t, n| {
            cr!("401.4");
            let l = Look {
                rest: Rest::Any,
                ..may_take(4)
            };
            let yes = ["Elite Vanguard", "Delver of Secrets", "Woodland Changeling"];
            let no = ["Human Frailty", "Llanowar Elves", "Forest", "Sol Ring"];
            enter_looks(t, n, l, &yes, &no);
        }),
        // "... You may reveal a Kithkin, Forest, or Plains card ..."
        ("Eclipsed Kithkin", |t, n| {
            let yes = [
                "Kithkin Zealot",
                "Forest",
                "Plains",
                "Dryad Arbor",
                "Hallowed Fountain",
            ];
            let no = ["Island", "Swamp", "Mountain", "Elite Vanguard"];
            enter_looks(t, n, may_take(4), &yes, &no);
        }),
        // "... You may reveal a Merfolk, Plains, or Island card ..."
        ("Eclipsed Merrow", |t, n| {
            let yes = [
                "Coral Merfolk",
                "Plains",
                "Island",
                "Merrow Commerce",
                "Steam Vents",
            ];
            let no = ["Forest", "Swamp", "Mountain", "Air Elemental"];
            enter_looks(t, n, may_take(4), &yes, &no);
        }),
        // "... You may reveal an Elemental, Island, or Mountain card ..."
        ("Eclipsed Flamekin", |t, n| {
            let yes = [
                "Air Elemental",
                "Island",
                "Mountain",
                "Eyes of the Wisent",
                "Blood Crypt",
            ];
            let no = ["Forest", "Swamp", "Plains", "Coral Merfolk"];
            enter_looks(t, n, may_take(4), &yes, &no);
        }),
        // "... You may reveal an Elf, Swamp, or Forest card ..."
        ("Eclipsed Elf", |t, n| {
            let yes = [
                "Elvish Archers",
                "Swamp",
                "Forest",
                "Eyeblight's Ending",
                "Temple Garden",
            ];
            let no = ["Island", "Mountain", "Plains", "Kithkin Zealot"];
            enter_looks(t, n, may_take(4), &yes, &no);
        }),
        // "... You may reveal a noncreature, nonland card from among them and put it into your
        // hand. Put the rest on the bottom of your library in any order."
        ("Spock, Always Your Friend", |t, n| {
            let l = Look {
                rest: Rest::Any,
                ..may_take(4)
            };
            let yes = ["Shock", "Sol Ring", "Jace Beleren", "Smuggler's Copter"];
            let no = ["Forest", "Grizzly Bears", "Memnite", "Dryad Arbor"];
            enter_looks(t, n, l, &yes, &no);
        }),
        // "... You may reveal an artifact card ..."
        ("Casey Jones, Jury-Rig Justiciar", |t, n| {
            let yes = ["Sol Ring", "Memnite", "Smuggler's Copter"];
            let no = ["Forest", "Grizzly Bears", "Glorious Anthem", "Shock"];
            enter_looks(t, n, may_take(4), &yes, &no);
        }),
        // "... You may reveal an artifact or enchantment card ..."
        ("Arcanist's Owl", |t, n| {
            let yes = [
                "Sol Ring",
                "Glorious Anthem",
                "Memnite",
                "Courser of Kruphix",
            ];
            let no = ["Forest", "Grizzly Bears", "Jace Beleren", "Shock"];
            enter_looks(t, n, may_take(4), &yes, &no);
        }),
        // "... You may reveal an artifact or Pirate card ..."
        ("Staunch Crewmate", |t, n| {
            let yes = ["Sol Ring", "Ruin Raider", "Memnite", "Woodland Changeling"];
            let no = [
                "Forest",
                "Grizzly Bears",
                "Glorious Anthem",
                "Coral Merfolk",
            ];
            enter_looks(t, n, may_take(4), &yes, &no);
        }),
    ]);
}

#[test]
fn vg6e_look_enters_six_or_seven() {
    cases(&[
        // "When Siona enters, look at the top seven cards of your library. You may reveal an
        // Aura card from among them and put it into your hand. Put the rest on the bottom of
        // your library in a random order."
        ("Siona, Captain of the Pyleas", |t, n| {
            let yes = ["Pacifism", "Rancor", "Howl of the Hunt"];
            let no = [
                "Glorious Anthem",
                "Bonesplitter",
                "Forest",
                "Courser of Kruphix",
                "Shock",
            ];
            enter_looks(t, n, may_take(7), &yes, &no);
        }),
        // "... look at the top seven cards of your library. You may reveal an Equipment or
        // Vehicle card ..."
        ("Astor, Bearer of Blades", |t, n| {
            let yes = ["Bonesplitter", "Smuggler's Copter", "The Regalia"];
            let no = [
                "Sol Ring",
                "Memnite",
                "Pacifism",
                "Wurmwall Sweeper",
                "Forest",
            ];
            enter_looks(t, n, may_take(7), &yes, &no);
        }),
        // "When this artifact enters, look at the top six cards of your library. You may put a
        // land card from among them onto the battlefield tapped. Put the rest on the bottom in
        // a random order."
        ("Kaslem's Stonetree // Kaslem's Strider", |t, n| {
            let l = Look {
                to: To::Tapped,
                show: Show::None,
                ..may_take(6)
            };
            let yes = ["Forest", "Wastes", "Dryad Arbor"];
            let no = [
                "Grizzly Bears",
                "Rampant Growth",
                "Kazandu Mammoth",
                "Sol Ring",
            ];
            enter_looks(t, n, l, &yes, &no);
        }),
        // "When this creature enters, look at the top six cards of your library. You may reveal
        // a land card from among them and put it into your hand. ..."
        ("Floriferous Vinewall", |t, n| {
            let yes = ["Forest", "Evolving Wilds", "Dryad Arbor"];
            let no = [
                "Grizzly Bears",
                "Rampant Growth",
                "Kazandu Mammoth",
                "Sol Ring",
            ];
            enter_looks(t, n, may_take(6), &yes, &no);
        }),
        // "... look at the top six cards of your library. You may reveal an artifact or
        // enchantment card ... If you didn't put a card into your hand this way, put a +1/+1
        // counter on this creature."
        ("Rosecot Knight", |t, n| {
            let l = Look {
                or: &["Rosecot Knight@0 +1/+1=1", "Rosecot Knight@0 4/5"],
                ..may_take(6)
            };
            let yes = [
                "Sol Ring",
                "Glorious Anthem",
                "Memnite",
                "Courser of Kruphix",
            ];
            let no = ["Forest", "Grizzly Bears", "Jace Beleren", "Shock"];
            enter_looks(t, n, l, &yes, &no);
        }),
    ]);
}
