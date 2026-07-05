use diesel::prelude::*;
use diesel::sql_types::{BigInt, Text};

diesel::table! {
    users (user_id) {
        user_id -> Text,
        points -> BigInt,
    }
}

#[derive(Debug, Clone, Queryable, Insertable)]
#[diesel(table_name = users)]
pub struct User {
    pub user_id: String,
    pub points: i64,
}

pub fn get_user(conn: &mut SqliteConnection, user_id: &str) -> Result<Option<User>, String> {
    use self::users::dsl::*;

    users
        .find(user_id)
        .first(conn)
        .optional()
        .map_err(|e| e.to_string())
}

pub fn create_user(conn: &mut SqliteConnection, user_id: &str) -> Result<User, String> {
    use self::users::dsl::*;

    let user = User {
        user_id: user_id.to_string(),
        points: 0,
    };

    diesel::insert_into(users)
        .values(&user)
        .execute(conn)
        .map_err(|e| e.to_string())?;

    Ok(user)
}
