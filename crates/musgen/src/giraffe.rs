// graph implementation is here
#![allow(unused)]

use rand::{Rng, seq::IndexedRandom};

pub type Weight = f32;

pub struct Edge {
    pub to: usize,
    pub weight: Weight
}

pub struct Node<E> {
    pub edges: Vec<Edge>,
    pub data: E
}

pub struct Graph<E> {
    nodes: Vec<Node<E>>
}

impl<E> Graph<E> {
    // implementation
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn push(&mut self, d: E) -> usize {
        self.nodes.push(Node {
            edges: Vec::new(),
            data: d,
        });
        self.nodes.len() - 1
    }

    pub fn set_edge(&mut self, from: usize, to: usize, w: Weight) {
        assert!(from < self.nodes.len());
        assert!(to < self.nodes.len());
        self.nodes[from].edges.push(Edge {to, weight: w});
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
    }

    pub fn get(&self, index: usize) -> &Node<E> {
        &self.nodes[index]
    }

    pub fn pick(&self, current: usize, rng: &mut impl Rng) -> usize {
        assert!(current < self.nodes.len());
        self.nodes[current].edges.choose_weighted(rng, |e| e.weight)
                                 .map(|e| e.to)
                                .unwrap_or(current)
    }
}

#[cfg(test)]
mod tests {
    use rand::{SeedableRng, rngs::StdRng};

    use super::*;

    #[test]
    fn test_picking_1() {
        let mut g = Graph::<i32>::new();
        let mut rng = StdRng::seed_from_u64(42);

        let root = g.push(1);
        let left = g.push(1);
        let right = g.push(0);

        g.set_edge(root, left, 1.0);
        g.set_edge(root, right, 0.6);

        let result = g.pick(root, &mut rng);

        assert!(left == 1);
        assert!(right == 2);
        assert!(result == left);
    }

    #[test]
    fn test_picking_2() {
        let mut g = Graph::<i32>::new();
        let mut rng = StdRng::seed_from_u64(42);

        let root = g.push(1);
        let left = g.push(1);
        let right = g.push(0);

        g.set_edge(root, left, 0.6);
        g.set_edge(root, right, 0.3);

        let result = g.pick(root, &mut rng);

        assert!(left == 1);
        assert!(right == 2);
        println!("{result}")
    }
}
