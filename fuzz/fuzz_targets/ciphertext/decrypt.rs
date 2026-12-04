#![no_main]
// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;

use devolutions_crypto::ciphertext::Ciphertext;

#[derive(Arbitrary, Clone, Debug)]
struct Input {
    data: Ciphertext,
    key: Vec<u8>,
}

fuzz_target!(|data: Input| {
    let _ = data.data.decrypt(&data.key);
});
