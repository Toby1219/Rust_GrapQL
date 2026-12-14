pub mod author;
pub mod books;
pub mod loan;
pub mod member;

use async_graphql::{dataloader::DataLoader, EmptySubscription, MergedObject, Schema};
use sea_orm::DatabaseConnection;

#[derive(MergedObject, Default)]
pub struct Query(author::AuthorQuery, books::BooksQuery, member::MemeberQuery, loan::LoanQuery);

// Mutation
#[derive(MergedObject, Default)]
pub struct Mutation(author::AuthorMutation, books::BooksMutation, member::MemeberMutation, loan::LoanMutation);

pub type AppSchema = Schema<Query, Mutation, EmptySubscription>;

pub fn build_schema(db:DatabaseConnection) -> AppSchema {
    Schema::build(Query::default(), Mutation::default(), EmptySubscription)
        .data(db.clone())
        .data(DataLoader::new(author::AuthorLoader { db: db.clone() }, tokio::spawn))
        .data(DataLoader::new(books::BooksByAuthorLoader { db: db.clone() }, tokio::spawn))
        .data(DataLoader::new(books::BookLoader { db: db.clone() }, tokio::spawn))
        .data(DataLoader::new(member::MemeberLoader { db: db.clone() }, tokio::spawn))
        .data(DataLoader::new(loan::LoanByBooksLoader { db: db.clone() }, tokio::spawn))
        .data(DataLoader::new(loan::LoanByMemberLoader { db: db.clone() }, tokio::spawn))
        .finish()
}
