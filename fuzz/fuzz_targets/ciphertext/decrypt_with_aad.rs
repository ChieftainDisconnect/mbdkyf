#![no_main]
// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;

use devolutions_crypto::ciphertext::Ciphertext;

#[derive(Arbitrary, Clone, Debug)]
struct Input {
    data: Ciphertext,
    key: Vec<u8>,
    aad: Vec<u8>,
}

fuzz_target!(|data: Input| {
    let _ = data.data.decrypt_with_aad(&data.key, &data.aad);
});
