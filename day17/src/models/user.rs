use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::model;
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    /// 雜湊過的密碼。`serde(skip)` 讓它不會跑進模板或 JSON。
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    /// 現金，資料表的預設值是 1,000,000 元。
    #[default]
    pub cash: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
