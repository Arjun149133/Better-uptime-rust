use diesel::prelude::*;
use uuid::Uuid;

use crate::store::Store;

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = crate::schema::website)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Website {
    pub id: String,
    pub url: String,
    pub user_id: String,
}

impl Store {
    pub fn create_website(
        &mut self,
        url: String,
        user_id: String,
    ) -> Result<String, diesel::result::Error> {
        let id = Uuid::new_v4();

        let new_website = Website {
            id: id.to_string(),
            url,
            user_id,
        };

        diesel::insert_into(crate::schema::website::table)
            .values(&new_website)
            .returning(Website::as_returning())
            .get_result(&mut self.conn)?;

        Ok(id.to_string())
    }

    pub fn get_website(&mut self, input_id: String) -> Result<Website, diesel::result::Error> {
        use crate::schema::website::dsl::*;

        let website_res = website
            .filter(id.eq(input_id))
            .select(Website::as_select())
            .first(&mut self.conn)?;

        Ok(website_res)
    }
}
