//! Disabled reload freezes dependencies too, even before the first request.
use super::files::Files;
use actix_web::{http::Method, test as webtest, App};
use tetherscript::actix_web::ActixPlugin;
#[actix_web::test]
async fn disabled_reload_never_reopens_broken_helpers() {
    let files = Files::new();
    let plugin = ActixPlugin::from_file("/quote", Method::GET, files.entry())
        .hot_reload(false)
        .build()
        .unwrap();
    files.write("helpers/rate.tether", "fn broken(");
    let app = webtest::init_service(App::new().configure(|cfg| plugin.configure(cfg))).await;
    let request = webtest::TestRequest::get().uri("/quote").to_request();
    assert_eq!(webtest::call_and_read_body(&app, request).await, "21");
    assert!(plugin.reload_error().is_none());
}
#[test]
fn broken_modules_fail_at_startup_with_the_dependency_name() {
    let files = Files::new();
    files.write("helpers/rate.tether", "fn broken(");
    let error = ActixPlugin::from_file("/quote", Method::GET, files.entry())
        .build()
        .err()
        .unwrap();
    assert!(error.to_string().contains("rate.tether"));
}
