use anyhow::Result;
use mongodb::{bson::doc, Collection, Database};
use std::sync::Arc;

use crate::database::entities::concierge::ConciergeDocument;

pub struct ConciergeRepository {
    collection: Collection<ConciergeDocument>,
}

impl ConciergeRepository {
    pub fn new(db: Arc<Database>, collection_name: &str) -> Self {
        Self {
            collection: db.collection(collection_name),
        }
    }

    pub async fn find_by_id(&self, id: &str) -> Result<Option<ConciergeDocument>> {
        let doc = self.collection.find_one(doc! { "_id": id }).await?;
        Ok(doc)
    }

    pub async fn find_by_email(&self, email: &str) -> Result<Option<ConciergeDocument>> {
        let doc = self.collection.find_one(doc! { "email": email }).await?;
        Ok(doc)
    }
}
