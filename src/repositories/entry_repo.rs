use crate::connections::postgres;
use crate::schemas::entry_schema::Entry;
use uuid::Uuid;

pub async fn get_entry_by_id(id: Uuid) -> Result<Entry, sqlx::Error> {
    let pool = postgres::get_db_pool().await;
    let data = sqlx::query_as::<_, Entry>("SELECT * FROM entries WHERE id = $1;")
        .bind(id)
        .fetch_one(pool)
        .await;
    return data;
}
