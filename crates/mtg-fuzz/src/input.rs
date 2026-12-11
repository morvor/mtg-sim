//! Reading a fuzzer's input: fixed-size fields from the front, the rest as a whole. Reads
//! past the end give zeros, so every input is a valid one.

pub struct Input<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Input<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Input { data, pos: 0 }
    }

    pub fn u8(&mut self) -> u8 {
        let b = self.data.get(self.pos).copied().unwrap_or(0);
        self.pos += 1;
        b
    }

    pub fn u16(&mut self) -> u16 {
        u16::from_le_bytes([self.u8(), self.u8()])
    }

    pub fn u32(&mut self) -> u32 {
        u32::from_le_bytes([self.u8(), self.u8(), self.u8(), self.u8()])
    }

    /// The bytes not read yet.
    pub fn rest(&self) -> &'a [u8] {
        self.data.get(self.pos..).unwrap_or(&[])
    }

    /// The next line (without its `\n`), or None at the end.
    pub fn line(&mut self) -> Option<&'a [u8]> {
        let rest = self.rest();
        if rest.is_empty() {
            return None;
        }
        let n = rest.iter().position(|b| *b == b'\n').unwrap_or(rest.len());
        self.pos += (n + 1).min(rest.len());
        Some(&rest[..n])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fields_lines_and_zeros_past_the_end() {
        let mut i = Input::new(b"\x01\x02\x03ab\ncd");
        assert_eq!(i.u8(), 1);
        assert_eq!(i.u16(), 0x0302);
        assert_eq!(i.line(), Some(&b"ab"[..]));
        assert_eq!(i.line(), Some(&b"cd"[..]));
        assert_eq!(i.line(), None);
        assert_eq!(i.u32(), 0);
        assert_eq!(i.rest(), b"");
    }
}
