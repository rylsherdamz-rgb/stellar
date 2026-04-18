use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::process::Command;
use tower_http::cors::CorsLayer;

#[derive(Deserialize)]
struct RegisterRequest {
    citizen_addr: String,
    citizen_id: String,
    nfc_hash: String,
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/register", post(register_citizen))
        .layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    ax_println!("Gov Backend running on port 3000");
    axum::serve(listener, app).await.unwrap();
}

async fn register_citizen(Json(payload): Json<RegisterRequest>) -> Json<serde_json::Value> {
    // This calls your Stellar CLI to perform the Admin registration
    let output = Command::new("stellar")
        .args([
            "contract",
            "invoke",
            "--id",
            "YOUR_CONTRACT_ID",
            "--source",
            "richie", // Your Admin source
            "--network",
            "testnet",
            "--",
            "register_citizen",
            "--admin",
            "GCJJ7WCTRWLR7YLOWZH6VGCYKZ62HG2N7US7AUQPT762GDN7HFA4Y7Q5",
            "--citizen_addr",
            &payload.citizen_addr,
            "--citizen_id",
            &payload.citizen_id,
            "--nfc_hash",
            &payload.nfc_hash,
        ])
        .output()
        .expect("Failed to execute command");

    Json(serde_json::validate_output(output))
}
