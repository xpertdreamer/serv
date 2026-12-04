use crate::giraffe::Graph;
use common::protocol::Mode;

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
