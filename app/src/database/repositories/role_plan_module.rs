use anyhow::Result;
use mongodb::{bson::doc, Collection, Database};
use std::sync::Arc;
use futures::TryStreamExt;

use crate::database::entities::role_plan_module::RolePlanModuleDocument;

pub struct RolePlanModuleRepository {
    collection: Collection<RolePlanModuleDocument>,
}

impl RolePlanModuleRepository {
    pub fn new(db: Arc<Database>, collection_name: &str) -> Self {
        Self {
            collection: db.collection(collection_name),
        }
    }

    pub async fn find_many_by_role_id_and_plan_id(
        &self,
        role_id: &str,
        plan_id: &str,
    ) -> Result<Vec<RolePlanModuleDocument>> {
        let cursor = self
            .collection
            .find(doc! { "roleId": role_id, "planId": plan_id })
            .await?;
        let docs: Vec<RolePlanModuleDocument> = cursor.try_collect().await?;
        Ok(docs)
    }
}
