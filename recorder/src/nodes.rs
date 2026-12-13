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
    /// Left (true) branch of the decision.
    pub fn left(&self) -> Option<Rc<Node>> {
        self.l.clone()
    }

    /// Right (false) branch of the decision.
    pub fn right(&self) -> Option<Rc<Node>> {
        self.r.clone()
    }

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
            NodeType::Decision(DecisionNode { l, r, next: None }) => {
                // An empty branch is an implicit pass-through, therefore the
                // decision itself is a dangling end of that branch. Without
                // this, a decision with two empty branches at the end of an
                // outer branch would not be connected to the merge point.
                let mut dangling = Vec::new();
                match l {
                    Some(branch) => dangling.extend(Rc::clone(branch).dangling_nodes()),
                    None => dangling.push(Rc::clone(&self)),
                }
                match r {
                    Some(branch) => dangling.extend(Rc::clone(branch).dangling_nodes()),
                    None => {
                        if dangling.first().is_none_or(|node| node.id() != self.id()) {
                            dangling.push(Rc::clone(&self));
                        }
                    }
                }
                Box::new(dangling.into_iter())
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
        // The decision itself occupies one row above its branches. Omitting
        // this row made nested decisions report a subtree one row shorter than
        // it really is, which in turn placed the outer continuation on top of
        // the inner one.
        let branch_depth = i32::max(
            left_dims.map_or(0, TreeDimensions::depth),
            right_dims.map_or(0, TreeDimensions::depth),
        );
        let own_depth = branch_depth + 1;

        let left = left_dims.map_or(0, TreeDimensions::width);
        let right = right_dims.map_or(1, TreeDimensions::width);

        let next_dims = decision
            .next
            .as_deref()
            .map_or(TreeDimensions::default(), |x| {
                Self::update_subtree_dimensions(x)
            });
        TreeDimensions(left, right, own_depth).stack(next_dims)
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

#[cfg(test)]
mod tests {
    use super::*;

    fn terminal(text: &str) -> Rc<Node> {
        Node::new(text.to_string(), NodeType::Terminal(None))
    }

    fn process(text: &str) -> Rc<Node> {
        Node::new(text.to_string(), NodeType::Process(None))
    }

    fn decision(
        text: &str,
        left: Option<Rc<Node>>,
        right: Option<Rc<Node>>,
        next: Option<Rc<Node>>,
    ) -> Rc<Node> {
        Node::new(
            text.to_string(),
            NodeType::Decision(DecisionNode {
                l: left,
                r: right,
                next,
            }),
        )
    }

    #[test]
    fn node_ids_are_unique_and_text_is_preserved() {
        // Arrange / Act
        let first = process("first");
        let second = process("second");

        // Assert
        assert_ne!(first.id(), second.id());
        assert_eq!(first.text(), "first");
        assert_eq!(second.text(), "second");
    }

    #[test]
    fn tree_dimensions_accessors_and_stack() {
        // Arrange
        let mut dimensions = TreeDimensions(1, 2, 3);

        // Act / Assert
        assert_eq!(dimensions.left(), 1);
        assert_eq!(dimensions.right(), 2);
        assert_eq!(dimensions.depth(), 3);
        assert_eq!(dimensions.width(), 4);

        dimensions.set_left(5);
        dimensions.set_right(6);
        dimensions.set_depth(7);
        assert_eq!(dimensions, TreeDimensions(5, 6, 7));

        let stacked = TreeDimensions(1, 4, 2).stack(TreeDimensions(3, 2, 5));
        assert_eq!(stacked, TreeDimensions(3, 4, 7));
    }

    #[test]
    fn grid_location_arithmetic_moves_in_expected_directions() {
        // Arrange
        let location = GridLocation { x: 3, y: 4 };

        // Act / Assert
        assert_eq!(location.below(2), GridLocation { x: 3, y: 6 });
        assert_eq!(location.right(5), GridLocation { x: 8, y: 4 });
        assert_eq!(location.below_left(2, 1), GridLocation { x: 2, y: 6 });
        assert_eq!(location.below_right(2, 1), GridLocation { x: 4, y: 6 });
    }

    #[test]
    fn set_next_appends_continuation() {
        // Arrange
        let first = process("first");
        let second = process("second");

        // Act
        let inserted = first.inner_mut().typ.set_next(Rc::clone(&second));

        // Assert
        assert!(inserted);
        assert_eq!(first.next().unwrap().text(), "second");
    }

    #[test]
    fn set_next_reparents_existing_continuation() {
        // Arrange
        let first = process("first");
        let second = process("second");
        let third = process("third");
        first.inner_mut().typ.set_next(Rc::clone(&second));

        // Act
        let inserted = first.inner_mut().typ.set_next(Rc::clone(&third));

        // Assert
        assert!(inserted);
        assert_eq!(first.next().unwrap().text(), "third");
        assert_eq!(third.next().unwrap().text(), "second");
    }

    #[test]
    fn set_next_rejects_continuation_that_already_has_next() {
        // Arrange
        let first = process("first");
        let second = process("second");
        let third = process("third");
        let fourth = process("fourth");
        first.inner_mut().typ.set_next(Rc::clone(&second));
        third.inner_mut().typ.set_next(Rc::clone(&fourth));

        // Act
        let inserted = first.inner_mut().typ.set_next(Rc::clone(&third));

        // Assert
        assert!(!inserted);
        assert_eq!(first.next().unwrap().text(), "second");
    }

    #[test]
    fn set_next_is_not_supported_by_jump_nodes() {
        // Arrange
        let node = Node::new(
            "jump".to_string(),
            NodeType::Jump {
                target: None,
                direction: JumpDirection::ForwardAfter(None),
            },
        );

        // Act
        let inserted = node.inner_mut().typ.set_next(process("next"));

        // Assert
        assert!(!inserted);
        assert!(node.next().is_none());
    }

    #[test]
    fn insert_after_links_nodes_and_next_accessor_follows_chain() {
        // Arrange
        let first = process("first");
        let second = process("second");

        // Act
        first.insert_after(Rc::clone(&second));

        // Assert
        assert_eq!(first.next().unwrap().text(), "second");
        assert!(second.next().is_none());
    }

    #[test]
    fn parent_accessor_returns_upgraded_weak_pointer() {
        // Arrange
        let parent = process("parent");
        let child = process("child");
        child.inner_mut().parent = Some(Rc::downgrade(&parent));

        // Act / Assert
        assert_eq!(child.parent().unwrap().text(), "parent");
        drop(parent);
        assert!(child.parent().is_none());
    }

    #[test]
    fn build_graph_places_sequence_vertically() {
        // Arrange
        let first = process("first");
        let second = process("second");
        first.insert_after(Rc::clone(&second));

        // Act
        first.build_graph(GridLocation::default());

        // Assert
        assert_eq!(first.location(), GridLocation { x: 0, y: 0 });
        assert_eq!(second.location(), GridLocation { x: 0, y: 1 });
        assert_eq!(first.lrd(), TreeDimensions(0, 0, 2));
    }

    #[test]
    fn build_graph_places_decision_branches_and_continuation() {
        // Arrange
        let left = process("left");
        let right = process("right");
        let next = process("next");
        let root = decision("condition", Some(left.clone()), Some(right.clone()), Some(next.clone()));

        // Act
        root.build_graph(GridLocation::default());

        // Assert
        assert_eq!(root.location(), GridLocation { x: 0, y: 0 });
        assert_eq!(left.location(), GridLocation { x: 0, y: 1 });
        assert_eq!(right.location(), GridLocation { x: 1, y: 1 });
        assert_eq!(next.location(), GridLocation { x: 0, y: 2 });
    }

    #[test]
    fn build_graph_places_decision_with_empty_branches() {
        // Arrange
        let next = process("next");
        let root = decision("condition", None, None, Some(next.clone()));

        // Act
        root.build_graph(GridLocation::default());

        // Assert
        assert_eq!(next.location(), GridLocation { x: 0, y: 1 });
        assert_eq!(root.lrd().depth(), 2);
    }

    #[test]
    fn decision_dimensions_helpers_are_consistent() {
        // Arrange
        let left = process("left");
        let right = process("right");
        let root = decision("condition", Some(left), Some(right), None);
        root.update_subtree_dimensions();
        let dimensions = root.typ(|typ| match typ {
            NodeType::Decision(d) => (
                d.left_dimensions(),
                d.right_dimensions(),
                d.left_shift(),
                d.right_shift(),
                d.subtree_height(),
            ),
            _ => unreachable!(),
        });

        // Act / Assert
        assert_eq!(dimensions.0, Some(TreeDimensions(0, 0, 1)));
        assert_eq!(dimensions.1, Some(TreeDimensions(0, 0, 1)));
        assert_eq!(dimensions.2, 0);
        assert_eq!(dimensions.3, 0);
        assert_eq!(dimensions.4, 1);
    }

    #[test]
    fn dangling_nodes_returns_tail_of_sequence() {
        // Arrange
        let first = process("first");
        let last = process("last");
        first.insert_after(Rc::clone(&last));

        // Act
        let dangling: Vec<_> = Rc::clone(&first).dangling_nodes().collect();

        // Assert
        assert_eq!(dangling.len(), 1);
        assert_eq!(dangling[0].id(), last.id());
    }

    #[test]
    fn dangling_nodes_skips_dead_ending_nodes() {
        // Arrange
        let node = process("dead");
        node.inner_mut().die = true;

        // Act
        let dangling: Vec<_> = Rc::clone(&node).dangling_nodes().collect();

        // Assert
        assert!(dangling.is_empty());
        assert!(node.die());
    }

    #[test]
    fn dangling_nodes_counts_empty_branches_of_terminal_decision() {
        // Arrange
        let root = decision("condition", None, None, None);

        // Act
        let dangling: Vec<_> = Rc::clone(&root).dangling_nodes().collect();

        // Assert
        assert_eq!(dangling.len(), 1);
        assert_eq!(dangling[0].id(), root.id());
    }

    #[test]
    fn dangling_nodes_counts_decision_as_empty_branch() {
        // Arrange
        let left = process("left");
        let root = decision("condition", Some(left.clone()), None, None);

        // Act
        let dangling: Vec<_> = Rc::clone(&root).dangling_nodes().collect();

        // Assert
        assert_eq!(dangling.len(), 2);
        assert!(dangling.iter().any(|node| node.id() == left.id()));
        assert!(dangling.iter().any(|node| node.id() == root.id()));
    }

    #[test]
    fn dangling_nodes_uses_continuation_when_present() {
        // Arrange
        let next = process("next");
        let root = decision("condition", None, None, Some(next.clone()));

        // Act
        let dangling: Vec<_> = Rc::clone(&root).dangling_nodes().collect();

        // Assert
        assert_eq!(dangling.len(), 1);
        assert_eq!(dangling[0].id(), next.id());
    }

    #[test]
    fn precondition_loop_dimensions_include_body_width_and_depth() {
        // Arrange
        let body = process("body");
        let exit = process("exit");
        let loop_node = Node::new(
            "loop".to_string(),
            NodeType::PreconditionLoop(LoopNode {
                body: Some(body),
                exit: Some(exit.clone()),
                style: LoopStyle::ChamferedRect,
            }),
        );

        // Act
        let dimensions = loop_node.update_subtree_dimensions();
        loop_node.build_graph(GridLocation::default());

        // Assert
        assert_eq!(dimensions, TreeDimensions(0, 2, 2));
        assert_eq!(exit.location(), GridLocation { x: 1, y: 1 });
    }

    #[test]
    fn loop_end_location_is_below_body() {
        // Arrange
        let body = process("body");
        body.update_subtree_dimensions();
        let loop_node = LoopNode {
            body: Some(body),
            exit: None,
            style: LoopStyle::ChamferedRect,
        };

        // Act
        let end = loop_node.end_node_location(GridLocation { x: 4, y: 5 });

        // Assert
        assert_eq!(end, GridLocation { x: 4, y: 7 });
    }

    #[test]
    fn update_maybe_dimensions_without_continuation_is_default() {
        // Arrange
        let node = process("node");

        // Act
        let dimensions = Node::update_maybe_dimensions(&None, &node.inner());

        // Assert
        assert_eq!(dimensions, TreeDimensions(0, 0, 1));
    }
}
