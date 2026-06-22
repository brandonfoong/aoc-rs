pub struct StaticBitmapIter {
    bits: u64,
}

impl Iterator for StaticBitmapIter {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        if self.bits != 0 {
            let index = self.bits.trailing_zeros();
            self.bits ^= 1u64 << index;

            Some(index as u8)
        } else {
            None
        }
    }
}

#[derive(Clone, Copy)]
pub struct StaticBitmap {
    pub bits: u64,
}

impl StaticBitmap {
    pub fn new(value: u64) -> Self {
        StaticBitmap { bits: value }
    }
    pub fn set(&mut self, bit: u8) {
        self.bits |= 1u64 << bit;
    }

    pub fn unset(&mut self, bit: u8) {
        self.bits &= !(1u64 << bit);
    }
}

impl IntoIterator for StaticBitmap {
    type Item = u8;
    type IntoIter = StaticBitmapIter;

    // TODO: hide iterator type
    fn into_iter(self) -> Self::IntoIter {
        StaticBitmapIter { bits: self.bits }
    }
}
