use super::{AppState, auth, errors};
use crate::{cabinet::model::Cabinet, security::tokens::TokenRole};
use axum::{
    Json,
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
};
use serde_json::{Value, json};
use std::sync::Arc;

pub async fn list(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> (StatusCode, Json<Value>) {
    list_with_role(state, &headers, TokenRole::Api).await
}

pub async fn list_internal(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> (StatusCode, Json<Value>) {
    list_with_role(state, &headers, TokenRole::Internal).await
}

pub async fn list_physical(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(filters): Query<crate::services::physical_cabinet_service::CabinetFilters>,
) -> (StatusCode, Json<Value>) {
    list_physical_with_role(state, &headers, filters, TokenRole::Api).await
}

pub async fn list_physical_internal(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(filters): Query<crate::services::physical_cabinet_service::CabinetFilters>,
) -> (StatusCode, Json<Value>) {
    list_physical_with_role(state, &headers, filters, TokenRole::Internal).await
}

async fn list_with_role(
    state: Arc<AppState>,
    headers: &HeaderMap,
    role: TokenRole,
) -> (StatusCode, Json<Value>) {
    if !auth::authorized(headers, &state, role) {
        return errors::unauthorized();
    }
    match crate::db::cabinets::list(&state.pool).await {
        Ok(cabinets) => cabinet_response(cabinets),
        Err(_) => errors::unavailable("cabinet_store_unavailable"),
    }
}

async fn list_physical_with_role(
    state: Arc<AppState>,
    headers: &HeaderMap,
    filters: crate::services::physical_cabinet_service::CabinetFilters,
    role: TokenRole,
) -> (StatusCode, Json<Value>) {
    if !auth::authorized(headers, &state, role) {
        return errors::unauthorized();
    }
    if filters.validate().is_err() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({"error": "invalid_cabinet_filter"})),
        );
    }
    match crate::services::physical_cabinet_service::list(&state.pool, &filters).await {
        Ok(page) => (
            StatusCode::OK,
            Json(json!({"cabinets": page.items, "next_after": page.next_after})),
        ),
        Err(_) => errors::unavailable("physical_cabinet_store_unavailable"),
    }
}

fn cabinet_response(cabinets: Vec<Cabinet>) -> (StatusCode, Json<Value>) {
    (StatusCode::OK, Json(json!({"cabinets": cabinets})))
}
