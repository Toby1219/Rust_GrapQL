mod seed_data;
mod routes;
mod graphql;

use std;
use actix_web::{App, HttpResponse, HttpServer, Responder, get, middleware::Logger, web};
use async_graphql_actix_web::{GraphQLRequest, GraphQLResponse};
use sea_orm::{DatabaseConnection, Database};

use seed_data::seed;


#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
    pub schema: graphql::AppSchema
}

pub async fn connect_db(url:&str) -> DatabaseConnection {
    Database::connect(url).await.expect("DB connection failed")
}


pub async fn graphql_handler(schema: web::Data<AppState>, req: GraphQLRequest) -> GraphQLResponse {
    schema.schema.execute(req.into_inner()).await.into()
}


#[get("/")]
async fn hello() -> impl Responder {
    HttpResponse::Ok().body("Hello World")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenvy::dotenv().ok();
    unsafe {
        std::env::set_var("RUST_LOG", "debug");
        std::env::set_var("RUST_BACKTRACE", "1");
    }
    env_logger::init();

    let db_url = std::env::var("DATABASE_URL").expect("Invalid db url");
    let db_conn = connect_db(&db_url).await;
    let schema = graphql::build_schema(db_conn.clone());
    let state = web::Data::new(AppState{ db: db_conn.clone(), schema });
    
    if std::env::args().any(|a| a == "--seed"){
        seed(&state.db).await.expect("Cannot seed data to db");
        return Ok(());
    }

    HttpServer::new(move || {
        App::new()
            .wrap(Logger::default())
            .app_data(state.clone())
            .route("/graphql", web::post().to(graphql_handler))
            .service(hello)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}

