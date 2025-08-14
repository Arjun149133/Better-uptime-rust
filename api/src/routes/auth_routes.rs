use std::sync::{Arc, Mutex};

use poem::{
    handler,
    web::{Data, Json},
};
use store::store::Store;

use crate::{
    request_inputs::CreateUserInput,
    request_outputs::{CreateUserOutput, SignInUserOutput},
};

#[handler]
pub fn sign_up(
    Json(data): Json<CreateUserInput>,
    Data(s): Data<&Arc<Mutex<Store>>>,
) -> Json<CreateUserOutput> {
    let mut locked_s = s.lock().unwrap();

    let id = locked_s.sign_up(data.username, data.password).unwrap();

    Json(CreateUserOutput { id })
}

#[handler]
pub fn sign_in(
    Json(data): Json<CreateUserInput>,
    Data(s): Data<&Arc<Mutex<Store>>>,
) -> Json<SignInUserOutput> {
    let mut locked_s = s.lock().unwrap();

    let id = locked_s.sign_in(data.username, data.password).unwrap();

    // if id.len() == 0 {
    //     //return password not match
    // }

    Json(SignInUserOutput { jwt: id }) // return actual jwt
}
