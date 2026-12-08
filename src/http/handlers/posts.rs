use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::ValidatesRequest;
use serde::Serialize;
use serde_json::json;

use crate::models::{Like, Post, PostPolicy, User};

#[laravel::input(fills = Post)]
pub struct PostForm {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required, max_length(10000))]
    pub body: String,
}

impl ValidatesRequest for PostForm {
    async fn authorize(request: &Request) -> laravel::Result<bool> {
        if request.route("post").is_none() {
            return request.authenticated().await;
        }

        let post: Post = request.model("post").await?;

        request.can(PostPolicy::update, &post).await
    }
}

#[laravel::auth::page(home)]
pub async fn index(auth: Auth<User>) -> laravel::Result<Page> {
    let viewer = auth.id().await?;

    let posts = Post::query()
        .with(Post::user)
        .with_count(Post::likes)
        .with_exists(Post::liked_by(viewer))
        .order_by(Post::created_at.desc())
        .order_by(Post::id.desc())
        .paginate(10)
        .await?;

    let posts = posts.map(|post| PostSummary::new(&post, &post.user));

    Ok(inertia::render("Posts/Index", props! { posts }))
}

pub async fn create() -> Page {
    inertia::render("Posts/Create", props! {})
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<PostForm>,
) -> laravel::Result<Redirect> {
    let post = create!(Post { user: &user, ..form }).await?;

    inertia::flash("toast", "Post publicado.")?;

    Ok(redirect!(show, &post))
}

pub async fn show(auth: Auth<User>, mut post: Post) -> laravel::Result<Page> {
    let viewer = auth.id().await?;

    post.load(Post::user).await?;
    post.load_count(Post::likes).await?;
    post.load_exists(Post::liked_by(viewer)).await?;

    let can = json!({
        "update": auth.can(PostPolicy::update, &post).await?,
        "delete": auth.can(PostPolicy::delete, &post).await?,
    });

    let likers = recent_likers(&post).await?;
    let post = PostSummary::new(&post, &post.user);

    Ok(inertia::render("Posts/Show", props! { post, can, likers }))
}

pub async fn edit(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Page> {
    user.authorize(PostPolicy::update, &post).await?;

    Ok(inertia::render("Posts/Edit", props! { post }))
}

pub async fn update(mut post: Post, Valid(form): Valid<PostForm>) -> laravel::Result<Redirect> {
    update!(post { ..form }).await?;

    inertia::flash("toast", "Post atualizado.")?;

    Ok(redirect!(show, &post))
}

pub async fn destroy(Authenticated(user): Authenticated<User>, post: Post) -> laravel::Result<Redirect> {
    user.authorize(PostPolicy::delete, &post).await?;

    let id = post.id;

    post.delete()
        .await
        .with_context(|| format!("o post `{id}` não pôde ser apagado"))?;

    inertia::flash("toast", "Post apagado.")?;

    Ok(redirect!(index))
}

/// Popular posts may have thousands of likes, so the page lists the most recent ones and shows the rest as a count...
async fn recent_likers(post: &Post) -> laravel::Result<Vec<Author>> {
    let likes = Like::query()
        .filter(Like::post_id.eq(post.id))
        .with(Like::user)
        .order_by(Like::created_at.desc())
        .order_by(Like::id.desc())
        .limit(LIKERS_SHOWN)
        .get()
        .await?;

    Ok(likes.iter().map(|like| Author::from(&*like.user)).collect())
}

const LIKERS_SHOWN: u64 = 50;

/// The shape posts take on public pages, with the author's name but never their email...
#[derive(Serialize)]
pub struct PostSummary {
    pub id: u64,
    pub user_id: u64,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub user: Author,
    pub likes_count: u64,
    pub likes_exists: bool,
}

#[derive(Serialize)]
pub struct Author {
    pub id: u64,
    pub name: String,
}

impl PostSummary {
    pub fn new(post: &Post, author: &User) -> Self {
        Self {
            id: post.id,
            user_id: post.user_id,
            title: post.title.clone(),
            body: post.body.clone(),
            created_at: post.created_at,
            updated_at: post.updated_at,
            user: Author::from(author),
            likes_count: post.likes.count(),
            likes_exists: post.likes.exists(),
        }
    }
}

impl From<&User> for Author {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
        }
    }
}
