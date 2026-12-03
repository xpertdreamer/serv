pub struct Event {
    pub frequency: f32,
    pub duration: f32
}

pub struct Layer {
    pub events: Vec<Event>
}

pub struct Pattern {
    pub layers: Vec<Layer>
}

pub struct Composition {
    pub patterns: Vec<Pattern>
}
