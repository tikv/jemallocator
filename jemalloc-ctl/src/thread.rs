//! Thread specific operations.

use crate::error::Result;
use crate::keys::{bool_from_c, bool_to_c};
use crate::raw::{self, read_cstr, read_mib};
use core::ffi::CStr;

option! {
    allocatedp allocatedp_mib[ name: b"thread.allocatedp\0" ] => *mut u64 |
    ops:  |
    test: allocatedp_read_test |
    docs:
    /// Access to the total number of bytes allocated by the current thread.
    ///
    /// This cumulative counter includes allocations that have since been freed.
    ///
    /// Each call to [`Self::read`] returns a pointer to the calling thread's
    /// counter. [`ThreadLocal::get`] reads it without another `mallctl` call.
    ///
    /// # Example
    ///
    /// ```
    /// # #[global_allocator]
    /// # static ALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;
    /// #
    /// # fn main() {
    /// use tikv_jemalloc_ctl::thread;
    /// let allocated = thread::allocatedp::mib().unwrap();
    /// let allocated = allocated.read().unwrap();
    ///
    /// // SAFETY: These reads all occur before thread-local cleanup.
    /// let a = unsafe { allocated.get() };
    /// let buf = vec![0; 1024 * 1024];
    /// let b = unsafe { allocated.get() };
    /// drop(buf);
    /// let c = unsafe { allocated.get() };
    ///
    /// assert!(a < b);
    /// assert_eq!(b, c);
    /// # }
    /// ```
    mib_docs: /// See [`allocatedp`].
}

impl allocatedp {
    /// Reads value using string API.
    pub fn read() -> Result<ThreadLocal<u64>> {
        unsafe { read_cstr(Self::name()).map(ThreadLocal) }
    }
}

impl allocatedp_mib {
    /// Reads value using MIB API.
    pub fn read(&self) -> Result<ThreadLocal<u64>> {
        unsafe { read_mib(&self.0).map(ThreadLocal) }
    }
}

option! {
    deallocatedp deallocatedp_mib[ name: b"thread.deallocatedp\0" ] => *mut u64 |
    ops:  |
    test: deallocatedp_read_test |
    docs:
    /// Access to the total number of bytes deallocated by the current thread.
    ///
    /// Each call to [`Self::read`] returns a pointer to the calling thread's
    /// counter. [`ThreadLocal::get`] reads it without another `mallctl` call.
    ///
    /// # Example
    ///
    /// ```
    /// # #[global_allocator]
    /// # static ALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;
    /// #
    /// # fn main() {
    /// use tikv_jemalloc_ctl::thread;
    /// let deallocated = thread::deallocatedp::mib().unwrap();
    /// let deallocated = deallocated.read().unwrap();
    ///
    /// // SAFETY: These reads all occur before thread-local cleanup.
    /// let a = unsafe { deallocated.get() };
    /// let buf = vec![0; 1024 * 1024];
    /// let b = unsafe { deallocated.get() };
    /// drop(buf);
    /// let c = unsafe { deallocated.get() };
    ///
    /// assert_eq!(a, b);
    /// assert!(b < c);
    /// # }
    /// ```
    mib_docs: /// See [`deallocatedp`].
}

impl deallocatedp {
    /// Reads value using string API.
    pub fn read() -> Result<ThreadLocal<u64>> {
        unsafe { read_cstr(Self::name()).map(ThreadLocal) }
    }
}

impl deallocatedp_mib {
    /// Reads value using MIB API.
    pub fn read(&self) -> Result<ThreadLocal<u64>> {
        unsafe { read_mib(&self.0).map(ThreadLocal) }
    }
}

/// Enable/disable the calling thread's tcache.
///
/// The tcache is implicitly flushed as a side effect of becoming disabled
/// (see jemalloc's `thread.tcache.flush`).
///
/// # Example
///
/// ```
/// # #[global_allocator]
/// # static ALLOC: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;
/// #
/// # fn main() {
/// use tikv_jemalloc_ctl::thread;
/// let tcache = thread::tcache_enabled::mib().unwrap();
/// let enabled = tcache.read().unwrap();
///
/// // SAFETY: main() runs outside thread-local cleanup and allocator
/// // callbacks.
/// unsafe { thread::tcache_enabled::write(!enabled) }.unwrap();
/// assert_eq!(tcache.read().unwrap(), !enabled);
/// unsafe { tcache.write(enabled) }.unwrap();
/// assert_eq!(thread::tcache_enabled::read().unwrap(), enabled);
/// # }
/// ```
#[allow(non_camel_case_types)]
pub struct tcache_enabled;

/// See [`tcache_enabled`].
#[derive(Copy, Clone)]
#[allow(non_camel_case_types)]
pub struct tcache_enabled_mib([usize; 3]);

impl tcache_enabled {
    /// Returns the NUL-terminated mallctl key name.
    pub fn name() -> &'static CStr {
        CStr::from_bytes_with_nul(b"thread.tcache.enabled\0").unwrap()
    }

    /// Looks up the MIB for repeated access to this key.
    pub fn mib() -> Result<tcache_enabled_mib> {
        let mut indices = [0; 3];
        raw::name_to_mib(Self::name().to_bytes_with_nul(), &mut indices)?;
        Ok(tcache_enabled_mib(indices))
    }

    /// Reads whether the calling thread's tcache is enabled.
    pub fn read() -> Result<bool> {
        // SAFETY: This key returns a C boolean and has no input on reads.
        unsafe { read_cstr(Self::name()) }.map(bool_from_c)
    }

    /// Enables or disables the calling thread's tcache.
    ///
    /// If jemalloc cannot allocate the tcache and `opt.abort` is false,
    /// `write(true)` can return `Ok(())` while the tcache remains disabled.
    /// Use [`Self::read`] to confirm that it was enabled.
    ///
    /// # Safety
    ///
    /// Changing this setting can initialize or tear down the calling thread's
    /// tcache. Callers must invoke it before jemalloc begins thread-local
    /// cleanup - for instance it should not be called from a thread-local
    /// destructor that may run after jemalloc's own, or inside allocator
    /// callbacks such as extent hooks.
    pub unsafe fn write(enabled: bool) -> Result<()> {
        // SAFETY: The caller upholds the tcache write preconditions.
        unsafe { raw::write_cstr(Self::name(), bool_to_c(enabled)) }
    }
}

impl tcache_enabled_mib {
    /// Reads whether the calling thread's tcache is enabled.
    pub fn read(self) -> Result<bool> {
        // SAFETY: The private indices identify thread.tcache.enabled,
        // which returns a C boolean and has no input on reads.
        unsafe { read_mib(&self.0) }.map(bool_from_c)
    }

    /// Enables or disables the calling thread's tcache.
    ///
    /// As with [`tcache_enabled::write`], `write(true)` can return `Ok(())`
    /// while the tcache remains disabled. Use [`Self::read`] to confirm its state.
    ///
    /// # Safety
    ///
    /// See [`tcache_enabled::write`].
    pub unsafe fn write(self, enabled: bool) -> Result<()> {
        // SAFETY: The MIB identifies the key and the caller upholds its
        // write preconditions.
        unsafe { raw::write_mib(&self.0, bool_to_c(enabled)) }
    }
}

#[test]
fn tcache_enabled_write_test() {
    let mib = tcache_enabled::mib().unwrap();
    let initial = tcache_enabled::read().unwrap();
    assert_eq!(mib.read().unwrap(), initial);

    // SAFETY: Both writes run before thread-local cleanup and outside allocator callbacks.
    unsafe { tcache_enabled::write(!initial) }.unwrap();
    let toggled = mib.read();
    unsafe { mib.write(initial) }.unwrap();

    assert_eq!(toggled.unwrap(), !initial);
    assert_eq!(tcache_enabled::read().unwrap(), initial);
}

/// A thread-local pointer.
///
/// It is neither `Sync` nor `Send`.
// NB we need *const here specifically since it's !Sync + !Send
#[repr(transparent)]
#[derive(Copy, Clone)]
pub struct ThreadLocal<T>(*const T);

impl<T> ThreadLocal<T>
where
    T: Copy,
{
    /// Returns the current value at the pointer.
    ///
    /// See [`allocatedp`] and [`deallocatedp`] for usage examples.
    ///
    /// # Safety
    ///
    /// The underlying jemalloc thread data must still be live. In a
    /// thread-local destructor, the caller must ensure that jemalloc's
    /// cleanup occurs after this read.
    #[inline]
    pub unsafe fn get(self) -> T {
        unsafe { *self.0 }
    }
}
