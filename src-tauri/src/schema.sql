-- Esquema v1 de papeleria-tpos: el del oraculo Python con la
-- correccion de dinero (DECISIONES.md): toda columna monetaria es
-- INTEGER en centavos. En SQLite DECIMAL/NUMERIC son float64
-- disfrazados, asi que enteros es la unica representacion exacta.

CREATE TABLE IF NOT EXISTS users (
    id INTEGER NOT NULL PRIMARY KEY,
    username VARCHAR NOT NULL,
    password VARCHAR NOT NULL
);

CREATE TABLE IF NOT EXISTS suppliers (
    id INTEGER NOT NULL PRIMARY KEY,
    name VARCHAR NOT NULL,
    contact_name VARCHAR,
    phone VARCHAR,
    email VARCHAR,
    address VARCHAR
);

CREATE TABLE IF NOT EXISTS products (
    id INTEGER NOT NULL PRIMARY KEY,
    code VARCHAR NOT NULL,
    name VARCHAR NOT NULL,
    brand VARCHAR,
    price_cents INTEGER NOT NULL,
    stock INTEGER,
    image VARCHAR,
    active BOOLEAN NOT NULL DEFAULT 1,
    created_at DATETIME,
    updated_at DATETIME
);

-- Historial de precio de compra por proveedor (snapshot:
-- last_purchase_price guarda el precio anterior, como el oraculo).
CREATE TABLE IF NOT EXISTS supplier_products (
    id INTEGER NOT NULL PRIMARY KEY,
    supplier_id INTEGER NOT NULL,
    product_id INTEGER NOT NULL,
    purchase_price_cents INTEGER NOT NULL,
    last_purchase_price_cents INTEGER NOT NULL,
    CONSTRAINT uq_supplier_product UNIQUE (supplier_id, product_id),
    FOREIGN KEY (supplier_id) REFERENCES suppliers (id),
    FOREIGN KEY (product_id) REFERENCES products (id)
);

CREATE TABLE IF NOT EXISTS sales (
    id INTEGER NOT NULL PRIMARY KEY,
    user_id INTEGER NOT NULL,
    created_at DATETIME NOT NULL,
    total_cents INTEGER NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users (id)
);

-- product_name/supplier_name se congelan en el item (snapshot
-- historico del oraculo: el reporte no cambia si el producto cambia).
CREATE TABLE IF NOT EXISTS sale_items (
    id INTEGER NOT NULL PRIMARY KEY,
    sale_id INTEGER NOT NULL,
    product_id INTEGER,
    product_name VARCHAR NOT NULL,
    quantity INTEGER NOT NULL,
    unit_price_cents INTEGER NOT NULL,
    subtotal_cents INTEGER NOT NULL,
    FOREIGN KEY (sale_id) REFERENCES sales (id),
    FOREIGN KEY (product_id) REFERENCES products (id) ON DELETE SET NULL
);

CREATE TABLE IF NOT EXISTS purchases (
    id INTEGER NOT NULL PRIMARY KEY,
    user_id INTEGER NOT NULL,
    created_at DATETIME NOT NULL,
    total_cents INTEGER NOT NULL,
    FOREIGN KEY (user_id) REFERENCES users (id)
);

CREATE TABLE IF NOT EXISTS purchase_items (
    id INTEGER NOT NULL PRIMARY KEY,
    purchase_id INTEGER NOT NULL,
    product_id INTEGER,
    product_name VARCHAR NOT NULL,
    supplier_id INTEGER,
    supplier_name VARCHAR NOT NULL,
    quantity INTEGER NOT NULL,
    unit_price_cents INTEGER NOT NULL,
    subtotal_cents INTEGER NOT NULL,
    FOREIGN KEY (purchase_id) REFERENCES purchases (id),
    FOREIGN KEY (product_id) REFERENCES products (id) ON DELETE SET NULL,
    FOREIGN KEY (supplier_id) REFERENCES suppliers (id) ON DELETE SET NULL
);
