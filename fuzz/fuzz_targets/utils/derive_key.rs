#![no_main]
// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;

use devolutions_crypto::utils::derive_key_pbkdf2;

#[derive(Arbitrary, Clone, Debug)]
struct Input {
    input: Vec<u8>,
    salt: Vec<u8>,
    length: u8,
}

fuzz_target!(|data: Input| {
    let _ = derive_key_pbkdf2(&data.input, &data.salt, 10, data.length.into());
});
