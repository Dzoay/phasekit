//! Where cargo put the `cdylib` it built with a test of this crate, for the tests that read or link it: the unit
//! tests (`src/tests.rs`) and `smoke.rs`.

#![allow(clippy::disallowed_methods, reason = "a test helper that looks for the library in cargo's build directory")]

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::path::{Path, PathBuf};

/// The library's file name on this platform: `libphasekit_capi.so`, `phasekit_capi.dll`, `libphasekit_capi.dylib`.
pub fn file_name() -> String {
    format!("{DLL_PREFIX}phasekit_capi{DLL_SUFFIX}")
}

/// The directory of the library cargo built with the running test, or the test's own where there is none.
///
/// Up to cargo 1.99 that is the test's own directory, the profile's `deps/`. Since 1.100 every unit has a directory
/// to itself, `build/<package>/<hash>/out/`, so the library's is a sibling of the test's: of several (another feature
/// set's, another toolchain's) the last one built, as `deps/` held the last build's. Cargo names no library to a test
/// and keeps the layout of its build directory to itself, so a new layout fails the tests that call this.
pub fn dir() -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    let own = exe.parent().unwrap_or(Path::new("")).to_path_buf();
    let name = file_name();
    if own.join(&name).exists() {
        return own;
    }
    let units = own.parent().and_then(Path::parent).and_then(|package| std::fs::read_dir(package).ok());
    let built = units.into_iter().flatten().flatten().filter_map(|unit| {
        let out = unit.path().join("out");
        Some((std::fs::metadata(out.join(&name)).ok()?.modified().ok()?, out))
    });
    built.max_by_key(|(time, _)| *time).map_or(own, |(_, out)| out)
}
