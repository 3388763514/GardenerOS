use core::cell::{RefCell, RefMut};

/// 单核下安全访问全局可变数据的包装。
/// 用 RefCell 提供运行时借用检查，手动 impl Sync（因为单核无并发）。
pub struct UPSafeCell<T> {
    inner: RefCell<T>,
}

unsafe impl<T> Sync for UPSafeCell<T> {}

impl<T> UPSafeCell<T> {
    pub unsafe fn new(value: T) -> Self {
        Self {
            inner: RefCell::new(value),
        }
    }

    pub fn exclusive_access(&self) -> RefMut<'_, T> {
        self.inner.borrow_mut()
    }
}
