//! A simple Concrete Syntax Tree (CST) library.
//!
//! This library is fairly low level and provides little-to-no functionality beyond a
//! basic Concrete Syntax Tree implementation.

#![no_std]
#![warn(missing_debug_implementations)]

extern crate alloc;

use {
    alloc::vec::Vec,
    core::{fmt, ops},
};

/// References a node within a [`ConcreteSyntaxTree`].
#[derive(Clone)]
struct NodeData<L> {
    /// The label of the node.
    ///
    /// This is typically a number of an enum which tags the node with a specific semantic meaning.
    label: L,

    /// The number of descendants of the node. This is the number of children this node has,
    /// including indirect descendants.
    ///
    /// For terminal nodes (i.e. tokens, or leaf nodes), this is zero.
    descendant_count: u16,

    /// The start position of the node.
    start: u32,
    /// The end position of the node.
    end: u32,
}

/// Represents a complete concrete syntax tree.
#[derive(Clone)]
pub struct ConcreteSyntaxTree<L> {
    /// The list of nodes of the tree.
    ///
    /// The nodes here are stored contiguously in "pre-order traversal" order, which means that it
    /// is possible to traverse its direct children by skipping `descendant_count + 1` nodes
    /// each time.
    nodes: Vec<NodeData<L>>,
}

impl<L> ConcreteSyntaxTree<L> {
    /// Creates a new [`Builder<L>`].
    #[inline]
    pub fn builder() -> Builder<L> {
        Builder::default()
    }

    /// Returns an iterator over the roots of the tree.
    #[inline]
    pub fn roots(&self) -> Roots<'_, L> {
        Roots {
            tree: self.nodes.as_slice(),
            index: 0,
        }
    }

    /// Returns an iterator over all nodes in the tree.
    ///
    /// The iterator produces the nodes in pre-order traversal order, meaning they are visited
    /// in the order they were produced in the first place.
    #[inline]
    pub fn iter(&self) -> Iter<'_, L> {
        Iter {
            tree: self.nodes.as_slice(),
            index: 0,
        }
    }

    /// Returns a [`Node<L>`] reference to the requested node by index.
    ///
    /// # Panics
    ///
    /// This function panics if the provided index is out of bounds.
    #[inline]
    pub fn node(&self, index: usize) -> Node<'_, L> {
        Node {
            tree: self.nodes.as_slice(),
            index,
        }
    }

    /// Returns a [`Node<L>`] reference to the requested node by index.
    ///
    /// # Safety
    ///
    /// The caller must ensure that the provided index is within bounds.
    #[inline]
    pub unsafe fn node_unchecked(&self, index: usize) -> Node<'_, L> {
        Node {
            tree: self.nodes.as_slice(),
            index,
        }
    }

    /// Returns the number of nodes in the tree.
    #[inline]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns whether the tree contains any elements.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }
}

impl<L: fmt::Debug> fmt::Debug for ConcreteSyntaxTree<L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fn fmt_recurse<L: fmt::Debug>(
            f: &mut fmt::Formatter,
            n: Node<L>,
            ident: usize,
        ) -> fmt::Result {
            writeln!(
                f,
                "{:ident$}{:?} {}..{}",
                "",
                n.label(),
                n.start(),
                n.end(),
                ident = ident * 2,
            )?;
            n.children().try_for_each(|n| fmt_recurse(f, n, ident + 1))
        }

        if f.alternate() {
            self.roots().try_for_each(|n| fmt_recurse(f, n, 0))
        } else {
            f.debug_struct("ConcreteSyntaxTree").finish_non_exhaustive()
        }
    }
}

impl<L> Default for ConcreteSyntaxTree<L> {
    #[inline]
    fn default() -> Self {
        Self { nodes: Vec::new() }
    }
}

/// Represents a shared reference to some node inside of a [`ConcreteSyntaxTree<L>`].
pub struct Node<'a, L> {
    /// The index of the node in the tree.
    ///
    /// **Invariant:** The index is always within the bounds of the tree.
    index: usize,
    /// The list of nodes of the tree.
    tree: &'a [NodeData<L>],
}

impl<'a, L> Node<'a, L> {
    /// Returns a shared reference to the [`NodeData<L>`] associated with this [`Node<L>`] view.
    #[inline]
    fn data(self) -> &'a NodeData<L> {
        // SAFETY: The `Node<L>` type is guaranteed to have a valid index within the tree.
        unsafe { self.tree.get_unchecked(self.index) }
    }

    /// Returns the index of the node within the tree.
    ///
    /// This index can be used when storing a reference to the node without needing to store
    /// the `'a` reference to the tree itself.
    ///
    /// This is also much leaner (x3 smaller than [`Node<L>`]).
    #[inline]
    pub fn index(self) -> usize {
        self.index
    }

    /// Returns the label of the node.
    #[inline]
    pub fn label(self) -> &'a L {
        &self.data().label
    }

    /// Returns the starting position of the node (inclusive).
    ///
    /// This is the index of the first byte that the node starts at.
    #[inline]
    pub fn start(self) -> usize {
        self.data().start as usize
    }

    /// Returns the ending position of the node (exclusive).
    ///
    /// This is the index of the last byte that the node ends at, plus one.
    #[inline]
    pub fn end(self) -> usize {
        self.data().end as usize
    }

    /// Returns the `Range<usize>` of text associated with this node.
    #[inline]
    pub fn range(self) -> ops::Range<usize> {
        self.data().start as usize..self.data().end as usize
    }

    /// Returns the total number of children of this node, including indirect descendants.
    ///
    /// If this function returns `0`, the node is a terminal (i.e. token) node.
    #[inline]
    pub fn descendant_count(self) -> usize {
        self.data().descendant_count as usize
    }

    /// Returns an iterator over the direct children of this node.
    #[inline]
    pub fn children(self) -> Children<'a, L> {
        Children {
            index: self.index + 1,
            remaining: self.data().descendant_count as usize,
            tree: self.tree,
        }
    }
}

impl<L> PartialEq for Node<'_, L> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
    }
}

impl<L> Eq for Node<'_, L> {}

impl<L> PartialOrd for Node<'_, L> {
    #[inline]
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<L> Ord for Node<'_, L> {
    #[inline]
    fn cmp(&self, other: &Self) -> core::cmp::Ordering {
        self.index.cmp(&other.index)
    }
}

impl<L> Clone for Node<'_, L> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<L> Copy for Node<'_, L> {}

impl<L: fmt::Debug> fmt::Debug for Node<'_, L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Node")
            .field("label", &self.data().label)
            .field("start", &self.data().start)
            .field("end", &self.data().end)
            .field("descendant_count", &self.data().descendant_count)
            .finish()
    }
}

/// An iterator over the direct children of a [`Node<L>`].
///
/// This is created by calling [`Node::children`].
#[derive(Clone)]
pub struct Children<'a, L> {
    /// The index of the next node to return.
    index: usize,
    /// The remaining number of nodes to skip over.
    remaining: usize,
    /// The tree containing all nodes.
    tree: &'a [NodeData<L>],
}

impl<'a, L> Iterator for Children<'a, L> {
    type Item = Node<'a, L>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining == 0 {
            return None;
        }

        debug_assert!(self.index < self.tree.len());

        let result_index = self.index;

        // SAFETY: We know by invariant that the index is within bounds because we haven't
        // yet exhausted the remaining nodes.
        let result_data = unsafe { self.tree.get_unchecked(self.index) };
        let subtree_size = result_data.descendant_count as usize + 1;

        debug_assert!(self.remaining >= subtree_size);

        // Advance the iterator to the next child node. We can do that by skipping over all
        // child nodes of the node we're returning right now.
        self.index += subtree_size;
        self.remaining -= subtree_size;

        Some(Node {
            index: result_index,
            tree: self.tree,
        })
    }
}

impl<L> fmt::Debug for Children<'_, L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Children").finish_non_exhaustive()
    }
}

/// An iterator over the roots of a [`ConcreteSyntaxTree<L>`].
///
/// An instance of this type is created by calling [`ConcreteSyntaxTree::roots`].
pub struct Roots<'a, L> {
    /// The index of the next root to return.
    index: usize,
    /// The tree containing all nodes.
    tree: &'a [NodeData<L>],
}

impl<'a, L> Iterator for Roots<'a, L> {
    type Item = Node<'a, L>;

    fn next(&mut self) -> Option<Self::Item> {
        let result_data = self.tree.get(self.index)?;
        let result_index = self.index;

        let subtree_size = result_data.descendant_count as usize + 1;
        self.index += subtree_size;

        Some(Node {
            index: result_index,
            tree: self.tree,
        })
    }
}

impl<L> fmt::Debug for Roots<'_, L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Roots").finish_non_exhaustive()
    }
}

/// An iterator over all the nodes in a [`ConcreteSyntaxTree<L>`].
pub struct Iter<'a, L> {
    /// The nodes of the tree.
    tree: &'a [NodeData<L>],
    /// The index of the next node to be returned.
    index: usize,
}

impl<'a, L> Iterator for Iter<'a, L> {
    type Item = Node<'a, L>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index >= self.tree.len() {
            None
        } else {
            let result_index = self.index;
            self.index += 1;
            Some(Node {
                index: result_index,
                tree: self.tree,
            })
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remainder = self.len();
        (remainder, Some(remainder))
    }
}

impl<L> ExactSizeIterator for Iter<'_, L> {
    #[inline]
    fn len(&self) -> usize {
        self.tree.len() - self.index
    }
}

impl<L> fmt::Debug for Iter<'_, L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Iter").finish_non_exhaustive()
    }
}

/// A temporary structure that helps creating a [`ConcreteSyntaxTree<L>`].
#[derive(Clone)]
pub struct Builder<L> {
    /// The nodes being added to the tree.
    nodes: Vec<NodeData<L>>,
    /// A stack of node indices which trace the current leaf node back to its root, going
    /// through each ancestor.
    ancestors: Vec<usize>,
    /// The current position of the builder.
    position: u32,
}

impl<L> Builder<L> {
    /// Starts a new node with the given label.
    ///
    /// # Remarks
    ///
    /// This function does not check whether the provided position is valid for the
    /// tree. It is the responsibility of the caller to ensure that positions are
    /// valid.
    ///
    /// # Placeholder Label
    ///
    /// It is possible to change the label of a node at any time. If the label of this
    /// particular node is not yet known, a placeholder label should be used.
    ///
    /// You can call `label_mut` with the index of the node returned by this function to
    /// update the node's label.
    #[track_caller]
    pub fn start_node(&mut self, label: L) -> usize {
        let index = self.nodes.len();

        self.nodes.push(NodeData {
            label,
            descendant_count: 0,
            start: self.position,
            end: u32::MAX,
        });

        // Add one more child to all ancestors.
        for &i in self.ancestors.iter() {
            // SAFETY: The indices stored in `self.ancestors` are always valid.
            let data = unsafe { self.nodes.get_unchecked_mut(i) };
            data.descendant_count = data
                .descendant_count
                .checked_add(1)
                .unwrap_or_else(|| position_overflow());
        }

        // Add the node to the list of ancestors.
        self.ancestors.push(index);

        index
    }

    /// Finishes the current node.
    ///
    /// # Panics
    ///
    /// This function panics if no node is currently being built (there is no matching call to
    /// [`start_node`]).
    ///
    /// [`start_node`]: Self::start_node
    #[track_caller]
    pub fn finish_node(&mut self) {
        let node_index = self
            .ancestors
            .pop()
            .expect("Called `finish_node` without a matching `start_node`");

        // SAFETY: The indices stored in `self.ancestors` are always valid.
        let data = unsafe { self.nodes.get_unchecked_mut(node_index) };
        data.end = self.position;
    }

    /// Inserts a token into the tree at the provided position.
    pub fn insert_token(&mut self, length: usize, label: L) -> usize {
        let index = self.start_node(label);
        self.advance(length);
        self.finish_node();
        index
    }

    /// Advances the builder by the provided length without emiting any token.
    ///
    /// This can be used to skip over something in the source without labeling it
    /// in the tree.
    ///
    /// # Panics
    ///
    /// This function panics if the position cursor overflows.
    pub fn advance(&mut self, length: usize) {
        self.position = length
            .try_into()
            .ok()
            .and_then(|len| self.position.checked_add(len))
            .unwrap_or_else(|| position_overflow());
    }

    /// Returns a reference to the label of the requested node.
    ///
    /// # Panics
    ///
    /// This function panics if the requested node index is out of bounds.
    #[track_caller]
    pub fn label(&self, index: usize) -> &L {
        &self
            .nodes
            .get(index)
            .expect("Node index is out of bounds")
            .label
    }

    /// Returns a mutable reference to the label of the requested node.
    ///
    /// # Panics
    ///
    /// This function panics if the requested node index is out of bounds.
    #[track_caller]
    pub fn label_mut(&mut self, index: usize) -> &mut L {
        &mut self
            .nodes
            .get_mut(index)
            .expect("Node index is out of bounds")
            .label
    }

    /// Returns a shared reference to the label of the requested node.
    ///
    /// # Safety
    ///
    /// The caller must make sure that the provided node index is in bounds.
    #[inline]
    pub unsafe fn label_unchecked(&self, index: usize) -> &L {
        unsafe { &self.nodes.get_unchecked(index).label }
    }

    /// Returns an exclusive reference to the label of the requested node.
    ///
    /// # Safety
    ///
    /// The caller must make sure that the provided node index is in bounds.
    #[inline]
    pub unsafe fn label_mut_unchecked(&mut self, index: usize) -> &mut L {
        unsafe { &mut self.nodes.get_unchecked_mut(index).label }
    }

    /// Consumes this [`Builder<L>`] and returns a built [`ConcreteSyntaxTree<L>`].
    ///
    /// # Panics
    ///
    /// This function panics if there are still unfinished nodes in the builder (nodes that were
    /// not finished with [`finish_node`]).
    ///
    /// [`finish_node`]: Self::finish_node
    #[inline]
    #[track_caller]
    pub fn build(self) -> ConcreteSyntaxTree<L> {
        assert!(
            self.ancestors.is_empty(),
            "there are still unfinished nodes in the builder"
        );
        ConcreteSyntaxTree { nodes: self.nodes }
    }
}

impl<L> Default for Builder<L> {
    /// Creates a new empty [`Builder<L>`] instance.
    #[inline]
    fn default() -> Self {
        Self {
            ancestors: Vec::new(),
            nodes: Vec::new(),
            position: 0,
        }
    }
}

impl<L> fmt::Debug for Builder<L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Builder").finish_non_exhaustive()
    }
}

#[track_caller]
#[inline(never)]
#[cold]
fn position_overflow() -> ! {
    panic!("`oxipt-cst` stores position on 32-bit integers, and a position just overflowed")
}

#[cfg(test)]
mod test {
    use crate::ConcreteSyntaxTree;

    type Label = &'static str;

    #[test]
    fn empty_default() {
        let cst = ConcreteSyntaxTree::<Label>::default();
        assert_eq!(cst.len(), 0);
        assert!(cst.is_empty());
    }

    #[test]
    fn empty_builder() {
        let cst = ConcreteSyntaxTree::<Label>::builder().build();
        assert_eq!(cst.len(), 0);
        assert!(cst.is_empty());
    }

    #[test]
    fn one_node() {
        let mut b = ConcreteSyntaxTree::builder();
        let tok_hello = b.insert_token(5, "Hello");

        let cst = b.build();
        assert_eq!(cst.len(), 1);
        assert!(!cst.is_empty());

        assert_eq!(*cst.node(tok_hello).label(), "Hello");
        assert_eq!(cst.node(tok_hello).range(), 0..5);
    }

    #[test]
    fn three_root_nodes() {
        let mut b = ConcreteSyntaxTree::builder();
        let tok_hello = b.insert_token(5, "Hello");
        let tok_world = b.insert_token(7, ", world");
        let tok_bang = b.insert_token(1, "!");

        let cst = b.build();
        assert_eq!(cst.len(), 3);
        assert!(!cst.is_empty());

        assert_eq!(*cst.node(tok_hello).label(), "Hello");
        assert_eq!(cst.node(tok_hello).range(), 0..5);
        assert_eq!(*cst.node(tok_world).label(), ", world");
        assert_eq!(cst.node(tok_world).range(), 5..12);
        assert_eq!(*cst.node(tok_bang).label(), "!");
        assert_eq!(cst.node(tok_bang).range(), 12..13);
    }

    #[test]
    fn one_parent_three_children() {
        let mut b = ConcreteSyntaxTree::builder();
        let node_parent = b.start_node("Parent");
        let tok_hello = b.insert_token(5, "Hello");
        let tok_world = b.insert_token(7, ", world");
        let tok_bang = b.insert_token(1, "!");
        b.finish_node();

        let cst = b.build();
        assert_eq!(cst.len(), 4);
        assert!(!cst.is_empty());

        assert_eq!(*cst.node(node_parent).label(), "Parent");
        assert_eq!(cst.node(node_parent).range(), 0..13);
        assert_eq!(*cst.node(tok_hello).label(), "Hello");
        assert_eq!(cst.node(tok_hello).range(), 0..5);
        assert_eq!(*cst.node(tok_world).label(), ", world");
        assert_eq!(cst.node(tok_world).range(), 5..12);
        assert_eq!(*cst.node(tok_bang).label(), "!");
        assert_eq!(cst.node(tok_bang).range(), 12..13);
    }

    #[test]
    fn roots_iterator_empty() {
        let cst = ConcreteSyntaxTree::<Label>::default();
        let mut roots = cst.roots();
        assert!(roots.next().is_none());
    }

    #[test]
    fn roots_iterator_only_roots() {
        let mut b = ConcreteSyntaxTree::builder();
        let tok_hello = b.insert_token(5, "Hello");
        let tok_world = b.insert_token(7, ", world");
        let tok_bang = b.insert_token(1, "!");

        let cst = b.build();
        let mut roots = cst.roots();
        assert_eq!(roots.next().unwrap().index(), tok_hello);
        assert_eq!(roots.next().unwrap().index(), tok_world);
        assert_eq!(roots.next().unwrap().index(), tok_bang);
        assert!(roots.next().is_none());
        assert!(roots.next().is_none());
    }

    #[test]
    fn roots_iterator_one_parent_three_children() {
        let mut b = ConcreteSyntaxTree::builder();
        let node_parent = b.start_node("Parent");
        b.insert_token(5, "Hello");
        b.insert_token(7, ", world");
        b.insert_token(1, "!");
        b.finish_node();

        let cst = b.build();
        let mut roots = cst.roots();
        assert_eq!(roots.next().unwrap().index(), node_parent);
        assert!(roots.next().is_none());
    }

    #[test]
    fn roots_iterator_multiple_parents() {
        let mut b = ConcreteSyntaxTree::builder();
        let node_parent1 = b.start_node("Parent1");
        b.insert_token(5, "Hello");
        b.insert_token(7, ", world");
        b.insert_token(1, "!");
        b.finish_node();

        let node_parent2 = b.start_node("Parent2");
        b.insert_token(5, "Hello");
        b.insert_token(7, ", world");
        b.insert_token(1, "!");
        b.finish_node();

        let cst = b.build();
        let mut roots = cst.roots();
        assert_eq!(roots.next().unwrap().index(), node_parent1);
        assert_eq!(roots.next().unwrap().index(), node_parent2);
        assert!(roots.next().is_none());
    }

    #[test]
    fn debug_impl() {
        let mut b = ConcreteSyntaxTree::builder();
        b.start_node("Parent");
        b.insert_token(5, "Hello");
        b.start_node("Child");
        b.insert_token(7, ", world");
        b.insert_token(1, "!");
        b.finish_node();
        b.finish_node();

        let cst = b.build();
        let debug_text = alloc::format!("{:#?}", cst);

        const EXPECTED: &str = "\
\"Parent\" 0..13
  \"Hello\" 0..5
  \"Child\" 5..13
    \", world\" 5..12
    \"!\" 12..13
";

        assert_eq!(debug_text, EXPECTED);
    }

    #[test]
    fn children_iterator() {
        let mut b = ConcreteSyntaxTree::builder();
        let node1 = b.start_node("Parent");
        let tok1 = b.insert_token(5, "Hello");
        let node2 = b.start_node("Child");
        let tok2 = b.insert_token(7, ", world");
        let tok3 = b.insert_token(1, "!");
        b.finish_node();
        b.finish_node();

        let cst = b.build();
        let mut roots = cst.roots();

        let parent = roots.next().unwrap();
        assert_eq!(parent.index(), node1);
        assert!(roots.next().is_none());

        let mut children1 = parent.children();
        assert_eq!(children1.next().unwrap().index(), tok1);
        let child2 = children1.next().unwrap();
        assert_eq!(child2.index(), node2);
        assert!(children1.next().is_none());

        let mut children2 = child2.children();
        assert_eq!(children2.next().unwrap().index(), tok2);
        assert_eq!(children2.next().unwrap().index(), tok3);
        assert!(children2.next().is_none());
    }

    #[test]
    fn iter() {
        let mut b = ConcreteSyntaxTree::builder();
        let node1 = b.start_node("Parent");
        let tok1 = b.insert_token(5, "Hello");
        let node2 = b.start_node("Child");
        let tok2 = b.insert_token(7, ", world");
        let tok3 = b.insert_token(1, "!");
        b.finish_node();
        b.finish_node();

        let cst = b.build();

        let mut iter = cst.iter();
        assert_eq!(iter.next().unwrap().index(), node1);
        assert_eq!(iter.next().unwrap().index(), tok1);
        assert_eq!(iter.next().unwrap().index(), node2);
        assert_eq!(iter.next().unwrap().index(), tok2);
        assert_eq!(iter.next().unwrap().index(), tok3);
        assert!(iter.next().is_none());
    }
}
