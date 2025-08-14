use std::sync::{Arc, Mutex};

use poem::{EndpointExt, Route, Server, get, listener::TcpListener, post};
use store::store::Store;

use crate::routes::{
    auth_routes::{sign_in, sign_up},
    website_routes::{create_website, get_website},
};

pub mod request_inputs;
pub mod request_outputs;
pub mod routes;

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    let s = Arc::new(Mutex::new(Store::new().unwrap()));
    let app = Route::new()
        .at("/auth/signup", post(sign_up))
        .at("/auth/signin", post(sign_in))
        .at("/website", post(create_website))
        .at("/website/:website_id", get(get_website))
        .data(s);
    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .run(app)
        .await
}
