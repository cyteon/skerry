use core::ffi::{c_double, c_int};

#[unsafe(no_mangle)]
pub extern "C" fn fabs(x: c_double) -> c_double {
    todo!()
}

#[unsafe(no_mangle)]
pub extern "C" fn pow(x: c_double, y: c_double) -> c_double {
    todo!()
}

#[unsafe(no_mangle)]
pub extern "C" fn floor(x: c_double) -> c_double {
    todo!()
}

#[unsafe(no_mangle)]
pub extern "C" fn ldexp(x: c_double, exp: c_int) -> c_double {
    todo!()
}

#[unsafe(no_mangle)]
pub extern "C" fn frexp(x: c_double, exp: *mut c_int) -> c_double {
    todo!()
}

#[unsafe(no_mangle)]
pub extern "C" fn fmod(x: c_double, y: c_double) -> c_double {
    todo!()
}
