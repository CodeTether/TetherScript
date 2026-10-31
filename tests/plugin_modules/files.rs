//! Isolated on-disk module fixtures, retained for failure diagnosis.
use std::{
    fs,
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};
static NEXT: AtomicUsize = AtomicUsize::new(0);
pub struct Files(pub PathBuf);
impl Files {
    pub fn new() -> Self {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir()
            .join(format!(
                "tether-plugin-{}-{nonce}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ))
            .join("app");
        fs::create_dir_all(root.join("helpers")).unwrap();
        let files = Self(root);
        files.write("main.tether", "import \"./helpers/price.tether\" as price\nfn quote() { price.total() }\nfn handle(request) { let mut r = map(); r.body = \"{price.total()}\"; r }");
        files.write(
            "helpers/price.tether",
            "import \"./rate.tether\" as rate\nfn total() { rate.value() * 3 }\nexport total",
        );
        files.rate(7);
        files
    }
    pub fn entry(&self) -> PathBuf {
        self.0.join("main.tether")
    }
    pub fn write(&self, path: &str, source: &str) {
        fs::write(self.0.join(path), source).unwrap();
    }
    pub fn rate(&self, value: i64) {
        self.write(
            "helpers/rate.tether",
            &format!("fn value() {{ {value} }}\nexport value"),
        );
    }
}
