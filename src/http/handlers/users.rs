use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Rule, Rules, ValidatesRequest, invalid};
use serde_json::json;

use crate::http::handlers::posts::PostSummary;
use crate::models::{Post, User, UserPolicy, email_taken};

#[laravel::input]
pub struct UserForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(password, confirmed)]
    pub password: Option<Password>,
    #[serde(default)]
    pub is_admin: bool,
}

impl ValidatesRequest for UserForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if request.route("user").is_none() {
            return request.can(UserPolicy::create, ()).await;
        }

        let user: User = request.model("user").await?;

        request.can(UserPolicy::update, &user).await
    }

    async fn rules(&self, request: &Request, rules: Rules) -> laravel::Result<Rules> {
        if request.route("user").is_some() {
            let id: u64 = request.route_as("user")?;

            return Ok(rules.field("email", [Rule::unique(User::email).ignore(id)]));
        }

        Ok(rules
            .field("email", [Rule::unique(User::email)])
            .field("password", [Rule::required()]))
    }
}

pub async fn index() -> laravel::Result<Page> {
    let users = User::query().latest(User::created_at).get().await?;

    Ok(inertia::render("Users/Index", props! { users }))
}

pub async fn store(Valid(form): Valid<UserForm>) -> laravel::Result<Redirect> {
    let Some(password) = &form.password else {
        invalid!(password => "A senha é obrigatória.");
    };

    create!(User {
        name: &form.name,
        email: &form.email,
        password: password,
        is_admin: form.is_admin,
    })
    .await
    .map_err(email_taken)?;

    inertia::flash("toast", "Usuário criado com sucesso.")?;

    Ok(redirect!(index))
}

pub async fn update(
    Authenticated(admin): Authenticated<User>,
    mut user: User,
    Valid(form): Valid<UserForm>,
) -> laravel::Result<Redirect> {
    let is_admin = if user.id == admin.id {
        user.is_admin
    } else {
        form.is_admin
    };

    update!(user {
        name: &form.name,
        email: &form.email,
        is_admin: is_admin,
    })
    .await
    .map_err(email_taken)?;

    if let Some(password) = &form.password {
        update!(user { password: password }).await?;
    }

    inertia::flash("toast", "Usuário atualizado.")?;

    Ok(redirect!(index))
}

pub async fn destroy(Authenticated(admin): Authenticated<User>, user: User) -> laravel::Result<Redirect> {
    admin.authorize(UserPolicy::delete, &user).await?;

    let id = user.id;

    user.delete()
        .await
        .with_context(|| format!("o usuário `{id}` não pôde ser apagado"))?;

    inertia::flash("toast", "Usuário removido.")?;

    Ok(redirect!(index))
}

pub async fn show(auth: Auth<User>, mut user: User) -> laravel::Result<Page> {
    let viewer = auth.id().await?;

    user.load(User::posts.query(|posts| posts.order_by(Post::created_at.desc()).order_by(Post::id.desc())))
        .await?;
    user.posts.load_count(Post::likes).await?;
    user.posts.load_exists(Post::liked_by(viewer)).await?;

    let profile = json!({
        "id": user.id,
        "name": user.name,
        "created_at": user.created_at,
        "posts": user.posts.iter().map(|post| PostSummary::new(post, &user)).collect::<Vec<_>>(),
    });

    Ok(inertia::render("Users/Show", props! { "user" => profile }))
}
