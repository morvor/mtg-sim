//! What the automatic payment of mana takes for a price (register `automatic-mana-payment`): a
//! mana ability that costs mana is used where the payment without it costs more than tapping, as
//! few permanents as possible are sacrificed, and what a land does to its controller as it
//! becomes tapped, or is tapped for mana, counts as the damage its own ability would deal.

use crate::r601_audit_common::*;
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
    // Lands alone pay as before, without it.
    assert_eq!(
        paid("Zealous Persecution", &["Plains", "Fetid Heath", "Swamp"]),
        (names(&["Plains", "Swamp"]), vec![], 0)
    );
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
    // A land that pays half of it: one either way.
    let (tapped, gone, _) = paid(whisper, &["Wastes", "Blood Pet", "Blood Pet"]);
    assert_eq!((tapped, gone), (names(&["Wastes"]), names(&["Blood Pet"])));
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
/// controller.").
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
