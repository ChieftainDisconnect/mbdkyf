// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
#[cfg(not(target_arch = "wasm32"))]
fn main() {
    uniffi::uniffi_bindgen_main()
}

#[cfg(target_arch = "wasm32")]
fn main() {}
