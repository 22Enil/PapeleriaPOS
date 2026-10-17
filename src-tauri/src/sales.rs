use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::auth::AppState;
use crate::products::ahora;

// Puerto de backend/services/sales_service.py: la creacion de la venta
// es UNA transaccion (venta + items + descuento de stock) que se
// confirma al final; cualquier error la revierte completa. En Rust el
// rollback ocurre al soltar la transaccion sin commit.

#[derive(Deserialize, Debug)]
pub struct SaleItemInput {
    pub product_id: i64,
    pub quantity: i64,
}

#[derive(Serialize, Debug)]
pub struct SaleItem {
    pub id: i64,
    pub product_id: Option<i64>,
    pub product_name: String,
    pub quantity: i64,
    pub unit_price_cents: i64,
    pub subtotal_cents: i64,
}

#[derive(Serialize, Debug)]
pub struct Sale {
    pub id: i64,
    pub user_id: i64,
    pub created_at: String,
    pub total_cents: i64,
    pub items: Vec<SaleItem>,
}

/// Diferencia con el oraculo: el precio se toma del producto en el
/// momento de cobrar (snapshot); el cliente no lo envia. Con centavos
/// enteros la aritmetica (precio x cantidad) es exacta, sin Decimal.
pub fn crear_venta(
    conn: &mut Connection,
    user_id: i64,
    items: &[SaleItemInput],
) -> Result<Sale, String> {
    if items.is_empty() {
        return Err("La venta debe incluir al menos un producto.".into());
    }

    for item in items {
        if item.quantity <= 0 {
            return Err("La cantidad debe ser mayor a 0.".into());
        }
    }

    let ids: Vec<i64> = items.iter().map(|i| i.product_id).collect();
    let mut duplicados: Vec<i64> = Vec::new();
    for id in &ids {
        if ids.iter().filter(|x| *x == id).count() > 1 && !duplicados.contains(id) {
            duplicados.push(*id);
        }
    }
    if !duplicados.is_empty() {
        return Err("No se puede incluir el mismo producto más de una vez en una venta.".into());
    }

    let tx = conn
        .transaction()
        .map_err(|e| format!("Error iniciando transaccion: {e}"))?;

    let usuario_existe: bool = tx
        .query_row(
            "SELECT COUNT(*) FROM users WHERE id = ?1",
            [user_id],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|e| e.to_string())?
        > 0;

    if !usuario_existe {
        return Err("Usuario no encontrado.".into());
    }

    // Fase 1: validar todo y calcular el total SIN escribir nada.
    // Si algo falla aqui, la base queda intacta.
    struct ItemCalculado {
        product_id: i64,
        nombre: String,
        precio: i64,
        quantity: i64,
        subtotal: i64,
    }

    let mut total_cents: i64 = 0;
    let mut calculados: Vec<ItemCalculado> = Vec::new();

    for item in items {
        let producto: Option<(String, i64, i64)> = tx
            .query_row(
                "SELECT name, price_cents, stock FROM products WHERE id = ?1",
                [item.product_id],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .map(Some)
            .or_else(|e| match e {
                rusqlite::Error::QueryReturnedNoRows => Ok(None),
                otro => Err(otro),
            })
            .map_err(|e| e.to_string())?;

        let (nombre, precio, stock) = match producto {
            Some(p) => p,
            None => {
                return Err(format!(
                    "Producto con id {} no encontrado.",
                    item.product_id
                ))
            }
        };

        if stock < item.quantity {
            return Err(format!("Stock insuficiente para el producto '{nombre}'."));
        }

        let subtotal = precio * item.quantity;
        total_cents += subtotal;

        calculados.push(ItemCalculado {
            product_id: item.product_id,
            nombre,
            precio,
            quantity: item.quantity,
            subtotal,
        });
    }

    // Fase 2: escribir. La venta primero (para tener su id),
    // luego los items congelando nombre y precio (snapshot
    // historico: el reporte no cambia si el producto cambia despues),
    // y el descuento de stock.
    let created_at = ahora();
    tx.execute(
        "INSERT INTO sales (user_id, created_at, total_cents) VALUES (?1, ?2, ?3)",
        params![user_id, created_at, total_cents],
    )
    .map_err(|e| e.to_string())?;
    let sale_id = tx.last_insert_rowid();

    let mut items_creados: Vec<SaleItem> = Vec::new();

    for item in &calculados {
        tx.execute(
            "INSERT INTO sale_items (sale_id, product_id, product_name, quantity, unit_price_cents, subtotal_cents)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                sale_id,
                item.product_id,
                item.nombre,
                item.quantity,
                item.precio,
                item.subtotal
            ],
        )
        .map_err(|e| e.to_string())?;
        let item_id = tx.last_insert_rowid();

        tx.execute(
            "UPDATE products SET stock = stock - ?1 WHERE id = ?2",
            params![item.quantity, item.product_id],
        )
        .map_err(|e| e.to_string())?;

        items_creados.push(SaleItem {
            id: item_id,
            product_id: Some(item.product_id),
            product_name: item.nombre.clone(),
            quantity: item.quantity,
            unit_price_cents: item.precio,
            subtotal_cents: item.subtotal,
        });
    }

    tx.commit().map_err(|e| format!("Error confirmando la venta: {e}"))?;

    Ok(Sale {
        id: sale_id,
        user_id,
        created_at,
        total_cents,
        items: items_creados,
    })
}

/// Diferencia con el oraculo (mejora (a) de DECISIONES.md): el user_id
/// NO lo envia el frontend — venia quemado en 1 en sales.ts. Sale de
/// la sesion real guardada en el estado de la app.
#[tauri::command]
pub fn create_sale(
    items: Vec<SaleItemInput>,
    state: State<AppState>,
) -> Result<Sale, String> {
    let session = state
        .session
        .lock()
        .map_err(|_| "Error de estado de sesion".to_string())?
        .clone();

    let user_id = session
        .ok_or_else(|| "No hay sesión activa.".to_string())?
        .user_id;

    let mut conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;

    crear_venta(&mut conn, user_id, &items)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db_con_datos() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::tests::migrar_in_memory(&mut conn);

        conn.execute(
            "INSERT INTO users (username, password) VALUES ('vendedor', 'x')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO products (code, name, brand, price_cents, stock, active) VALUES ('A', 'Lapiz', 'BIC', 500, 10, 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO products (code, name, brand, price_cents, stock, active) VALUES ('B', 'Regla', 'Norma', 1200, 3, 1)",
            [],
        )
        .unwrap();

        conn
    }

    fn item(product_id: i64, quantity: i64) -> SaleItemInput {
        SaleItemInput { product_id, quantity }
    }

    #[test]
    fn venta_calcula_total_descuenta_stock_y_congela_datos() {
        let mut conn = db_con_datos();

        let venta = crear_venta(&mut conn, 1, &[item(1, 2), item(2, 1)]).unwrap();

        // 2 x $5.00 + 1 x $12.00 = $22.00 -> 2200 centavos exactos
        assert_eq!(venta.total_cents, 2200);
        assert_eq!(venta.items.len(), 2);
        assert_eq!(venta.items[0].product_name, "Lapiz");
        assert_eq!(venta.items[0].unit_price_cents, 500);
        assert_eq!(venta.items[0].subtotal_cents, 1000);

        let stock: i64 = conn
            .query_row("SELECT stock FROM products WHERE id = 1", [], |r| r.get(0))
            .unwrap();
        assert_eq!(stock, 8, "10 - 2 vendidos");

        // Persistido con items vinculados
        let (total, items): (i64, i64) = conn
            .query_row(
                "SELECT total_cents, (SELECT COUNT(*) FROM sale_items WHERE sale_id = sales.id) FROM sales WHERE id = ?1",
                [venta.id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((total, items), (2200, 2));
    }

    #[test]
    fn error_a_medio_camino_no_deja_nada_escrito() {
        let mut conn = db_con_datos();

        // Producto 2 tiene stock 3: pedir 5 debe fallar DESPUES de que
        // el producto 1 ya se proceso. La transaccion se revierte entera.
        let resultado = crear_venta(&mut conn, 1, &[item(1, 2), item(2, 5)]);

        assert_eq!(
            resultado.unwrap_err(),
            "Stock insuficiente para el producto 'Regla'."
        );

        let ventas: i64 = conn
            .query_row("SELECT COUNT(*) FROM sales", [], |r| r.get(0))
            .unwrap();
        let items: i64 = conn
            .query_row("SELECT COUNT(*) FROM sale_items", [], |r| r.get(0))
            .unwrap();
        let stock: i64 = conn
            .query_row("SELECT stock FROM products WHERE id = 1", [], |r| r.get(0))
            .unwrap();

        assert_eq!((ventas, items, stock), (0, 0, 10), "rollback completo");
    }

    #[test]
    fn validaciones_del_oraculo() {
        let mut conn = db_con_datos();

        // Vacia (pydantic pedia min_length=1)
        assert_eq!(
            crear_venta(&mut conn, 1, &[]).unwrap_err(),
            "La venta debe incluir al menos un producto."
        );

        // Cantidad invalida (pydantic pedia gt=0)
        assert_eq!(
            crear_venta(&mut conn, 1, &[item(1, 0)]).unwrap_err(),
            "La cantidad debe ser mayor a 0."
        );

        // Mismo producto dos veces
        assert_eq!(
            crear_venta(&mut conn, 1, &[item(1, 1), item(1, 2)]).unwrap_err(),
            "No se puede incluir el mismo producto más de una vez en una venta."
        );

        // Usuario inexistente
        assert_eq!(
            crear_venta(&mut conn, 99, &[item(1, 1)]).unwrap_err(),
            "Usuario no encontrado."
        );

        // Producto inexistente
        assert_eq!(
            crear_venta(&mut conn, 1, &[item(99, 1)]).unwrap_err(),
            "Producto con id 99 no encontrado."
        );
    }

    #[test]
    fn stock_exacto_se_agota() {
        let mut conn = db_con_datos();

        // Vender exactamente el stock disponible debe permitirlo y dejarlo en 0
        let venta = crear_venta(&mut conn, 1, &[item(2, 3)]).unwrap();
        assert_eq!(venta.total_cents, 3600);

        let stock: i64 = conn
            .query_row("SELECT stock FROM products WHERE id = 2", [], |r| r.get(0))
            .unwrap();
        assert_eq!(stock, 0);
    }
}
