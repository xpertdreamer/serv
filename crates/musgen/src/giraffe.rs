// graph implementation is here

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

    pub fn push(&mut self, w: Weight, d: E) -> usize {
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
}
