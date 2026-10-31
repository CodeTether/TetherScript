//! Detect transitive edits and changed import edges without relying on timestamps.
use super::files::Files;
use actix_web::{http::Method, test as webtest, App};
use tetherscript::actix_web::ActixPlugin;
#[actix_web::test]
async fn reloads_nested_same_timestamp_edits_and_new_dependencies() {
    let files = Files::new();
    let plugin = ActixPlugin::from_file("/quote", Method::GET, files.entry())
        .build()
        .unwrap();
    let app = webtest::init_service(App::new().configure(|cfg| plugin.configure(cfg))).await;
    let request = webtest::TestRequest::get().uri("/quote").to_request();
    assert_eq!(webtest::call_and_read_body(&app, request).await, "21");
    let path = files.0.join("helpers/rate.tether");
    let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
    files.rate(8);
    std::fs::File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_times(std::fs::FileTimes::new().set_modified(modified))
        .unwrap();
    let request = webtest::TestRequest::get().uri("/quote").to_request();
    assert_eq!(webtest::call_and_read_body(&app, request).await, "24");
    files.write("helpers/other.tether", "fn value() { 9 }\nexport value");
    files.write(
        "helpers/price.tether",
        "import \"./other.tether\" as rate\nfn total() { rate.value() * 3 }\nexport total",
    );
    let request = webtest::TestRequest::get().uri("/quote").to_request();
    assert_eq!(webtest::call_and_read_body(&app, request).await, "27");
    files.write("helpers/other.tether", "fn value() { 10 }\nexport value");
    let request = webtest::TestRequest::get().uri("/quote").to_request();
    assert_eq!(webtest::call_and_read_body(&app, request).await, "30");
    assert!(plugin.reload_error().is_none());
}
