use anyhow::Result;
use mongodb::{bson::doc, options::FindOptions, Collection, Database};
use std::sync::Arc;
use futures::TryStreamExt;

use crate::database::entities::season::SeasonDocument;

pub struct SeasonRepository {
    collection: Collection<SeasonDocument>,
}

impl SeasonRepository {
    pub fn new(db: Arc<Database>, collection_name: &str) -> Self {
        Self {
            collection: db.collection(collection_name),
        }
    }

    pub async fn find_many_by_building_id(&self, building_id: &str) -> Result<Vec<SeasonDocument>> {
        let options = FindOptions::builder()
            .sort(doc! { "_id": -1 })
            .build();
        let cursor = self
            .collection
            .find(doc! { "buildingId": building_id })
            .with_options(options)
            .await?;
        let docs: Vec<SeasonDocument> = cursor.try_collect().await?;
        Ok(docs)
    }
}
