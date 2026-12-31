//! Rogozhin's universal Turing machine with 2 states and 18 symbols, as the paper "Magic: The
//! Gathering Is Turing Complete" (Churchill, Biderman, Herrick, FUN 2021) uses it, simulated on
//! its own: nothing here knows the engine. `turing_machine.rs` compares the paper's Magic
//! position with it (docs/turing-machine/README.md).
//!
//! The machine is written down twice, from the two halves of the paper's Table 2, and the tests
//! below check that both say the same: [`PROGRAM`] is Rogozhin's program in his notation, and
//! [`CARDS`] is what each of the 36 creatures says after its text is changed.

use std::collections::VecDeque;

/// The 18 symbols in the paper's order, in Rogozhin's notation: `>x` and `<x` are x with an arrow
/// to the right or to the left over it, and a final `'` is the subscript 1.
pub const SYMBOLS: [&str; 18] = [
    "1", ">1", "<1", ">1'", "<1'", "b", ">b", "<b", ">b'", "<b'", "b2", "b3", "c", ">c", "<c",
    ">c'", "<c'", "c2",
];

/// The creature types the paper has stand for the symbols, in the same order.
pub const PAPER_TYPES: [&str; 18] = [
    "Aetherborn",
    "Basilisk",
    "Cephalid",
    "Demon",
    "Elf",
    "Faerie",
    "Giant",
    "Harpy",
    "Illusion",
    "Juggernaut",
    "Kavu",
    "Leviathan",
    "Myr",
    "Noggle",
    "Orc",
    "Pegasus",
    "Rhino",
    "Sliver",
];

/// Any cell not written yet holds `<1`, the third symbol.
pub const BLANK: usize = 2;

/// Rogozhin's program: for each state, what's read, what's written, where the head moves, and
/// the next state.
pub const PROGRAM: [[&str; 18]; 2] = [
    [
        "1 c2 L1",
        ">1 <1' R1",
        "<1 c2 L1",
        ">1' 1 R1",
        "<1' >1' L1",
        "b <b R1",
        ">b <b' R1",
        "<b b L1",
        ">b' b R1",
        "<b' >b' L1",
        "b2 b3 L2",
        "b3 >b' L2",
        "c >1 L2",
        ">c <c R1",
        "<c >c' L1",
        ">c' <c' R2",
        "<c' HALT",
        "c2 <1 R1",
    ],
    [
        "1 <1 R2",
        ">1 <1 R2",
        "<1 >1 L2",
        ">1' <1' R2",
        "<1' 1 L2",
        "b b2 R1",
        ">b <b R2",
        "<b >b L2",
        ">b' <b' R2",
        "<b' >b L2",
        "b2 b R1",
        "b3 <b' R2",
        "c <c R2",
        ">c <c R2",
        "<c >c L2",
        ">c' c2 R2",
        "<c' c2 L1",
        "c2 c L2",
    ],
];

/// What the creatures of each half say: "whenever a [first] dies, create a 2/2 [color] [last]".
/// With "tapped" it's a Xathrid Necromancer, and otherwise a Rotlung Reanimator.
pub const CARDS: [[&str; 18]; 2] = [
    [
        "Aetherborn white Sliver",
        "Basilisk green Elf",
        "Cephalid white Sliver",
        "Demon green Aetherborn",
        "Elf white Demon",
        "Faerie green Harpy",
        "Giant green Juggernaut",
        "Harpy white Faerie",
        "Illusion green Faerie",
        "Juggernaut white Illusion",
        "Kavu tapped white Leviathan",
        "Leviathan tapped white Illusion",
        "Myr tapped white Basilisk",
        "Noggle green Orc",
        "Orc white Pegasus",
        "Pegasus tapped green Rhino",
        "Rhino blue Assassin",
        "Sliver green Cephalid",
    ],
    [
        "Aetherborn green Cephalid",
        "Basilisk green Cephalid",
        "Cephalid white Basilisk",
        "Demon green Elf",
        "Elf white Aetherborn",
        "Faerie tapped green Kavu",
        "Giant green Harpy",
        "Harpy white Giant",
        "Illusion green Juggernaut",
        "Juggernaut white Giant",
        "Kavu tapped green Faerie",
        "Leviathan green Juggernaut",
        "Myr green Orc",
        "Noggle green Orc",
        "Orc white Noggle",
        "Pegasus green Sliver",
        "Rhino tapped white Sliver",
        "Sliver white Myr",
    ],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    Left,
    Right,
}

/// A transition: what's written, where the head goes, and the next state (0 or 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    pub write: usize,
    pub dir: Dir,
    pub next: usize,
}

fn symbol(s: &str) -> usize {
    SYMBOLS
        .iter()
        .position(|x| *x == s)
        .unwrap_or_else(|| panic!("no symbol {s}"))
}

/// The transition of `state` (0 or 1) reading `read`; `None` halts.
pub fn rule(state: usize, read: usize) -> Option<Rule> {
    let line = PROGRAM[state][read];
    let w: Vec<&str> = line.split(' ').collect();
    assert_eq!(symbol(w[0]), read, "{line}");
    if w[1] == "HALT" {
        return None;
    }
    let (dir, next) = match w[2] {
        "L1" => (Dir::Left, 0),
        "L2" => (Dir::Left, 1),
        "R1" => (Dir::Right, 0),
        "R2" => (Dir::Right, 1),
        o => panic!("{o}"),
    };
    Some(Rule {
        write: symbol(w[1]),
        dir,
        next,
    })
}

/// What a step did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// The state it began in.
    pub state: usize,
    pub read: usize,
    /// `None`: the machine halted.
    pub rule: Option<Rule>,
    /// The cell read lay beyond the end of what the tape held (in the paper's position, an
    /// end marker was read).
    pub past_end: Option<Dir>,
}

/// The machine: the cells the tape holds so far, and the head, which can be one cell past
/// either end of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Machine {
    pub cells: VecDeque<usize>,
    /// The index in `cells` of the cell under the head: -1 or `cells.len()` past the ends.
    pub head: i64,
    pub state: usize,
    pub halted: bool,
}

impl Machine {
    /// A tape written with the initials of the paper's types (A to P, R and S), with the head on
    /// the one in brackets: `"AB[C]D"`. It starts in the first state.
    pub fn new(tape: &str) -> Machine {
        let mut cells = VecDeque::new();
        let mut head = None;
        for c in tape.chars() {
            match c {
                '[' => head = Some(cells.len() as i64),
                ']' => {}
                c => cells.push_back(
                    PAPER_TYPES
                        .iter()
                        .position(|t| t.starts_with(c))
                        .unwrap_or_else(|| panic!("no symbol {c}")),
                ),
            }
        }
        Machine {
            cells,
            head: head.expect("a cell in brackets"),
            state: 0,
            halted: false,
        }
    }

    pub fn step(&mut self) -> Step {
        assert!(!self.halted);
        let past_end = if self.head < 0 {
            self.cells.push_front(BLANK);
            self.head = 0;
            Some(Dir::Left)
        } else if self.head == self.cells.len() as i64 {
            self.cells.push_back(BLANK);
            Some(Dir::Right)
        } else {
            None
        };
        let at = self.head as usize;
        let read = self.cells[at];
        let step = Step {
            state: self.state,
            read,
            rule: rule(self.state, read),
            past_end,
        };
        match step.rule {
            None => self.halted = true,
            Some(r) => {
                self.cells[at] = r.write;
                self.state = r.next;
                self.head += match r.dir {
                    Dir::Left => -1,
                    Dir::Right => 1,
                };
            }
        }
        step
    }
}

/// The two halves of Table 2 encode the same machine: each creature's text follows from the
/// transition (white for a move to the left, green to the right, tapped for a change of state).
#[test]
fn the_cards_say_what_rogozhins_program_says() {
    for state in 0..2 {
        for read in 0..18 {
            let (color, tapped, made) = match rule(state, read) {
                None => ("blue", "", "Assassin"),
                Some(r) => (
                    match r.dir {
                        Dir::Left => "white",
                        Dir::Right => "green",
                    },
                    if r.next == state { "" } else { "tapped " },
                    PAPER_TYPES[r.write],
                ),
            };
            let text = format!("{} {tapped}{color} {made}", PAPER_TYPES[read]);
            assert_eq!(CARDS[state][read], text, "state {}", state + 1);
        }
    }
    // 29 Rotlung Reanimators and 7 Xathrid Necromancers (Table 1), and one halting transition.
    let all = || CARDS.iter().flatten();
    assert_eq!(all().filter(|c| c.contains("tapped")).count(), 7);
    assert_eq!(all().filter(|c| c.contains("Assassin")).count(), 1);
    // Reading a blank never changes the state, which the paper's end markers rely on.
    for state in 0..2 {
        assert_eq!(rule(state, BLANK).map(|r| r.next), Some(state));
    }
}

/// Steps worked out by hand from the program. `A` is `1`, `K` is `b2`, `M` is `c`, `R` is `<c'`.
#[test]
fn the_simulator_follows_hand_worked_steps() {
    let show = |m: &Machine| {
        let mut s = String::new();
        for i in -1..=m.cells.len() as i64 {
            let c = usize::try_from(i)
                .ok()
                .and_then(|i| m.cells.get(i))
                .map(|c| &PAPER_TYPES[*c][..1]);
            match (c, i == m.head) {
                (Some(c), true) => s += &format!("[{c}]"),
                (Some(c), false) => s += c,
                (None, true) => s += "[]",
                (None, false) => {}
            }
        }
        format!("{} {s}", m.state + 1)
    };
    let mut m = Machine::new("K[A]M");
    let mut seen = vec![show(&m)];
    for _ in 0..12 {
        m.step();
        seen.push(show(&m));
    }
    assert_eq!(
        seen,
        [
            "1 K[A]M",
            // 1 in q1: c2, left. b2 in q1: b3, left, q2.
            "1 [K]SM",
            "2 []LSM",
            // A blank in q2: >1, left; and again.
            "2 []BLSM",
            "2 []BBLSM",
            "2 []BBBLSM",
            "2 []BBBBLSM",
            "2 []BBBBBLSM",
            "2 []BBBBBBLSM",
            "2 []BBBBBBBLSM",
            "2 []BBBBBBBBLSM",
            "2 []BBBBBBBBBLSM",
            "2 []BBBBBBBBBBLSM",
        ]
    );
    // Right past the end, in both states, and the halt.
    let mut m = Machine::new("[P]");
    let mut seen = vec![];
    for _ in 0..5 {
        let s = m.step();
        seen.push((show(&m), s.past_end));
    }
    assert_eq!(
        seen,
        [
            // >c' in q1: <c', right, q2.
            ("2 R[]".to_string(), None),
            // A blank in q2: >1, left. <c' in q2: c2, left, q1.
            ("2 [R]B".to_string(), Some(Dir::Right)),
            ("1 []SB".to_string(), None),
            // A blank in q1: c2, left.
            ("1 []SSB".to_string(), Some(Dir::Left)),
            ("1 []SSSB".to_string(), Some(Dir::Left)),
        ]
    );
    let mut m = Machine::new("[N]R");
    assert_eq!(m.step().rule.map(|r| r.dir), Some(Dir::Right));
    assert_eq!(show(&m), "1 O[R]");
    assert_eq!(m.step().rule, None);
    assert!(m.halted);
}
