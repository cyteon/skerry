use core::ffi::c_long;

type c_time_t = c_long;
type c_clock_t = c_long;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn time(t: *mut c_time_t) -> c_time_t {
    todo!();
}
