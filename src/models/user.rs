use laravel::auth::{Access, Authenticatable, RememberToken, policy};
use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;

use crate::models::Post;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    pub is_admin: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub posts: HasMany<Post>,
}

/// Two requests can both pass the `unique` rule and race to insert the same email; the loser gets a form error instead of a 500...
pub fn email_taken(error: laravel::Error) -> laravel::Error {
    if !db::is_unique_violation(&error) {
        return error;
    }

    let mut invalid = InvalidInput::new();
    invalid.add("email", "Este e-mail já está em uso.");

    invalid.into()
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_admin
    }

    pub fn create(user: &User) -> bool {
        user.is_admin
    }

    pub fn update(user: &User, _target: &User) -> bool {
        user.is_admin
    }

    pub fn delete(user: &User, target: &User) -> Access {
        if !user.is_admin {
            return Access::deny("Apenas administradores podem apagar usuários.");
        }

        if user.id == target.id {
            return Access::deny("Você não pode apagar a sua própria conta.");
        }

        Access::allow()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.is_admin(true))
    }
}
