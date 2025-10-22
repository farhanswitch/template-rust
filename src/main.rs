mod connections;
mod router;
mod utilities;
use actix_cors::Cors;
use actix_web::middleware::Logger;
use actix_web::{App, HttpServer, http::header, web};

use chrono::{DateTime, NaiveDateTime, Utc};
use dotenv::dotenv;
use sqlx::{Pool, Postgres};
pub struct AppState {
    db: &'static Pool<Postgres>,
}
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    if std::env::var_os("RUST_LOG").is_none() {
        unsafe { std::env::set_var("RUST_LOG", "actix_web=info") };
    }
    dotenv().ok();
    env_logger::init();
    let pool = connections::postgres::get_db_pool().await;
    // Contoh query
    match sqlx::query_as::<_, (NaiveDateTime,)>("SELECT created_at FROM public.entries LIMIT 1;")
        .fetch_one(pool)
        .await
    {
        Ok(row) => {
            println!("Query result: {}", row.0);
            // Mengonversi ke zona waktu Asia/Jakarta untuk ditampilkan
            // let jakarta_timezone = chrono_tz::Asia::Jakarta;
            // let timestamp_in_jakarta = row.0.with_timezone(&jakarta_timezone);
            // println!(
            //     "Waktu di Jakarta: {}",
            //     timestamp_in_jakarta.format("%Y-%m-%d %H:%M:%S %Z")
            // );
        }
        Err(e) => println!("Query failed: {}", e),
    }

    match utilities::uuidv7::generate_uuid_v7() {
        Ok(uuid) => println!("{}", uuid),
        Err(e) => panic!("{}", e),
    }
    HttpServer::new(move || {
        let cors = Cors::default()
            .send_wildcard()
            .allowed_methods(vec!["GET", "POST", "PATCH", "DELETE"])
            .allowed_headers(vec![
                header::CONTENT_TYPE,
                header::AUTHORIZATION,
                header::ACCEPT,
            ])
            .supports_credentials();
        App::new()
            .app_data(web::Data::new(AppState { db: pool }))
            .configure(router::config)
            .wrap(cors)
            .wrap(Logger::default())
    })
    .bind(("127.0.0.1", 7222))?
    .run()
    .await
}
