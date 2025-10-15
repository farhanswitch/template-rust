mod health_check;
use actix_web::web;
pub fn config(conf: &mut web::ServiceConfig) {
    let scope = web::scope("/api/v1").service(health_check::health_checker_handler);

    conf.service(scope);
}
