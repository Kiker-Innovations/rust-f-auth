use anyhow::Result;
use mongodb::{bson::doc, Collection, Database};
use std::sync::Arc;
use futures::TryStreamExt;

use crate::database::entities::page::PageDocument;

pub struct PageRepository {
    collection: Collection<PageDocument>,
}

impl PageRepository {
    pub fn new(db: Arc<Database>, collection_name: &str) -> Self {
        Self {
            collection: db.collection(collection_name),
        }
    }

    pub async fn find_many_by_ids(&self, ids: &[String]) -> Result<Vec<PageDocument>> {
        if ids.is_empty() {
            return Ok(vec![]);
        }
        let cursor = self
            .collection
            .find(doc! { "_id": { "$in": ids } })
            .await?;
        let docs: Vec<PageDocument> = cursor.try_collect().await?;
        Ok(docs)
    }
}
