#![allow(non_camel_case_types)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[unsafe(no_mangle)]
pub extern "C" fn answer() -> u32 {
    size_of::<answer_t>() as u32
}
