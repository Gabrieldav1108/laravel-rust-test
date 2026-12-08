use app::models::{Post, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_can_read_the_feed(app: Application) -> laravel::Result<()> {
    let post = Post::factory().create().await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("Posts/Index")
        .has_count("posts.data", 1)
        .equals("posts.data.0.title", post.title.as_str())
        .has("posts.data.0.user.name")
        .missing("posts.data.0.user.email");

    app.get(format!("/posts/{}", post.id))
        .await
        .assert_inertia()
        .component("Posts/Show")
        .missing("post.user.email");

    Ok(())
}

#[laravel::test]
async fn guests_are_sent_to_login_to_write_a_post(app: Application) -> laravel::Result<()> {
    app.get("/posts/create").await.assert_redirect_to("/login");
    app.post("/posts")
        .form([("title", "Oi"), ("body", "Texto")])
        .await
        .assert_redirect_to("/login");

    app.assert_database_count("posts", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_publish_a_post(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/posts")
        .acting_as(&user)
        .form([("title", "Meu primeiro post"), ("body", "Olá, mundo!")])
        .await
        .assert_redirect();

    app.assert_database_has(
        "posts",
        json!({ "user_id": user.id, "title": "Meu primeiro post", "body": "Olá, mundo!" }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn a_post_needs_a_title_and_body(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/posts")
        .acting_as(&user)
        .from("/posts/create")
        .form([("title", ""), ("body", "")])
        .await
        .assert_redirect_back_with_errors(&["title", "body"]);

    app.assert_database_count("posts", 0).await;

    Ok(())
}

#[laravel::test]
async fn authors_can_edit_their_post(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &author).create().await?;

    app.get(format!("/posts/{}/edit", post.id))
        .acting_as(&author)
        .await
        .assert_ok();

    app.put(format!("/posts/{}", post.id))
        .acting_as(&author)
        .form([("title", "Título novo"), ("body", "Texto novo")])
        .await
        .assert_redirect_to(format!("/posts/{}", post.id));

    let post = Post::find_or_fail(post.id).await?;
    assert_eq!(post.title, "Título novo");

    Ok(())
}

#[laravel::test]
async fn users_cannot_edit_or_delete_someone_elses_post(app: Application) -> laravel::Result<()> {
    let intruder = User::factory().create().await?;
    let post = Post::factory().create().await?;

    app.get(format!("/posts/{}/edit", post.id))
        .acting_as(&intruder)
        .await
        .assert_forbidden();

    app.put(format!("/posts/{}", post.id))
        .acting_as(&intruder)
        .form([("title", "Hackeado"), ("body", "Hackeado")])
        .await
        .assert_forbidden();

    app.delete(format!("/posts/{}", post.id))
        .acting_as(&intruder)
        .await
        .assert_forbidden();

    let unchanged = Post::find_or_fail(post.id).await?;
    assert_eq!(unchanged.title, post.title);

    Ok(())
}

#[laravel::test]
async fn authors_can_delete_their_post(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = Post::factory().for_(Post::user, &author).create().await?;

    app.delete(format!("/posts/{}", post.id))
        .acting_as(&author)
        .await
        .assert_redirect_to("/");

    app.assert_model_missing(&post).await;

    Ok(())
}

#[laravel::test]
async fn the_post_page_only_offers_editing_to_its_author(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let reader = User::factory().create().await?;
    let post = create!(Post::factory() { user: &author, title: "Olá" }).await?;

    app.get(format!("/posts/{}", post.id))
        .acting_as(&author)
        .await
        .assert_inertia()
        .component("Posts/Show")
        .equals("post.title", "Olá")
        .equals("can.update", true);

    app.get(format!("/posts/{}", post.id))
        .acting_as(&reader)
        .await
        .assert_inertia()
        .equals("can.update", false)
        .equals("can.delete", false);

    Ok(())
}

#[laravel::test]
async fn admins_can_moderate_any_post(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let post = Post::factory().create().await?;

    app.put(format!("/posts/{}", post.id))
        .acting_as(&admin)
        .form([("title", "Moderado"), ("body", "Conteúdo removido pela moderação.")])
        .await
        .assert_redirect();

    assert_eq!(Post::find_or_fail(post.id).await?.title, "Moderado");

    app.delete(format!("/posts/{}", post.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/");

    app.assert_model_missing(&post).await;

    Ok(())
}
