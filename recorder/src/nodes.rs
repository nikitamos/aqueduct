use crate::nodes::NodeType::AuxNone;

pub type NodeId = i64;

#[derive(Debug)]
pub enum JumpTarget {
    ForwardAfter(NodeId),
    ForwardBefore(NodeId),
    BackwardBefore(NodeId),
    BackwardAfter(NodeId),
}

type MaybeNext = Option<Box<Node>>;
#[derive(Debug)]
pub enum NodeType {
    Terminal(MaybeNext),
    Io(MaybeNext),
    Process(MaybeNext),
    Decision(MaybeNext, MaybeNext, Box<Node>),
    AuxNone(String),
    AuxReturn(String),
    Jump(Option<Box<Node>>, JumpTarget),
    PreconditionLoop(Box<Node>, MaybeNext),
    PostconditionLoop(Box<Node>, MaybeNext),
}

impl Default for NodeType {
    fn default() -> Self {
        Self::AuxNone(String::new())
    }
}

#[derive(Default, Debug)]
pub struct Node {
    pub id: NodeId,
    pub text: String,
    pub typ: NodeType,
    left: i64,
    right: i64,
    depth: i64,
}

impl NodeType {
    pub(crate) fn type_tikz(&self) -> Option<&'static str> {
        match self {
            NodeType::Terminal(node) => Some("term"),
            NodeType::Io(node) => Some("io"),
            NodeType::Process(node) => Some("instr"),
            NodeType::Decision(..)
            | NodeType::PreconditionLoop(..)
            | NodeType::PostconditionLoop(..) => Some("decision"),
            NodeType::AuxNone(_) | NodeType::AuxReturn(_) => Some(""),
            NodeType::Jump(..) => None,
        }
    }
    fn take(&mut self) -> Self {
        std::mem::replace(self, AuxNone(String::new()))
    }
}
#[inline(always)]
pub fn aux_id(node_id: NodeId) -> NodeId {
    node_id + (0x01 << 63)
}
impl Node {
    pub fn new(id: NodeId, text: String, typ: NodeType) -> Self {
        Self {
            id,
            text,
            typ,
            left: 0,
            right: 0,
            depth: 1,
        }
    }

    pub fn left(&self) -> i64 {
        self.left
    }

    pub fn right(&self) -> i64 {
        self.right
    }

    pub fn full_width(&self) -> i64 {
        self.right + self.left + 1
    }

    pub fn depth(&self) -> i64 {
        self.depth
    }
    /// Returns the tuple of (left, right, depth)
    /// If `this` is `None`, returns default values `(0, 0, 1)`
    pub fn lrd(&self) -> (i64, i64, i64) {
        (self.left, self.right, self.depth)
    }
    pub fn update_cons(mut self, cons: Node) -> Node {
        use NodeType::*;
        println!("update_cons {}", self.id);
        let (cons_left, cons_right, cons_depth) = cons.lrd();
        match self.typ.take() {
            Terminal(_) => {
                with!(self.with_cons_dims(&cons) => typ = Terminal(Some(Box::new(cons))))
            }
            Io(node) => {
                with!(self.with_cons_dims(&cons) => typ = Io(Some(Box::new(cons))))
            }
            Process(node) => {
                with!(self.with_cons_dims(&cons) => typ = Process(Some(Box::new(cons))))
            }
            Decision(l, r, _) => {
                let l_ref = l.as_deref();
                let r_ref = r.as_deref();
                let max_proper_depth =
                    1 + i64::max(l_ref.map_or(0, Self::depth), r_ref.map_or(0, Self::depth));
                let new_cons = Box::new(cons);
                with!(self:
                    left = l_ref.map_or(0, Self::full_width).max(cons_left),
                    // FIXME: I have no idea how to translate it from F#
                    right = (cons_right+1).max(r_ref.map_or(1, Self::right)),
                    // If no continuation, increase depth to insert an auxiliary reconcile node
                    depth = new_cons.depth + max_proper_depth,
                    typ = Decision(l, r, new_cons)
                )
            }
            PreconditionLoop(body, has_cons) => {
                let left = body.left.max(cons_left) + 1;
                // One extra allocated lane for the right subtree may be left empty (?) if there
                // are no break operators in the loop body
                let right = body.right.max(cons_right) + 1;
                let depth = self.depth + body.depth + 1;
                let cons = Some(Box::new(cons));
                with!(self: left, right, depth, typ=PreconditionLoop(body, cons))
            }
            PostconditionLoop(body, has_cons) => {
                let cons = Some(Box::new(cons)); 
                with!(self:
                    left = body.left.max(cons_left) + 1,
                    right = body.right.max(cons_right) + 1,
                    depth = body.depth + cons_depth,
                    typ = PostconditionLoop(body, cons)
                )
            }
            typ @ AuxNone(_) | typ @ AuxReturn(_) | typ @ Jump(..) => {
                eprintln!("updateCons called on node without cons");
                with!(self: typ)
            }
        }
    }
    fn with_cons_dims(self, cons: &Node) -> Self {
        with!(self:
            left = cons.left,
            right = cons.right,
            depth = cons.depth + 1)
    }
    // fn node_cons(self, prev: Node) -> Option<Node> {
    //     use NodeType::*;
    //     match prev.typ {
    //         Terminal(cons) => {
    //             let cons_traversed = cons.map(|x| node_cons(Box::into_inner(x), self));
    //         }
    //         _ => todo!(),
    //     }
    //     todo!()
    // }
}

// pub fn node_cons(next: Node, prev: Node) -> Node {
//     // let mut new_cont = None;
//     println!("node_cons {}->{}", prev.id, next.id);
//     // let update_cons = |n| Node::update_cons(prev, n);
//     match prev.typ {
//         NodeType::Terminal(cons) => todo!(),
//         NodeType::Io(node) => todo!(),
//         NodeType::Process(node) => todo!(),
//         NodeType::Decision(node, node1, node2) => todo!(),
//         NodeType::PreconditionLoop(node, node1) => todo!(),
//         _ => panic!("unable to continue non-unary node"),
//     }
// }

// pub fn traverse_to_end(next: Node, cons: Option<Node>) -> Option<Node> {
//     match cons {
//         Some(cons) => Some(node_cons(cons, next)),
//         None => Some(next),
//     }
// }
