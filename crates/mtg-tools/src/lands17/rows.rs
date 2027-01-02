//! A game of 17lands' replay data: one row, a few dozen columns for each half-turn.
//!
//! The columns are named `<user|oppo>_turn_<N>_<what>`: whose turn it is, which of that
//! player's turns (up to 30), and what; an `<what>` about one player's things names the
//! player too (`user_mana_spent`, `eot_oppo_creatures_in_play`). The logging player ("user") is
//! player 0 here, the opponent player 1. Lists of cards and abilities are Arena's ids with
//! `|` between them. The row also has the draft's id and time: they aren't read.

use super::board::counts;
use super::csv::Record;
use std::collections::BTreeMap;

/// The turns of a player that have columns.
pub const TURNS: usize = 30;

/// What one half-turn's columns say. `[x; 2]` is by player.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HalfTurn {
    /// Whose turn it is.
    pub active: usize,
    /// Which of that player's turns (from 1).
    pub number: usize,
    pub lands_played: Vec<u32>,
    /// Permanent spells the active player cast. The other player's (with flash) aren't told.
    pub creatures_cast: Vec<u32>,
    pub noncreatures_cast: Vec<u32>,
    pub instants_cast: [Vec<u32>; 2],
    /// The activated and triggered abilities each player had on the stack.
    pub abilities: [Vec<u32>; 2],
    pub attacked: Vec<u32>,
    pub blocked: Vec<u32>,
    pub unblocked: Vec<u32>,
    pub blocking: Vec<u32>,
    /// Whether those four lists repeated something ([`HalfTurn::drop_repeated`]).
    pub repeated: bool,
    pub killed_combat: [Vec<u32>; 2],
    pub killed_other: [Vec<u32>; 2],
    pub discarded: Vec<u32>,
    /// The cards the user drew in a turn of theirs, in order. (Of the opponent's turns only how
    /// many is told.)
    pub drawn: Vec<u32>,
    pub mana: [f64; 2],
    /// At the end of the turn.
    pub lands: [Vec<u32>; 2],
    pub creatures: [Vec<u32>; 2],
    pub noncreatures: [Vec<u32>; 2],
    pub life: [f64; 2],
    /// The user's hand, and how many cards the opponent's has.
    pub hand: Vec<u32>,
    pub opponent_hand: f64,
}

impl HalfTurn {
    /// Changes every card id.
    pub fn map_cards(&mut self, f: impl Fn(u32) -> u32) {
        let lists = [
            &mut self.lands_played,
            &mut self.creatures_cast,
            &mut self.noncreatures_cast,
            &mut self.attacked,
            &mut self.blocked,
            &mut self.unblocked,
            &mut self.blocking,
            &mut self.discarded,
            &mut self.drawn,
            &mut self.hand,
        ];
        let of_each = [
            &mut self.instants_cast,
            &mut self.killed_combat,
            &mut self.killed_other,
            &mut self.lands,
            &mut self.creatures,
            &mut self.noncreatures,
        ];
        for v in lists.into_iter().chain(of_each.into_iter().flatten()) {
            v.iter_mut().for_each(|x| *x = f(*x));
        }
    }
    /// Drops what the lists of attackers and blockers repeat: they are of every combat of the
    /// turn, and sometimes of one combat twice or more. No more of a card are kept than were
    /// there at some time in the half-turn. (Of one that never was, as far as the columns
    /// tell, all are.) How many were dropped.
    pub fn drop_repeated(&mut self, before: &HalfTurn) -> usize {
        let (a, d) = (self.active, 1 - self.active);
        let most = [a, d].map(|p| {
            let came = self.cast(p).into_iter();
            let came = came.chain(self.lands_played.iter().copied().filter(|_| p == a));
            let died = (self.killed_combat[p].iter()).chain(&self.killed_other[p]);
            let mut most = counts(before.board(p).chain(came));
            for (x, n) in counts(self.board(p).chain(died.copied())) {
                let m = most.entry(x).or_default();
                *m = n.max(*m);
            }
            most
        });
        let mut dropped = 0;
        for (list, most) in [
            (&mut self.attacked, &most[0]),
            (&mut self.blocked, &most[0]),
            (&mut self.unblocked, &most[0]),
            (&mut self.blocking, &most[1]),
        ] {
            let mut seen: BTreeMap<u32, usize> = BTreeMap::new();
            let n = list.len();
            list.retain(|x| {
                let k = seen.entry(*x).or_default();
                *k += 1;
                most.get(x).is_none_or(|m| *k <= *m)
            });
            dropped += n - list.len();
        }
        self.repeated = dropped > 0;
        dropped
    }
    /// The permanents a player has at the end of the turn.
    pub fn board(&self, player: usize) -> impl Iterator<Item = u32> + '_ {
        [&self.lands, &self.creatures, &self.noncreatures]
            .into_iter()
            .flat_map(move |v| v[player].iter().copied())
    }
    /// The spells a player cast that the columns tell of.
    pub fn cast(&self, player: usize) -> Vec<u32> {
        let mut out = self.instants_cast[player].clone();
        if player == self.active {
            out.extend(self.creatures_cast.iter().chain(&self.noncreatures_cast));
        }
        out
    }
}

/// A game.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Game {
    /// In the order played.
    pub turns: Vec<HalfTurn>,
}

/// What a column fills in.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Field {
    LandsPlayed,
    CreaturesCast,
    NoncreaturesCast,
    Instants(usize),
    Abilities(usize),
    Attacked,
    Blocked,
    Unblocked,
    Blocking,
    KilledCombat(usize),
    KilledOther(usize),
    Discarded,
    Drawn,
    Mana(usize),
    Lands(usize),
    Creatures(usize),
    Noncreatures(usize),
    Life(usize),
    Hand,
    OpponentHand,
}

fn field(what: &str) -> Option<Field> {
    use Field::*;
    let (eot, rest) = match what.strip_prefix("eot_") {
        Some(r) => (true, r),
        None => (false, what),
    };
    // Whose, for the columns that say so.
    let (p, rest) = match (rest.strip_prefix("user_"), rest.strip_prefix("oppo_")) {
        (Some(r), _) => (Some(0), r),
        (_, Some(r)) => (Some(1), r),
        _ => (None, rest),
    };
    Some(match (eot, p, rest) {
        (false, None, "lands_played") => LandsPlayed,
        (false, None, "creatures_cast") => CreaturesCast,
        (false, None, "non_creatures_cast") => NoncreaturesCast,
        (false, None, "creatures_attacked") => Attacked,
        (false, None, "creatures_blocked") => Blocked,
        (false, None, "creatures_unblocked") => Unblocked,
        (false, None, "creatures_blocking") => Blocking,
        (false, None, "cards_discarded") => Discarded,
        (false, None, "cards_drawn") => Drawn,
        (false, Some(p), "instants_sorceries_cast") => Instants(p),
        (false, Some(p), "abilities") => Abilities(p),
        (false, Some(p), "creatures_killed_combat") => KilledCombat(p),
        (false, Some(p), "creatures_killed_non_combat") => KilledOther(p),
        (false, Some(p), "mana_spent") => Mana(p),
        (true, Some(p), "lands_in_play") => Lands(p),
        (true, Some(p), "creatures_in_play") => Creatures(p),
        (true, Some(p), "non_creatures_in_play") => Noncreatures(p),
        (true, Some(p), "life") => Life(p),
        (true, Some(0), "cards_in_hand") => Hand,
        (true, Some(1), "cards_in_hand") => OpponentHand,
        _ => return None,
    })
}

/// The columns read, from a file's header.
pub struct Columns {
    on_play: usize,
    num_turns: usize,
    /// Each column, with the half-turn it's about: (whose, turn - 1).
    turns: Vec<(usize, usize, usize, Field)>,
}

impl Columns {
    /// `None` when it isn't the header of a file of replay data.
    pub fn new(header: &Record) -> Option<Columns> {
        let mut turns = Vec::new();
        let (mut on_play, mut num_turns) = (None, None);
        for (i, name) in header.iter().enumerate() {
            match name {
                "on_play" => on_play = Some(i),
                "num_turns" => num_turns = Some(i),
                _ => {}
            }
            let (whose, rest) = match (
                name.strip_prefix("user_turn_"),
                name.strip_prefix("oppo_turn_"),
            ) {
                (Some(r), _) => (0, r),
                (_, Some(r)) => (1, r),
                _ => continue,
            };
            let Some((n, what)) = rest.split_once('_') else {
                continue;
            };
            let (Ok(n), Some(f)) = (n.parse::<usize>(), field(what)) else {
                continue;
            };
            if (1..=TURNS).contains(&n) {
                turns.push((i, whose, n - 1, f));
            }
        }
        (!turns.is_empty()).then_some(Columns {
            on_play: on_play?,
            num_turns: num_turns?,
            turns,
        })
    }

    /// Reads a game. Only as many turns as it lasted.
    pub fn game(&self, row: &Record) -> Game {
        let lasted = number(row.get(self.num_turns)) as usize;
        let lasted = lasted.clamp(0, TURNS);
        let first = match row.get(self.on_play) {
            "True" => 0,
            _ => 1,
        };
        // In the order played: the first player's turn n, then the other's.
        let mut turns: Vec<HalfTurn> = (0..lasted * 2)
            .map(|i| HalfTurn {
                active: if i % 2 == 0 { first } else { 1 - first },
                number: i / 2 + 1,
                ..Default::default()
            })
            .collect();
        for &(i, whose, n, f) in &self.turns {
            let at = n * 2 + usize::from(whose != first);
            let Some(t) = turns.get_mut(at) else { continue };
            let cell = row.get(i);
            if cell.is_empty() {
                continue;
            }
            use Field::*;
            let list = match f {
                LandsPlayed => &mut t.lands_played,
                CreaturesCast => &mut t.creatures_cast,
                NoncreaturesCast => &mut t.noncreatures_cast,
                Instants(p) => &mut t.instants_cast[p],
                Abilities(p) => &mut t.abilities[p],
                Attacked => &mut t.attacked,
                Blocked => &mut t.blocked,
                Unblocked => &mut t.unblocked,
                Blocking => &mut t.blocking,
                KilledCombat(p) => &mut t.killed_combat[p],
                KilledOther(p) => &mut t.killed_other[p],
                Discarded => &mut t.discarded,
                // (How many, in an opponent's turn.)
                Drawn if whose == 1 => continue,
                Drawn => &mut t.drawn,
                Lands(p) => &mut t.lands[p],
                Creatures(p) => &mut t.creatures[p],
                Noncreatures(p) => &mut t.noncreatures[p],
                Hand => &mut t.hand,
                Mana(p) => {
                    t.mana[p] = number(cell);
                    continue;
                }
                Life(p) => {
                    t.life[p] = number(cell);
                    continue;
                }
                OpponentHand => {
                    t.opponent_hand = number(cell);
                    continue;
                }
            };
            list.extend(cell.split('|').filter_map(|x| x.parse::<u32>().ok()));
        }
        // The game may have ended in the first player's turn.
        if let Some(t) = turns.last() {
            let nothing = HalfTurn {
                active: t.active,
                number: t.number,
                ..Default::default()
            };
            if *t == nothing {
                turns.pop();
            }
        }
        Game { turns }
    }
}

fn number(cell: &str) -> f64 {
    cell.parse().unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::super::csv::Reader;
    use super::*;

    #[test]
    fn a_row_is_a_game_in_the_order_played() {
        let text =
            "draft_id,on_play,num_turns,user_turn_1_lands_played,user_turn_1_creatures_cast,\
            user_turn_1_oppo_mana_spent,user_turn_1_eot_user_creatures_in_play,\
            user_turn_1_eot_oppo_cards_in_hand,oppo_turn_1_oppo_instants_sorceries_cast,\
            oppo_turn_1_user_abilities,oppo_turn_1_eot_oppo_life,user_turn_2_lands_played,\
            user_turn_1_cards_drawn,oppo_turn_1_cards_drawn,\"deck_A, B\"\n\
            x,False,1,7,8|9,2.0,8|9|8,6.0,11,12|13,17.0,99,9|7,1,1\n\
            x,True,2,7,,,,,,,,99,,,1\n";
        let mut r = Reader::new(text.as_bytes());
        let cols = Columns::new(&r.read().unwrap().unwrap()).unwrap();
        let g = cols.game(&r.read().unwrap().unwrap());
        assert_eq!(g.turns.len(), 2, "turns past the last aren't read");
        let [theirs, mine] = &g.turns[..] else {
            panic!()
        };
        assert_eq!((theirs.active, theirs.number), (1, 1));
        assert_eq!(theirs.instants_cast, [vec![], vec![11]]);
        assert_eq!(theirs.abilities, [vec![12, 13], vec![]]);
        assert_eq!(theirs.life, [0.0, 17.0]);
        assert_eq!(theirs.cast(1), [11]);
        assert_eq!((mine.active, mine.number), (0, 1));
        assert_eq!(mine.mana, [0.0, 2.0]);
        assert_eq!(mine.cast(0), [8, 9]);
        assert_eq!(mine.board(0).collect::<Vec<_>>(), [8, 9, 8]);
        assert_eq!(mine.opponent_hand, 6.0);
        assert_eq!((&mine.drawn, &theirs.drawn), (&vec![9, 7], &vec![]));
        let g = cols.game(&r.read().unwrap().unwrap());
        // Nothing is told of the last half-turn: the game ended before it.
        let order: Vec<_> = g.turns.iter().map(|t| (t.active, t.number)).collect();
        assert_eq!(order, [(0, 1), (1, 1), (0, 2)]);
        assert_eq!(g.turns[2].lands_played, [99]);
    }

    #[test]
    fn an_attack_listed_twice_is_one() {
        let mut before = HalfTurn::default();
        before.creatures = [vec![1, 1, 2], vec![3]];
        // Two of card 1 and one of 2 attack; 4 was cast this turn; 5 is never on a board.
        let mut now = HalfTurn {
            creatures_cast: vec![4],
            attacked: vec![1, 1, 2, 4, 5, 5, 1, 1, 2, 4, 5, 5],
            blocked: vec![2, 2],
            unblocked: vec![1, 1, 4, 1, 1, 4],
            blocking: vec![3, 3],
            ..Default::default()
        };
        assert_eq!(now.drop_repeated(&before), 4 + 1 + 3 + 1);
        assert_eq!(now.attacked, [1, 1, 2, 4, 5, 5, 5, 5]);
        assert_eq!(now.blocked, [2]);
        assert_eq!(now.unblocked, [1, 1, 4]);
        assert_eq!(now.blocking, [3]);
        assert!(now.repeated);
        assert_eq!(now.drop_repeated(&before), 0);
        assert!(!now.repeated);
    }

    #[test]
    fn another_file_has_no_such_columns() {
        let mut r = Reader::new("id,text\n".as_bytes());
        assert!(Columns::new(&r.read().unwrap().unwrap()).is_none());
    }
}
