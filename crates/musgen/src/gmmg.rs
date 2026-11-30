// graph method music generation
// node based system
// graphs in rust sucks
// you can find graph implementation in giraffe.rs

/*
Core idea:

    We have two graphs: one for core notes (generates once at the biginning) and
other one for melodic transitions.
    Choose first root and perfrom probabilistic grap traverse. After some count of choosen notes ->
choose new root with first graph, recalculate weights of second graph and continue right before composition finalized.

 */

const DEGREES: usize = 7;

#[derive(Copy, Clone)]
pub enum Mode {
    Major,
    Minor,
}

impl From<Mode> for char {
    fn from(mode: Mode) -> Self {
        match mode {
            Mode::Major => 'J',
            Mode::Minor => 'N',
        }
    }
}

impl TryFrom<char> for Mode {
    type Error = ();

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'J' => Ok(Mode::Major),
            'N' => Ok(Mode::Minor),
            _ => Err(()),
        }
    }
}

pub fn is_mode(c: char) -> bool {
    Mode::try_from(c).is_ok()
}
