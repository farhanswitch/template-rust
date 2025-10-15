use actix_web::{HttpResponse, Responder, get};
use serde_json::json;

#[get("/healthchecker")]
pub async fn health_checker_handler() -> impl Responder {
    const MESSAGE: &str = "Server is active and running";

    HttpResponse::Ok().json(json!({"status": "success","message": MESSAGE}))
}
