pub const LINE: usize = 8192;
const MASK: usize = LINE - 1;

pub struct Line {
    data: [f32; LINE],
    write: usize
}

impl Line {
    pub fn clear(&mut self) {
        self.data.fill(0.0);
        self.write = 0;
    }

    #[inline]
    pub fn push(&mut self, value: f32) {
        self.data[self.write] = value;
        self.write = (self.write + 1) & MASK;
    }

    #[inline]
    fn at(&self, delay: usize) -> f32 {
        self.data[(self.write + LINE - delay) & MASK]
    }

    // a value pushed is read back `delay` samples later through a third order Lagrange interpolator, at least 2
    #[inline]
    pub fn read(&self, delay: f32) -> f32 {
        let delay = delay.clamp(2.0, (LINE - 4) as f32);
        let whole = delay as usize;
        let fraction = delay - whole as f32 + 1.0;
        let (minus, minus2, minus3) = (fraction - 1.0, fraction - 2.0, fraction - 3.0);
        let h0 = -minus * minus2 * minus3 / 6.0;
        let h1 = fraction * minus2 * minus3 * 0.5;
        let h2 = -fraction * minus * minus3 * 0.5;
        let h3 = fraction * minus * minus2 / 6.0;
        h0 * self.at(whole - 1) + h1 * self.at(whole) + h2 * self.at(whole + 1) + h3 * self.at(whole + 2)
    }
}
