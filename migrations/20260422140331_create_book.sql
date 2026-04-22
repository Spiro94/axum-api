CREATE TABLE IF NOT EXISTS books (
    id     UUID PRIMARY KEY,
    title  TEXT NOT NULL,
    author TEXT NOT NULL,
    year   INTEGER NOT NULL,
    isbn   TEXT NOT NULL UNIQUE
);