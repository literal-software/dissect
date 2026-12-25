//! Keeps the counters of a program that ends without its exit handlers.
//!
//! The profile runtime writes its file when a process exits. A program that a
//! test stops with a signal writes nothing, so its functions would be missing
//! from the record. In the continuous mode of the runtime, the counters are a
//! part of the file while the program runs. The worker asks for this mode,
//! and the code must be compiled for it.

/// The runtime of Apple maps the profile sections of a program or of a
/// dynamic library into the file, so the linker must start each of them at a
/// page. The value is the largest page size, as a hexadecimal number. A call
/// that does not link ignores the options.
const ALIGNED_SECTIONS: [&str; 3] = [
  "-Clink-arg=-Wl,-sectalign,__DATA,__llvm_prf_cnts,4000",
  "-Clink-arg=-Wl,-sectalign,__DATA,__llvm_prf_data,4000",
  "-Clink-arg=-Wl,-sectalign,__DATA,__llvm_prf_bits,4000",
];

/// On the other platforms, each function finds its counters through an
/// address that the runtime sets when it maps the file.
const MOVABLE_COUNTERS: [&str; 1] = ["-Cllvm-args=-runtime-counter-relocation"];

/// The options for the test code of this platform.
pub(super) fn options() -> &'static [&'static str] {
  options_for(cfg!(target_vendor = "apple"))
}

fn options_for(is_apple: bool) -> &'static [&'static str] {
  if is_apple {
    &ALIGNED_SECTIONS
  } else {
    &MOVABLE_COUNTERS
  }
}

#[cfg(test)]
#[path = "tests/continuous.rs"]
mod tests;
