//! Hot-reload a real multi-file controller without recompiling the Rust host.
//! Start the CI-built example, then edit examples/plugin_modules/pricing.tether.
use actix_web::{http::Method, App, HttpServer};
use tetherscript::actix_web::ActixPlugin;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let controller = ActixPlugin::from_file(
        "/quote",
        Method::GET,
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "examples/plugin_modules/controller.tether".into()),
    )
    .build()
    .map_err(std::io::Error::other)?;
    println!("GET http://127.0.0.1:18081/quote; edit pricing.tether to reload");
    HttpServer::new(move || {
        let controller = controller.clone();
        App::new().configure(move |cfg| controller.configure(cfg))
    })
    .bind(("127.0.0.1", 18081))?
    .run()
    .await
}
