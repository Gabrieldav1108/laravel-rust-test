use app::models::{Post, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_like_a_post_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().create().await?;

    for _ in 0..2 {
        app.post(format!("/posts/{}/like", post.id))
            .acting_as(&user)
            .from("/")
            .await
            .assert_redirect_to("/");
    }

    app.assert_database_count("likes", 1).await;
    app.assert_database_has("likes", json!({ "user_id": user.id, "post_id": post.id }))
        .await;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("posts.data.0.likes_count", 1)
        .equals("posts.data.0.likes_exists", true);

    Ok(())
}

#[laravel::test]
async fn users_can_unlike_a_post(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let post = Post::factory().create().await?;

    app.post(format!("/posts/{}/like", post.id)).acting_as(&user).await;
    app.delete(format!("/posts/{}/like", post.id))
        .acting_as(&user)
        .await
        .assert_redirect();

    app.assert_database_count("likes", 0).await;

    Ok(())
}

#[laravel::test]
async fn another_users_like_does_not_count_as_mine(app: Application) -> laravel::Result<()> {
    let fan = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let post = Post::factory().create().await?;

    app.post(format!("/posts/{}/like", post.id)).acting_as(&fan).await;

    app.get("/")
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("posts.data.0.likes_count", 1)
        .equals("posts.data.0.likes_exists", false);

    Ok(())
}

#[laravel::test]
async fn guests_cannot_like_posts(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.post(format!("/posts/{}/like", post.id))
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("likes", 0).await;

    Ok(())
}

#[laravel::test]
async fn the_post_page_lists_who_liked_it_newest_first(app: Application) -> laravel::Result<()> {
    let first = User::factory().create().await?;
    let second = User::factory().create().await?;
    let post = Post::factory().create().await?;

    app.post(format!("/posts/{}/like", post.id)).acting_as(&first).await;
    app.travel(1.minutes());
    app.post(format!("/posts/{}/like", post.id)).acting_as(&second).await;

    app.get(format!("/posts/{}", post.id))
        .await
        .assert_inertia()
        .component("Posts/Show")
        .has_count("likers", 2)
        .equals("likers.0.name", second.name.as_str())
        .equals("likers.1.name", first.name.as_str())
        .equals("post.likes_count", 2)
        .missing("likers.0.email");

    Ok(())
}

#[laravel::test]
async fn a_post_without_likes_has_no_likers(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.get(format!("/posts/{}", post.id))
        .await
        .assert_inertia()
        .has_count("likers", 0);

    Ok(())
}
