#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum Compass {
    N = 1,
    E = 2,
    S = 4,
    W = 8,
}

impl Compass {
    pub fn inverted(&self) -> Compass {
        match self {
            Compass::N => Compass::S,
            Compass::E => Compass::W,
            Compass::S => Compass::N,
            Compass::W => Compass::E,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum FullCompass {
    N = 1,
    NE = 2,
    E = 4,
    SE = 8,
    S = 16,
    SW = 32,
    W = 64,
    NW = 128,
}

impl FullCompass {
    pub fn inverted(&self) -> FullCompass {
        match self {
            FullCompass::N => FullCompass::S,
            FullCompass::NE => FullCompass::SW,
            FullCompass::E => FullCompass::W,
            FullCompass::SE => FullCompass::NW,
            FullCompass::S => FullCompass::N,
            FullCompass::SW => FullCompass::NE,
            FullCompass::W => FullCompass::E,
            FullCompass::NW => FullCompass::SE,
        }
    }
}
