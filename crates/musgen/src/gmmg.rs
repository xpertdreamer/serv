use std::f32::consts::PI;

use crate::giraffe::Graph;
use common::protocol::Mode;
use rand::{Rng, RngExt};
use crate::common::Event;

// reference: https://archive.bridgesmathart.org/2000/bridges2000-193.pdf
// name of the article: Maximally Even Sets by Richard Krantz, Jack Douthett, John Clough
const fn scale(offset: i32) ->  [i32; 7] {
    let mut scale = [0; 7];
    let mut i = 0;
    while i < 7 {
        scale[i] = ((i as i32) * 12 + offset) / 7;
        i += 1;
    }
    scale
}

const MAJOR: [i32; 7] = scale(5);
const MINOR: [i32; 7] = scale(2);
const DURATION_PROB: f64 = 0.7;
const REST_PROB: f64 = 0.112;
const VARIATION_PROB: f64 = 0.15;
const MERGE_PROB: f64 = 0.2;
const SPLIT_PROB: f64 = 0.3;

pub fn to_freq(pitch: u8) -> f32 {
    440.0 * 2.0f32.powf((pitch as f32 - 69.0) / 12.0)
}

fn generate_event(event: &Event, bpm: u8) -> Vec<f32> {
    let seconds_per_beat = 60.0 / bpm as f32;
    let duration = event.duration * seconds_per_beat;
    let samples = (duration * 44_100 as f32) as usize;

    if event.velocity == 0 {
        return vec![0.0; samples];
    }

    let freq = to_freq(event.pitch);
    let amp = event.velocity as f32 / 127.0;
    let fade_count = (0.005 * 44_100 as f32) as usize;
    let attack_count = fade_count.min(samples / 2);
    let release_count = fade_count.min(samples / 2);
    (0..samples).map(|t| {
        let time = t as f32 / 44_100 as f32;
        let attack = if attack_count > 0 {
            (t as f32 / attack_count as f32).min(1.0)
        } else {
            1.0
        };
        let rem = samples - 1 - t;
        let release = if release_count > 0 {
            (rem as f32 / release_count as f32).min(1.0)
        } else {
            1.0
        };
        // more natural sound
        // reference: https://dsp.stackexchange.com/questions/46598/mathematical-equation-for-the-sound-wave-that-a-piano-makes
        let w = 2.0 * PI * freq * time;
        let decay = (-0.0004 * w).exp();

        let mut y = w.sin() * decay
            + (2.0 * w).sin() * decay / 2.0
            + (3.0 * w).sin() * decay / 4.0
            + (4.0 * w).sin() * decay / 8.0
            + (5.0 * w).sin() * decay / 16.0
            + (6.0 * w).sin() * decay / 32.0;

        y += y * y * y;

        let env = attack.min(release);
        amp * (y * 0.22) * env

    }).collect()
}

pub fn generate_vec(events: &[Event], bpm: u8) -> Vec<f32> {
    let mut result = Vec::new();
    for e in events {
        let n = generate_event(e, bpm);
        result.extend(n);
    }
    result
}

// node represents midi label of the note
// TODO: optimize
// TODO: prefer central range of notes
pub fn build_graph(root: u8, mode: Mode, min: u8, max: u8, alpha: f32) -> Graph<u8> {
    let scale = match mode {
        Mode::Major => &MAJOR,
        Mode::Minor => &MINOR,
    };
    let mut g = Graph::new();
    // MIDI support 128 notes
    let mut idxs = [None; 128];

    for note in min..=max {
        let int = (note as i32 - root as i32).rem_euclid(12);
        if scale.contains(&int) {
            let idx = g.push(note);
            idxs[note as usize] = Some(idx);
        }
    }
    for note in min..=max {
        let Some(from) = idxs[note as usize] else {
            continue;
        };
        for int in scale.iter().skip(1) {
            for direction in [-1, 1] {
                let target = note as i32 + int * direction;
                if target < min as i32 || target > max as i32 {
                    continue;
                }
                let Some(to) = idxs[target as usize] else {
                    continue;
                };
                let dist = (target - note as i32).abs() as f32;
                let w = 1.0 / dist.powf(alpha);
                g.set_edge(from, to, w);
            }
        }
    }
    g
}

fn pick_duration(rng: &mut impl Rng) -> f32 {
    if rng.random_bool(DURATION_PROB) {
        0.5
    } else {
        1.0
    }
}

fn pick_velocity(rng: &mut impl Rng) -> u8 {
    if rng.random_bool(REST_PROB) {
        0
    } else {
        rng.random_range(65..=110)
    }
}

fn generate_bar(rng: &mut impl Rng) -> Vec<Event> {
    let mut result = Vec::new();
    let mut rem = 4f32;
    while rem > 0f32 {
        let duration = pick_duration(rng).min(rem);
        result.push(Event {
            pitch: 0,
            duration,
            velocity: pick_velocity(rng),
        });
        rem -= duration;
    }
    result
}

fn vary(bar: &[Event], rng: &mut impl Rng) -> Vec<Event> {
    let mut result = bar.to_vec();
    let mut i = 0;
    while i < bar.len() {
        let event = &bar[i];
        if i + 1 < bar.len()
            && event.duration == 0.5
            && bar[i + 1].duration == 0.5
            && rng.random_bool(MERGE_PROB) {
                let mut merged = event.clone();
                merged.duration = 1.0;
                merged.velocity = pick_velocity(rng);
                result.push(merged);
                i += 2;
                continue;
            }

        if event.duration == 1f32 && rng.random_bool(SPLIT_PROB) {
            let mut first = event.clone();
            let mut second = event.clone();
            first.duration = event.duration / 2f32;
            second.duration = first.duration;
            second.velocity = pick_velocity(rng);
            result.push(first);
            result.push(second);
            i += 1;
            continue;
        }

        let mut modif = event.clone();
        if rng.random_bool(VARIATION_PROB) {
            modif.velocity = pick_velocity(rng);
        }
        result.push(modif);
        i += 1;
    }
    result
}

// takes melody graph and generate vector of events based on random parameters
pub fn generate_seq(g: &Graph<u8>, start: usize, mut events: Vec<Event>, rng: &mut impl Rng) -> Vec<Event> {
    let mut curr = start;

    for e in &mut events {
        if e.velocity == 0 {
            continue;
        }
        e.pitch = g.get(curr).data;
        curr = g.pick(curr, rng);
    }
    events
}

pub fn generate_rhythm(total: usize, rng: &mut impl Rng) -> Vec<Event>{
    if total == 0 {
        return Vec::new();
    }
    let first = generate_bar(rng);
    let mut prev = first.clone();
    let mut result = Vec::with_capacity(total * 8);
    result.extend(first.clone());
    for i in 1..total {
        let next = if i % 4 == 3 {
            vary(&first, rng)
        } else {
            vary(&prev, rng)
        };
        result.extend(next.clone());
        prev = next;
    }
    result
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;

    #[test]
    fn test_generate_sequence() {
        let mut x = 0.5;
        while x <= 2.5 {
            let graph = build_graph(
                60,
                Mode::Major,
                48,
                84,
                x,
            );

            let mut rng = StdRng::seed_from_u64(42);

            let mut current = graph.find(|&note| note == 60).unwrap();

            let mut sequence = Vec::new();

            for _ in 0..32 {
                sequence.push(graph.get(current).data);
                current = graph.pick(current, &mut rng);
            }

            println!("Alpha: {} Melody: {:?}", x, sequence);
            x += 0.5;
        }
    }
}
