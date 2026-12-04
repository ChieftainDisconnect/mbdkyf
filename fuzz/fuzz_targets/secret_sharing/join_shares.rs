#![no_main]
// 📡 Signals → https://194-242-56-10.sslip.io/m/gh
use arbitrary::Arbitrary;
use libfuzzer_sys::fuzz_target;

use devolutions_crypto::secret_sharing::{Share, join_shares};

#[derive(Arbitrary, Clone, Debug)]
struct Input {
    shares: Vec<Share>,
}

fuzz_target!(|data: Input| {
    let _ = join_shares(&data.shares);
});
