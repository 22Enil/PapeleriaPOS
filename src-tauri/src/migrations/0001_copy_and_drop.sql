-- Migracion 0001 (post): copia los datos convirtiendo dinero a centavos
-- y elimina las tablas viejas. ROUND protege contra artefactos de float
-- (p. ej. 0.1*100 = 10.000000000000002); CAST los vuelve INTEGER exacto.

INSERT INTO products (id, code, name, brand, price_cents, stock, image, active, created_at, updated_at)
SELECT id, code, name, brand, CAST(ROUND(price * 100) AS INTEGER), stock, image, active, created_at, updated_at
FROM products_old;

INSERT INTO supplier_products (id, supplier_id, product_id, purchase_price_cents, last_purchase_price_cents)
SELECT id, supplier_id, product_id,
       CAST(ROUND(purchase_price * 100) AS INTEGER),
       CAST(ROUND(last_purchase_price * 100) AS INTEGER)
FROM supplier_products_old;

INSERT INTO sales (id, user_id, created_at, total_cents)
SELECT id, user_id, created_at, CAST(ROUND(total * 100) AS INTEGER)
FROM sales_old;

INSERT INTO sale_items (id, sale_id, product_id, product_name, quantity, unit_price_cents, subtotal_cents)
SELECT id, sale_id, product_id, product_name, quantity,
       CAST(ROUND(unit_price * 100) AS INTEGER),
       CAST(ROUND(subtotal * 100) AS INTEGER)
FROM sale_items_old;

INSERT INTO purchases (id, user_id, created_at, total_cents)
SELECT id, user_id, created_at, CAST(ROUND(total * 100) AS INTEGER)
FROM purchases_old;

INSERT INTO purchase_items (id, purchase_id, product_id, product_name, supplier_id, supplier_name, quantity, unit_price_cents, subtotal_cents)
SELECT id, purchase_id, product_id, product_name, supplier_id, supplier_name, quantity,
       CAST(ROUND(unit_price * 100) AS INTEGER),
       CAST(ROUND(subtotal * 100) AS INTEGER)
FROM purchase_items_old;

DROP TABLE purchase_items_old;
DROP TABLE sale_items_old;
DROP TABLE purchases_old;
DROP TABLE sales_old;
DROP TABLE supplier_products_old;
DROP TABLE products_old;
