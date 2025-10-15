use sqlx::postgres::PgPoolOptions;
use std::env;
use tokio::sync::OnceCell;

static DB_POOL: OnceCell<sqlx::PgPool> = OnceCell::const_new();

pub async fn get_db_pool() -> &'static sqlx::PgPool {
    DB_POOL
        .get_or_init(|| async {
            let database_url =
                env::var("DATABASE_URL").expect("DATABASE_URL must be set in environment");

            match PgPoolOptions::new()
                .max_connections(10)
                .connect(&database_url)
                .await
            {
                Ok(pool) => {
                    println!("Connection to the database is successful!");
                    pool
                }
                Err(err) => {
                    eprintln!("Failed to connect to the database: {:?}", err);
                    std::process::exit(1);
                }
            }
        })
        .await
}
