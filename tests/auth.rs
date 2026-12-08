use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_register(app: Application) -> laravel::Result<()> {
    let response = app
        .post("/register")
        .form([
            ("name", "Maria Silva"),
            ("email", "Maria@Example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await;

    response.assert_redirect_to("/").assert_authenticated();

    app.assert_database_has("users", json!({ "name": "Maria Silva", "email": "maria@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn registration_requires_a_confirmed_password(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .from("/register")
        .form([
            ("name", "Maria"),
            ("email", "maria@example.com"),
            ("password", "password123"),
            ("password_confirmation", "different123"),
        ])
        .await
        .assert_redirect_back_with_errors(&["password"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_to("/")
        .assert_authenticated_as(&user);

    Ok(())
}

#[laravel::test]
async fn a_wrong_password_does_not_log_in(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "wrong-password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn logged_in_users_cannot_see_the_login_page(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/login").acting_as(&user).await.assert_redirect_to("/");

    Ok(())
}

#[laravel::test]
async fn users_can_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}
