trait Float:
    Copy
    + PartialOrd
    + core::ops::Mul<Output = Self>
    + core::ops::Add<Output = Self>
    + core::ops::Sub<Output = Self>
    + Default
{
    fn is_nan(self) -> bool;
}

impl Float for f64 {
    fn is_nan(self) -> bool {
        self.is_nan()
    }
}
impl Float for f32 {
    fn is_nan(self) -> bool {
        self.is_nan()
    }
}

#[unsafe(no_mangle)]
extern "C" fn wcslen(ptr: *const u16) -> usize {
    if ptr.is_null() {
        return 0;
    }
    let mut len = 0;
    while unsafe { *ptr.add(len) } != 0 {
        len += 1;
    }
    len
}

#[unsafe(no_mangle)]
extern "C" fn fma(x: f64, y: f64, z: f64) -> f64 {
    fma_generic(x, y, z)
}

#[unsafe(no_mangle)]
extern "C" fn fmaf(x: f32, y: f32, z: f32) -> f32 {
    fma_generic(x, y, z)
}

fn fma_generic<T: Float>(x: T, y: T, z: T) -> T {
    let result = x * y + z;
    if result.is_nan() {
        T::default()
    } else {
        result
    }
}

#[unsafe(no_mangle)]
#[allow(suspicious_runtime_symbol_definitions)]
unsafe extern "C" fn memcpy(dest: *mut u8, src: *const u8, count: usize) -> *mut u8 {
    let mut i = 0;
    while i < count {
        let byte = unsafe { core::ptr::read_volatile(src.add(i)) };
        unsafe { core::ptr::write_volatile(dest.add(i), byte) };
        i += 1;
    }
    dest
}

#[unsafe(no_mangle)]
#[allow(suspicious_runtime_symbol_definitions)]
unsafe extern "C" fn memset(dest: *mut u8, value: core::ffi::c_int, count: usize) -> *mut u8 {
    #[allow(clippy::cast_sign_loss, clippy::cast_possible_truncation)]
    let byte = value as u8;
    let mut i = 0;
    while i < count {
        unsafe { core::ptr::write_volatile(dest.add(i), byte) };
        i += 1;
    }
    dest
}

#[cfg(target_pointer_width = "32")]
mod x86;
