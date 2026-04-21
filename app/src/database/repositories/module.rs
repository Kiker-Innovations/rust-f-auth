use anyhow::Result;
use mongodb::{bson::doc, Collection, Database};
use std::sync::Arc;
use futures::TryStreamExt;

use crate::database::entities::module::ModuleDocument;

pub struct ModuleRepository {
    collection: Collection<ModuleDocument>,
}

impl ModuleRepository {
    pub fn new(db: Arc<Database>, collection_name: &str) -> Self {
        Self {
            collection: db.collection(collection_name),
        }
    }

    pub async fn find_many_by_ids(&self, ids: &[String]) -> Result<Vec<ModuleDocument>> {
        if ids.is_empty() {
            return Ok(vec![]);
        }
        let cursor = self
            .collection
            .find(doc! { "_id": { "$in": ids } })
            .await?;
        let docs: Vec<ModuleDocument> = cursor.try_collect().await?;
        Ok(docs)
    }
}
