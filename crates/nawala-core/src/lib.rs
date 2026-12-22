//! Transliteration core shared by the CLI, the web playground and the WASM build.

/// Version of the core, reported by every front end.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_semver() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
