use core::{ffi::CStr, mem::MaybeUninit, ptr};

/// # Safety
/// The named mallctl must return a value of type `T`.
pub unsafe fn read<T: Copy>(name: &[u8]) -> T {
    let name = CStr::from_bytes_with_nul(name).unwrap();
    let mut value = MaybeUninit::<T>::uninit();
    let mut len = core::mem::size_of::<T>();
    let status = unsafe {
        tikv_jemalloc_sys::mallctl(
            name.as_ptr(),
            value.as_mut_ptr().cast(),
            &mut len,
            ptr::null_mut(),
            0,
        )
    };
    assert_eq!(status, 0, "mallctl({:?}) failed", name);
    assert_eq!(len, core::mem::size_of::<T>());
    unsafe { value.assume_init() }
}
