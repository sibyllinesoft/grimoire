
use actix_web::{web, App, HttpResponse, HttpServer, Result, middleware::Logger};
use serde::{Deserialize, Serialize};
use sqlx::{Pool, Postgres};
use uuid::Uuid;

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

pub async fn create_user(
    pool: web::Data<Pool<Postgres>>,
    req: web::Json<CreateUserRequest>,
) -> Result<HttpResponse> {
    let user_id = Uuid::new_v4();
    
    let result = sqlx::query!(
        r#"INSERT INTO users (id, name, email, created_at) VALUES ($1, $2, $3, $4)"#,
        user_id, req.name, req.email, chrono::Utc::now()
    ).execute(pool.get_ref()).await;
    
    match result {
        Ok(_) => {
            let user = User {
                id: user_id,
                name: req.name.clone(),
                email: req.email.clone(),
                created_at: chrono::Utc::now(),
            };
            Ok(HttpResponse::Created().json(user))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json("Failed to create user"))
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init();
    
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");
    
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(Logger::default())
            .route("/users", web::post().to(create_user))
            .route("/health", web::get().to(|| async { HttpResponse::Ok().json("healthy") }))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
