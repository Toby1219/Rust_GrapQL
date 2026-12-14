use sea_orm::prelude::*;

#[derive(Clone, Eq, PartialEq, Debug, DeriveEntityModel)]
#[sea_orm(table_name = "author")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    pub username: String,
    pub created_at: DateTimeUtc,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl Related<super::books::Entity> for Entity {
    fn to() -> RelationDef {
        super::books::Relation::AuthorId.def().rev()
    }
}

impl ActiveModelBehavior for ActiveModel {}
