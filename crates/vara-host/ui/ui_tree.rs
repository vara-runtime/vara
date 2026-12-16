#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NodeID(usize);

pub struct UiNode {
    pub taffy_node: taffy::NodeId,
    pub parent: NodeID,
    pub children: Vec<NodeID>,

    pub dirty: bool
}

pub struct UiTree {
    nodes: Vec<UiNode>
}

pub enum NodeKind {
    Frame,
    Text(String),
}