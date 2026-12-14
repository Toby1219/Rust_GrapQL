use sea_orm::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "loans")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment=false)]
    pub id: Uuid,
    pub member_id: Uuid,
    pub book_id: Uuid,
    pub borrowed_at: DateTimeUtc,
    pub due_date: DateTimeUtc,
    pub returned: bool,
    pub returned_at: Option<DateTimeUtc>
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {
    #[sea_orm(
        belongs_to = "super::books::Entity",
        from = "Column::BookId",
        to = "super::books::Column::Id",
        on_delete = "Cascade",
    )]
    BookId,

    #[sea_orm(
        belongs_to = "super::member::Entity",
        from = "Column::MemberId",
        to = "super::member::Column::Id",
        on_delete = "Cascade",
    )]
    MemberId
}

impl Related<super::books::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::BookId.def()
    }
}

impl Related<super::member::Entity> for Entity {
    fn to() -> RelationDef {
        Relation::MemberId.def()
    }
}

impl ActiveModelBehavior for ActiveModel {}