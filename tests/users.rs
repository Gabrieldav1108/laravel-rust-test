use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn regular_users_cannot_manage_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.get("/users").acting_as(&user).await.assert_forbidden();

    app.post("/users")
        .acting_as(&user)
        .form([
            ("name", "Novo"),
            ("email", "novo@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
        ])
        .await
        .assert_forbidden();

    app.put(format!("/users/{}", other.id))
        .acting_as(&user)
        .form([
            ("name", "Hackeado"),
            ("email", other.email.as_str()),
            ("is_admin", "true"),
        ])
        .await
        .assert_forbidden();

    app.delete(format!("/users/{}", other.id))
        .acting_as(&user)
        .await
        .assert_forbidden();

    app.assert_model_exists(&other).await;
    assert!(!User::find_or_fail(other.id).await?.is_admin);

    Ok(())
}

#[laravel::test]
async fn admins_can_list_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.get("/users")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("Users/Index")
        .has_count("users", 1)
        .equals("auth.can.manage_users", true);

    Ok(())
}

#[laravel::test]
async fn admins_can_create_another_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.post("/users")
        .acting_as(&admin)
        .form([
            ("name", "Ana"),
            ("email", "ana@example.com"),
            ("password", "password123"),
            ("password_confirmation", "password123"),
            ("is_admin", "true"),
        ])
        .await
        .assert_redirect_to("/users");

    app.assert_database_has("users", json!({ "email": "ana@example.com", "is_admin": true }))
        .await;

    Ok(())
}

#[laravel::test]
async fn admins_can_promote_and_demote_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.put(format!("/users/{}", user.id))
        .acting_as(&admin)
        .form([
            ("name", user.name.as_str()),
            ("email", user.email.as_str()),
            ("is_admin", "true"),
        ])
        .await
        .assert_redirect_to("/users");

    assert!(User::find_or_fail(user.id).await?.is_admin);

    app.put(format!("/users/{}", user.id))
        .acting_as(&admin)
        .form([("name", user.name.as_str()), ("email", user.email.as_str())])
        .await
        .assert_redirect_to("/users");

    assert!(!User::find_or_fail(user.id).await?.is_admin);

    Ok(())
}

#[laravel::test]
async fn admins_cannot_demote_or_delete_themselves(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;

    app.put(format!("/users/{}", admin.id))
        .acting_as(&admin)
        .form([("name", "Eu mesmo"), ("email", admin.email.as_str())])
        .await
        .assert_redirect_to("/users");

    let me = User::find_or_fail(admin.id).await?;
    assert_eq!(me.name, "Eu mesmo");
    assert!(me.is_admin);

    app.delete(format!("/users/{}", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.assert_model_exists(&admin).await;

    Ok(())
}

#[laravel::test]
async fn admins_can_delete_other_users(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let user = User::factory().create().await?;

    app.delete(format!("/users/{}", user.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/users");

    app.assert_model_missing(&user).await;

    Ok(())
}

#[laravel::test]
async fn the_menu_hides_user_management_from_regular_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.can.manage_users", false);

    Ok(())
}

#[laravel::test]
async fn the_admin_command_grants_and_revokes_access(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.command(&format!("users:admin {}", user.email))
        .await
        .assert_successful();
    assert!(User::find_or_fail(user.id).await?.is_admin);

    app.command(&format!("users:admin {} --revoke", user.email))
        .await
        .assert_successful();
    assert!(!User::find_or_fail(user.id).await?.is_admin);

    app.command("users:admin ninguem@example.com").await.assert_failed();

    Ok(())
}
