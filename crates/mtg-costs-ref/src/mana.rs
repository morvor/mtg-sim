//! Mana symbols, mana costs, colors and mana value (CR 106, 107.4, 202).

use std::fmt;

/// The five colors (CR 105.1, 106.1a).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Color {
    W,
    U,
    B,
    R,
    G,
}

/// All five colors in WUBRG order.
pub const COLORS: [Color; 5] = [Color::W, Color::U, Color::B, Color::R, Color::G];

impl Color {
    /// Index in WUBRG order.
    pub fn index(self) -> usize {
        match self {
            Color::W => 0,
            Color::U => 1,
            Color::B => 2,
            Color::R => 3,
            Color::G => 4,
        }
    }

    fn letter(self) -> char {
        ['W', 'U', 'B', 'R', 'G'][self.index()]
    }

    fn from_letter(c: &str) -> Option<Color> {
        Some(match c {
            "W" => Color::W,
            "U" => Color::U,
            "B" => Color::B,
            "R" => Color::R,
            "G" => Color::G,
            _ => return None,
        })
    }
}

/// The six types of mana (CR 106.1b).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ManaType {
    Color(Color),
    Colorless,
}

impl ManaType {
    pub const W: ManaType = ManaType::Color(Color::W);
    pub const U: ManaType = ManaType::Color(Color::U);
    pub const B: ManaType = ManaType::Color(Color::B);
    pub const R: ManaType = ManaType::Color(Color::R);
    pub const G: ManaType = ManaType::Color(Color::G);
    pub const C: ManaType = ManaType::Colorless;
}

/// One half of a hybrid mana symbol (CR 107.4e): a color, colorless (`{C/W}`) or a
/// generic amount (`{2/W}`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HybridHalf {
    Color(Color),
    Colorless,
    Generic(u64),
}

impl HybridHalf {
    /// The half's contribution to mana value (CR 202.3f: "use the largest component").
    fn amount(self) -> u64 {
        match self {
            HybridHalf::Generic(n) => n,
            _ => 1,
        }
    }
}

/// A mana symbol in a cost (CR 107.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Symbol {
    /// A numerical symbol `{N}` (generic mana, CR 107.4b); `{0}` is `Generic(0)` (107.4d).
    Generic(u64),
    /// `{W}`, `{U}`, `{B}`, `{R}`, `{G}` (CR 107.4a).
    Color(Color),
    /// `{C}` (CR 107.4c).
    Colorless,
    /// `{X}` (CR 107.3, 107.4b).
    X,
    /// A hybrid symbol (CR 107.4e): `{W/U}`, `{2/W}`, `{C/W}`.
    Hybrid(HybridHalf, HybridHalf),
    /// A Phyrexian symbol `{W/P}` (CR 107.4f).
    Phyrexian(Color),
    /// A hybrid Phyrexian symbol `{W/U/P}` (CR 107.4f).
    HybridPhyrexian(Color, Color),
    /// The snow symbol `{S}` (CR 107.4h).
    Snow,
}

/// A mana cost or the mana part of any other cost: a sequence of mana symbols.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ManaCost {
    pub symbols: Vec<Symbol>,
}

/// Error parsing a mana cost string.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError(pub String);

impl ManaCost {
    /// The empty mana cost (`{0}` once announced, CR 601.2f).
    pub fn empty() -> ManaCost {
        ManaCost { symbols: vec![] }
    }

    /// Parses Scryfall-style text such as `"{3}{U}{U}"`, `"{X}{R}"`, `"{2/W}"`, `"{G/W/P}"`.
    pub fn parse(s: &str) -> Result<ManaCost, ParseError> {
        let mut symbols = Vec::new();
        let mut rest = s.trim();
        while !rest.is_empty() {
            let Some(stripped) = rest.strip_prefix('{') else {
                return Err(ParseError(format!("expected '{{' in {s:?}")));
            };
            let Some(end) = stripped.find('}') else {
                return Err(ParseError(format!("unclosed symbol in {s:?}")));
            };
            let body = &stripped[..end];
            symbols.push(
                parse_symbol(body).ok_or_else(|| ParseError(format!("bad symbol {{{body}}}")))?,
            );
            rest = &stripped[end + 1..];
        }
        Ok(ManaCost { symbols })
    }

    /// Whether the cost contains `{X}`.
    pub fn has_x(&self) -> bool {
        self.symbols.contains(&Symbol::X)
    }

    /// Number of `{X}` symbols.
    pub fn x_count(&self) -> u64 {
        self.symbols.iter().filter(|s| **s == Symbol::X).count() as u64
    }

    /// The mana value of this mana cost (CR 202.3), with `x` the value of X (CR 202.3e:
    /// 0 off the stack, the announced value on the stack). Saturates at `u64::MAX`.
    pub fn mana_value(&self, x: u64) -> u64 {
        self.symbols.iter().fold(0u64, |acc, s| {
            let v = match *s {
                Symbol::Generic(n) => n,
                Symbol::X => x,
                Symbol::Hybrid(a, b) => a.amount().max(b.amount()),
                Symbol::Color(_)
                | Symbol::Colorless
                | Symbol::Phyrexian(_)
                | Symbol::HybridPhyrexian(_, _)
                | Symbol::Snow => 1,
            };
            acc.saturating_add(v)
        })
    }

    /// The colors of an object with this mana cost (CR 202.2, 202.2d), in WUBRG order.
    pub fn colors(&self) -> Vec<Color> {
        let mut has = [false; 5];
        for s in &self.symbols {
            match *s {
                Symbol::Color(c) | Symbol::Phyrexian(c) => has[c.index()] = true,
                Symbol::HybridPhyrexian(a, b) => {
                    has[a.index()] = true;
                    has[b.index()] = true;
                }
                Symbol::Hybrid(a, b) => {
                    for h in [a, b] {
                        if let HybridHalf::Color(c) = h {
                            has[c.index()] = true;
                        }
                    }
                }
                _ => {}
            }
        }
        COLORS.iter().copied().filter(|c| has[c.index()]).collect()
    }

    /// Concatenation of two costs.
    pub fn plus(&self, other: &ManaCost) -> ManaCost {
        let mut symbols = self.symbols.clone();
        symbols.extend(other.symbols.iter().copied());
        ManaCost { symbols }
    }
}

fn parse_half(s: &str) -> Option<HybridHalf> {
    if s == "C" {
        return Some(HybridHalf::Colorless);
    }
    if let Some(c) = Color::from_letter(s) {
        return Some(HybridHalf::Color(c));
    }
    s.parse::<u64>().ok().map(HybridHalf::Generic)
}

fn parse_symbol(body: &str) -> Option<Symbol> {
    let parts: Vec<&str> = body.split('/').collect();
    match parts.as_slice() {
        ["X"] => Some(Symbol::X),
        ["C"] => Some(Symbol::Colorless),
        ["S"] => Some(Symbol::Snow),
        [one] => Color::from_letter(one)
            .map(Symbol::Color)
            .or_else(|| one.parse::<u64>().ok().map(Symbol::Generic)),
        [c, "P"] => Color::from_letter(c).map(Symbol::Phyrexian),
        [a, b, "P"] => Some(Symbol::HybridPhyrexian(
            Color::from_letter(a)?,
            Color::from_letter(b)?,
        )),
        [a, b] => {
            let (a, b) = (parse_half(a)?, parse_half(b)?);
            // At least one half must be a color (CR 107.4: the hybrid symbols listed).
            let colored = |h: HybridHalf| matches!(h, HybridHalf::Color(_));
            if !colored(a) && !colored(b) {
                return None;
            }
            Some(Symbol::Hybrid(a, b))
        }
        _ => None,
    }
}

impl fmt::Display for HybridHalf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            HybridHalf::Color(c) => write!(f, "{}", c.letter()),
            HybridHalf::Colorless => write!(f, "C"),
            HybridHalf::Generic(n) => write!(f, "{n}"),
        }
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Symbol::Generic(n) => write!(f, "{{{n}}}"),
            Symbol::Color(c) => write!(f, "{{{}}}", c.letter()),
            Symbol::Colorless => write!(f, "{{C}}"),
            Symbol::X => write!(f, "{{X}}"),
            Symbol::Hybrid(a, b) => write!(f, "{{{a}/{b}}}"),
            Symbol::Phyrexian(c) => write!(f, "{{{}/P}}", c.letter()),
            Symbol::HybridPhyrexian(a, b) => write!(f, "{{{}/{}/P}}", a.letter(), b.letter()),
            Symbol::Snow => write!(f, "{{S}}"),
        }
    }
}

impl fmt::Display for ManaCost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.symbols.is_empty() {
            return write!(f, "{{0}}");
        }
        for s in &self.symbols {
            write!(f, "{s}")?;
        }
        Ok(())
    }
}

/// Shorthand for [`ManaCost::parse`] that panics on malformed input (for tests and
/// literal card data only).
pub fn mc(s: &str) -> ManaCost {
    match ManaCost::parse(s) {
        Ok(c) => c,
        Err(e) => panic!("bad mana cost literal {s:?}: {e:?}"),
    }
}

/// The kinds of object CR 202.3a–d computes mana value for.
#[derive(Clone, Debug)]
pub enum ManaValueOf<'a> {
    /// An ordinary object: its mana cost (`None`: no mana cost, CR 202.3a) and, if it is a
    /// spell on the stack, the announced X (CR 202.3e).
    Object {
        cost: Option<&'a ManaCost>,
        x_on_stack: Option<u64>,
    },
    /// The back face of a nonmodal double-faced permanent or spell (CR 202.3b): computed
    /// from the front face's mana cost.
    NonmodalBackFace { front: Option<&'a ManaCost> },
    /// A copy of the back face of a nonmodal double-faced object (CR 202.3b): 0.
    CopyOfNonmodalBackFace,
    /// A melded permanent (CR 202.3c): the combined mana costs of its front faces.
    Melded { fronts: Vec<Option<&'a ManaCost>> },
    /// A copy of a melded permanent (CR 202.3c): 0.
    CopyOfMelded,
    /// A split card not on the stack, or a fused split spell (CR 202.3d): combined halves.
    SplitCombined { halves: Vec<&'a ManaCost> },
    /// A split card on the stack cast as one half (CR 202.3d).
    SplitHalfOnStack { half: &'a ManaCost, x: u64 },
}

/// Mana value per CR 202.3 (saturating at `u64::MAX`).
pub fn mana_value(of: &ManaValueOf<'_>) -> u64 {
    match of {
        ManaValueOf::Object { cost, x_on_stack } => match cost {
            None => 0,
            Some(c) => c.mana_value(x_on_stack.unwrap_or(0)),
        },
        ManaValueOf::NonmodalBackFace { front } => front.map_or(0, |c| c.mana_value(0)),
        ManaValueOf::CopyOfNonmodalBackFace | ManaValueOf::CopyOfMelded => 0,
        ManaValueOf::Melded { fronts } => fronts.iter().fold(0u64, |a, c| {
            a.saturating_add(c.map_or(0, |c| c.mana_value(0)))
        }),
        ManaValueOf::SplitCombined { halves } => halves
            .iter()
            .fold(0u64, |a, c| a.saturating_add(c.mana_value(0))),
        ManaValueOf::SplitHalfOnStack { half, x } => half.mana_value(*x),
    }
}
