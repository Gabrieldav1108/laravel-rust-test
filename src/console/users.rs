use laravel::console::{Console, command};
use laravel::model::update;

use crate::models::User;

/// Concede (ou, com --revoke, remove) o acesso de admin ao usuário com este e-mail.
#[command("users:admin")]
pub async fn admin(
    /// O e-mail do usuário.
    email: String,
    /// Remove o acesso de admin em vez de conceder.
    #[arg(long)]
    revoke: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let Some(mut user) = User::query()
        .filter(User::email.eq(email.to_lowercase()))
        .first()
        .await?
    else {
        console.error(format!("Nenhum usuário com o e-mail `{email}`."));

        return Ok(1);
    };

    update!(user { is_admin: !revoke }).await?;

    if revoke {
        console.info(format!("{} não é mais admin.", user.name));
    } else {
        console.info(format!("{} agora é admin.", user.name));
    }

    Ok(0)
}
