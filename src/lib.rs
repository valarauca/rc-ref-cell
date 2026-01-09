use std::{
    cell::{Cell, UnsafeCell},
    ops::{Deref, DerefMut},
    rc::{Rc, Weak},
};

#[cfg(test)]
mod tests;

// Internal shared state
struct Inner<T> {
    state: Cell<isize>, // >0 = readers, -1 = writer, 0 = unlocked
    value: UnsafeCell<T>,
}

/// `Rc<RefCell<T>>` like abstraction without lifetimes
pub struct RcRefCell<T> {
    inner: Rc<Inner<T>>,
}

/// Read guard - owns an Rc, no lifetime parameter
pub struct ReadGuard<T> {
    inner: Rc<Inner<T>>,
}

/// Write guard - owns an Rc, no lifetime parameter
pub struct WriteGuard<T> {
    inner: Rc<Inner<T>>,
}

/// `Weak<RefCell<T>>` for handling cycle structures
///
/// The only thing you can do with this is upgrade it.
pub struct WeakRefCell<T> {
    inner: Weak<Inner<T>>,
}
impl<T> WeakRefCell<T> {
    pub fn strong_count(&self) -> usize {
        self.inner.strong_count()
    }
    pub fn weak_count(&self) -> usize {
        self.inner.weak_count()
    }
    pub fn upgrade(&self) -> Option<RcRefCell<T>> {
        let inner: Rc<Inner<T>> = self.inner.upgrade()?;
        Some(RcRefCell { inner })
    }
}
impl<T> Clone for WeakRefCell<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Weak::clone(&self.inner),
        }
    }
}

impl<T> RcRefCell<T> {
    pub fn new(value: T) -> Self {
        Self {
            inner: Rc::new(Inner {
                state: Cell::new(0),
                value: UnsafeCell::new(value),
            }),
        }
    }

    /// Returns a mutable reference into the cell, if there are no other RcRefCell copies
    /// WeakPointers, active ReadGuards, active WriteGuards
    pub fn try_get_mut(&mut self) -> Option<&mut T> {
        let state = self.inner.state.get();
        if state != 0 {
            return None;
        }
        let inner: &mut Inner<T> = Rc::get_mut(&mut self.inner)?;
        Some(inner.value.get_mut())
    }

    pub fn get_mut(&mut self) -> &mut T {
        self.try_get_mut().expect("already borrowed")
    }

    /// Returns a immutable reference.
    ///
    /// This may suceeded if multiple copies or ReadGuards
    /// exist. It will fail if an active write guard exists.
    pub fn try_get_ref(&self) -> Option<&T> {
        let state = self.inner.state.get();
        if state < 0 {
            return None;
        }
        // SAFETY: same check we perform in ReadGuard was performed.
        Some(unsafe { &*self.inner.value.get() })
    }

    /// Returns an immutable reference
    pub fn get_ref(&self) -> &T {
        self.try_get_ref().expect("already borrowed mutably")
    }

    /// Try to acquire a read lock
    pub fn try_borrow(&self) -> Result<ReadGuard<T>, BorrowError> {
        let state = self.inner.state.get();
        if state >= 0 {
            let next = state.checked_add(1).unwrap();
            self.inner.state.set(next);
            Ok(ReadGuard {
                inner: Rc::clone(&self.inner),
            })
        } else {
            Err(BorrowError)
        }
    }

    /// Try to acquire a write lock
    pub fn try_borrow_mut(&self) -> Result<WriteGuard<T>, BorrowMutError> {
        let state = self.inner.state.get();
        if state == 0 {
            // SAFETY: Reader may access the immutable reference
            self.inner.state.set(-1);
            Ok(WriteGuard {
                inner: Rc::clone(&self.inner),
            })
        } else {
            Err(BorrowMutError)
        }
    }

    /// Are there active ReadGuards?
    pub fn has_active_ref(&self) -> bool {
        let state = self.inner.state.get();
        state >= 1
    }

    /// Are there active write guards?
    pub fn has_active_mut(&self) -> bool {
        let state = self.inner.state.get();
        state == -1
    }

    /// Returns a weak handle for cyclic structures
    pub fn downgrade(arg: &Self) -> WeakRefCell<T> {
        WeakRefCell {
            inner: Rc::downgrade(&arg.inner),
        }
    }

    pub fn strong_count(&self) -> usize {
        Rc::strong_count(&self.inner)
    }

    pub fn weak_count(&self) -> usize {
        Rc::weak_count(&self.inner)
    }

    pub fn try_unwrap(self) -> Result<T, Self> {
        let state = self.inner.state.get();
        if state != 0 {
            return Err(self);
        }
        Rc::try_unwrap(self.inner)
            .map(|inner: Inner<T>| inner.value.into_inner())
            .map_err(|inner: Rc<Inner<T>>| Self { inner })
    }

    /// Simply calls `try_unwrap().ok()`
    pub fn try_into_inner(self) -> Option<T> {
        self.try_unwrap().ok()
    }

    /// A panicking version of `try_unwrap()`
    pub fn into_inner(self) -> T {
        self.try_into_inner()
            .expect("multiple copies or active borrows exist")
    }

    /// Panicking version of try_borrow
    pub fn borrow(&self) -> ReadGuard<T> {
        self.try_borrow().expect("already borrowed mutably")
    }

    /// Panicking version of try_borrow_mut
    pub fn borrow_mut(&self) -> WriteGuard<T> {
        self.try_borrow_mut().expect("already borrowed")
    }
}
/*
impl<T: Default> RcRefCell<T> {
    /// Takes the wrapped value, leaving `Default::default()` in its place.
    ///
    /// # Panics
    ///
    /// Panics if the value is currently borrowed.
    ///
    /// # Examples
    ///
    /// ```
    /// use rc_ref_cell::RcRefCell;
    ///
    /// let c = RcRefCell::new(5);
    /// let five = c.take();
    ///
    /// assert_eq!(five, 5);
    /// assert_eq!(c.into_inner(), 0);
    /// ```
    pub fn take(&self) -> T {
        assert!(self.inner.state.get() == 0, "there must be no active Read/Write Guards");
    }
}
*/
impl<T> Clone for RcRefCell<T> {
    fn clone(&self) -> Self {
        Self {
            inner: Rc::clone(&self.inner),
        }
    }
}

impl<T> Deref for ReadGuard<T> {
    type Target = T;
    fn deref(&self) -> &T {
        debug_assert!(self.inner.state.get() >= 1, "state corruption");
        // SAFETY: Reader may access the immutable reference
        unsafe { &*self.inner.value.get() }
    }
}
impl<T> AsRef<T> for ReadGuard<T> {
    fn as_ref(&self) -> &T {
        debug_assert!(self.inner.state.get() >= 1, "state corruption");
        // SAFETY: Reader may access the immutable reference
        unsafe { &*self.inner.value.get() }
    }
}
impl<T> Drop for ReadGuard<T> {
    fn drop(&mut self) {
        let state = self.inner.state.get();
        debug_assert!(state >= 1, "state corruption");
        self.inner.state.set(state - 1);
    }
}
impl<T> Clone for ReadGuard<T> {
    fn clone(&self) -> Self {
        debug_assert!(self.inner.state.get() >= 1, "state corruption");
        let state = self.inner.state.get();
        // rolling over would set the value negative
        let next = state.checked_add(1).unwrap();
        self.inner.state.set(next);
        Self {
            inner: Rc::clone(&self.inner),
        }
    }
}

impl<T: Default> WriteGuard<T> {
    /// Takes the wrapped value, leaving `Default::default()` in its place.
    pub fn take(&mut self) -> T {
        std::mem::take(self.deref_mut())
    }
}
impl<T> Deref for WriteGuard<T> {
    type Target = T;
    fn deref(&self) -> &T {
        debug_assert_eq!(self.inner.state.get(), -1, "state corruption");
        // SAFETY: Write guard is permitted to access `&T`
        unsafe { &*self.inner.value.get() }
    }
}
impl<T> AsRef<T> for WriteGuard<T> {
    fn as_ref(&self) -> &T {
        debug_assert_eq!(self.inner.state.get(), -1, "state corruption");
        // SAFETY: Write guard is permitted to access `&T`
        unsafe { &*self.inner.value.get() }
    }
}
impl<T> DerefMut for WriteGuard<T> {
    fn deref_mut(&mut self) -> &mut T {
        debug_assert_eq!(self.inner.state.get(), -1, "state corruption");
        // SAFETY: Write guard is permitted to access `&mut T`
        unsafe { &mut *self.inner.value.get() }
    }
}
impl<T> AsMut<T> for WriteGuard<T> {
    fn as_mut(&mut self) -> &mut T {
        debug_assert_eq!(self.inner.state.get(), -1, "state corruption");
        // SAFETY: Write guard is permitted to access `&mut T`
        unsafe { &mut *self.inner.value.get() }
    }
}

impl<T> Drop for WriteGuard<T> {
    fn drop(&mut self) {
        debug_assert_eq!(self.inner.state.get(), -1, "state corruption");
        self.inner.state.set(0);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BorrowError;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BorrowMutError;
impl std::fmt::Display for BorrowError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "already borrowed mutably")
    }
}

impl std::fmt::Display for BorrowMutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "already borrowed")
    }
}
impl std::error::Error for BorrowError {}
impl std::error::Error for BorrowMutError {}
