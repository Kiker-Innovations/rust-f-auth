use anyhow::Result;
use mongodb::{bson::doc, Collection, Database};
use std::sync::Arc;

use crate::database::entities::admin::AdminDocument;

pub struct AdminRepository {
    collection: Collection<AdminDocument>,
}

impl AdminRepository {
    pub fn new(db: Arc<Database>, collection_name: &str) -> Self {
        Self {
            collection: db.collection(collection_name),
        }
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<AdminDocument>> {
        let doc = self.collection.find_one(doc! { "_id": id }).await?;
        Ok(doc)
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<AdminDocument>> {
        let doc = self.collection.find_one(doc! { "email": email }).await?;
        Ok(doc)
    }
}
