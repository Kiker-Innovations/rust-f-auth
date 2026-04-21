use anyhow::Result;
use mongodb::{bson::doc, Collection, Database};
use std::sync::Arc;
use futures::TryStreamExt;

use crate::database::entities::building_page::BuildingPageDocument;

pub struct BuildingPageRepository {
    collection: Collection<BuildingPageDocument>,
}

impl BuildingPageRepository {
    pub fn new(db: Arc<Database>, collection_name: &str) -> Self {
        Self {
            collection: db.collection(collection_name),
        }
    }

    pub async fn find_many_by_building_id(
        &self,
        building_id: &str,
    ) -> Result<Vec<BuildingPageDocument>> {
        let cursor = self
            .collection
            .find(doc! { "buildingId": building_id })
            .await?;
        let docs: Vec<BuildingPageDocument> = cursor.try_collect().await?;
        Ok(docs)
    }
}
