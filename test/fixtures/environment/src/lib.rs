#[unsafe(no_mangle)]
pub extern "C" fn answer() -> u32 {
    env!("ANSWER").parse().unwrap()
}
