use serde::{Deserialize, Serialize};

#[derive(Deserialize, Serialize)]
pub struct CreateUserOutput {
    pub id: String,
}

#[derive(Deserialize, Serialize)]
pub struct CreateWebsiteOutput {
    pub id: String,
}
#[derive(Deserialize, Serialize)]
pub struct SignInUserOutput {
    pub jwt: String,
}

#[derive(Deserialize, Serialize)]
pub struct GetWebsiteOutput {
    pub id: String,
    pub url: String,
}
