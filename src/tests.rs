use super::*;

#[test]
fn new_creates_unlocked_cell() {
    let cell = RcRefCell::new(42usize);
    assert_eq!(*cell.borrow(), 42);
}

#[test]
fn try_borrow_succeeds_when_unlocked() {
    let cell = RcRefCell::new(100usize);
    let guard = cell.try_borrow();
    assert!(guard.is_ok());
    assert_eq!(*guard.unwrap(), 100);
}

#[test]
fn try_borrow_succeeds_with_multiple_readers() {
    let cell = RcRefCell::new(5usize);
    let _guard1 = cell.try_borrow().unwrap();
    let _guard2 = cell.try_borrow().unwrap();
    let guard3 = cell.try_borrow();
    assert!(guard3.is_ok());
}

#[test]
fn try_borrow_fails_when_borrowed_mutably() {
    let cell = RcRefCell::new(10usize);
    let _write_guard = cell.try_borrow_mut().unwrap();
    let read_result = cell.try_borrow();
    assert!(read_result.is_err());
}

#[test]
fn try_borrow_mut_succeeds_when_unlocked() {
    let cell = RcRefCell::new(50usize);
    let guard = cell.try_borrow_mut();
    assert!(guard.is_ok());
}

#[test]
fn try_borrow_mut_fails_when_borrowed() {
    let cell = RcRefCell::new(7usize);
    let _read_guard = cell.try_borrow().unwrap();
    let write_result = cell.try_borrow_mut();
    assert!(write_result.is_err());
}

#[test]
fn try_borrow_mut_fails_when_borrowed_mutably() {
    let cell = RcRefCell::new(3usize);
    let _write_guard = cell.try_borrow_mut().unwrap();
    let write_result = cell.try_borrow_mut();
    assert!(write_result.is_err());
}

#[test]
fn write_guard_allows_mutation() {
    let cell = RcRefCell::new(20usize);
    {
        let mut guard = cell.borrow_mut();
        *guard = 30;
    }
    assert_eq!(*cell.borrow(), 30);
}

#[test]
fn read_guard_derefs_to_value() {
    let cell = RcRefCell::new(String::from("hello"));
    let guard = cell.borrow();
    assert_eq!(&*guard, "hello");
}

#[test]
fn read_guard_clone_increases_ref_count() {
    let cell = RcRefCell::new(15usize);
    let guard1 = cell.borrow();
    let _guard2 = guard1.clone();
    assert!(cell.has_active_ref());
}

#[test]
fn dropping_read_guard_releases_lock() {
    let cell = RcRefCell::new(99usize);
    {
        let _guard = cell.borrow();
        assert!(cell.has_active_ref());
    }
    assert!(!cell.has_active_ref());
}

#[test]
fn dropping_write_guard_releases_lock() {
    let cell = RcRefCell::new(88usize);
    {
        let _guard = cell.borrow_mut();
        assert!(cell.has_active_mut());
    }
    assert!(!cell.has_active_mut());
}

#[test]
fn clone_rcrefcell_shares_state() {
    let cell1 = RcRefCell::new(100usize);
    let cell2 = cell1.clone();
    *cell1.borrow_mut() = 200;
    assert_eq!(*cell2.borrow(), 200);
}

#[test]
fn clone_rcrefcell_increases_strong_count() {
    let cell1 = RcRefCell::new(1usize);
    assert_eq!(cell1.strong_count(), 1);
    let _cell2 = cell1.clone();
    assert_eq!(cell1.strong_count(), 2);
}

#[test]
fn has_active_ref_false_when_unlocked() {
    let cell = RcRefCell::new(0usize);
    assert!(!cell.has_active_ref());
}

#[test]
fn has_active_ref_true_when_borrowed() {
    let cell = RcRefCell::new(0usize);
    let _guard = cell.borrow();
    assert!(cell.has_active_ref());
}

#[test]
fn has_active_mut_false_when_unlocked() {
    let cell = RcRefCell::new(0usize);
    assert!(!cell.has_active_mut());
}

#[test]
fn has_active_mut_true_when_borrowed_mutably() {
    let cell = RcRefCell::new(0usize);
    let _guard = cell.borrow_mut();
    assert!(cell.has_active_mut());
}

#[test]
fn try_get_ref_succeeds_when_unlocked() {
    let cell = RcRefCell::new(42usize);
    let val = cell.try_get_ref();
    assert!(val.is_some());
    assert_eq!(*val.unwrap(), 42);
}

#[test]
fn try_get_ref_succeeds_with_active_readers() {
    let cell = RcRefCell::new(10usize);
    let _guard = cell.borrow();
    let val = cell.try_get_ref();
    assert!(val.is_some());
}

#[test]
fn try_get_ref_fails_when_borrowed_mutably() {
    let cell = RcRefCell::new(5usize);
    let _guard = cell.borrow_mut();
    let val = cell.try_get_ref();
    assert!(val.is_none());
}

#[test]
fn get_ref_returns_reference() {
    let cell = RcRefCell::new(123usize);
    let val = cell.get_ref();
    assert_eq!(*val, 123);
}

#[test]
fn try_get_mut_succeeds_when_unique() {
    let mut cell = RcRefCell::new(50usize);
    let val = cell.try_get_mut();
    assert!(val.is_some());
    *val.unwrap() = 60;
    assert_eq!(*cell.borrow(), 60);
}

#[test]
fn try_get_mut_fails_when_cloned() {
    let mut cell1 = RcRefCell::new(10usize);
    let _cell2 = cell1.clone();
    let val = cell1.try_get_mut();
    assert!(val.is_none());
}

#[test]
fn try_get_mut_fails_when_borrowed() {
    let mut cell = RcRefCell::new(10usize);
    let _guard = cell.borrow();
    let val = cell.try_get_mut();
    assert!(val.is_none());
}

#[test]
fn try_get_mut_fails_when_borrowed_mutably() {
    let mut cell = RcRefCell::new(10usize);
    let _guard = cell.borrow_mut();
    let val = cell.try_get_mut();
    assert!(val.is_none());
}

#[test]
fn get_mut_returns_mutable_reference() {
    let mut cell = RcRefCell::new(77usize);
    let val = cell.get_mut();
    *val = 88;
    assert_eq!(*cell.borrow(), 88);
}

#[test]
fn downgrade_creates_weak_reference() {
    let cell = RcRefCell::new(100usize);
    let weak = RcRefCell::downgrade(&cell);
    assert_eq!(weak.strong_count(), 1);
    assert_eq!(weak.weak_count(), 1);
}

#[test]
fn weak_upgrade_succeeds_when_alive() {
    let cell = RcRefCell::new(200usize);
    let weak = RcRefCell::downgrade(&cell);
    let upgraded = weak.upgrade();
    assert!(upgraded.is_some());
    assert_eq!(*upgraded.unwrap().borrow(), 200);
}

#[test]
fn weak_upgrade_fails_when_dropped() {
    let weak = {
        let cell = RcRefCell::new(300usize);
        RcRefCell::downgrade(&cell)
    };
    let upgraded = weak.upgrade();
    assert!(upgraded.is_none());
}

#[test]
fn weak_clone_increases_weak_count() {
    let cell = RcRefCell::new(1usize);
    let weak1 = RcRefCell::downgrade(&cell);
    let _weak2 = weak1.clone();
    assert_eq!(weak1.weak_count(), 2);
}

#[test]
fn strong_count_reflects_clones() {
    let cell1 = RcRefCell::new(1usize);
    let cell2 = cell1.clone();
    let cell3 = cell1.clone();
    assert_eq!(cell1.strong_count(), 3);
    assert_eq!(cell2.strong_count(), 3);
    assert_eq!(cell3.strong_count(), 3);
}

#[test]
fn weak_count_reflects_downgrades() {
    let cell = RcRefCell::new(1usize);
    let _weak1 = RcRefCell::downgrade(&cell);
    let _weak2 = RcRefCell::downgrade(&cell);
    assert_eq!(cell.weak_count(), 2);
}

#[test]
fn try_unwrap_succeeds_when_unique() {
    let cell = RcRefCell::new(42usize);
    let result = cell.try_unwrap();
    assert!(result.is_ok());
    assert_eq!(result.ok().unwrap(), 42);
}

#[test]
fn try_unwrap_fails_when_cloned() {
    let cell1 = RcRefCell::new(10usize);
    let _cell2 = cell1.clone();
    let result = cell1.try_unwrap();
    assert!(result.is_err());
}

#[test]
fn try_unwrap_fails_when_borrowed() {
    let cell = RcRefCell::new(10usize);
    let _guard = cell.borrow();
    let result = cell.try_unwrap();
    assert!(result.is_err());
}

#[test]
fn try_unwrap_fails_when_borrowed_mutably() {
    let cell = RcRefCell::new(10usize);
    let _guard = cell.borrow_mut();
    let result = cell.try_unwrap();
    assert!(result.is_err());
}

#[test]
fn try_into_inner_returns_some_when_unique() {
    let cell = RcRefCell::new(99usize);
    let val = cell.try_into_inner();
    assert_eq!(val, Some(99));
}

#[test]
fn try_into_inner_returns_none_when_cloned() {
    let cell1 = RcRefCell::new(5usize);
    let _cell2 = cell1.clone();
    let val = cell1.try_into_inner();
    assert_eq!(val, None);
}

#[test]
fn into_inner_extracts_value() {
    let cell = RcRefCell::new(555usize);
    let val = cell.into_inner();
    assert_eq!(val, 555);
}

#[test]
#[should_panic(expected = "multiple copies or active borrows exist")]
fn into_inner_panics_when_cloned() {
    let cell1 = RcRefCell::new(1usize);
    let _cell2 = cell1.clone();
    let _ = cell1.into_inner();
}

#[test]
#[should_panic(expected = "multiple copies or active borrows exist")]
fn into_inner_panics_when_borrowed() {
    let cell = RcRefCell::new(1usize);
    let _guard = cell.borrow();
    let _ = cell.into_inner();
}

#[test]
#[should_panic(expected = "already borrowed mutably")]
fn borrow_panics_when_borrowed_mutably() {
    let cell = RcRefCell::new(1usize);
    let _guard = cell.borrow_mut();
    let _ = cell.borrow();
}

#[test]
#[should_panic(expected = "already borrowed")]
fn borrow_mut_panics_when_borrowed() {
    let cell = RcRefCell::new(1usize);
    let _guard = cell.borrow();
    let _ = cell.borrow_mut();
}

#[test]
#[should_panic(expected = "already borrowed")]
fn borrow_mut_panics_when_borrowed_mutably() {
    let cell = RcRefCell::new(1usize);
    let _guard = cell.borrow_mut();
    let _ = cell.borrow_mut();
}

#[test]
#[should_panic(expected = "already borrowed mutably")]
fn get_ref_panics_when_borrowed_mutably() {
    let cell = RcRefCell::new(1usize);
    let _guard = cell.borrow_mut();
    let _ = cell.get_ref();
}

#[test]
#[should_panic(expected = "already borrowed")]
fn get_mut_panics_when_cloned() {
    let mut cell1 = RcRefCell::new(1usize);
    let _cell2 = cell1.clone();
    let _ = cell1.get_mut();
}

#[test]
#[should_panic(expected = "already borrowed")]
fn get_mut_panics_when_borrowed() {
    let mut cell = RcRefCell::new(1usize);
    let _guard = cell.borrow();
    let _ = cell.get_mut();
}

#[test]
fn write_guard_take_replaces_with_default() {
    let cell = RcRefCell::new(String::from("original"));
    let mut guard = cell.borrow_mut();
    let taken = guard.take();
    assert_eq!(taken, "original");
    assert_eq!(&*guard, "");
}

#[test]
fn write_guard_deref_mut_allows_modification() {
    let cell = RcRefCell::new(vec![1usize, 2, 3]);
    let mut guard = cell.borrow_mut();
    guard.push(4);
    assert_eq!(&*guard, &[1usize, 2, 3, 4]);
}

#[test]
fn read_guard_as_ref_returns_reference() {
    let cell = RcRefCell::new(42usize);
    let guard = cell.borrow();
    let val: &usize = guard.as_ref();
    assert_eq!(*val, 42);
}

#[test]
fn write_guard_as_ref_returns_reference() {
    let cell = RcRefCell::new(42usize);
    let guard = cell.borrow_mut();
    let val: &usize = guard.as_ref();
    assert_eq!(*val, 42);
}

#[test]
fn write_guard_as_mut_returns_mutable_reference() {
    let cell = RcRefCell::new(42usize);
    let mut guard = cell.borrow_mut();
    let val: &mut usize = guard.as_mut();
    *val = 100;
    assert_eq!(*val, 100);
}

#[test]
fn multiple_read_guards_can_coexist() {
    let cell = RcRefCell::new(5usize);
    let guard1 = cell.borrow();
    let guard2 = cell.borrow();
    let guard3 = cell.borrow();
    assert_eq!(*guard1, 5);
    assert_eq!(*guard2, 5);
    assert_eq!(*guard3, 5);
}

#[test]
fn borrow_succeeds_after_read_guard_drop() {
    let cell = RcRefCell::new(10usize);
    {
        let _guard = cell.borrow();
    }
    let guard2 = cell.borrow();
    assert_eq!(*guard2, 10);
}

#[test]
fn borrow_mut_succeeds_after_write_guard_drop() {
    let cell = RcRefCell::new(10usize);
    {
        let _guard = cell.borrow_mut();
    }
    let guard2 = cell.borrow_mut();
    assert_eq!(*guard2, 10);
}

#[test]
fn borrow_mut_succeeds_after_read_guard_drop() {
    let cell = RcRefCell::new(10usize);
    {
        let _guard = cell.borrow();
    }
    let mut guard2 = cell.borrow_mut();
    *guard2 = 20;
    assert_eq!(*guard2, 20);
}

#[test]
fn borrow_succeeds_after_write_guard_drop() {
    let cell = RcRefCell::new(10usize);
    {
        let mut guard = cell.borrow_mut();
        *guard = 20;
    }
    let guard2 = cell.borrow();
    assert_eq!(*guard2, 20);
}

#[test]
fn cloning_rcrefcell_preserves_active_borrow() {
    let cell1 = RcRefCell::new(5usize);
    let _guard = cell1.borrow();
    let cell2 = cell1.clone();
    assert!(cell2.has_active_ref());
}

#[test]
fn weak_counts_persist_after_strong_drop() {
    let weak = {
        let cell = RcRefCell::new(1usize);
        let weak = RcRefCell::downgrade(&cell);
        let _weak2 = weak.clone();
        weak
    };
    assert_eq!(weak.strong_count(), 0);
}

#[test]
fn try_borrow_error_equality() {
    let err1 = BorrowError;
    let err2 = BorrowError;
    assert_eq!(err1, err2);
}

#[test]
fn try_borrow_mut_error_equality() {
    let err1 = BorrowMutError;
    let err2 = BorrowMutError;
    assert_eq!(err1, err2);
}

#[test]
fn read_guard_clone_allows_independent_access() {
    let cell = RcRefCell::new(10usize);
    let guard1 = cell.borrow();
    let guard2 = guard1.clone();
    assert_eq!(*guard1, 10);
    assert_eq!(*guard2, 10);
}

#[test]
fn dropping_one_cloned_read_guard_keeps_lock() {
    let cell = RcRefCell::new(5usize);
    let guard1 = cell.borrow();
    {
        let _guard2 = guard1.clone();
        assert!(cell.has_active_ref());
    }
    assert!(cell.has_active_ref());
}

#[test]
fn write_guard_can_read_and_write() {
    let cell = RcRefCell::new(100usize);
    let mut guard = cell.borrow_mut();
    let current = *guard;
    *guard = current * 2;
    assert_eq!(*guard, 200);
}

#[test]
fn try_get_mut_fails_with_weak_reference() {
    let mut cell1 = RcRefCell::new(10usize);
    let _weak = RcRefCell::downgrade(&cell1);
    let val = cell1.try_get_mut();
    assert!(val.is_none());
}

#[test]
fn try_unwrap_succeeds_with_weak_reference() {
    let cell = RcRefCell::new(10usize);
    let _weak = RcRefCell::downgrade(&cell);
    let result = cell.try_unwrap();
    assert!(result.is_ok());
    drop(_weak);
}
