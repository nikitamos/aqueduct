use std::{
    cell::RefCell,
    fmt::Debug,
    rc::{Rc, Weak},
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};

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
pub struct DecisionNode {
    pub(crate) l: MaybeNode,
    pub(crate) r: MaybeNode,
    pub(crate) next: MaybeNode,
}

impl DecisionNode {
    /// Dimensions of the left branch subtree
    #[inline(always)]
    pub fn left_dimensions(&self) -> Option<TreeDimensions> {
        self.l.as_deref().map(Node::lrd)
    }
    /// Dimensions of the left branch subtree
    #[inline(always)]
    pub fn right_dimensions(&self) -> Option<TreeDimensions> {
        self.r.as_deref().map(Node::lrd)
    }
    /// Amount of cells to shift left branch
    #[inline(always)]
    pub fn left_shift(&self) -> i32 {
        let shift_of_right = self.right_dimensions().map_or_default(TreeDimensions::left);
        shift_of_right + self.left_dimensions().map_or_default(TreeDimensions::right)
    }
    /// Amount of cells to shift right branch
    #[inline(always)]
    pub fn right_shift(&self) -> i32 {
        let left_space = self.right_dimensions().map_or_default(TreeDimensions::left);
        if left_space > 0 { 1 } else { 0 }
    }
    pub fn subtree_height(&self) -> i32 {
        i32::max(
            self.l.as_deref().map_or_default(Node::depth),
            self.r.as_deref().map_or_default(Node::depth),
        )
    }
}

#[derive(Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LoopStyle {
    #[default]
    ChamferedRect,
}

#[derive(Debug, Default)]
pub struct LoopNode {
    pub(crate) body: MaybeNode,
    pub(crate) exit: MaybeNode,
    pub(crate) style: LoopStyle,
}

impl LoopNode {
    pub fn end_node_location(&self, start_location: GridLocation) -> GridLocation {
        start_location.below(self.body.as_deref().map_or_default(Node::depth) + 1)
    }
}

#[derive(Debug)]
pub struct JumpNode {
    target: WeakNode,
    direction: JumpDirection,
}

#[derive(Debug)]
pub enum NodeType {
    Terminal(MaybeNode),
    Io(MaybeNode),
    Process(MaybeNode),
    Decision(DecisionNode),
    Jump {
        target: WeakNode,
        direction: JumpDirection,
    },
    PreconditionLoop(LoopNode),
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
            NodeType::Decision(DecisionNode { next, .. }) => Some(next),
            NodeType::Jump { .. } => None,
            NodeType::PreconditionLoop(LoopNode { exit, .. })
            | NodeType::PostconditionLoop { exit, .. } => Some(exit),
        }
    }
    fn next(&self) -> MaybeNode {
        match self {
            NodeType::Terminal(node) | NodeType::Io(node) | NodeType::Process(node) => node.clone(),
            NodeType::Decision(DecisionNode { next, .. }) => next.clone(),
            NodeType::Jump { .. } => None,
            NodeType::PreconditionLoop(LoopNode { exit, .. })
            | NodeType::PostconditionLoop { exit, .. } => exit.clone(),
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

/// Is location given relative to the subtree root or parent node?
#[derive(Default, Copy, Clone, Debug, PartialEq)]
pub struct GridLocation {
    pub x: i32,
    pub y: i32,
}

impl GridLocation {
    pub fn below_left(self, below: i32, left: i32) -> GridLocation {
        with!(self: x = self.x - left, y = self.y + below)
    }
    pub fn below_right(self, below: i32, left: i32) -> GridLocation {
        with!(self: x = self.x + left, y = self.y + below)
    }
    pub fn below(self, below: i32) -> GridLocation {
        with!(self: y = self.y + below)
    }
    pub fn right(self, right: i32) -> GridLocation {
        with!(self: x = self.x + right)
    }
}

#[derive(Debug)]
pub struct NodeInner {
    text: String,
    left: i32,
    right: i32,
    depth: i32,
    location: GridLocation,
    typ: NodeType,
    parent: WeakNode,
    next: MaybeNode,
    die: bool,
}

impl NodeInner {
    pub fn set_dimensions(&mut self, TreeDimensions(l, r, d): TreeDimensions) {
        self.left = l;
        self.right = r;
        self.depth = d;
    }
}

#[derive(Debug, Clone, Copy, Default, Hash, PartialEq, Eq, PartialOrd, Ord)]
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
    pub fn width(self) -> i32 {
        self.0 + self.1 + 1
    }
    pub fn set_left(&mut self, left: i32) {
        self.0 = left;
    }
    pub fn set_right(&mut self, right: i32) {
        self.1 = right;
    }
    pub fn set_depth(&mut self, depth: i32) {
        self.2 = depth;
    }
    /// Returns the dimension of tree when `other` is
    /// stacked right after `self`
    pub fn stack(self, other: TreeDimensions) -> TreeDimensions {
        TreeDimensions(self.0.max(other.0), self.1.max(other.1), self.2 + other.2)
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

pub type NodeId = u64;

pub struct Node {
    inner: RefCell<NodeInner>,
    id: NodeId,
}

impl Debug for Node {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.inner().fmt(f)
    }
}

impl Node {
    fn next_id() -> u64 {
        static ID_COUNTER: AtomicU64 = AtomicU64::new(0);
        ID_COUNTER.fetch_add(1, Relaxed)
    }
    pub fn new(text: String, typ: NodeType) -> Rc<Self> {
        Rc::new(Self {
            inner: RefCell::new(NodeInner {
                text,
                typ,
                left: 0,
                right: 0,
                depth: 1,
                location: GridLocation::default(),
                parent: None,
                next: None,
                die: false,
            }),
            id: Self::next_id(),
        })
    }
    pub fn id(&self) -> u64 {
        self.id
    }
    fn inner(&self) -> std::cell::Ref<'_, NodeInner> {
        self.inner.borrow()
    }
    fn inner_mut(&self) -> std::cell::RefMut<'_, NodeInner> {
        self.inner.borrow_mut()
    }

    pub fn die(&self) -> bool {
        self.inner().die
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

    pub fn location(&self) -> GridLocation {
        self.inner().location
    }

    /// Returns the tuple of (left, right, depth)
    /// If `this` is `None`, returns default values `(0, 0, 1)`
    #[doc(alias = "dimensions")]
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
        let _inner = self.inner_mut();
        todo!()
    }

    pub fn remove(self: Rc<Self>) {
        let inner = self.inner_mut();
        let Some(_parent) = inner.parent.as_ref().unwrap().upgrade() else {
            todo!()
        };
        // parent.
    }

    fn set_location(&self, location: GridLocation) {
        self.inner_mut().location = location;
    }

    pub fn build_graph(&self, location: GridLocation) {
        self.update_subtree_dimensions();
        self.place_at(location);
    }

    pub(crate) fn place_at(&self, location: GridLocation) {
        let mut inner = self.inner_mut();
        inner.location = location;
        let _location = match &inner.typ {
            NodeType::Terminal(next) | NodeType::Io(next) | NodeType::Process(next) => {
                if let Some(next) = next {
                    next.place_at(location.below(1));
                }
                location
            }
            NodeType::Decision(d) => {
                let left_shift = d.l.as_deref().map_or_default(Node::right);
                let right_shift = d.r.as_deref().map_or_default(Node::left) + 1;
                if let Some(ref l) = d.l {
                    l.place_at(location.below_left(1, left_shift));
                }
                if let Some(ref r) = d.r {
                    r.place_at(location.below_right(1, right_shift));
                }
                if let Some(ref next) = d.next {
                    next.place_at(location.below(d.subtree_height() + 1));
                }
                location
            }
            NodeType::Jump {
                target: _,
                direction: _,
            } => todo!(),
            NodeType::PreconditionLoop(cycle) => {
                if LoopStyle::ChamferedRect == cycle.style {
                    let shift = inner.left + 1;
                    if let Some(ref exit) = cycle.exit {
                        exit.place_at(location.below_right(1, shift));
                    }
                    location.right(shift)
                } else {
                    unreachable!()
                }
            }
            NodeType::PostconditionLoop { body: _, exit: _ } => todo!(),
        };
    }

    pub fn update_subtree_dimensions(&self) -> TreeDimensions {
        let mut inner = self.inner_mut();
        let dimensions = match &inner.typ {
            NodeType::Terminal(next) | NodeType::Io(next) | NodeType::Process(next) => {
                Self::update_maybe_dimensions(next, &inner)
            }
            NodeType::Decision(d) => Self::update_decision_dimensions(d, &inner),
            NodeType::Jump {
                target: _,
                direction: _,
            } => todo!(),
            NodeType::PreconditionLoop(cycle) => Self::update_loop_dimension(cycle),
            NodeType::PostconditionLoop { body: _, exit: _ } => todo!(),
        };
        inner.set_dimensions(dimensions);
        dimensions
    }
    pub fn typ<T>(&self, map_typ: impl FnOnce(&NodeType) -> T) -> T {
        map_typ(&self.inner().typ)
    }
    pub fn parent(&self) -> Option<Rc<Node>> {
        self.inner().parent.as_ref().and_then(Weak::upgrade)
    }
    pub fn next(&self) -> Option<Rc<Node>> {
        self.inner().typ.next()
    }
    pub fn text(&self) -> String {
        self.inner().text.clone()
    }

    pub fn update_maybe_dimensions(next: &MaybeNode, _inner: &NodeInner) -> TreeDimensions {
        if let Some(next) = next {
            let mut dim = next.update_subtree_dimensions();
            dim.2 = dim.depth() + 1;
            dim
        } else {
            TreeDimensions(0, 0, 1)
        }
    }

    /// Gets dangling nodes in the subtree,
    /// i.e. all such nodes that do not have
    /// continuation and are not terminal
    pub fn dangling_nodes(self: Rc<Self>) -> Box<dyn Iterator<Item = Rc<Node>>> {
        Rc::clone(&self).typ(|ty| match ty {
            NodeType::Terminal(Some(next))
            | NodeType::Io(Some(next))
            | NodeType::Process(Some(next))
            | NodeType::Decision(DecisionNode {
                next: Some(next), ..
            }) => Rc::clone(next).dangling_nodes(),
            NodeType::Decision(DecisionNode { l, r, next: _ }) => {
                Box::new(Box::new(std::iter::chain(
                    l.clone().into_iter().flat_map(|x| x.dangling_nodes()),
                    r.clone().into_iter().flat_map(|x| x.dangling_nodes()),
                )))
            }
            NodeType::Jump { .. } => Box::new(std::iter::empty()),
            NodeType::PreconditionLoop(_loop_node) => todo!(),
            NodeType::PostconditionLoop { body: _, exit: _ } => todo!(),
            NodeType::Terminal(None) | NodeType::Io(None) | NodeType::Process(None) => {
                let res: Box<dyn Iterator<Item = _>> = match self.die() {
                    true => Box::new(std::iter::empty()),
                    false => Box::new(std::iter::once(self)),
                };
                res
            }
        })
    }

    pub fn update_decision_dimensions(
        decision: &DecisionNode,
        _inner: &NodeInner,
    ) -> TreeDimensions {
        let left_dims = decision.l.as_deref().map(|x| x.update_subtree_dimensions());
        let right_dims = decision.r.as_deref().map(|x| x.update_subtree_dimensions());
        // Reconcile node must be inserted.
        // Maximum of branch depths plus the decision node itself
        let proper_depth = i32::max(
            left_dims.map_or(0, TreeDimensions::depth),
            right_dims.map_or(0, TreeDimensions::depth),
        );

        let left = left_dims.map_or(0, TreeDimensions::width);
        let right = right_dims.map_or(1, TreeDimensions::width);

        let next_dims = decision
            .next
            .as_deref()
            .map_or(TreeDimensions(0, 0, 1), |x| {
                Self::update_subtree_dimensions(x)
            });
        TreeDimensions(left, right, proper_depth).stack(next_dims)
    }
    fn update_loop_dimension(cycle: &LoopNode) -> TreeDimensions {
        match cycle.style {
            LoopStyle::ChamferedRect => {
                let body_dimension = cycle
                    .body
                    .as_deref()
                    .map_or_default(|x| x.update_subtree_dimensions());
                TreeDimensions(0, 1 + body_dimension.width(), body_dimension.depth() + 1)
            }
        }
    }
}
