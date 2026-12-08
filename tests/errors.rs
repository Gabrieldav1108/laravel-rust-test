use app::models::{User, email_taken};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::validation::InvalidInput;

#[laravel::test]
async fn too_many_failed_logins_show_a_form_error(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .from("/login")
            .form([("email", user.email.as_str()), ("password", "wrong-password")])
            .await
            .assert_redirect_back_with_errors(&["email"]);
    }

    app.post("/login")
        .from("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn a_denied_action_shows_the_policys_message(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.delete(format!("/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden()
        .assert_inertia()
        .component("Error")
        .equals("error.status", 403)
        .equals("error.message", "Você não pode apagar a sua própria conta.");

    Ok(())
}

#[laravel::test]
async fn a_missing_post_renders_the_error_page(app: Application) {
    app.get("/posts/999999999")
        .await
        .assert_not_found()
        .assert_inertia()
        .component("Error")
        .equals("error.status", 404);
}

#[laravel::test]
async fn a_duplicate_email_insert_becomes_a_form_error(_app: Application) -> laravel::Result<()> {
    let existing = User::factory().create().await?;

    let error = create!(User::factory() { email: &existing.email })
        .await
        .map_err(email_taken)
        .expect_err("the unique index should reject the duplicate email");

    assert!(error.is::<InvalidInput>());

    Ok(())
}
