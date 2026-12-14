use chrono::Utc;
use std::{sync::Arc, collections::HashMap};
use async_graphql::{SimpleObject, Object, Context, Result, ComplexObject, dataloader::{Loader, DataLoader}};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set, prelude::{DatabaseConnection, DateTimeUtc, Uuid}};

use entities::member;
use crate::graphql::{loan::{LoanGphl, LoanByMemberLoader}};

#[derive(SimpleObject, Clone)]
#[graphql(name = "member", complex)]
pub struct MemberGphl {
    pub id: Uuid,
    pub username: String,
    pub email: String,
    pub created_at: DateTimeUtc
}

impl From::<member::Model> for MemberGphl {
    fn from(value: member::Model) -> Self {
        Self { id: value.id, username: value.username, email: value.email, created_at: value.created_at }
    }
}

#[ComplexObject]
impl MemberGphl {
    async fn loans(&self, ctx: &Context<'_>) -> Result<Option<Vec<LoanGphl>>> {
        let loader = ctx.data::<DataLoader<LoanByMemberLoader>>()?;
        loader.load_one(self.id).await.map_err(Into::into)
    }
}

#[derive(Default)]
pub struct MemeberQuery {}

#[Object]
impl MemeberQuery {
    async fn members(&self, ctx: &Context<'_>) -> Result<Vec<MemberGphl>> {
        let db = ctx.data::<DatabaseConnection>()?;
        let rows = member::Entity::find()
            .all(db)
            .await?
            .into_iter()
            .map(MemberGphl::from)
            .collect();
        Ok(rows)
    }

    async fn member(&self, ctx: &Context<'_>, member_id: Uuid) -> Result<Option<MemberGphl>> {
        let db = ctx.data::<DatabaseConnection>()?;
        let model = member::Entity::find_by_id(member_id)
            .one(db)
            .await?
            .map(MemberGphl::from);
        Ok(model)
    }
}


#[derive(Default)]
pub struct MemeberMutation {}

#[Object]
impl MemeberMutation {
    async fn create_member(&self, ctx: &Context<'_>, name: String, email: String) -> Result<MemberGphl> {
        let db = ctx.data::<DatabaseConnection>()?;
        let model = member::ActiveModel {
            id: Set(Uuid::new_v4()),
            username: Set(name),
            email: Set(email),
            created_at: Set(Utc::now()),
            ..Default::default()
        }.insert(db).await?;
        Ok(MemberGphl::from(model))
    }
}

pub struct MemeberLoader {
    pub db: DatabaseConnection
}

impl Loader<Uuid> for MemeberLoader {
    type Value = MemberGphl;
    type Error = Arc<sea_orm::DbErr>;
    
    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        let rows = member::Entity::find()
            .filter(member::Column::Id.is_in(keys.to_vec()))
            .all(&self.db)
            .await
            .map_err(Arc::new)?;
        Ok(rows.into_iter().map(|m| (m.id, MemberGphl::from(m))).collect())
    }
}
