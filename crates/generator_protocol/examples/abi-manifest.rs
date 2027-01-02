//! Regenerates the checked-in ABI manifest.
//!
//! An example rather than a binary so that guests depending on this crate never build it.
//!
//! ```sh
//! cargo run -p sysmvp-generator-protocol --example abi-manifest \
//!     > docs/generation/generator-abi.json
//! ```

fn main() {
    print!("{}", sysmvp_generator_protocol::contract_manifest());
}
