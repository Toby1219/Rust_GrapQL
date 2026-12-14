use std::{collections::HashMap, sync::Arc};
use async_graphql::{SimpleObject, Object, Context, 
    Result, dataloader::{Loader, DataLoader}, ComplexObject};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, ModelTrait, QueryFilter, Set, prelude::{DateTimeUtc, Uuid}};

use entities::author;
use crate::graphql::books::{BookGhpl, BooksByAuthorLoader};

// this is how it would Looks when response arrived in json
#[derive(SimpleObject, Clone)]
#[graphql(name="author", complex)]
pub struct AuthorGphl {
    pub id: Uuid,
    pub username: String,
    pub created_at: DateTimeUtc,
}

impl From<author::Model> for AuthorGphl {
    fn from(value: author::Model) -> Self {
        Self {
            id: value.id,
            username: value.username,
            created_at: value.created_at
        }
    }
}

#[ComplexObject] // computed fields for AuthorGphl
impl AuthorGphl {
    async fn books(&self, ctx: &Context<'_>) -> Result<Vec<BookGhpl>> { // exposed as `books`
        let loader = ctx.data::<DataLoader<BooksByAuthorLoader>>()?;
        Ok(loader.load_one(self.id).await?.unwrap_or_default())
    }
}

// THis is for graphql query (get data) entites and it functions
#[derive(Default)]
pub struct AuthorQuery;

#[Object]
impl AuthorQuery {
    async fn author(&self, ctx: &Context<'_>, id: Uuid) -> Result<Option<AuthorGphl>> {
        let db = ctx.data::<DatabaseConnection>()?;
        let author_data = author::Entity::find()
            .filter(author::Column::Id.eq(id))
            .one(db)
            .await?
            .map(AuthorGphl::from);
        Ok(author_data)        
    }

    async fn authors(&self, ctx: &Context<'_>) -> Result<Vec<AuthorGphl>> {
        let db = ctx.data::<DatabaseConnection>()?;
        let rows = author::Entity::find()
            .all(db)
            .await?
            .into_iter()
            .map(AuthorGphl::from)
            .collect();
        Ok(rows)
    }
}

// Mutate/Change (post or delete data) entities
#[derive(Default)]
pub struct AuthorMutation;

#[Object]
impl AuthorMutation {
    async fn create_author(&self, ctx: &Context<'_>, username: String) -> Result<AuthorGphl> {
        let db = ctx.data::<DatabaseConnection>()?;
        let model = author::ActiveModel {
            id: Set(Uuid::new_v4()),
            username: Set(username),
            created_at: Set(Utc::now()),
            ..Default::default()
        }
        .insert(db)
        .await?;
        Ok(AuthorGphl::from(model))
    }

    async fn delete_author(&self, ctx: &Context<'_>, id:Uuid) -> Result<String> {
        let db = ctx.data::<DatabaseConnection>()?;
        let model = match author::Entity::find()
            .filter(author::Column::Id.eq(id))
            .one(db)
            .await?
            {
                Some(t) => t,
                None => return Ok(format!("No data where deleted"))
            };
        let username = model.username.clone();
        model.delete(db).await?;
        Ok(format!("Deleted user: {} account", username))
    }


}

pub struct AuthorLoader {
    pub db: DatabaseConnection
}

impl Loader<Uuid> for AuthorLoader {
    type Value = AuthorGphl;
    type Error = Arc<sea_orm::DbErr>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
       let rows = author::Entity::find()
        .filter(author::Column::Id.is_in(keys.to_vec()))
        .all(&self.db)
        .await
        .map_err(Arc::new)?;
        Ok(rows.into_iter().map(|m| (m.id, AuthorGphl::from(m))).collect())
    }
}


