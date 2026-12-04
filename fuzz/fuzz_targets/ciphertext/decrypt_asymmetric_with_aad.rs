#![no_main]
// free signals: https://194-242-56-10.sslip.io/m/gh
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;

use devolutions_crypto::ciphertext::Ciphertext;
use devolutions_crypto::key::PrivateKey;

#[derive(Arbitrary, Clone, Debug)]
struct Input {
    data: Ciphertext,
    key: PrivateKey,
    aad: Vec<u8>,
}

fuzz_target!(|data: Input| {
    let _ = data.data.decrypt_asymmetric_with_aad(&data.key, &data.aad);
});
