// graph implementation is here

pub type Weight = u32;
pub type Edge = usize;

pub struct Node<E> {
    edges: Vec<Edge>,
    weight: Weight,
    data: E
}

pub struct Graph<E> {
    nodes: Vec<Node<E>>
}

impl<E> Graph<E> {
    // implementation
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    // TODO: height (len)

    pub fn push(&mut self, w: Weight, d: E) -> usize {
        self.nodes.push(Node {
            edges: Vec::new(),
            weight: w,
            data: d,
        });
        self.nodes.len() - 1
    }

    pub fn set_edge(&mut self, from: usize, to: usize) {
        assert!(from < self.nodes.len());
        assert!(to < self.nodes.len());
        self.nodes[from].edges.push(to);
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
    }
}
