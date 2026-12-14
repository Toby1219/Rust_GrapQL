use chrono::{Utc, Duration};
use std::{collections::HashMap, sync::Arc};
use async_graphql::{Object, ComplexObject, SimpleObject, Context, Result, dataloader::{Loader, DataLoader}};
use sea_orm::{ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter, Set, prelude::{DateTimeUtc, Uuid}};

use entities::loan;
use crate::graphql::{books, member};

#[derive(SimpleObject, Clone)]
#[graphql(name = "loan", complex)]
pub struct LoanGphl {
    pub id: Uuid,
    pub member_id: Uuid,
    pub book_id: Uuid,
    pub borrowed_at: DateTimeUtc,
    pub due_date: DateTimeUtc,
    pub returned: bool,
    pub returned_at: Option<DateTimeUtc>
}

impl From::<loan::Model> for LoanGphl {
    fn from(value: loan::Model) -> Self {
        Self {
            id: value.id,
            member_id: value.member_id,
            book_id: value.book_id,
            borrowed_at: value.borrowed_at,
            due_date: value.due_date,
            returned: value.returned,
            returned_at: value.returned_at
        }
    }
}

#[ComplexObject]
impl LoanGphl {
    async fn member_loan(&self, ctx: &Context<'_>) -> Result<Option<member::MemberGphl>> {
        let loader = ctx.data::<DataLoader<member::MemeberLoader>>()?;
        loader.load_one(self.member_id).await.map_err(Into::into)
    }

    async fn book_loan(&self, ctx: &Context<'_>) -> Result<Option<books::BookGhpl>> {
        let loader = ctx.data::<DataLoader<books::BookLoader>>()?;
        loader.load_one(self.book_id).await.map_err(Into::into)
    }
}


#[derive(Default)]
pub struct LoanQuery;

#[Object]
impl LoanQuery {
    async fn loan(&self, ctx: &Context<'_>, member_id: Uuid) -> Result<Vec<LoanGphl>> {
        let db = ctx.data::<DatabaseConnection>()?;
        let rows = loan::Entity::find()
            .filter(loan::Column::MemberId.eq(member_id))
            .all(db)
            .await?;
        Ok(rows.into_iter().map(LoanGphl::from).collect())
    }
}

#[derive(Default)]
pub struct LoanMutation;

#[Object]
impl LoanMutation {
    async fn borrow_book(&self, ctx: &Context<'_>, member_id: Uuid, book_id: Uuid) -> Result<LoanGphl> {
        let db = ctx.data::<DatabaseConnection>()?;
        match loan::Entity::find().filter(
            Condition::any() // OR
                .add(Condition::all() // AND
                    // Check books and member are in loan already borrwed by the requested member
                    .add(loan::Column::BookId.eq(book_id))
                    .add(loan::Column::MemberId.eq(member_id))
                )
                .add(Condition::all() // AND
                    // Check book in in loan already borrwed by others
                    .add(loan::Column::BookId.eq(book_id))
                )
            )
            .one(db)
            .await?
            {
                Some(t) => {
                    if !t.returned{
                        return Err(async_graphql::Error::new("Book already borrowed"));
                    }else {
                        let new_loan = loan::ActiveModel {
                            id: Set(Uuid::new_v4()),
                            member_id: Set(member_id),
                            book_id: Set(book_id),
                            borrowed_at: Set(Utc::now()),
                            due_date: Set(Utc::now() + Duration::days(14)),
                            returned: Set(false),
                            returned_at: Set(None),
                        }.insert(db).await?;
                        return Ok(LoanGphl::from(new_loan));  
                    }
                },
                None => {
                    let new_loan = loan::ActiveModel {
                        id: Set(Uuid::new_v4()),
                        member_id: Set(member_id),
                        book_id: Set(book_id),
                        borrowed_at: Set(Utc::now()),
                        due_date: Set(Utc::now() + Duration::days(14)),
                        returned: Set(false),
                        returned_at: Set(None),
                    }.insert(db).await?;
                    Ok(LoanGphl::from(new_loan))
                }
            }
    }
}


pub struct LoanByMemberLoader {
    pub db: DatabaseConnection
}

impl Loader<Uuid> for LoanByMemberLoader {
    type Value = Vec<LoanGphl>;
    type Error = Arc<sea_orm::DbErr>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        let model_rows = loan::Entity::find()
            .filter(loan::Column::MemberId.is_in(keys.to_vec()))
            .all(&self.db)
            .await
            .map_err(Arc::new)?;
        let mut mapped_data: HashMap<Uuid, Vec<LoanGphl>> = HashMap::new();
        for m in model_rows{
            mapped_data.entry(m.member_id)
                .or_default()
                .push(LoanGphl::from(m));
        }
        Ok(mapped_data)
    }
}

pub struct LoanByBooksLoader {
    pub db: DatabaseConnection
}

impl Loader<Uuid> for LoanByBooksLoader {
    type Value = Vec<LoanGphl>;
    type Error = Arc<sea_orm::DbErr>;

    async fn load(&self, keys: &[Uuid]) -> Result<HashMap<Uuid, Self::Value>, Self::Error> {
        let model_rows = loan::Entity::find()
            .filter(loan::Column::BookId.is_in(keys.to_vec()))
            .all(&self.db)
            .await
            .map_err(Arc::new)?;
        let mut mapped_data: HashMap<Uuid, Vec<LoanGphl>> = HashMap::new();
        for m in model_rows{
            mapped_data.entry(m.book_id)
                .or_default()
                .push(LoanGphl::from(m));
        }
        Ok(mapped_data)
    }
}