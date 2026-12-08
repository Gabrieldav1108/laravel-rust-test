use laravel::model::create;
use laravel::prelude::*;

use crate::models::{Like, Post, User};

pub async fn store(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    Like::first_or_create(
        Like::post_id.eq(post.id) & Like::user_id.eq(user.id),
        create!(Like {
            user: &user,
            post: &post
        }),
    )
    .await
    .with_context(|| format!("o usuário `{}` não pôde curtir o post `{}`", user.id, post.id))?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    Like::query()
        .filter(Like::post_id.eq(post.id) & Like::user_id.eq(user.id))
        .delete()
        .await
        .with_context(|| format!("o usuário `{}` não pôde descurtir o post `{}`", user.id, post.id))?;

    Ok(Redirect::back())
}
