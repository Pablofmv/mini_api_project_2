use axum::{
    extract::{Path, State},
    Json,
};

use crate::{
    models::{CreateUserRequest, User},
    state::*,
};

pub async fn health_check() -> &'static str {
    "OK"
}

pub async fn create_user(State(state): State<AppState>, Json(payload): Json<CreateUserRequest>) -> Json<User> {
    
    let mut users = state.users.lock().expect("mutex poisoned");

    let id = users.len() as u32 + 1;

    let user = User {
        id,
        name: payload.name,
        email: payload.email,
    };

    users.push(user.clone());

    
    Json(user)
}

pub async fn get_users(
    State(state): State<AppState>,
) -> Json<Vec<User>> {
    let users = state.users.lock().expect("mutex poisoned");

    Json(users.clone())
}

pub async fn get_user_by_id(
    Path(id): Path<u32>,
    State(state): State<AppState>,
) -> Result<Json<User>, AppError> {
    let users = state.users.lock().expect("mutex poisoned");

    users
        .iter()
        .find(|user| user.id == id)
        .cloned()
        .map(Json)
}