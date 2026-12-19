use super::*;

/// Slot of a component in its storage, or none.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(feature = "use_serde", derive(serde::Serialize, serde::Deserialize))]
#[repr(transparent)]
pub struct Slot(u32);

impl Slot {
    /// None is coded as u32::MAX
    pub const NONE: Slot = Slot(u32::MAX);

    #[inline]
    pub fn new(index: usize) -> Slot {
        assert!(index < u32::MAX as usize, "too many components of one type");
        Slot(index as u32)
    }

    #[inline]
    pub fn from_option(index: Option<usize>) -> Slot {
        index.map_or(Slot::NONE, Slot::new)
    }

    #[inline]
    pub fn get(self) -> Option<usize> {
        if self.0 == u32::MAX { None } else { Some(self.0 as usize) }
    }

    #[inline]
    pub fn is_some(self) -> bool {
        self.0 != u32::MAX
    }

    #[inline]
    pub fn take(&mut self) -> Option<usize> {
        std::mem::replace(self, Slot::NONE).get()
    }
}

/// Packed storage of one component type: the components are contiguous, in `data`, and `owners[i]` is the
/// arena index of the entity owning `data[i]`.
///
/// Removing swaps the last component into the hole, so the order of `data` depends on the history of
/// inserts and removes. It is still deterministic: the same operations give the same order, and clone and
/// serde keep both vectors as they are.
/// 
/// The naive version would be to use Slab, but Slab does NOT keep track of the free head on Clone,
/// causing issues with determinism after-clone.
#[cfg_attr(feature = "use_serde", derive(serde::Serialize, serde::Deserialize))]
pub struct DenseStorage<C> {
    data: Vec<C>,
    owners: Vec<u32>,
}

impl<C> DenseStorage<C> {
    pub fn new() -> Self {
        Self { data: Vec::new(), owners: Vec::new() }
    }

    #[inline]
    pub fn get(&self, slot: usize) -> Option<&C> {
        self.data.get(slot)
    }

    #[inline]
    pub fn get_mut(&mut self, slot: usize) -> Option<&mut C> {
        self.data.get_mut(slot)
    }

    #[inline]
    pub fn len(&self) -> usize {
        self.data.len()
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// The components, packed
    #[inline]
    pub fn data(&self) -> &[C] {
        &self.data
    }

    /// `owners()[i]` is the arena index of the entity that owns `data()[i]`
    #[inline]
    pub fn owners(&self) -> &[u32] {
        &self.owners
    }

    /// Returns the slot of the new component
    #[doc(hidden)]
    pub fn push(&mut self, component: C, owner: usize) -> usize {
        assert!(owner < u32::MAX as usize, "too many entities");
        self.data.push(component);
        self.owners.push(owner as u32);
        self.data.len() - 1
    }

    /// Removes the component at `slot`. If another component was moved into `slot` to fill the hole,
    /// also returns its owner, whose slot id must then be updated to `slot`.
    #[doc(hidden)]
    pub fn swap_remove(&mut self, slot: usize) -> (C, Option<usize>) {
        let component = self.data.swap_remove(slot);
        self.owners.swap_remove(slot);
        (component, self.owners.get(slot).map(|o| *o as usize))
    }
}

impl<C: Clone> Clone for DenseStorage<C> {
    fn clone(&self) -> Self {
        Self { data: self.data.clone(), owners: self.owners.clone() }
    }

    fn clone_from(&mut self, other: &Self) {
        self.data.clone_from(&other.data);
        self.owners.clone_from(&other.owners);
    }
}

impl<C> Default for DenseStorage<C> {
    fn default() -> Self {
        Self::new()
    }
}

/// Storage of all the components of a kind of entity: one `DenseStorage` per component type.
pub trait ComponentsStorage: Clone {
    type Ref: EntityRefBase;
    fn new() -> Self;
}
