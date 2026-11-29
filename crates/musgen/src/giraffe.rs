// graph implementation is here

type Weight = u32;
type Edge = usize;

struct Node {
    edges: Vec<Edge>,
    weight: Weight,
    data: u32
}

pub struct Graph {
    nodes: Vec<Node>
}

impl Graph {
    // implementation
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    // TODO: height (len)

    pub fn push(&mut self, w: Weight, d: u32) -> usize {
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
