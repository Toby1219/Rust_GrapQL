use sea_orm::prelude::*;

#[derive(Clone, Eq, PartialEq, Debug, DeriveEntityModel)]
#[sea_orm(table_name = "books")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    #[sea_orm(indexed)]
    pub author_id: Uuid,
    pub bookname: String,
    pub title: String,
    pub created_at: DateTimeUtc
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::author::Entity",
        from = "Column::AuthorId",
        to = "super::author::Column::Id",
        on_delete = "Cascade"
    )]
    AuthorId
}

impl Related<super::author::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::AuthorId.def()
    }
}

impl Related<super::loan::Entity> for Entity {
    fn to() -> RelationDef {
        super::loan::Relation::BookId.def().rev()
    }
}

impl ActiveModelBehavior for ActiveModel {}
