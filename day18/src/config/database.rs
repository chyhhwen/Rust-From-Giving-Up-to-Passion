use laravel::config::database::{ConnectionConfig, Database};
use laravel::config::{self, Env};

/// 預設用 MySQL。帳號密碼寫在 `.env` 的 `DATABASE_URL`。
#[config::section]
fn database(env: &Env) -> Database {
    let mut database = Database::from_env(env);

    database.default = env.get("DB_CONNECTION").unwrap_or_else(|| "mysql".to_owned());
    database
        .add_connection("mysql", ConnectionConfig::new("mysql://root@127.0.0.1/passion"))
        .apply_env(env);

    database
}
