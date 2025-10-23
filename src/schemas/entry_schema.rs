use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};
use uuid::Uuid;
#[derive(Debug, Serialize, Deserialize, sqlx::FromRow)]
pub struct Entry {
    id: Uuid,
    folder_id: Uuid,
    title: String,
    url: Option<String>,
    username: Option<String>,
    password: String,
    notes: Option<String>,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
}
#[derive(Debug, Serialize, sqlx::FromRow)]
struct EntryWithFolder {
    id: Uuid,
    title: String,
    url: Option<String>,
    username: Option<String>,
    password: String,
    notes: Option<String>,
    created_at: NaiveDateTime,
    updated_at: NaiveDateTime,
    folder_name: String,
    folder_id: Uuid,
}
