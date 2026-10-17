-- Esquema de papeleria-tpos.
-- Columnas identicas al oraculo Python (papeleria-pos) para que
-- papeleria.db migre tal cual. Cada modulo agrega sus tablas aqui.

CREATE TABLE IF NOT EXISTS users (
    id INTEGER NOT NULL PRIMARY KEY,
    username VARCHAR NOT NULL,
    password VARCHAR NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS ix_users_username ON users (username);
