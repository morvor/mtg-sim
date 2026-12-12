//! Mana costs: colors (CR 202.2) and mana value (CR 202.3).

use crate::model::Color;

fn symbols(cost: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur: Option<String> = None;
    for ch in cost.chars() {
        match ch {
            '{' => cur = Some(String::new()),
            '}' => {
                if let Some(s) = cur.take() {
                    out.push(s.to_ascii_uppercase());
                }
            }
            c => {
                if let Some(s) = cur.as_mut() {
                    s.push(c);
                }
            }
        }
    }
    out
}

fn color_of_letter(s: &str) -> Option<Color> {
    match s {
        "W" => Some(Color::White),
        "U" => Some(Color::Blue),
        "B" => Some(Color::Black),
        "R" => Some(Color::Red),
        "G" => Some(Color::Green),
        _ => None,
    }
}

/// The colors of the colored mana symbols in a mana cost (CR 202.2, 107.4e–f).
pub fn colors(cost: &str) -> Vec<Color> {
    let mut out: Vec<Color> = Vec::new();
    for sym in symbols(cost) {
        for part in sym.split('/') {
            if let Some(c) = color_of_letter(part) {
                if !out.contains(&c) {
                    out.push(c);
                }
            }
        }
    }
    out.sort();
    out
}

/// How many mana symbols of a color a mana cost has: a hybrid or Phyrexian symbol of the
/// color counts (CR 107.4e–f).
pub fn symbols_of(cost: &str, color: Color) -> i64 {
    symbols(cost)
        .iter()
        .filter(|sym| sym.split('/').any(|p| color_of_letter(p) == Some(color)))
        .count() as i64
}

/// The mana value of a mana cost, with X as 0 (CR 202.3, 202.3e–g).
pub fn mana_value(cost: &str) -> i64 {
    let mut total: i64 = 0;
    for sym in symbols(cost) {
        let parts: Vec<&str> = sym.split('/').collect();
        let mut best = 0;
        for part in &parts {
            let v = if let Ok(n) = part.parse::<i64>() {
                n
            } else {
                match *part {
                    "X" | "Y" | "Z" => 0,
                    // The Phyrexian component of a Phyrexian symbol doesn't add (CR 202.3g).
                    "P" => 0,
                    _ => 1,
                }
            };
            best = best.max(v);
        }
        total = total.saturating_add(best);
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mana_values() {
        assert_eq!(mana_value("{2}{W}{W}"), 4);
        assert_eq!(mana_value("{X}{R}"), 1);
        assert_eq!(mana_value("{2/W}{2/W}"), 4);
        assert_eq!(mana_value("{W/P}"), 1);
        assert_eq!(mana_value("{2}{W/U}{W/U}"), 4);
        assert_eq!(mana_value(""), 0);
    }

    #[test]
    fn cost_colors() {
        assert_eq!(colors("{2}{W/U}"), vec![Color::White, Color::Blue]);
        assert_eq!(colors("{4}"), vec![]);
        assert_eq!(colors("{G/P}{C}"), vec![Color::Green]);
    }
}
