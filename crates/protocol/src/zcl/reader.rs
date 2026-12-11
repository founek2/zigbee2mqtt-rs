//! Bounds checked little-endian byte reader shared by the ZCL / ZDO / OTA codecs.

/// Byte reader with bounds checking.
pub struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }
    /// The bytes read so far.
    pub fn position(&self) -> usize {
        self.pos
    }
    /// Moves to byte `pos` (herdsman `setPosition`); past the end every read fails.
    pub fn seek(&mut self, pos: usize) {
        self.pos = pos;
    }
    pub fn remaining(&self) -> usize {
        self.buf.len().saturating_sub(self.pos)
    }
    pub fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.remaining() < n {
            return None;
        }
        // after a seek past the end only `take(0)` gets here
        let start = self.pos.min(self.buf.len());
        let s = &self.buf[start..start + n];
        self.pos += n;
        Some(s)
    }
    pub fn u8(&mut self) -> Option<u8> {
        self.take(1).map(|b| b[0])
    }
    pub fn i16(&mut self) -> Option<i16> {
        self.u16().map(|v| i16::from_le_bytes(v.to_le_bytes()))
    }
    pub fn u16(&mut self) -> Option<u16> {
        self.take(2).map(|b| u16::from_le_bytes([b[0], b[1]]))
    }
    pub fn u32(&mut self) -> Option<u32> {
        self.take(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    pub fn uint_n(&mut self, n: usize) -> Option<u64> {
        self.take(n).map(|b| {
            b.iter()
                .rev()
                .fold(0u64, |acc, &x| (acc << 8) | u64::from(x))
        })
    }
    pub fn int_n(&mut self, n: usize) -> Option<i64> {
        let raw = self.uint_n(n)?;
        let shift = 64 - 8 * n;
        Some(((raw << shift) as i64) >> shift)
    }
    pub fn ieee(&mut self) -> Option<u64> {
        self.uint_n(8)
    }
    pub fn rest(&mut self) -> &'a [u8] {
        let s = &self.buf[self.pos.min(self.buf.len())..];
        self.pos = self.buf.len();
        s
    }
}
