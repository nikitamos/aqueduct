use std::{
    cell::RefCell,
    fmt::Debug,
    rc::{Rc, Weak},
};

pub type NodeId = i32;
type MaybeNode = Option<Rc<Node>>;
type WeakNode = Option<Weak<Node>>;

#[derive(Debug)]
pub enum JumpDirection {
    ForwardAfter(WeakNode),
    ForwardBefore(WeakNode),
    BackwardBefore(WeakNode),
    BackwardAfter(WeakNode),
}

#[derive(Debug)]
pub enum NodeType {
    Terminal(MaybeNode),
    Io(MaybeNode),
    Process(MaybeNode),
    Decision {
        l: MaybeNode,
        r: MaybeNode,
        next: MaybeNode,
    },
    Jump {
        target: WeakNode,
        direction: JumpDirection,
    },
    PreconditionLoop {
        body: MaybeNode,
        exit: MaybeNode,
    },
    PostconditionLoop {
        body: MaybeNode,
        exit: MaybeNode,
    },
}

impl NodeType {
    /// Returns mutable reference to the next node if it exists
    /// or [`None`] if is not supported by the node type
    fn next_mut(&mut self) -> Option<&mut MaybeNode> {
        match self {
            NodeType::Terminal(node) | NodeType::Io(node) | NodeType::Process(node) => Some(node),
            NodeType::Decision { next, .. } => Some(next),
            NodeType::Jump { .. } => None,
            NodeType::PreconditionLoop { exit, .. } | NodeType::PostconditionLoop { exit, .. } => {
                Some(exit)
            }
        }
    }
    fn next(&self) -> MaybeNode {
        match self {
            NodeType::Terminal(node) | NodeType::Io(node) | NodeType::Process(node) => node.clone(),
            NodeType::Decision { next, .. } => next.clone(),
            NodeType::Jump { .. } => None,
            NodeType::PreconditionLoop { exit, .. } | NodeType::PostconditionLoop { exit, .. } => {
                exit.clone()
            }
        }
    }
    /// # Summary
    /// Sets the next node to `next`. If `self` already
    /// has next node, it is reparented to the `next`.
    /// `next` must have no continuation; if it has continuation,
    /// this function is no-op and returns `false`.
    ///
    /// # Returns
    /// - `true` if `next` was updated successfully.
    /// - `false` if `self` does not support continuations
    ///   or `next` has children.
    fn set_next(&mut self, next: Rc<Node>) -> bool {
        let Some(old_next) = self.next_mut() else {
            return false;
        };
        if let Some(old_next) = old_next {
            if next.next().is_some() {
                return false;
            }
            next.insert_after(Rc::clone(old_next));
            *old_next = next;
        } else {
            *old_next = Some(next);
        }
        true
    }
}

#[derive(Debug)]
pub struct NodeInner {
    text: String,
    left: i32,
    right: i32,
    depth: i32,
    typ: NodeType,
    parent: WeakNode,
    next: MaybeNode,
}

#[derive(Debug, Clone, Copy)]
pub struct TreeDimensions(pub i32, pub i32, pub i32);
impl TreeDimensions {
    pub fn left(self) -> i32 {
        self.0
    }
    pub fn right(self) -> i32 {
        self.1
    }
    pub fn depth(self) -> i32 {
        self.2
    }
}

impl NodeInner {
    fn remove_subtree(&mut self) {
        if let Some(child) = self.typ.next_mut() {
            *child = None;
        }
    }
    fn lrd(&self) -> TreeDimensions {
        TreeDimensions(self.left, self.right, self.depth)
    }
}

pub struct Node {
    inner: RefCell<NodeInner>,
}

impl Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.inner().fmt(f)
    }
}

impl Node {
    pub fn new(text: String, typ: NodeType) -> Rc<Self> {
        Rc::new(Self {
            inner: RefCell::new(NodeInner {
                text,
                typ,
                left: 0,
                right: 0,
                depth: 1,
                parent: None,
                next: None,
            }),
        })
    }
    fn inner(&self) -> std::cell::Ref<'_, NodeInner> {
        self.inner.borrow()
    }
    fn inner_mut(&self) -> std::cell::RefMut<'_, NodeInner> {
        self.inner.borrow_mut()
    }

    pub fn left(&self) -> i32 {
        self.inner().left
    }

    pub fn right(&self) -> i32 {
        self.inner().right
    }

    pub fn full_width(&self) -> i32 {
        let inner = self.inner();
        inner.right + inner.left + 1
    }

    pub fn depth(&self) -> i32 {
        self.inner().depth
    }
    /// Returns the tuple of (left, right, depth)
    /// If `this` is `None`, returns default values `(0, 0, 1)`
    pub fn lrd(&self) -> TreeDimensions {
        self.inner().lrd()
    }

    /// Inserts `cons` right after self.
    pub fn insert_after(&self, cons: Rc<Node>) {
        let mut inner = self.inner_mut();
        inner.typ.set_next(cons);
        // TODO: update the tree
        // todo!()
    }

    pub fn insert_before(self: Rc<Self>, parent: Rc<Node>) {
        parent.insert_after(Rc::clone(&self));
        let mut inner = self.inner_mut();
        todo!()
    }

    pub fn remove(self: Rc<Self>) {
        let mut inner = self.inner_mut();
        let Some(parent) = inner.parent.as_ref().unwrap().upgrade() else {
            todo!()
        };
        // parent.
    }
    pub fn update_subtree_dimensions(&self, depth: i32) -> TreeDimensions {
        let mut inner = self.inner_mut();
        match &inner.typ {
            NodeType::Terminal(next) | NodeType::Io(next) | NodeType::Process(next) => {
                if let Some(next) = next {
                    let TreeDimensions(l, r, _) = next.update_subtree_dimensions(depth + 1);
                    inner.left = l;
                    inner.right = r;
                } else {
                    inner.left = 0;
                    inner.right = 0;
                }
                inner.depth = depth;
            }
            NodeType::Decision { l, r, next } => {
                let left_dims = l.as_deref().map(|x| x.update_subtree_dimensions(0));
                let right_dims = r.as_deref().map(|x| x.update_subtree_dimensions(0));
                // Reconcile node must be inserted.
                // Maximum of branch depths plus the decision node itself
                let proper_depth = left_dims
                    .map_or(0, TreeDimensions::depth)
                    .max(right_dims.map_or(0, TreeDimensions::depth))
                    + 1;
                // If right branch is present, or the left one takes space on the right,
                // the left branch should be shifted to the left.
                let left_shift = {
                    let shift_of_right = if r.is_some() { 1 } else { 0 };
                    shift_of_right + left_dims.map(TreeDimensions::right).unwrap_or_default()
                };
                // If right branch takes space on the left, it
                // should be shifted to the right.
                let right_shift = {
                    let left_space = right_dims.map(TreeDimensions::left).unwrap_or_default();
                    if left_space > 0 {
                        1
                    } else {
                        0
                    }
                };

                let proper_left = todo!();
                let proper_right = todo!();
                let next_dims = next.as_deref().map_or(TreeDimensions(0, 0, 0), |x| {
                    Self::update_subtree_dimensions(x, depth + proper_depth)
                });
                // let next_dims =
            }
            NodeType::Jump { target, direction } => todo!(),
            NodeType::PreconditionLoop { body, exit } => todo!(),
            NodeType::PostconditionLoop { body, exit } => todo!(),
        }
        inner.lrd()
    }
    pub fn typ<T>(&self, map_typ: impl FnOnce(&NodeType) -> T) -> T {
        map_typ(&self.inner().typ)
    }
    pub fn parent(&self) -> Option<Rc<Node>> {
        self.inner().parent.as_ref().map(Weak::upgrade).flatten()
    }
    pub fn next(&self) -> Option<Rc<Node>> {
        self.inner().typ.next()
    }
    pub fn text(&self) -> String {
        self.inner().text.clone()
    }
}
