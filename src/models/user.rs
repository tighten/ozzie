use laravel::auth::{Authenticatable, UserProvider};
use laravel::container::singleton;
use laravel::db;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub github_id: String,
    pub github_username: String,
    pub avatar_url: Option<String>,
    #[serde(skip)]
    pub remember_token: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

// Ozzie's users sign in only through GitHub, so their table has no `password` column. The
// `Authenticatable` derive and `model::Users` both require one, so the trait and the session
// guard's provider are implemented by hand.
impl Authenticatable for User {
    type Id = i64;

    fn auth_id(&self) -> i64 {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        None
    }

    fn remember_token(&self) -> Option<&str> {
        self.remember_token.as_deref()
    }
}

pub struct Users;

impl UserProvider for Users {
    type User = User;

    async fn find(&self, id: &i64) -> laravel::Result<Option<User>> {
        User::find(*id).await
    }

    async fn find_for_login(&self, _login: &str) -> laravel::Result<Option<User>> {
        Ok(None)
    }

    async fn update_password(&self, _user: &User, _password: &PasswordHash) -> laravel::Result<()> {
        Err(laravel::Error::msg("users sign in through GitHub and have no password"))
    }

    async fn update_remember_token(&self, user: &User, token: &str) -> laravel::Result<()> {
        let id = user.id;
        db::query!("update users set remember_token = {token} where id = {id}")
            .update()
            .await?;
        Ok(())
    }
}

#[singleton]
async fn users() -> laravel::Result<Users> {
    Ok(Users)
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            github_id: fake.unique().number(1..=999_999_999).to_string(),
            github_username: fake.unique().user_name(),
        })
    }
}
