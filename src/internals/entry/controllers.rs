use crate::repositories::entry_repo;
use crate::schemas::{ApiResponse, entry_schema};
use actix_web::{HttpResponse, Result, get, web};
use log::error;
use uuid::Uuid;
#[get("/entries/{id}")]
pub async fn get_entry_by_id_ctrl(id: web::Path<Uuid>) -> Result<HttpResponse> {
    let entry_id = id.into_inner();
    let entry_data = entry_repo::get_entry_by_id(entry_id).await;
    match entry_data {
        Ok(dt) => Ok(HttpResponse::Ok().json(ApiResponse {
            success: true,
            data: Some(dt),
            message: Some("Entry found".to_string()),
        })),
        Err(err) => {
            error!(
                "Error get_entry_by_id_ctrl. Id {:?} Err {:?}",
                entry_id, err
            );
            Ok(
                HttpResponse::NotFound().json(ApiResponse::<entry_schema::Entry> {
                    success: false,
                    data: None,
                    message: Some("Entry not found".to_string()),
                }),
            )
        }
    }
}
