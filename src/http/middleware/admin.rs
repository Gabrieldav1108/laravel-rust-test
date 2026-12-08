use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::models::UserPolicy;

#[middleware]
pub async fn ensure_admin(request: Request, next: Next) -> laravel::Result<Response> {
    request.authorize(UserPolicy::view_any, ()).await?;

    Ok(next.run(request).await)
}
