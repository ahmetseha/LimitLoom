//! Prints the TypeScript contract. Used by `tools/generate-types.mjs`.

fn main() {
    print!("{}", limitloom_core::application::contract::typescript());
}
