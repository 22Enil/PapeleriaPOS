use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::auth::AppState;
use crate::products::ahora;

// Puerto de backend/services/purchases_service.py. Diferencias con
// ventas: el unit_price LO ENVIA el cliente (precio negociado), el
// stock AUMENTA, y cada item actualiza el precio del proveedor con
// historial (last_purchase_price = precio anterior).
//
// Compra sin proveedor (decision de negocio 2026-10-17): las papelerias
// chicas abastecen de forma esporadica, sin proveedor oficial. El
// frontend envia supplier_id = null y aqui se resuelve contra el
// registro reservado "Sin proveedor": el historial queda uniforme para
// reportes. El reservado NUNCA valida asociacion ni actualiza precios
// (regla inmune a que alguien le haya asociado productos desde el
// modal de productos). El precio sigue siendo obligatorio (> 0): una
// compra esporadica tambien cuesta.

#[derive(Deserialize, Debug)]
pub struct PurchaseItemInput {
    pub product_id: i64,
    pub supplier_id: Option<i64>,
    pub quantity: i64,
    pub unit_price_cents: i64,
}

#[derive(Serialize, Debug)]
pub struct PurchaseItem {
    pub id: i64,
    pub purchase_id: i64,
    pub product_id: i64,
    pub product_name: String,
    pub supplier_id: i64,
    pub supplier_name: String,
    pub quantity: i64,
    pub unit_price_cents: i64,
    pub subtotal_cents: i64,
}

#[derive(Serialize, Debug)]
pub struct Purchase {
    pub id: i64,
    pub user_id: i64,
    pub created_at: String,
    pub total_cents: i64,
    pub items: Vec<PurchaseItem>,
}

/// Mismo patron que ventas: fase 1 valida TODO sin escribir, fase 2
/// escribe; soltar la transaccion sin commit = rollback completo.
pub fn crear_compra(
    conn: &mut Connection,
    user_id: i64,
    items: &[PurchaseItemInput],
) -> Result<Purchase, String> {
    if items.is_empty() {
        return Err("La compra debe incluir al menos un producto.".into());
    }

    for item in items {
        if item.quantity <= 0 {
            return Err("La cantidad debe ser mayor a 0.".into());
        }

        if item.unit_price_cents <= 0 {
            return Err("El precio de compra debe ser mayor a 0.".into());
        }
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

    // Fase 1: validar todo y calcular, SIN escribir.
    struct ItemCalculado {
        product_id: i64,
        product_name: String,
        supplier_id: i64,
        supplier_name: String,
        es_reservado: bool,
        quantity: i64,
        unit_price_cents: i64,
        subtotal_cents: i64,
        // None = sin proveedor real: no hay precio que actualizar
        precio_actual_proveedor: Option<i64>,
    }

    let mut total_cents: i64 = 0;
    let mut calculados: Vec<ItemCalculado> = Vec::new();

    for item in items {
        let producto: Option<String> = tx
            .query_row(
                "SELECT name FROM products WHERE id = ?1",
                [item.product_id],
                |row| row.get(0),
            )
            .map(Some)
            .or_else(no_fila)
            .map_err(|e| e.to_string())?;

        let product_name = match producto {
            Some(n) => n,
            None => {
                return Err(format!(
                    "Producto con id {} no encontrado.",
                    item.product_id
                ))
            }
        };

        // null -> registro reservado "Sin proveedor"; id explicito se
        // resuelve normal. Se detecta por NOMBRE: aunque alguien pase
        // el id del reservado a proposito, aplica la misma regla.
        let (supplier_id, supplier_name, es_reservado) = match item.supplier_id {
            None => {
                let reservado: Option<(i64, String)> = tx
                    .query_row(
                        "SELECT id, name FROM suppliers WHERE name = ?1",
                        [crate::suppliers::PROVEEDOR_RESERVADO],
                        |row| Ok((row.get(0)?, row.get(1)?)),
                    )
                    .map(Some)
                    .or_else(no_fila)
                    .map_err(|e| e.to_string())?;

                match reservado {
                    // Sembrado al arrancar; si faltara, es un error
                    // de instalacion, no del usuario
                    None => {
                        return Err(
                            "No existe el proveedor reservado del sistema.".into()
                        )
                    }
                    Some((id, nombre)) => (id, nombre, true),
                }
            }
            Some(id) => {
                let proveedor: Option<String> = tx
                    .query_row(
                        "SELECT name FROM suppliers WHERE id = ?1",
                        [id],
                        |row| row.get(0),
                    )
                    .map(Some)
                    .or_else(no_fila)
                    .map_err(|e| e.to_string())?;

                match proveedor {
                    Some(nombre) => {
                        let reservado =
                            nombre == crate::suppliers::PROVEEDOR_RESERVADO;
                        (id, nombre, reservado)
                    }
                    None => {
                        return Err(format!(
                            "Proveedor con id {id} no encontrado."
                        ))
                    }
                }
            }
        };

        // Solo los proveedores reales exigen (y actualizan) asociacion
        let precio_actual_proveedor = if es_reservado {
            None
        } else {
            let asociacion: Option<i64> = tx
                .query_row(
                    "SELECT purchase_price_cents FROM supplier_products
                     WHERE product_id = ?1 AND supplier_id = ?2",
                    params![item.product_id, supplier_id],
                    |row| row.get(0),
                )
                .map(Some)
                .or_else(no_fila)
                .map_err(|e| e.to_string())?;

            match asociacion {
                Some(p) => Some(p),
                None => {
                    return Err(format!(
                        "El proveedor '{supplier_name}' no está asociado al producto '{product_name}'."
                    ))
                }
            }
        };

        let subtotal = item.unit_price_cents * item.quantity;
        total_cents += subtotal;

        calculados.push(ItemCalculado {
            product_id: item.product_id,
            product_name,
            supplier_id,
            supplier_name,
            es_reservado,
            quantity: item.quantity,
            unit_price_cents: item.unit_price_cents,
            subtotal_cents: subtotal,
            precio_actual_proveedor,
        });
    }

    // Fase 2: escribir. Compra, items (con snapshot de nombres),
    // aumento de stock y actualizacion de precio del proveedor.
    let created_at = ahora();
    tx.execute(
        "INSERT INTO purchases (user_id, created_at, total_cents) VALUES (?1, ?2, ?3)",
        params![user_id, created_at, total_cents],
    )
    .map_err(|e| e.to_string())?;
    let purchase_id = tx.last_insert_rowid();

    let mut items_creados: Vec<PurchaseItem> = Vec::new();

    for item in &calculados {
        tx.execute(
            "INSERT INTO purchase_items
                (purchase_id, product_id, product_name, supplier_id, supplier_name,
                 quantity, unit_price_cents, subtotal_cents)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![
                purchase_id,
                item.product_id,
                item.product_name,
                item.supplier_id,
                item.supplier_name,
                item.quantity,
                item.unit_price_cents,
                item.subtotal_cents
            ],
        )
        .map_err(|e| e.to_string())?;
        let item_id = tx.last_insert_rowid();

        // Abastecimiento: el stock SUBE con la compra
        tx.execute(
            "UPDATE products SET stock = stock + ?1 WHERE id = ?2",
            params![item.quantity, item.product_id],
        )
        .map_err(|e| e.to_string())?;

        // Historial de precio SOLO para proveedores reales: el precio
        // vigente baja a last_. El reservado nunca toca precios.
        if let Some(precio_actual) = item.precio_actual_proveedor {
            tx.execute(
                "UPDATE supplier_products
                 SET last_purchase_price_cents = ?1, purchase_price_cents = ?2
                 WHERE product_id = ?3 AND supplier_id = ?4",
                params![
                    precio_actual,
                    item.unit_price_cents,
                    item.product_id,
                    item.supplier_id
                ],
            )
            .map_err(|e| e.to_string())?;
        }

        items_creados.push(PurchaseItem {
            id: item_id,
            purchase_id,
            product_id: item.product_id,
            product_name: item.product_name.clone(),
            supplier_id: item.supplier_id,
            supplier_name: item.supplier_name.clone(),
            quantity: item.quantity,
            unit_price_cents: item.unit_price_cents,
            subtotal_cents: item.subtotal_cents,
        });
    }

    tx.commit().map_err(|e| format!("Error confirmando la compra: {e}"))?;

    Ok(Purchase {
        id: purchase_id,
        user_id,
        created_at,
        total_cents,
        items: items_creados,
    })
}

/// Convierte "la consulta no devolvio filas" en None; cualquier otro
/// error se propaga. (Patron query_row -> Option<T> sin panic.)
fn no_fila<T>(e: rusqlite::Error) -> Result<Option<T>, rusqlite::Error> {
    match e {
        rusqlite::Error::QueryReturnedNoRows => Ok(None),
        otro => Err(otro),
    }
}

/// user_id desde la sesion real (mejora (a)); el frontend no lo envia.
#[tauri::command]
pub fn create_purchase(
    items: Vec<PurchaseItemInput>,
    state: State<AppState>,
) -> Result<Purchase, String> {
    let session = state
        .session
        .lock()
        .map_err(|_| "Error de estado de sesion".to_string())?
        .clone();

    let user_id = session
        .ok_or_else(|| "No hay sesión activa.".to_string())?
        .user_id;

    let mut conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;

    crear_compra(&mut conn, user_id, &items)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db_con_datos() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::tests::migrar_in_memory(&mut conn);

        conn.execute(
            "INSERT INTO users (username, password) VALUES ('admin', 'x')",
            [],
        )
        .unwrap();
        // id 1: el reservado (como en la app real, sembrado al arrancar)
        crate::suppliers::inicializar_datos_por_defecto(&conn).unwrap();
        // id 2: distribuidora real
        conn.execute(
            "INSERT INTO suppliers (name) VALUES ('Distribuidora')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO products (code, name, brand, price_cents, stock, active) VALUES ('A', 'Lapiz', 'BIC', 500, 2, 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO supplier_products (supplier_id, product_id, purchase_price_cents, last_purchase_price_cents)
             VALUES (2, 1, 300, 250)",
            [],
        )
        .unwrap();

        conn
    }

    fn item(supplier_id: Option<i64>, quantity: i64, price: i64) -> PurchaseItemInput {
        PurchaseItemInput {
            product_id: 1,
            supplier_id,
            quantity,
            unit_price_cents: price,
        }
    }

    #[test]
    fn compra_aumenta_stock_actualiza_precio_y_congela_nombres() {
        let mut conn = db_con_datos();

        let compra = crear_compra(&mut conn, 1, &[item(Some(2), 10, 350)]).unwrap();

        // 10 x $3.50 = $35.00
        assert_eq!(compra.total_cents, 3500);
        assert_eq!(compra.items[0].product_name, "Lapiz");
        assert_eq!(compra.items[0].supplier_name, "Distribuidora");
        assert_eq!(compra.items[0].subtotal_cents, 3500);

        // Stock sube: 2 + 10
        let stock: i64 = conn
            .query_row("SELECT stock FROM products WHERE id = 1", [], |r| r.get(0))
            .unwrap();
        assert_eq!(stock, 12);

        // Precio del proveedor: nuevo 350, anterior baja a last_
        let (precio, anterior): (i64, i64) = conn
            .query_row(
                "SELECT purchase_price_cents, last_purchase_price_cents FROM supplier_products WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((precio, anterior), (350, 300));
    }

    #[test]
    fn error_a_medio_camino_no_deja_nada_escrito() {
        let mut conn = db_con_datos();

        // Segundo item con proveedor NO asociado (id 99): debe fallar
        // despues de que el primero ya valido, y no escribir nada.
        let resultado = crear_compra(
            &mut conn,
            1,
            &[
                item(Some(2), 5, 300),
                PurchaseItemInput {
                    product_id: 1,
                    supplier_id: Some(99),
                    quantity: 1,
                    unit_price_cents: 100,
                },
            ],
        );

        assert_eq!(resultado.unwrap_err(), "Proveedor con id 99 no encontrado.");

        let compras: i64 = conn
            .query_row("SELECT COUNT(*) FROM purchases", [], |r| r.get(0))
            .unwrap();
        let items: i64 = conn
            .query_row("SELECT COUNT(*) FROM purchase_items", [], |r| r.get(0))
            .unwrap();
        let stock: i64 = conn
            .query_row("SELECT stock FROM products WHERE id = 1", [], |r| r.get(0))
            .unwrap();
        let (precio, anterior): (i64, i64) = conn
            .query_row(
                "SELECT purchase_price_cents, last_purchase_price_cents FROM supplier_products WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();

        assert_eq!((compras, items, stock, precio, anterior), (0, 0, 2, 300, 250));
    }

    #[test]
    fn validaciones_del_oraculo() {
        let mut conn = db_con_datos();

        assert_eq!(
            crear_compra(&mut conn, 1, &[]).unwrap_err(),
            "La compra debe incluir al menos un producto."
        );

        assert_eq!(
            crear_compra(&mut conn, 1, &[item(Some(2), 0, 300)]).unwrap_err(),
            "La cantidad debe ser mayor a 0."
        );

        // pydantic pedia unit_price > 0 (tambien para compra esporadica)
        assert_eq!(
            crear_compra(&mut conn, 1, &[item(Some(2), 1, 0)]).unwrap_err(),
            "El precio de compra debe ser mayor a 0."
        );

        assert_eq!(
            crear_compra(&mut conn, 1, &[item(None, 1, 0)]).unwrap_err(),
            "El precio de compra debe ser mayor a 0."
        );

        assert_eq!(
            crear_compra(&mut conn, 99, &[item(Some(2), 1, 300)]).unwrap_err(),
            "Usuario no encontrado."
        );

        assert_eq!(
            crear_compra(&mut conn, 1, &[PurchaseItemInput {
                product_id: 99,
                supplier_id: Some(2),
                quantity: 1,
                unit_price_cents: 100,
            }])
            .unwrap_err(),
            "Producto con id 99 no encontrado."
        );
    }

    #[test]
    fn proveedor_no_asociado_se_rechaza_con_nombres() {
        let mut conn = db_con_datos();

        // Proveedor real (id 3) pero sin asociacion con el producto
        conn.execute("INSERT INTO suppliers (name) VALUES ('Otro Proveedor')", [])
            .unwrap();

        let err = crear_compra(
            &mut conn,
            1,
            &[PurchaseItemInput {
                product_id: 1,
                supplier_id: Some(3),
                quantity: 1,
                unit_price_cents: 100,
            }],
        )
        .unwrap_err();

        assert_eq!(
            err,
            "El proveedor 'Otro Proveedor' no está asociado al producto 'Lapiz'."
        );
    }

    /// La decision de negocio: compra esporadica sin proveedor se
    /// registra contra el reservado, sin tocar precios de nadie.
    #[test]
    fn compra_sin_proveedor_se_registra_contra_el_reservado() {
        let mut conn = db_con_datos();

        // supplier_id null -> "Sin proveedor" (id 1 en la fixture)
        let compra =
            crear_compra(&mut conn, 1, &[item(None, 5, 400)]).unwrap();

        assert_eq!(compra.items[0].supplier_id, 1);
        assert_eq!(compra.items[0].supplier_name, "Sin proveedor");
        assert_eq!(compra.total_cents, 2000);

        // El stock sube igual
        let stock: i64 = conn
            .query_row("SELECT stock FROM products WHERE id = 1", [], |r| r.get(0))
            .unwrap();
        assert_eq!(stock, 7);

        // Y NO se toco ningun precio de proveedor
        let (precio, anterior): (i64, i64) = conn
            .query_row(
                "SELECT purchase_price_cents, last_purchase_price_cents FROM supplier_products WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((precio, anterior), (300, 250));
    }

    /// Compra mixta: un item con proveedor real y otro esporadico
    /// conviven en la misma transaccion.
    #[test]
    fn compra_mixta_con_y_sin_proveedor() {
        let mut conn = db_con_datos();

        conn.execute(
            "INSERT INTO products (code, name, brand, price_cents, stock, active) VALUES ('B', 'Regla', 'Norma', 1200, 0, 1)",
            [],
        )
        .unwrap();

        let compra = crear_compra(
            &mut conn,
            1,
            &[
                item(Some(2), 10, 350),          // Lapiz via Distribuidora
                PurchaseItemInput {
                    product_id: 2,               // Regla esporadica
                    supplier_id: None,
                    quantity: 3,
                    unit_price_cents: 900,
                },
            ],
        )
        .unwrap();

        assert_eq!(compra.items.len(), 2);
        assert_eq!(compra.total_cents, 3500 + 2700);

        // El real actualizo su precio; el reservado no toco nada
        let (precio, anterior): (i64, i64) = conn
            .query_row(
                "SELECT purchase_price_cents, last_purchase_price_cents FROM supplier_products WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((precio, anterior), (350, 300));

        let stock_regla: i64 = conn
            .query_row("SELECT stock FROM products WHERE id = 2", [], |r| r.get(0))
            .unwrap();
        assert_eq!(stock_regla, 3);
    }
}
