use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct CreateUserInput {
    pub username: String,
    pub password: String,
}
#[derive(Deserialize, Serialize)]
pub struct CreateWebsiteInput {
    pub url: String,
    pub name: String,
    pub user_id: String,
}

#[derive(Deserialize, Serialize)]
pub struct GetWebsiteInput {
    pub id: String,
}
