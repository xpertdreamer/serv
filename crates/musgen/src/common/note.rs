// note itself uses midi-like numbers
// to convert this number into frequency i'll use:
// f = (A / 32) * 2 ^ ((n-9)/12)
// where A = 440hz as A note frequency


pub struct Note {
    pub pitch: u8
}

impl Note {
    pub fn new(p: u8) -> Self {
        Self { pitch: p }
    }

    pub fn freq(&self) -> f32 {
        (440.0 / 32.0) * 2.0_f32.powf((self.pitch as f32 - 9.0) / 12.0)
    }

    pub fn interval(&self, other: &Note) -> i16 {
        other.pitch as i16 - self.pitch as i16
    }
}
