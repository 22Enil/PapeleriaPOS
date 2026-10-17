-- Migracion 0001 (pre): aparta las tablas del esquema viejo del oraculo
-- para que schema.sql/indexes.sql creen las nuevas con columnas en centavos.

DROP INDEX IF EXISTS ix_users_id;
DROP INDEX IF EXISTS ix_suppliers_id;
DROP INDEX IF EXISTS ix_products_code;
DROP INDEX IF EXISTS ix_products_id;
DROP INDEX IF EXISTS ix_supplier_products_id;
DROP INDEX IF EXISTS ix_sales_id;
DROP INDEX IF EXISTS ix_sale_items_id;
DROP INDEX IF EXISTS ix_purchases_id;
DROP INDEX IF EXISTS ix_purchase_items_id;

ALTER TABLE products RENAME TO products_old;
ALTER TABLE supplier_products RENAME TO supplier_products_old;
ALTER TABLE sales RENAME TO sales_old;
ALTER TABLE purchases RENAME TO purchases_old;
ALTER TABLE sale_items RENAME TO sale_items_old;
ALTER TABLE purchase_items RENAME TO purchase_items_old;
