use std::f32::consts::TAU;

use crate::{SAMPLE_RATE, common::event::Chord, common::event::Event };

pub fn synth_event(e: &Event) -> Vec<f32> {
    let count = (e.duration * SAMPLE_RATE as f32) as usize;
    let f = e.note.freq();

    (0..count).map(|i| {
        let t = i as f32 / SAMPLE_RATE as f32;
        e.velocity * (TAU * f * t).sin()
    }).collect()
}

pub fn synth_chord(c: &Chord, v: f32) -> Vec<f32> {
    let count = (c.duration * SAMPLE_RATE as f32) as usize;
    let mut out = vec![0.0; count];

    let gain = v / c.notes.len() as f32;

    for n in &c.notes {
        let f = n.freq();
        for (i, sample) in out.iter_mut().enumerate() {
            let t = i as f32 / SAMPLE_RATE as f32;
            *sample += gain * (TAU * f * t).sin();
        }
    }
    out
}
