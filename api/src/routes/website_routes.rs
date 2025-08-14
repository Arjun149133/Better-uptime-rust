use std::sync::{Arc, Mutex};

use poem::{
    handler,
    web::{Data, Json, Path},
};
use store::store::Store;

use crate::{
    request_inputs::CreateWebsiteInput,
    request_outputs::{CreateWebsiteOutput, GetWebsiteOutput},
};

#[handler]
pub fn create_website(
    Json(data): Json<CreateWebsiteInput>,
    Data(s): Data<&Arc<Mutex<Store>>>,
) -> Json<CreateWebsiteOutput> {
    let mut locked_s = s.lock().unwrap();

    let id = locked_s.create_website(data.url, data.user_id).unwrap();

    Json(CreateWebsiteOutput { id })
}

#[handler]
pub fn get_website(
    Path(id): Path<String>,
    Data(s): Data<&Arc<Mutex<Store>>>,
) -> Json<GetWebsiteOutput> {
    let mut locked_s = s.lock().unwrap();

    let website = locked_s.get_website(id).unwrap();

    Json(GetWebsiteOutput {
        id: website.id,
        url: website.url,
    }) // return actual jwt
}
