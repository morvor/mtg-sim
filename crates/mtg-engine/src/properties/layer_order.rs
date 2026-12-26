//! Layer order-independence (CR 613.7, 613.8; `docs/PROPERTIES.md`, property 10): the
//! characteristics of every object depend on timestamps and dependencies, never on the
//! order in which the engine happens to list objects and effects. The lists of permanents,
//! exiled cards, objects in the command zone and continuous effects are put in another order
//! on a copy of the game (every object and effect keeps its timestamp), the characteristics
//! are computed again, and every object must have the ones it had.
//!
//! What the characteristics should *be* is for the layer comparison with the independent
//! reference (`mtg-tools layers-diff`); this also covers the states that comparison can't
//! translate.

use crate::ability::{without_ability_uids, Ability};
use crate::acquired_links::ACQUIRED_LINK_BASE;
use crate::game::Game;
use crate::types::ObjectId;
use rand::seq::SliceRandom;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

/// What [`check`] compared.
#[derive(Clone, Copy, Debug, Default)]
pub struct Compared {
    pub objects: u64,
    /// Continuous effects and permanents whose order was changed.
    pub effects: u64,
    pub permanents: u64,
}

/// Every object's characteristics and controller, as text.
fn characteristics(g: &Game) -> Vec<(ObjectId, String)> {
    g.live_objects()
        .into_iter()
        .map(|id| {
            let o = g.obj(id);
            // An object's abilities have no order. Those an effect lets it have ("has all
            // activated abilities of all lands") are listed, and their links numbered, as
            // the engine finds what has them.
            let mut chars = o.chars.clone();
            let abilities = std::mem::take(&mut chars.abilities);
            without_ability_uids(|| {
                let gained = |a: &Ability| a.link >= ACQUIRED_LINK_BASE;
                let one = |a: &Ability| {
                    let text = format!("{a:?}");
                    match gained(a) {
                        true => text.replace(&format!("link: {}", a.link), "link: gained"),
                        false => text,
                    }
                };
                // Each with those a gained link links it to.
                let linked = |a: &Ability| {
                    let same = |b: &&Ability| gained(a) && b.link == a.link;
                    let mut v: Vec<String> = abilities.iter().filter(same).map(one).collect();
                    v.sort();
                    format!("{} {v:?}", one(a))
                };
                let mut abilities: Vec<String> = abilities.iter().map(linked).collect();
                abilities.sort();
                (id, format!("{:?} {chars:?} {abilities:?}", o.controller))
            })
        })
        .collect()
}

/// Compares the characteristics computed with the lists in `orders` other orders: the reverse
/// one, then random ones.
pub fn check(g: &Game, seed: u64, orders: u32) -> Result<Compared, String> {
    let mut base = g.clone();
    base.set_agents(vec![]);
    base.observer = None;
    base.dirty = true;
    base.recompute();
    let mut expected = characteristics(&base);
    expected.sort();
    let mut done = Compared::default();
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    for n in 0..orders {
        let mut c = base.clone();
        if n == 0 {
            c.battlefield.reverse();
            c.exile.reverse();
            c.command.reverse();
            c.effects.reverse();
        } else {
            c.battlefield.shuffle(&mut rng);
            c.exile.shuffle(&mut rng);
            c.command.shuffle(&mut rng);
            c.effects.shuffle(&mut rng);
        }
        c.dirty = true;
        c.recompute();
        let mut now = characteristics(&c);
        now.sort();
        done.objects += now.len() as u64;
        done.effects += c.effects.len() as u64;
        done.permanents += c.battlefield.len() as u64;
        if let Some((a, b)) = expected.iter().zip(&now).find(|(a, b)| a != b) {
            let order = if n == 0 { "reversed" } else { "shuffled" };
            return Err(format!(
                "turn {}: {} has other characteristics with the effects and permanents {order} \
                 (CR 613.7): {}",
                g.turn.number,
                g.obj(a.0).chars.name,
                super::agent::first_difference_text(&a.1, &b.1)
            ));
        }
        if expected.len() != now.len() {
            return Err("the objects differ".into());
        }
    }
    Ok(done)
}
