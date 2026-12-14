use std::{collections::HashMap, sync::Arc};
use async_graphql::{ComplexObject, Context, Object, Result, SimpleObject, dataloader::{DataLoader, Loader}};
use chrono::Utc;
use sea_orm::{ActiveModelTrait, ActiveValue::Set, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, prelude::{DateTimeUtc, Uuid}};

use entities::{books};
use crate::graphql::author::{AuthorGphl, AuthorLoader};


#[derive(SimpleObject, Clone)]
#[graphql(name = "books", complex)]
pub struct BookGhpl {
    pub id: Uuid,
    pub author_id: Uuid,
    pub bookname: String,
    pub title: String,
    pub created_at: DateTimeUtc
}

impl From::<books::Model> for BookGhpl {
    fn from(value: books::Model) -> Self {
        Self {
            id: value.id,
            author_id: value.author_id,
            bookname: value.bookname,
            title: value.title,
            created_at: value.created_at
        }
    }
}


#[ComplexObject]
impl BookGhpl {
    async fn book_author(&self, ctx: &Context<'_>) -> Result<Option<AuthorGphl>> {
        let loader = ctx.data::<DataLoader<AuthorLoader>>()?;
        loader.load_one(self.author_id).await.map_err(Into::into)
    }
}

#[derive(Default)]
pub struct BooksQuery;

#[Object]
impl BooksQuery {
    async fn book(&self, ctx: &Context<'_>, book_id: Uuid) -> Result<Option<BookGhpl>> {
        let db = ctx.data::<DatabaseConnection>()?;
        let model = books::Entity::find()
            .filter(books::Column::Id.eq(book_id))
            .one(db)
            .await?
            .map(BookGhpl::from);
        Ok(model)
    }

    async fn books(&self, ctx: &Context<'_>, author_id: Uuid) -> Result<Vec<BookGhpl>> {
        let db = ctx.data::<DatabaseConnection>()?;
        let rows = books::Entity::find()
            .filter(books::Column::AuthorId.eq(author_id))
            .all(db)
            .await?
            .into_iter()
            .map(BookGhpl::from)
            .collect();
        Ok(rows)
    }
}


#[derive(Default)]
pub struct BooksMutation;

#[Object]
impl BooksMutation {
    async fn create_book(&self, ctx: &Context<'_>, author_id:Uuid, name:String) -> Result<BookGhpl> {
        let db = ctx.data::<DatabaseConnection>()?;
        let book_name = name.clone().replace(" ", "-");

        let new_book = books::ActiveModel {
            id: Set(Uuid::new_v4()),
            author_id: Set(author_id),
            bookname: Set(book_name),
            title: Set(name),
            created_at: Set(Utc::now()),
            ..Default::default()
        }
        .insert(db).await?;
        Ok(BookGhpl::from(new_book))
    }
}


pub struct BooksByAuthorLoader {
    pub db: DatabaseConnection
}

impl Loader<Uuid> for BooksByAuthorLoader {
    type Value = Vec<BookGhpl>;
    type Error = Arc<sea_orm::DbErr>;

    async fn load(&self, keys: &[Uuid]) ->Result<HashMap<Uuid, Self::Value>, Self::Error> {
        let rows = books::Entity::find()
            .filter(books::Column::AuthorId.is_in(keys.to_vec()))
            .all(&self.db)
            .await
            .map_err(Arc::new)?;

        let mut map_data: HashMap<Uuid, Vec<BookGhpl>> = HashMap::new();
        for m in rows {
            map_data.entry(m.author_id)
                .or_default()
                .push(BookGhpl::from(m));
        }
        Ok(map_data)
    }
}

pub struct BookLoader {
    pub db: DatabaseConnection
}

impl Loader<Uuid> for BookLoader {
    type Value = BookGhpl;
    type Error = Arc<sea_orm::DbErr>;

    async fn load(&self, keys: &[Uuid]) ->Result<HashMap<Uuid, Self::Value>, Self::Error> {
        let rows = books::Entity::find()
            .filter(books::Column::Id.is_in(keys.to_vec()))
            .all(&self.db)
            .await
            .map_err(Arc::new)?;
        Ok(rows.into_iter().map(|m| (m.id, BookGhpl::from(m))).collect())
    }
}


