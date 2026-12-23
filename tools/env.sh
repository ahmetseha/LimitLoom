# Optional: use the project-local GNU toolchain when Rust/MSVC is not installed system-wide.
# Usage (Git Bash): source tools/env.sh
root="$(cygpath -m "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)")"
if [ -d "$root/.toolchain/cargo" ]; then
  export RUSTUP_HOME="$root/.toolchain/rustup" CARGO_HOME="$root/.toolchain/cargo"
  export PATH="$(cygpath -u "$root/.toolchain/cargo/bin"):$(cygpath -u "$root/.toolchain/mingw64/bin"):$PATH"
fi
