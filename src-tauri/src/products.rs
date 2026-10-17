use std::fs;
use std::path::PathBuf;

use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State};

use crate::auth::AppState;

// Puerto del oraculo: backend/api/routes/product.py (8 endpoints).
// El dinero viaja en centavos enteros (i64) de punta a punta: el
// frontend convierte solo para mostrar. Los mensajes de error son
// identicos a los del oraculo para no sorprender al usuario.

#[derive(Serialize, Clone, Debug)]
pub struct Product {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub brand: String,
    pub price_cents: i64,
    pub stock: i64,
    pub image: Option<String>,
    pub active: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// Equivalente a ProductCreate del oraculo (backend/schemas/product_schema.py),
/// con price float -> price_cents i64.
#[derive(Deserialize)]
pub struct ProductInput {
    pub code: Option<String>,
    pub name: String,
    pub brand: String,
    pub price_cents: i64,
    pub stock: i64,
    pub image: Option<String>,
}

#[derive(Serialize, Debug)]
pub struct ProductSupplier {
    pub id: i64,
    pub supplier_id: i64,
    pub product_id: i64,
    pub supplier_name: String,
    pub purchase_price_cents: i64,
    pub last_purchase_price_cents: i64,
}

/// Equivalente a ProductSupplierChange: purchase_price (>0) pasa a
/// purchase_price_cents, con la misma validacion de positivo.
#[derive(Deserialize)]
pub struct SupplierChange {
    pub supplier_id: i64,
    pub purchase_price_cents: i64,
    #[serde(default)]
    pub remove_previous_supplier: bool,
    #[serde(default)]
    pub previous_supplier_id: Option<i64>,
}

/// Formato de timestamp que dejaba SQLAlchemy en el oraculo
/// ("2026-07-31 13:10:27.921036"): naive UTC con microsegundos.
/// Mantenerlo hace que los ORDER BY por fecha convivan datos viejos y nuevos.
pub fn ahora() -> String {
    chrono::Utc::now().format("%Y-%m-%d %H:%M:%S%.6f").to_string()
}

fn fila_a_producto(row: &rusqlite::Row) -> rusqlite::Result<Product> {
    Ok(Product {
        id: row.get(0)?,
        code: row.get(1)?,
        name: row.get(2)?,
        brand: row.get(3)?,
        price_cents: row.get(4)?,
        stock: row.get(5)?,
        image: row.get(6)?,
        active: row.get::<_, i64>(7)? != 0,
        created_at: row.get(8)?,
        updated_at: row.get(9)?,
    })
}

const SELECT_PRODUCT: &str =
    "SELECT id, code, name, brand, price_cents, stock, image, active, created_at, updated_at FROM products";

// ---------------------------------------------------------------
// Generador de codigos (backend/utils/product_code.py)
// "Lapicera Azul BIC" -> LAP-AZU-BIC -> LAP-AZU-BIC-001
// ------------------------------------------------------------

/// ¿Cuenta como caracter de palabra? Mismo conjunto que la regex
/// del oraculo: [A-Za-zÁÉÍÓÚáéíóúÑñ0-9]
fn es_caracter_de_palabra(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || matches!(
            c,
            'Á' | 'É' | 'Í' | 'Ó' | 'Ú' | 'á' | 'é' | 'í' | 'ó' | 'ú' | 'Ñ' | 'ñ'
        )
}

fn generar_codigo_base(name: &str) -> String {
    let mut partes: Vec<String> = Vec::new();
    let mut actual = String::new();

    // Tokeniza a mano: Rust no necesita regex para esto
    for c in name.chars() {
        if es_caracter_de_palabra(c) {
            actual.push(c);
        } else if !actual.is_empty() {
            partes.push(actual.chars().take(3).collect());
            actual.clear();
        }
    }
    if !actual.is_empty() {
        partes.push(actual.chars().take(3).collect());
    }

    // .upper() del oraculo: "Láp" -> "LÁP" (acentos preservados)
    partes
        .iter()
        .map(|p| p.to_uppercase())
        .collect::<Vec<_>>()
        .join("-")
}

pub fn generar_codigo_unico(conn: &Connection, name: &str) -> Result<String, String> {
    let base = generar_codigo_base(name);

    let mut counter = 1;
    loop {
        let code = format!("{base}-{:03}", counter);

        let existe: bool = conn
            .query_row(
                "SELECT COUNT(*) FROM products WHERE code = ?1",
                [&code],
                |row| row.get::<_, i64>(0),
            )
            .map_err(|e| e.to_string())?
            > 0;

        if !existe {
            return Ok(code);
        }

        counter += 1;
    }
}

// -----------------------------------------------------------
// CRUD
// -----------------------------------------------------------------

pub fn listar_productos(conn: &Connection) -> Result<Vec<Product>, String> {
    let mut stmt = conn
        .prepare(&format!("{SELECT_PRODUCT} ORDER BY id"))
        .map_err(|e| e.to_string())?;

    let productos = stmt
        .query_map([], fila_a_producto)
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(productos)
}

pub fn crear_producto(conn: &Connection, input: &ProductInput) -> Result<Product, String> {
    // Codigo vacio o ausente -> se genera desde el nombre (como el oraculo)
    let code = match input.code.as_deref() {
        Some(c) if !c.is_empty() => c.to_string(),
        _ => generar_codigo_unico(conn, &input.name)?,
    };

    let existe: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM products WHERE code = ?1",
            [&code],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|e| e.to_string())?
        > 0;

    if existe {
        return Err("Ya existe un producto con ese código.".into());
    }

    let ahora = ahora();
    conn.execute(
        "INSERT INTO products (code, name, brand, price_cents, stock, image, active, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 1, ?7, ?7)",
        params![
            code,
            input.name,
            input.brand,
            input.price_cents,
            input.stock,
            input.image,
            ahora
        ],
    )
    .map_err(|e| e.to_string())?;

    producto_por_id(conn, conn.last_insert_rowid())
}

pub fn actualizar_producto(
    conn: &Connection,
    product_id: i64,
    input: &ProductInput,
) -> Result<Product, String> {
    let existe: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM products WHERE id = ?1",
            [product_id],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|e| e.to_string())?
        > 0;

    if !existe {
        return Err("Producto no encontrado.".into());
    }

    // Codigo duplicado en OTRO producto (mismo filtro id != product_id del oraculo)
    let code = input.code.as_deref().unwrap_or("");
    let duplicado: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM products WHERE code = ?1 AND id != ?2",
            params![code, product_id],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|e| e.to_string())?
        > 0;

    if duplicado {
        return Err("Ya existe un producto con ese código.".into());
    }

    conn.execute(
        "UPDATE products
         SET code = ?1, name = ?2, brand = ?3, price_cents = ?4, stock = ?5, image = ?6, updated_at = ?7
         WHERE id = ?8",
        params![
            code,
            input.name,
            input.brand,
            input.price_cents,
            input.stock,
            input.image,
            ahora(),
            product_id
        ],
    )
    .map_err(|e| e.to_string())?;

    producto_por_id(conn, product_id)
}

pub fn eliminar_producto(conn: &Connection, product_id: i64) -> Result<String, String> {
    let borrados = conn
        .execute("DELETE FROM products WHERE id = ?1", [product_id])
        .map_err(|e| e.to_string())?;

    if borrados == 0 {
        return Err("Producto no encontrado.".into());
    }

    Ok("Producto eliminado correctamente.".into())
}

fn producto_por_id(conn: &Connection, product_id: i64) -> Result<Product, String> {
    conn.query_row(
        &format!("{SELECT_PRODUCT} WHERE id = ?1"),
        [product_id],
        fila_a_producto,
    )
    .map_err(|_| "Producto no encontrado.".to_string())
}

// -----------------------------------------------------------------
// Proveedores del producto
// -------------------------------------------------------------------

fn fila_a_supplier(row: &rusqlite::Row) -> rusqlite::Result<ProductSupplier> {
    Ok(ProductSupplier {
        id: row.get(0)?,
        supplier_id: row.get(1)?,
        product_id: row.get(2)?,
        supplier_name: row.get(3)?,
        purchase_price_cents: row.get(4)?,
        last_purchase_price_cents: row.get(5)?,
    })
}

const SELECT_SUPPLIERS: &str = "
    SELECT sp.id, sp.supplier_id, sp.product_id, s.name,
           sp.purchase_price_cents, sp.last_purchase_price_cents
    FROM supplier_products sp
    JOIN suppliers s ON s.id = sp.supplier_id
";

pub fn listar_proveedores_de_producto(
    conn: &Connection,
    product_id: i64,
) -> Result<Vec<ProductSupplier>, String> {
    if !existe_producto(conn, product_id)? {
        return Err("Producto no encontrado.".into());
    }

    let mut stmt = conn
        .prepare(&format!("{SELECT_SUPPLIERS} WHERE sp.product_id = ?1"))
        .map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map([product_id], fila_a_supplier)
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(filas)
}

pub fn cambiar_proveedor(
    conn: &Connection,
    product_id: i64,
    cambio: &SupplierChange,
) -> Result<ProductSupplier, String> {
    if !existe_producto(conn, product_id)? {
        return Err("Producto no encontrado.".into());
    }

    // Validacion que hacia pydantic con Field(gt=0), con mensaje claro
    if cambio.purchase_price_cents <= 0 {
        return Err("El precio de compra debe ser mayor a 0.".into());
    }

    let proveedor_existe: bool = conn
        .query_row(
            "SELECT COUNT(*) FROM suppliers WHERE id = ?1",
            [cambio.supplier_id],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|e| e.to_string())?
        > 0;

    if !proveedor_existe {
        return Err("Proveedor no encontrado.".into());
    }

    let existente: Option<(i64, i64, i64)> = conn
        .query_row(
            "SELECT id, purchase_price_cents, last_purchase_price_cents
             FROM supplier_products
             WHERE product_id = ?1 AND supplier_id = ?2",
            params![product_id, cambio.supplier_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .map(Some)
        .or_else(|e| match e {
            rusqlite::Error::QueryReturnedNoRows => Ok(None),
            otro => Err(otro),
        })
        .map_err(|e| e.to_string())?;

    let sp_id = match existente {
        // Ya estaba asociado: el precio actual baja a last_ (snapshot
        // historico, igual que el oraculo)
        Some((id, precio_actual, _)) => {
            conn.execute(
                "UPDATE supplier_products
                 SET last_purchase_price_cents = ?1, purchase_price_cents = ?2
                 WHERE id = ?3",
                params![precio_actual, cambio.purchase_price_cents, id],
            )
            .map_err(|e| e.to_string())?;
            id
        }
        // Asociacion nueva: ambos precios arrancan iguales
        None => {
            conn.execute(
                "INSERT INTO supplier_products (supplier_id, product_id, purchase_price_cents, last_purchase_price_cents)
                 VALUES (?1, ?2, ?3, ?3)",
                params![cambio.supplier_id, product_id, cambio.purchase_price_cents],
            )
            .map_err(|e| e.to_string())?;
            conn.last_insert_rowid()
        }
    };

    if cambio.remove_previous_supplier
        && cambio.previous_supplier_id.is_some()
        && cambio.previous_supplier_id != Some(cambio.supplier_id)
    {
        let previous = cambio.previous_supplier_id.unwrap();
        let borrados = conn
            .execute(
                "DELETE FROM supplier_products WHERE product_id = ?1 AND supplier_id = ?2",
                params![product_id, previous],
            )
            .map_err(|e| e.to_string())?;

        if borrados == 0 {
            return Err(
                "El proveedor anterior no está asociado a este producto.".into()
            );
        }
    }

    conn.query_row(
        &format!("{SELECT_SUPPLIERS} WHERE sp.id = ?1"),
        [sp_id],
        fila_a_supplier,
    )
    .map_err(|e| e.to_string())
}

fn existe_producto(conn: &Connection, product_id: i64) -> Result<bool, String> {
    conn.query_row(
        "SELECT COUNT(*) FROM products WHERE id = ?1",
        [product_id],
        |row| row.get::<_, i64>(0),
    )
    .map(|n| n > 0)
    .map_err(|e| e.to_string())
}

// -----------------------------------------------------------------
// Imagen del producto
// -------------------------------------------------------------------

/// Puerto del POST /products/{id}/image. Diferencias con el oraculo:
/// 1) el archivo vive en el directorio de DATOS de la app (no en
///    storage/ relativo al cwd), 2) la db guarda la ruta RELATIVA
///    ("uploads/products/product_1.jpg") y el frontend la resuelve
///    con convertFileSrc (el oraculo guardaba la URL de FastAPI).
pub fn guardar_imagen(
    conn: &Connection,
    data_dir: &PathBuf,
    product_id: i64,
    bytes: &[u8],
) -> Result<Product, String> {
    if !existe_producto(conn, product_id)? {
        return Err("Producto no encontrado.".into());
    }

    let upload_dir = data_dir.join("uploads").join("products");
    fs::create_dir_all(&upload_dir)
        .map_err(|e| format!("No se pudo crear el directorio de imagenes: {e}"))?;

    let filename = format!("product_{product_id}.jpg");
    fs::write(upload_dir.join(&filename), bytes)
        .map_err(|e| format!("No se pudo escribir la imagen: {e}"))?;

    let ruta_relativa = format!("uploads/products/{filename}");
    conn.execute(
        "UPDATE products SET image = ?1, updated_at = ?2 WHERE id = ?3",
        params![ruta_relativa, ahora(), product_id],
    )
    .map_err(|e| e.to_string())?;

    producto_por_id(conn, product_id)
}

// ---------------------------------------------------------
// Comandos Tauri (lo que invoca el frontend)
// -----------------------------------------------------------

#[tauri::command]
pub fn get_products(state: State<AppState>) -> Result<Vec<Product>, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    listar_productos(&conn)
}

#[tauri::command]
pub fn suggest_product_code(name: String, state: State<AppState>) -> Result<String, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    generar_codigo_unico(&conn, &name)
}

#[tauri::command]
pub fn create_product(input: ProductInput, state: State<AppState>) -> Result<Product, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    crear_producto(&conn, &input)
}

#[tauri::command]
pub fn update_product(
    product_id: i64,
    input: ProductInput,
    state: State<AppState>,
) -> Result<Product, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    actualizar_producto(&conn, product_id, &input)
}

#[tauri::command]
pub fn delete_product(product_id: i64, state: State<AppState>) -> Result<String, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    eliminar_producto(&conn, product_id)
}

#[tauri::command]
pub fn get_product_suppliers(
    product_id: i64,
    state: State<AppState>,
) -> Result<Vec<ProductSupplier>, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    listar_proveedores_de_producto(&conn, product_id)
}

#[tauri::command]
pub fn change_product_supplier(
    product_id: i64,
    cambio: SupplierChange,
    state: State<AppState>,
) -> Result<ProductSupplier, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    cambiar_proveedor(&conn, product_id, &cambio)
}

#[tauri::command]
pub fn save_product_image(
    product_id: i64,
    bytes: Vec<u8>,
    app: AppHandle,
    state: State<AppState>,
) -> Result<Product, String> {
    let data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo resolver el directorio de datos: {e}"))?;

    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    guardar_imagen(&conn, &data_dir, product_id, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// db en memoria con esquema v1 + un proveedor de prueba
    fn db_de_prueba() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::tests::migrar_in_memory(&mut conn);
        conn.execute(
            "INSERT INTO suppliers (name) VALUES ('Distribuidora Nova')",
            [],
        )
        .unwrap();
        conn
    }

    fn input(nombre: &str, cents: i64) -> ProductInput {
        ProductInput {
            code: None,
            name: nombre.to_string(),
            brand: "BIC".to_string(),
            price_cents: cents,
            stock: 10,
            image: None,
        }
    }

    #[test]
    fn genera_codigos_como_el_oraculo() {
        let conn = db_de_prueba();

        // "Lapicera Azul BIC" -> LAP-AZU-BIC-001 (ejemplo del docstring del oraculo)
        assert_eq!(
            generar_codigo_unico(&conn, "Lapicera Azul BIC").unwrap(),
            "LAP-AZU-BIC-001"
        );
        // Acentos preservados (la regex del oraculo los incluye)
        assert_eq!(generar_codigo_base("Lápiz Rojo"), "LÁP-ROJ");

        crear_producto(&conn, &input("Lapicera Azul BIC", 500)).unwrap();
        assert_eq!(
            generar_codigo_unico(&conn, "Lapicera Azul BIC").unwrap(),
            "LAP-AZU-BIC-002",
            "el contador debe saltar codigos ya ocupados"
        );
    }

    #[test]
    fn crear_sin_codigo_lo_genera_y_rechaza_duplicados() {
        let conn = db_de_prueba();

        let p = crear_producto(&conn, &input("Lapicera Azul BIC", 500)).unwrap();
        assert_eq!(p.code, "LAP-AZU-BIC-001");
        assert_eq!(p.price_cents, 500);
        assert!(p.active);
        assert!(!p.created_at.is_empty());

        // Codigo explicito duplicado -> mismo mensaje del oraculo
        let dup = crear_producto(
            &conn,
            &ProductInput {
                code: Some("LAP-AZU-BIC-001".into()),
                name: "Otra cosa".into(),
                brand: "X".into(),
                price_cents: 100,
                stock: 1,
                image: None,
            },
        );
        assert_eq!(dup.unwrap_err(), "Ya existe un producto con ese código.");
    }

    #[test]
    fn actualizar_valida_codigo_y_producto_inexistente() {
        let conn = db_de_prueba();

        let a = crear_producto(&conn, &input("Producto A", 100)).unwrap();
        crear_producto(&conn, &input("Producto B", 200)).unwrap();

        // 404 del oraculo
        assert_eq!(
            actualizar_producto(&conn, 999, &input("Nada", 1)).unwrap_err(),
            "Producto no encontrado."
        );

        // Tomar el codigo de B con A -> duplicado
        let cambio = ProductInput {
            code: Some("PRO-B-001".into()),
            name: "Producto A editado".into(),
            brand: "BIC".into(),
            price_cents: 150,
            stock: 5,
            image: None,
        };
        assert_eq!(
            actualizar_producto(&conn, a.id, &cambio).unwrap_err(),
            "Ya existe un producto con ese código."
        );

        // Edit valido: mantener SU codigo
        let ok = ProductInput {
            code: Some(a.code.clone()),
            name: "Producto A editado".into(),
            brand: "BIC".into(),
            price_cents: 150,
            stock: 5,
            image: None,
        };
        let actualizado = actualizar_producto(&conn, a.id, &ok).unwrap();
        assert_eq!(actualizado.name, "Producto A editado");
        assert_eq!(actualizado.price_cents, 150);
    }

    #[test]
    fn eliminar_producto_de_la_db() {
        let conn = db_de_prueba();
        let p = crear_producto(&conn, &input("Temporal", 100)).unwrap();

        assert_eq!(
            eliminar_producto(&conn, p.id).unwrap(),
            "Producto eliminado correctamente."
        );
        assert_eq!(
            eliminar_producto(&conn, p.id).unwrap_err(),
            "Producto no encontrado."
        );
        assert!(listar_productos(&conn).unwrap().is_empty());
    }

    #[test]
    fn cambiar_proveedor_hace_snapshot_del_precio() {
        let conn = db_de_prueba();
        let p = crear_producto(&conn, &input("Regla 30cm", 1200)).unwrap();
        let supplier_id = conn.last_insert_rowid(); // el supplier de db_de_prueba

        // Asociacion nueva: ambos precios iguales
        let sp = cambiar_proveedor(
            &conn,
            p.id,
            &SupplierChange {
                supplier_id,
                purchase_price_cents: 800,
                remove_previous_supplier: false,
                previous_supplier_id: None,
            },
        )
        .unwrap();
        assert_eq!(sp.purchase_price_cents, 800);
        assert_eq!(sp.last_purchase_price_cents, 800);
        assert_eq!(sp.supplier_name, "Distribuidora Nova");

        // Segundo cambio: el precio anterior baja a last_
        let sp2 = cambiar_proveedor(
            &conn,
            p.id,
            &SupplierChange {
                supplier_id,
                purchase_price_cents: 950,
                remove_previous_supplier: false,
                previous_supplier_id: None,
            },
        )
        .unwrap();
        assert_eq!(sp2.purchase_price_cents, 950);
        assert_eq!(sp2.last_purchase_price_cents, 800);

        // Precio invalido (pydantic pedia > 0)
        assert_eq!(
            cambiar_proveedor(
                &conn,
                p.id,
                &SupplierChange {
                    supplier_id,
                    purchase_price_cents: 0,
                    remove_previous_supplier: false,
                    previous_supplier_id: None,
                }
            )
            .unwrap_err(),
            "El precio de compra debe ser mayor a 0."
        );

        assert_eq!(listar_proveedores_de_producto(&conn, p.id).unwrap().len(), 1);
        assert_eq!(
            listar_proveedores_de_producto(&conn, 999).unwrap_err(),
            "Producto no encontrado."
        );
    }

    #[test]
    fn quitar_proveedor_anterior_al_cambiar() {
        let conn = db_de_prueba();
        conn.execute("INSERT INTO suppliers (name) VALUES ('Proveedor 2')", [])
            .unwrap();
        let p = crear_producto(&conn, &input("Carpeta", 2500)).unwrap();

        let ids: Vec<i64> = conn
            .prepare("SELECT id FROM suppliers ORDER BY id")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();

        // Asocia proveedor 1...
        cambiar_proveedor(&conn, p.id, &SupplierChange {
            supplier_id: ids[0],
            purchase_price_cents: 100,
            remove_previous_supplier: false,
            previous_supplier_id: None,
        })
        .unwrap();

        // ...cambia al 2 pidiendo borrar al 1
        cambiar_proveedor(&conn, p.id, &SupplierChange {
            supplier_id: ids[1],
            purchase_price_cents: 200,
            remove_previous_supplier: true,
            previous_supplier_id: Some(ids[0]),
        })
        .unwrap();

        let restantes = listar_proveedores_de_producto(&conn, p.id).unwrap();
        assert_eq!(restantes.len(), 1);
        assert_eq!(restantes[0].supplier_id, ids[1]);

        // Pedir borrar un proveedor no asociado -> error del oraculo
        assert_eq!(
            cambiar_proveedor(&conn, p.id, &SupplierChange {
                supplier_id: ids[1],
                purchase_price_cents: 200,
                remove_previous_supplier: true,
                previous_supplier_id: Some(ids[0]),
            })
            .unwrap_err(),
            "El proveedor anterior no está asociado a este producto."
        );
    }

    #[test]
    fn guardar_imagen_escribe_archivo_y_ruta_relativa() {
        let conn = db_de_prueba();
        let p = crear_producto(&conn, &input("Marcador", 1500)).unwrap();

        let dir = std::env::temp_dir().join("tpos_img_test");
        let p_actualizado = guardar_imagen(&conn, &dir, p.id, b"jpg-falso").unwrap();

        let archivo = dir.join("uploads").join("products").join(format!("product_{}.jpg", p.id));
        assert_eq!(fs::read(&archivo).unwrap(), b"jpg-falso");
        assert_eq!(p_actualizado.image.as_deref(), Some("uploads/products/product_1.jpg"));

        let _ = fs::remove_dir_all(&dir);
    }
}
