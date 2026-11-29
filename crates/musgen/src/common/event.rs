use super::note::*;

pub struct Chord {
    pub notes: Vec<Note>,
    pub duration: f32,
}

pub struct Event {
    pub note: Note,
    pub duration: f32,
    pub velocity: f32,
}
