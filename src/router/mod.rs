use crate::internals::entry;
mod health_check;
use actix_web::web;
pub fn config(conf: &mut web::ServiceConfig) {
    let health_check = web::scope("/api/v1").service(health_check::health_checker_handler);
    let entry_routes = web::scope("/api").service(entry::controllers::get_entry_by_id_ctrl);

    conf.service(health_check).service(entry_routes);
}
