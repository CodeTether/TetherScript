//! resources regression coverage.
use super::*;
#[test]
fn image_uris_never_fetch_files_or_network_resources() {
    for uri in ["/etc/passwd", "https://example.invalid/secret.png"] {
        let model = model();
        set(&image_descriptor(&model), "uri", text(uri));
        let error = render(&model, &options(&[]), 1024).unwrap_err();
        assert!(error.contains("no ambient I/O"));
    }
}
