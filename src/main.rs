use actix_web::{App, HttpResponse, HttpServer, Responder, get, web};
use serde::Serialize;

#[derive(Serialize)]
struct Status {
    status: String,
}

#[get("/")]
async fn index() -> impl Responder {
    HttpResponse::Ok()
        .content_type("text/plain; charset=utf-8")
        .body("Actix приветствует вас!")
}

#[get("/status")]
async fn status() -> impl Responder {
    web::Json(Status {
        status: "OK".to_string(),
    })
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Сервер запущен на http://localhost:8080");
    HttpServer::new(|| App::new().service(index).service(status))
        .bind(("127.0.0.1", 8080))?
        .run()
        .await
}
