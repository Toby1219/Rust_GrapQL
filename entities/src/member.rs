use sea_orm::prelude::*;

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel)]
#[sea_orm(table_name = "member")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment=false)]
    pub id: Uuid,
    pub username: String,
    #[sea_orm(unique, indexed)]
    pub email: String,
    pub created_at: DateTimeUtc
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl Related<super::loan::Entity> for Entity {
    fn to() -> RelationDef {
        super::loan::Relation::MemberId.def().rev()
    }
}


impl ActiveModelBehavior for ActiveModel {}