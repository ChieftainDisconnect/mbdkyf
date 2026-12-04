#![no_main]
// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
use libfuzzer_sys::fuzz_target;

use devolutions_crypto::signing_key::SigningKeyPair;

use std::convert::TryFrom;

fuzz_target!(|data: &[u8]| {
    let _ = SigningKeyPair::try_from(data);
});
