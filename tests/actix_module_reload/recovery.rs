//! Reject broken graphs while serving the last working graph, then recover.
use super::files::Files;
use actix_web::{http::Method, test as webtest, App};
use tetherscript::actix_web::ActixPlugin;
#[actix_web::test]
async fn rejected_dependencies_keep_last_good_and_identical_restore_clears_error() {
    let files = Files::new();
    let plugin = ActixPlugin::from_file("/quote", Method::GET, files.entry())
        .build()
        .unwrap();
    let app = webtest::init_service(App::new().configure(|cfg| plugin.configure(cfg))).await;
    for invalid in [
        "fn value(",
        "export missing",
        "panic(\"bad initializer\")",
        "import \"../main.tether\" as cycle",
        "while true {}",
    ] {
        files.write("helpers/rate.tether", invalid);
        let request = webtest::TestRequest::get().uri("/quote").to_request();
        assert_eq!(webtest::call_and_read_body(&app, request).await, "21");
        assert!(plugin.reload_error().is_some(), "{invalid}");
    }
    // Change the import to a missing path instead of destroying evidence files.
    files.write(
        "helpers/rate.tether",
        "import \"./missing.tether\" as missing",
    );
    let request = webtest::TestRequest::get().uri("/quote").to_request();
    assert_eq!(webtest::call_and_read_body(&app, request).await, "21");
    assert!(plugin.reload_error().unwrap().contains("missing.tether"));
    files.rate(7);
    let request = webtest::TestRequest::get().uri("/quote").to_request();
    assert_eq!(webtest::call_and_read_body(&app, request).await, "21");
    assert!(plugin.reload_error().is_none());
    files.rate(11);
    let request = webtest::TestRequest::get().uri("/quote").to_request();
    assert_eq!(webtest::call_and_read_body(&app, request).await, "33");
}
