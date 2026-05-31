mod errors;
mod handlers;
mod state;
mod models;

use axum::{
    routing::{get,post},
    Router,
};

use crate::{
    handlers::*,
    state::*,
};

use std::sync::{Arc, Mutex};

#[tokio::main]
async fn main() {

    let state = AppState{
        users: Arc::new(Mutex::new(Vec::new())),
    };

    let app: Router<AppState> = Router::new()
        .route("/health", get(health_check))
        .route("/users", post(create_user).get(get_users))
        .route("/users/{id}", get(get_user_by_id))
        .with_state(state);

    println!("Router Created");
}
