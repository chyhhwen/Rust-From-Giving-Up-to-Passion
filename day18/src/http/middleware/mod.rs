use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::User;

/// 讓每個 view 都拿得到登入的使用者，版面上方的選單要用。
#[middleware]
pub async fn share_user(request: Request, next: Next) -> laravel::Result<Response> {
    let user: Option<User> = request.user().await?;

    laravel::view::share("user", user);

    Ok(next.run(request).await)
}
