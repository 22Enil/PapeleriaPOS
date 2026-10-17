use std::fs;
use std::path::PathBuf;

use rusqlite::Connection;
use tauri::AppHandle;
use tauri::Manager;

const SCHEMA: &str = include_str!("schema.sql");
const INDEXES: &str = include_str!("indexes.sql");
const MIGRATION_0001_PRE: &str = include_str!("migrations/0001_rename_old.sql");
const MIGRATION_0001_POST: &str = include_str!("migrations/0001_copy_and_drop.sql");

const SCHEMA_VERSION: i64 = 1;

/// Abre (o crea) papeleria.db en el directorio de datos de la app
/// (%APPDATA%/com.papeleria.tpos en Windows) y deja el esquema al dia.
///
/// Diferencia con el oraculo Python: alla la ruta era relativa al
/// directorio donde corriera uvicorn; aqui siempre es el directorio
/// de datos del usuario, escribible y estable.
pub fn init(app: &AppHandle) -> Result<Connection, String> {
    let data_dir: PathBuf = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("No se pudo resolver el directorio de datos: {e}"))?;

    fs::create_dir_all(&data_dir)
        .map_err(|e| format!("No se pudo crear el directorio de datos: {e}"))?;

    let db_path = data_dir.join("papeleria.db");

    let mut conn = Connection::open(&db_path)
        .map_err(|e| format!("No se pudo abrir la base de datos: {e}"))?;

    migrate(&mut conn)?;

    // Dato por defecto que el oraculo sembraba en cada arranque
    crate::suppliers::inicializar_datos_por_defecto(&conn)?;

    Ok(conn)
}

/// Runner de migraciones versionado con PRAGMA user_version
/// (el contador de version de esquema que trae SQLite).
///
/// version 0 + tabla products con columna `price`  -> db del oraculo:
///     migracion 0001 (renombra, crea esquema v1, convierte a centavos)
/// version 0 sin tablas                             -> instalacion nueva:
///     solo schema + indices
/// version 1                                        -> al dia
fn migrate(conn: &mut Connection) -> Result<(), String> {
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|e| format!("Error leyendo la version del esquema: {e}"))?;

    if version > SCHEMA_VERSION {
        return Err(format!(
            "La base de datos es de una version mas nueva ({version}) que la app ({SCHEMA_VERSION})"
        ));
    }

    if version == SCHEMA_VERSION {
        return Ok(());
    }

    let tenia_esquema_viejo = tiene_columna(conn, "products", "price");

    let tx = conn
        .transaction()
        .map_err(|e| format!("Error iniciando migracion: {e}"))?;

    if tenia_esquema_viejo {
        tx.execute_batch(MIGRATION_0001_PRE)
            .map_err(|e| format!("Error en migracion 0001 (pre): {e}"))?;
    }

    tx.execute_batch(SCHEMA)
        .map_err(|e| format!("Error creando el esquema: {e}"))?;
    tx.execute_batch(INDEXES)
        .map_err(|e| format!("Error creando indices: {e}"))?;

    if tenia_esquema_viejo {
        tx.execute_batch(MIGRATION_0001_POST)
            .map_err(|e| format!("Error en migracion 0001 (post): {e}"))?;
    }

    tx.pragma_update(None, "user_version", SCHEMA_VERSION)
        .map_err(|e| format!("Error fijando la version del esquema: {e}"))?;

    tx.commit().map_err(|e| format!("Error confirmando la migracion: {e}"))?;

    Ok(())
}

fn tiene_columna(conn: &Connection, tabla: &str, columna: &str) -> bool {
    conn.query_row(
        "SELECT COUNT(*) FROM pragma_table_info(?1) WHERE name = ?2",
        [tabla, columna],
        |row| row.get::<_, i64>(0),
    )
    .map(|n| n > 0)
    .unwrap_or(false)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Helper para otros modulos de tests: db en memoria con esquema v1.
    pub fn migrar_in_memory(conn: &mut Connection) {
        migrate(conn).expect("la migracion de prueba no debe fallar");
    }

    /// DDL que genero SQLAlchemy en el oraculo Python (papeleria-pos),
    /// tal como vive en el papeleria.db real: dinero en FLOAT/NUMERIC.
    const ESQUEMA_ORACULO: &str = "
        CREATE TABLE users (
            id INTEGER NOT NULL, username VARCHAR, password VARCHAR, PRIMARY KEY (id)
        );
        CREATE TABLE suppliers (
            id INTEGER NOT NULL, name VARCHAR NOT NULL, contact_name VARCHAR,
            phone VARCHAR, email VARCHAR, address VARCHAR, PRIMARY KEY (id)
        );
        CREATE TABLE products (
            id INTEGER NOT NULL, code VARCHAR, name VARCHAR, brand VARCHAR,
            price FLOAT, stock INTEGER, image VARCHAR, active BOOLEAN,
            created_at DATETIME, updated_at DATETIME, PRIMARY KEY (id)
        );
        CREATE TABLE supplier_products (
            id INTEGER NOT NULL, supplier_id INTEGER NOT NULL, product_id INTEGER NOT NULL,
            purchase_price NUMERIC(10, 2) NOT NULL, last_purchase_price NUMERIC(10, 2) NOT NULL,
            PRIMARY KEY (id),
            CONSTRAINT uq_supplier_product UNIQUE (supplier_id, product_id),
            FOREIGN KEY(supplier_id) REFERENCES suppliers (id),
            FOREIGN KEY(product_id) REFERENCES products (id)
        );
        CREATE TABLE sales (
            id INTEGER NOT NULL, user_id INTEGER NOT NULL, created_at DATETIME NOT NULL,
            total NUMERIC(10, 2) NOT NULL, PRIMARY KEY (id),
            FOREIGN KEY(user_id) REFERENCES users (id)
        );
        CREATE TABLE sale_items (
            id INTEGER NOT NULL, sale_id INTEGER NOT NULL, product_id INTEGER,
            product_name VARCHAR NOT NULL, quantity INTEGER NOT NULL,
            unit_price NUMERIC(10, 2) NOT NULL, subtotal NUMERIC(10, 2) NOT NULL,
            PRIMARY KEY (id),
            FOREIGN KEY(sale_id) REFERENCES sales (id),
            FOREIGN KEY(product_id) REFERENCES products (id) ON DELETE SET NULL
        );
        CREATE TABLE purchases (
            id INTEGER NOT NULL, user_id INTEGER NOT NULL, created_at DATETIME NOT NULL,
            total NUMERIC(10, 2) NOT NULL, PRIMARY KEY (id),
            FOREIGN KEY(user_id) REFERENCES users (id)
        );
        CREATE TABLE purchase_items (
            id INTEGER NOT NULL, purchase_id INTEGER NOT NULL, product_id INTEGER,
            product_name VARCHAR NOT NULL, supplier_id INTEGER, supplier_name VARCHAR NOT NULL,
            quantity INTEGER NOT NULL, unit_price NUMERIC(10, 2) NOT NULL,
            subtotal NUMERIC(10, 2) NOT NULL, PRIMARY KEY (id),
            FOREIGN KEY(purchase_id) REFERENCES purchases (id),
            FOREIGN KEY(product_id) REFERENCES products (id) ON DELETE SET NULL,
            FOREIGN KEY(supplier_id) REFERENCES suppliers (id) ON DELETE SET NULL
        );
    ";

    #[test]
    fn instalacion_nueva_crea_esquema_v1_con_centavos() {
        let mut conn = Connection::open_in_memory().unwrap();

        migrate(&mut conn).unwrap();

        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).unwrap(),
            1
        );
        assert!(tiene_columna(&conn, "products", "price_cents"));
        assert!(tiene_columna(&conn, "sales", "total_cents"));
        assert!(!tiene_columna(&conn, "products", "price"));
    }

    #[test]
    fn migra_db_del_oraculo_convirtiendo_dinero_a_centavos() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(ESQUEMA_ORACULO).unwrap();

        // Dinero con casos exigentes: .5 exacto, artefacto de float
        // (0.1+0.2) y centavos reales (999.99).
        conn.execute_batch("
            INSERT INTO users VALUES (1, 'admin', 'x');
            INSERT INTO suppliers VALUES (1, 'Prov', NULL, NULL, NULL, NULL);
            INSERT INTO products VALUES (1, 'P001', 'Lapiz', 'Norma', 12.5, 100, NULL, 1, NULL, NULL);
            INSERT INTO products VALUES (2, 'P002', 'Borrador', 'Norma', 0.30000000000000004, 50, NULL, 1, NULL, NULL);
            INSERT INTO products VALUES (3, 'P003', 'Set premium', 'Faber', 999.99, 5, NULL, 1, NULL, NULL);
            INSERT INTO supplier_products VALUES (1, 1, 1, 10.0, 9.5);
            INSERT INTO sales VALUES (1, 1, '2026-01-01', 160.0);
            INSERT INTO sale_items VALUES (1, 1, 1, 'Lapiz', 2, 12.5, 25.0);
            INSERT INTO purchases VALUES (1, 1, '2026-01-02', 99.0);
            INSERT INTO purchase_items VALUES (1, 1, 1, 'Lapiz', 1, 'Prov', 10, 10.0, 100.0);
        ")
        .unwrap();

        migrate(&mut conn).unwrap();

        // Conversion exacta a centavos
        let precios: Vec<i64> = conn
            .prepare("SELECT price_cents FROM products ORDER BY id")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(precios, vec![1250, 30, 99999]);

        // El resto del dinero tambien migra
        assert_eq!(
            conn.query_row("SELECT purchase_price_cents, last_purchase_price_cents FROM supplier_products", [], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
            }).unwrap(),
            (1000, 950)
        );
        assert_eq!(
            conn.query_row("SELECT total_cents FROM sales", [], |r| r.get::<_, i64>(0)).unwrap(),
            16000
        );
        assert_eq!(
            conn.query_row("SELECT unit_price_cents, subtotal_cents FROM sale_items", [], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?))
            }).unwrap(),
            (1250, 2500)
        );
        assert_eq!(
            conn.query_row("SELECT total_cents FROM purchases", [], |r| r.get::<_, i64>(0)).unwrap(),
            9900
        );

        // Sin rastro del esquema viejo y version al dia
        assert!(!tiene_columna(&conn, "products", "price"));
        assert_eq!(
            conn.query_row("PRAGMA user_version", [], |r| r.get::<_, i64>(0)).unwrap(),
            1
        );

        // La migracion es idempotente por version: re-migrar no hace nada
        migrate(&mut conn).unwrap();
        assert_eq!(
            conn.query_row("SELECT COUNT(*) FROM products", [], |r| r.get::<_, i64>(0)).unwrap(),
            3
        );
    }
}
