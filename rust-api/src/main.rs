use axum::{
    extract::{Path, State},
    http::StatusCode,
    routing::{delete, get, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use sqlx::{MySqlPool, FromRow};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
struct Barang {
    id: String,
    nama: String,
    harga: f64,
    stok: i32,
    kategori: String,
}

#[derive(Debug, Deserialize)]
struct BarangBaru {
    nama: String,
    harga: f64,
    stok: i32,
    kategori: String,
}

type Db = MySqlPool;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let db_url = std::env::var("DATABASE_URL").expect("DATABASE_URL tak set dalam .env");
    let pool = MySqlPool::connect(&db_url).await.expect("Gagal connect MySQL");

    // Auto-create table kalau takde lagi
    sqlx::query(
        "CREATE TABLE IF NOT EXISTS barang (
            id VARCHAR(36) PRIMARY KEY,
            nama VARCHAR(255) NOT NULL,
            harga DECIMAL(10,2) NOT NULL,
            stok INT NOT NULL DEFAULT 0,
            kategori VARCHAR(100) NOT NULL,
            created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
            updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
        )"
    ).execute(&pool).await.unwrap();

    let cors = CorsLayer::new().allow_origin(Any).allow_methods(Any).allow_headers(Any);

    let app = Router::new()
        .route("/api/barang", get(list_barang).post(tambah_barang))
        .route("/api/barang/:id", get(dapat_barang).put(kemaskini_barang).delete(padam_barang))
        .route("/health", get(|| async { "OK" }))
        .with_state(pool)
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    println!("Rust API + MySQL jalan di http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// GET /api/barang
async fn list_barang(State(pool): State<Db>) -> Result<Json<Vec<Barang>>, StatusCode> {
    let rows = sqlx::query_as::<_, Barang>("SELECT id, nama, harga, stok, kategori FROM barang ORDER BY created_at DESC")
        .fetch_all(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(rows))
}

// GET /api/barang/:id
async fn dapat_barang(Path(id): Path<String>, State(pool): State<Db>) -> Result<Json<Barang>, StatusCode> {
    let row = sqlx::query_as::<_, Barang>("SELECT id, nama, harga, stok, kategori FROM barang WHERE id = ?")
        .bind(&id).fetch_optional(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?
        .ok_or(StatusCode::NOT_FOUND)?;
    Ok(Json(row))
}

// POST /api/barang
async fn tambah_barang(State(pool): State<Db>, Json(p): Json<BarangBaru>) -> Result<(StatusCode, Json<Barang>), StatusCode> {
    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO barang (id, nama, harga, stok, kategori) VALUES (?, ?, ?, ?, ?)")
        .bind(&id).bind(&p.nama).bind(p.harga).bind(p.stok).bind(&p.kategori)
        .execute(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let barang = Barang { id, nama: p.nama, harga: p.harga, stok: p.stok, kategori: p.kategori };
    Ok((StatusCode::CREATED, Json(barang)))
}

// PUT /api/barang/:id
async fn kemaskini_barang(Path(id): Path<String>, State(pool): State<Db>, Json(p): Json<BarangBaru>) -> Result<Json<Barang>, StatusCode> {
    let res = sqlx::query("UPDATE barang SET nama=?, harga=?, stok=?, kategori=? WHERE id=?")
        .bind(&p.nama).bind(p.harga).bind(p.stok).bind(&p.kategori).bind(&id)
        .execute(&pool).await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if res.rows_affected() == 0 { return Err(StatusCode::NOT_FOUND); }
    Ok(Json(Barang { id, nama: p.nama, harga: p.harga, stok: p.stok, kategori: p.kategori }))
}

// DELETE /api/barang/:id
async fn padam_barang(Path(id): Path<String>, State(pool): State<Db>) -> StatusCode {
    let res = sqlx::query("DELETE FROM barang WHERE id = ?").bind(&id).execute(&pool).await;
    match res {
        Ok(r) if r.rows_affected() > 0 => StatusCode::NO_CONTENT,
        Ok(_) => StatusCode::NOT_FOUND,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}
