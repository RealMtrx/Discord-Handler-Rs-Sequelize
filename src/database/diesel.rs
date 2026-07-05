use diesel::prelude::*;
use diesel::r2d2::{ConnectionManager, Pool, PooledConnection};
use std::time::Duration;

pub type DbPool = Pool<ConnectionManager<SqliteConnection>>;
pub type DbConnection = PooledConnection<ConnectionManager<SqliteConnection>>;

pub async fn connect(url: &str) -> Option<DbPool> {
    if url.is_empty() || url == "#" {
        println!("  ❌ Database: No URL provided");
        return None;
    }

    let manager = ConnectionManager::<SqliteConnection>::new(url);

    match Pool::builder()
        .max_size(8)
        .connection_timeout(Duration::from_secs(10))
        .build(manager)
    {
        Ok(pool) => {
            match pool.get() {
                Ok(_) => {
                    println!("  ✅ Database: Connected successfully");
                    Some(pool)
                }
                Err(e) => {
                    println!("  ❌ Database: Connection failed: {}", e);
                    None
                }
            }
        }
        Err(e) => {
            println!("  ❌ Database: Pool creation failed: {}", e);
            None
        }
    }
}

pub async fn disconnect() {
    println!("  ℹ️ Database: Disconnected");
}
