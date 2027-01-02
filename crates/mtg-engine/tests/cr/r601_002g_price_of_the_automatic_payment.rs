//! What the automatic payment of mana takes for a price (register `automatic-mana-payment`): a
//! mana ability that costs mana is used where the payment without it costs more than tapping, as
//! few permanents as possible are sacrificed, and what a land does to its controller as it
//! becomes tapped, or is tapped for mana, counts as the damage its own ability would deal.

use crate::r105_util::card_from_text;
use crate::r601_audit_common::*;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Casts `card` with `board`, in every rotation of its order. Returns what was tapped and what
/// left the battlefield, sorted, and the life lost once the abilities that triggered are
/// resolved; the same each time.
fn paid(card: &str, board: &[&str]) -> (Vec<String>, Vec<String>, i32) {
    let mut board = board.to_vec();
    let mut results = vec![];
    for _ in 0..board.len() {
        board.rotate_right(1);
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let mine: Vec<ObjectId> = board.iter().map(|n| t.battlefield(P0, n)).collect();
        let c = t.hand(P0, card);
        t.cast(P0, c).go();
        let named = |f: &dyn Fn(ObjectId) -> bool| {
            let all = mine.iter().zip(&board).filter(|(o, _)| f(**o));
            let mut v: Vec<String> = all.map(|(_, n)| n.to_string()).collect();
            v.sort();
            v
        };
        let gone = named(&|o| !t.on_battlefield(o));
        let tapped = named(&|o| t.on_battlefield(o) && is_tapped(&t, o));
        // The abilities triggered are above the spell.
        t.settle();
        while t.stack_len() > 1 {
            t.resolve();
        }
        results.push((tapped, gone, 20 - t.life(P0)));
    }
    results.dedup();
    assert_eq!(results.len(), 1, "{card}: {results:?}");
    results.remove(0)
}

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| s.to_string()).collect()
}

/// Zealous Persecution ({W}{B}): the Plains' {W} for Fetid Heath's {W}{B} ("{W/B}, {T}: Add
/// {W}{W}, {W}{B}, or {B}{B}.") rather than anything dearer.
#[test]
fn a_filter_land_is_used_rather_than_a_dearer_payment() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    for dear in [
        "Blood Pet",
        "Lotus Petal",
        "Mana Confluence",
        "City of Brass",
    ] {
        assert_eq!(
            paid("Zealous Persecution", &["Plains", "Fetid Heath", dear]),
            (names(&["Fetid Heath", "Plains"]), vec![], 0),
            "{dear}"
        );
    }
    // Nor is life paid for a Phyrexian symbol ({1}{B/P}).
    assert_eq!(
        paid("Vault Skirge", &["Plains", "Fetid Heath"]),
        (names(&["Fetid Heath", "Plains"]), vec![], 0)
    );
    // Nor does a filter help that pays only the {1} (Azorius Signet: "{1}, {T}: Add {W}{U}."):
    // life pays for the {B/P}, before Blood Pet is sacrificed for it.
    assert_eq!(
        paid("Vault Skirge", &["Wastes", "Azorius Signet"]),
        (names(&["Wastes"]), vec![], 2)
    );
    assert_eq!(
        paid("Vault Skirge", &["Wastes", "Azorius Signet", "Blood Pet"]),
        (names(&["Wastes"]), vec![], 2)
    );
    // What pays for the filter land isn't dearer in another way: {W}{W} for 1 life with Mana
    // Confluence's mana for it, not for a creature sacrificed instead of the 2 life without it.
    let confluence = "Mana Confluence";
    let board = ["Fetid Heath", confluence, confluence, "Blood Pet"];
    assert_eq!(
        paid("White Knight", &board),
        (names(&["Fetid Heath", confluence]), vec![], 1)
    );
    // Nor is an artifact sacrificed to Krark-Clan Ironworks ("Sacrifice an artifact: Add {C}{C}.")
    // for the {1} of Initiates of the Ebon Hand ("{1}: Add {B}.") instead of that life.
    let ironworks = ["Krark-Clan Ironworks", "Ornithopter"];
    let board = [
        confluence,
        "Initiates of the Ebon Hand",
        ironworks[0],
        ironworks[1],
    ];
    assert_eq!(
        paid("Dark Ritual", &board),
        (names(&[confluence]), vec![], 1)
    );
    // Lands alone pay as before, without it.
    assert_eq!(
        paid("Zealous Persecution", &["Plains", "Fetid Heath", "Swamp"]),
        (names(&["Plains", "Swamp"]), vec![], 0)
    );
}

/// The cost of the filter is paid with what's given up anyway: for {1}{W}{B}, Blood Vassal's
/// {B}{B} ("Sacrifice this creature: Add {B}{B}.") pays the {1} of Orzhov Signet ("{1}, {T}: Add
/// {W}{B}.") as well as the spell's. A land that pays with the Vassal alone isn't needed, nor
/// Elves of Deep Shadow, which don't.
#[test]
fn a_filter_is_paid_for_with_what_is_given_up_anyway() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    for dear in ["Mana Confluence", "City of Brass", "Elves of Deep Shadow"] {
        let kambal = "Kambal, Consul of Allocation";
        assert_eq!(
            paid(kambal, &["Orzhov Signet", dear, "Blood Vassal"]),
            (names(&["Orzhov Signet"]), names(&["Blood Vassal"]), 0),
            "{dear}"
        );
    }
}

/// Night's Whisper ({1}{B}): Blood Vassal ("Sacrifice this creature: Add {B}{B}.") alone, not
/// two Blood Pets.
#[test]
fn one_permanent_is_sacrificed_rather_than_two() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    let whisper = "Night's Whisper";
    let vassal = names(&["Blood Vassal"]);
    assert_eq!(
        paid(whisper, &["Blood Pet", "Blood Pet", "Blood Vassal"]),
        (vec![], vassal.clone(), 0)
    );
    // Nor one and a point of damage.
    let brass = "City of Brass";
    assert_eq!(
        paid(whisper, &["Blood Pet", "Blood Pet", "Blood Vassal", brass]),
        (vec![], vassal.clone(), 0)
    );
    // One and another point of damage, or of life, rather than two, where a land that deals one
    // pays the {G} of {1}{B}{G} anyway: what the player survives comes before a sacrifice.
    for second in [brass, "Mana Confluence"] {
        let board = [brass, second, "Blood Pet", "Blood Pet"];
        let (_, gone, life) = paid("Varolz, the Scar-Striped", &board);
        assert_eq!((gone, life), (names(&["Blood Pet"]), 2), "{second}");
    }
    // A land that pays half of it: one either way.
    let (tapped, gone, _) = paid(whisper, &["Wastes", "Blood Pet", "Blood Pet"]);
    assert_eq!((tapped, gone), (names(&["Wastes"]), names(&["Blood Pet"])));
    // Others than the one with the ability: {2} is one creature with Ashnod's Altar ("Sacrifice
    // a creature: Add {C}{C}."), two Goblins with Skirk Prospector ("Sacrifice a Goblin: Add
    // {R}.").
    let goblins = ["Skirk Prospector", "Goblin Piker", "Goblin Piker"];
    for altar_first in [false, true] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let altar = "Ashnod's Altar";
        let before = altar_first.then(|| t.battlefield(P0, altar));
        let goblins = goblins.map(|n| t.battlefield(P0, n));
        before.unwrap_or_else(|| t.battlefield(P0, altar));
        let stone = t.hand(P0, "Mind Stone");
        t.cast(P0, stone).go();
        let left = goblins.iter().filter(|g| t.on_battlefield(**g)).count();
        assert_eq!(left, 2, "{altar_first}");
    }
}

/// City of Brass ("Whenever this land becomes tapped, it deals 1 damage to you."): its mana
/// costs 1 damage, as Caves of Koilos' {W} or {B} does.
#[test]
fn the_damage_a_land_deals_as_it_becomes_tapped_is_a_price_of_its_mana() {
    cr!("601.2g", "605.3a");
    interp!("automatic-mana-payment");
    ruling!(
        "City of Brass",
        "The first ability triggers no matter how the land becomes tapped."
    );
    assert_eq!(
        paid(
            "Zealous Persecution",
            &["Scrubland", "Savannah", "City of Brass"]
        ),
        (names(&["Savannah", "Scrubland"]), vec![], 0)
    );
    // Something else has to be given up here ({W}{B}{B}): the damage, before the Pet.
    let board = ["Scrubland", "Savannah", "City of Brass", "Blood Pet"];
    assert_eq!(
        paid("Souls of the Faultless", &board),
        (
            names(&["City of Brass", "Savannah", "Scrubland"]),
            vec![],
            1
        )
    );
    // It's used rather than a sacrifice where Caves of Koilos is, and only there.
    let beside_a_pet = |land: &str| {
        let (tapped, gone, life) = paid("Carnophage", &[land, "Blood Pet"]);
        (tapped.len(), gone, life)
    };
    assert_eq!(
        beside_a_pet("City of Brass"),
        beside_a_pet("Caves of Koilos")
    );
    // Beside creatures too, as beside a pain land.
    for creature in ["Birds of Paradise", "Elves of Deep Shadow"] {
        let (tapped, _, _) = paid("Village Rites", &["City of Brass", creature, "Swamp"]);
        assert!(!tapped.contains(&"City of Brass".to_string()));
    }
    let (tapped, _, life) = paid("Dark Ritual", &["City of Brass", "Birds of Paradise"]);
    assert_eq!((tapped, life), (names(&["Birds of Paradise"]), 0));
    // What has to be tapped is: one of two where one will do, and nothing is refused at 1 life.
    let (tapped, _, life) = paid(
        "Zealous Persecution",
        &["City of Brass", "City of Brass", "Plains"],
    );
    assert_eq!((tapped, life), (names(&["City of Brass", "Plains"]), 1));
    let mut t = TestGame::new(2);
    t.set_step(P0, Step::PrecombatMain);
    t.g.players[P0.idx()].life = 1;
    t.battlefield(P0, "City of Brass");
    let ritual = t.hand(P0, "Dark Ritual");
    t.cast(P0, ritual).go();
}

/// The same from another permanent: Burning Earth ("Whenever a player taps a nonbasic land for
/// mana, this enchantment deals 1 damage to that player."), Manabarbs (any land) and Psychic
/// Venom ("Whenever enchanted land becomes tapped, this Aura deals 2 damage to that land's
/// controller."), but not from Barbflare Gremlin while it's untapped ("Whenever a player taps a
/// land for mana, if this creature is tapped, ..."), nor from what harms opponents only.
#[test]
fn damage_another_permanent_deals_for_tapping_a_land_is_a_price_too() {
    cr!("601.2g", "605.3a", "106.12");
    interp!("automatic-mana-payment");
    ruling!(
        "Burning Earth",
        "To tap a land for mana is to activate one of that land’s mana abilities that has {T} in its activation cost and produces mana as it resolves."
    );
    ruling!(
        "Psychic Venom",
        "Whenever the land is tapped for any reason, the ability triggers."
    );
    let elves = "Elves of Deep Shadow";
    let dual = ["Bayou", "Birds of Paradise"];
    for (enchantment, lands, tapped) in [
        ("Grizzly Bears", dual, "Bayou"),
        ("Burning Earth", dual, "Birds of Paradise"),
        ("Burning Earth", ["Swamp", "Birds of Paradise"], "Swamp"),
        (
            "Manabarbs",
            ["Swamp", "Birds of Paradise"],
            "Birds of Paradise",
        ),
        // 1 damage either way.
        ("Manabarbs", ["Swamp", elves], "Swamp"),
        ("Barbflare Gremlin", dual, "Bayou"),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, enchantment);
        let mine = lands.map(|n| t.battlefield(P0, n));
        let ritual = t.hand(P0, "Dark Ritual");
        t.cast(P0, ritual).go();
        for (o, n) in mine.iter().zip(lands) {
            assert_eq!(is_tapped(&t, *o), n == tapped, "{enchantment}: {n}");
        }
    }
    // (No printed card deals damage to its controller's opponents alone for this.)
    let text = "Whenever an opponent taps a land for mana, ~ deals 1 damage to that player.";
    for (controller, tapped) in [(P0, "Bayou"), (P1, "Birds of Paradise")] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let barbs = card_from_text("Test Barbs", "{2}{R}", "Enchantment", None, text);
        t.custom(controller, barbs, Zone::Battlefield);
        let mine = dual.map(|n| t.battlefield(P0, n));
        let ritual = t.hand(P0, "Dark Ritual");
        t.cast(P0, ritual).go();
        for (o, n) in mine.iter().zip(dual) {
            assert_eq!(is_tapped(&t, *o), n == tapped, "{controller:?}: {n}");
        }
    }
    for venom_first in [false, true] {
        let mut t = TestGame::new(2);
        let swamps = t.lands(P0, "Swamp", 2);
        t.set_step(P1, Step::PrecombatMain);
        t.lands(P1, "Island", 2);
        let venom = t.hand(P1, "Psychic Venom");
        let on = swamps[usize::from(!venom_first)];
        t.cast(P1, venom).target(on).go();
        t.resolve_all();
        t.set_step(P0, Step::PrecombatMain);
        let ritual = t.hand(P0, "Dark Ritual");
        t.cast(P0, ritual).go();
        assert!(!is_tapped(&t, on));
    }
}

/// Haunting Wind ("Whenever an artifact becomes tapped or a player activates an artifact's
/// ability without {T} in its activation cost, this enchantment deals 1 damage to that
/// artifact's controller.") and Overabundance ("Whenever a player taps a land for mana, that
/// player adds one mana of any type that land produced, and this enchantment deals 1 damage to
/// the player.", a mana ability itself).
#[test]
fn so_is_the_damage_of_a_trigger_on_tapping_among_others_and_of_a_mana_ability() {
    cr!("601.2g", "605.1b", "605.3a", "106.12a");
    interp!("automatic-mana-payment");
    for (enchantment, other, tapped) in [
        ("Haunting Wind", "Alloy Myr", "Birds of Paradise"),
        ("Overabundance", "Swamp", "Birds of Paradise"),
        ("Overabundance", "Elves of Deep Shadow", "Birds of Paradise"),
        ("Haunting Wind", "Swamp", "Swamp"),
    ] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.battlefield(P1, enchantment);
        let mine = [other, "Birds of Paradise"].map(|n| (n, t.battlefield(P0, n)));
        let ritual = t.hand(P0, "Dark Ritual");
        t.cast(P0, ritual).go();
        for (n, o) in mine {
            assert_eq!(is_tapped(&t, o), n == tapped, "{enchantment}: {n}");
        }
        assert_eq!(t.life(P0), 20);
    }
}

/// A triggered mana ability resolves as the mana is made, so its damage is dealt before life
/// is paid: with Overabundance, a Wastes for Dismember's {1} ({1}{B/P}{B/P}) leaves 3 life of 4.
#[test]
fn a_triggered_mana_ability_deals_its_damage_before_life_is_paid() {
    cr!("601.2g", "601.2h", "605.4a", "119.4");
    ruling!(
        "Overabundance",
        "There is no chance to respond to it in order to prevent the damage."
    );
    for life in [4, 5, 6] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        t.g.players[P0.idx()].life = life;
        t.battlefield(P1, "Overabundance");
        let bears = t.battlefield(P1, "Grizzly Bears");
        t.battlefield(P0, "Wastes");
        let dismember = t.hand(P0, "Dismember");
        let offered = can_cast(&mut t, P0, dismember, CastMethod::Normal);
        assert_eq!(offered, life > 4, "{life}");
        if life == 6 {
            t.cast(P0, dismember).target(bears).go();
            assert_eq!(t.life(P0), 1);
        }
    }
}

/// X paid with mana of several colors is paid in an order of its own (Soul Burn, {X}{2}{B}:
/// "Spend only black and/or red mana on X."), the damage counted there too: with a Swamp and
/// two Wastes for the rest, X = 1 is Birds of Paradise's rather than City of Brass's.
#[test]
fn the_damage_is_a_price_of_mana_for_x_too() {
    cr!("107.3a", "601.2g", "605.3a");
    interp!("automatic-mana-payment");
    for (land, tapped) in [("City of Brass", false), ("Badlands", true)] {
        let mut t = TestGame::new(2);
        t.set_step(P0, Step::PrecombatMain);
        let land = t.battlefield(P0, land);
        let birds = t.battlefield(P0, "Birds of Paradise");
        t.battlefield(P0, "Swamp");
        t.lands(P0, "Wastes", 2);
        let burn = t.hand(P0, "Soul Burn");
        t.cast(P0, burn).x(1).target(P1).go();
        assert_eq!([land, birds].map(|o| is_tapped(&t, o)), [tapped, !tapped]);
    }
}
