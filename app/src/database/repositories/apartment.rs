use anyhow::Result;
use mongodb::{bson::doc, Collection, Database};
use std::sync::Arc;

use crate::database::entities::apartment::ApartmentDocument;

pub struct ApartmentRepository {
    collection: Collection<ApartmentDocument>,
}

impl ApartmentRepository {
    pub fn new(db: Arc<Database>, collection_name: &str) -> Self {
        Self {
            collection: db.collection(collection_name),
        }
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<ApartmentDocument>> {
        let doc = self.collection.find_one(doc! { "_id": id }).await?;
        Ok(doc)
    }
}
