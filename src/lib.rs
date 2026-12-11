use std::ffi::CString;
use std::os::raw::c_char;

#[no_mangle]
pub extern "C" fn ytm_core_ping() -> *mut c_char {
    CString::new("ytm-rs core iOS ready").unwrap().into_raw()
}