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

    pub fn bit(&self) -> u8 {
        *self as u8
    }

    pub fn offset(&self) -> (isize, isize) {
        match self {
            Compass::N => (0, -1),
            Compass::E => (1, 0),
            Compass::S => (0, 1),
            Compass::W => (-1, 0),
        }
    }
}

impl TryFrom<(isize, isize)> for Compass {
    type Error = String;

    fn try_from(value: (isize, isize)) -> Result<Self, Self::Error> {
        match value {
            (0, -1) => Ok(Compass::N),
            (1, 0) => Ok(Compass::N),
            (0, 1) => Ok(Compass::N),
            (-1, 0) => Ok(Compass::N),
            _ => Err(format!("Illegal offset {:?}", value)),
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

    pub fn bit(&self) -> u8 {
        *self as u8
    }
}
