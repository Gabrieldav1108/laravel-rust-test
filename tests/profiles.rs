use app::models::{Post, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_profile_lists_the_users_posts(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    Post::factory().count(2).for_(Post::user, &author).create().await?;
    Post::factory().create().await?;

    app.get(format!("/users/{}", author.id))
        .await
        .assert_inertia()
        .component("Users/Show")
        .equals("user.name", author.name.as_str())
        .has_count("user.posts", 2)
        .missing("user.password")
        .missing("user.email")
        .missing("user.posts.0.user.email");

    Ok(())
}

#[laravel::test]
async fn guests_cannot_manage_users(app: Application) -> laravel::Result<()> {
    app.get("/users").await.assert_redirect_to("/login");

    Ok(())
}
