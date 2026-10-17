-- Indices v1 (equivalentes a los que creaba SQLAlchemy en el oraculo).
-- Van aparte del schema para que la migracion 0001 pueda recrearlos
-- tras soltar las tablas viejas: los indices viejos mueren con ellas.

CREATE UNIQUE INDEX IF NOT EXISTS ix_users_username ON users (username);
CREATE INDEX IF NOT EXISTS ix_users_id ON users (id);

CREATE INDEX IF NOT EXISTS ix_suppliers_id ON suppliers (id);

CREATE UNIQUE INDEX IF NOT EXISTS ix_products_code ON products (code);
CREATE INDEX IF NOT EXISTS ix_products_id ON products (id);

CREATE INDEX IF NOT EXISTS ix_supplier_products_id ON supplier_products (id);

CREATE INDEX IF NOT EXISTS ix_sales_id ON sales (id);
CREATE INDEX IF NOT EXISTS ix_sale_items_id ON sale_items (id);

CREATE INDEX IF NOT EXISTS ix_purchases_id ON purchases (id);
CREATE INDEX IF NOT EXISTS ix_purchase_items_id ON purchase_items (id);
