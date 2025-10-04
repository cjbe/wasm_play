

unsafe extern "C" {
    fn alert(n: u32);
}

#[unsafe(no_mangle)]
pub fn greet() {
    unsafe{ alert(42) };
}
