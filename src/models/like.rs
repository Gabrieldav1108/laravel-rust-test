use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Post, User};

#[model]
pub struct Like {
    pub id: u64,
    pub user_id: u64,
    pub post_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub post: BelongsTo<Post>,
}
