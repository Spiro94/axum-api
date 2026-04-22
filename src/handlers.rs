use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};

use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    errors::AppError,
    models::{Book, CreateBook, UpdateBook},
};

pub async fn health() -> &'static str {
    "ok"
}

pub async fn list_books(State(pool): State<PgPool>) -> Result<Json<Vec<Book>>, AppError> {
    let books = sqlx::query_as!(
        Book,
        "SELECT id, title, author, year, isbn, created_at, updated_at
    FROM books"
    )
    .fetch_all(&pool)
    .await?;

    Ok(Json(books))
}

pub async fn create_book(
    State(pool): State<PgPool>,
    Json(payload): Json<CreateBook>,
) -> Result<Json<Book>, AppError> {
    if payload.title.trim().is_empty() {
        return Err(AppError::BadRequest("title must be set".to_string()));
    }

    if payload.author.trim().is_empty() {
        return Err(AppError::BadRequest("author must be set".to_string()));
    }

    if payload.isbn.is_empty() {
        return Err(AppError::BadRequest("isbn must be set".to_string()));
    }

    let book = sqlx::query_as!(
        Book,
        "INSERT INTO books (id, title, author, year, isbn)
    VALUES ($1, $2, $3, $4, $5)
    RETURNING id, title, author, year, isbn, created_at, updated_at",
        Uuid::new_v4(),
        payload.title,
        payload.author,
        payload.year,
        payload.isbn,
    )
    .fetch_one(&pool)
    .await?;

    Ok(Json(book))
}

pub async fn get_book(State(pool): State<PgPool>, Path(id): Path<Uuid>) -> AppState<Json<Book>> {
    let book = sqlx::query_as!(
        Book,
        "SELECT id, title, author, year, isbn, created_at, updated_at 
    FROM books 
    WHERE id = $1",
        id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(book))
}

pub async fn update_book(
    State(pool): State<PgPool>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateBook>,
) -> AppState<Json<Book>> {
    let existing_book = sqlx::query_as!(
        Book,
        "SELECT id, title, author, year, isbn, created_at, updated_at
    FROM books
    WHERE id = $1",
        id
    )
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::NotFound)?;

    let new_title = payload.title.unwrap_or(existing_book.title);
    let new_author = payload.author.unwrap_or(existing_book.author);
    let new_year = payload.year.unwrap_or(existing_book.year);
    let new_isbn = payload.isbn.unwrap_or(existing_book.isbn);

    let updated_book = sqlx::query_as!(
        Book,
        "UPDATE books
    SET title = $1, author = $2, year = $3, isbn = $4, updated_at = NOW()
    WHERE id = $5
    RETURNING id, title, author, year, isbn, created_at, updated_at",
        new_title,
        new_author,
        new_year,
        new_isbn,
        id,
    )
    .fetch_one(&pool)
    .await?;

    Ok(Json(updated_book))
}

pub async fn delete_book(State(pool): State<PgPool>, Path(id): Path<Uuid>) -> AppState<StatusCode> {
    let result = sqlx::query!("DELETE FROM books WHERE id = $1", id)
        .execute(&pool)
        .await?;

    let rows_affected = result.rows_affected();

    if rows_affected == 0 {
        return Err(AppError::NotFound);
    }
    Ok(StatusCode::OK)
}

type AppState<T> = Result<T, AppError>;
