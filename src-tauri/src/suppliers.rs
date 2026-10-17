use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::auth::AppState;

// Puerto del CRUD de proveedores (backend/api/routes/supplier.py).
// NOTA: los endpoints /suppliers/{id}/products/* del oraculo (asociar
// productos desde el lado del proveedor) eran codigo muerto — ningun
// frontend los llamaba; la asociacion producto-proveedor vive en el
// modulo products (change_product_supplier) y ya esta portada.

/// Registro reservado del sistema: existe desde el arranque y no se
// puede editar ni eliminar (misma regla que el oraculo).
pub const PROVEEDOR_RESERVADO: &str = "Sin proveedor";

#[derive(Serialize, Debug)]
pub struct Supplier {
    pub id: i64,
    pub name: String,
    pub contact_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
}

/// Equivalente a SupplierCreate del oraculo.
#[derive(Deserialize, Debug)]
pub struct SupplierInput {
    pub name: String,
    pub contact_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
}

/// Siembra el proveedor reservado "Sin proveedor" si no existe
/// (puerto de backend/services/initialization_service.py, que el
/// oraculo ejecutaba en cada arranque).
pub fn inicializar_datos_por_defecto(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "INSERT INTO suppliers (name)
         SELECT ?1
         WHERE NOT EXISTS (SELECT 1 FROM suppliers WHERE name = ?1)",
        [PROVEEDOR_RESERVADO],
    )
    .map_err(|e| e.to_string())?;

    Ok(())
}

fn fila_a_supplier(row: &rusqlite::Row) -> rusqlite::Result<Supplier> {
    Ok(Supplier {
        id: row.get(0)?,
        name: row.get(1)?,
        contact_name: row.get(2)?,
        phone: row.get(3)?,
        email: row.get(4)?,
        address: row.get(5)?,
    })
}

const SELECT_SUPPLIER: &str =
    "SELECT id, name, contact_name, phone, email, address FROM suppliers";

pub fn listar_suppliers(conn: &Connection) -> Result<Vec<Supplier>, String> {
    let mut stmt = conn
        .prepare(&format!("{SELECT_SUPPLIER} ORDER BY id"))
        .map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map([], fila_a_supplier)
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(filas)
}

fn existe_nombre(conn: &Connection, nombre: &str, excluir_id: Option<i64>) -> Result<bool, String> {
    conn.query_row(
        "SELECT COUNT(*) FROM suppliers WHERE name = ?1 AND (?2 IS NULL OR id != ?2)",
        params![nombre, excluir_id],
        |row| row.get::<_, i64>(0),
    )
    .map(|n| n > 0)
    .map_err(|e| e.to_string())
}

fn supplier_por_id(conn: &Connection, supplier_id: i64) -> Result<Supplier, String> {
    conn.query_row(
        &format!("{SELECT_SUPPLIER} WHERE id = ?1"),
        [supplier_id],
        fila_a_supplier,
    )
    .map_err(|_| "Proveedor no encontrado.".to_string())
}

pub fn crear_supplier(conn: &Connection, input: &SupplierInput) -> Result<Supplier, String> {
    let nombre = input.name.trim();

    if nombre.is_empty() {
        return Err("El nombre del proveedor es obligatorio.".into());
    }

    if existe_nombre(conn, nombre, None)? {
        return Err("Ya existe un proveedor con ese nombre.".into());
    }

    conn.execute(
        "INSERT INTO suppliers (name, contact_name, phone, email, address) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![nombre, input.contact_name, input.phone, input.email, input.address],
    )
    .map_err(|e| e.to_string())?;

    supplier_por_id(conn, conn.last_insert_rowid())
}

pub fn actualizar_supplier(
    conn: &Connection,
    supplier_id: i64,
    input: &SupplierInput,
) -> Result<Supplier, String> {
    let actual = supplier_por_id(conn, supplier_id)?;

    if actual.name == PROVEEDOR_RESERVADO {
        return Err(format!(
            "El proveedor '{PROVEEDOR_RESERVADO}' es un registro reservado del sistema."
        ));
    }

    let nombre = input.name.trim();

    if nombre.is_empty() {
        return Err("El nombre del proveedor es obligatorio.".into());
    }

    if existe_nombre(conn, nombre, Some(supplier_id))? {
        return Err("Ya existe un proveedor con ese nombre.".into());
    }

    conn.execute(
        "UPDATE suppliers SET name = ?1, contact_name = ?2, phone = ?3, email = ?4, address = ?5
         WHERE id = ?6",
        params![nombre, input.contact_name, input.phone, input.email, input.address, supplier_id],
    )
    .map_err(|e| e.to_string())?;

    supplier_por_id(conn, supplier_id)
}

pub fn eliminar_supplier(conn: &Connection, supplier_id: i64) -> Result<String, String> {
    let actual = supplier_por_id(conn, supplier_id)?;

    if actual.name == PROVEEDOR_RESERVADO {
        return Err(format!(
            "El proveedor '{PROVEEDOR_RESERVADO}' es un registro reservado del sistema."
        ));
    }

    conn.execute("DELETE FROM suppliers WHERE id = ?1", [supplier_id])
        .map_err(|e| e.to_string())?;

    Ok("Proveedor eliminado correctamente.".into())
}

// ---------------------------------------------------------
// Comandos Tauri
// -----------------------------------------------------------

#[tauri::command]
pub fn get_suppliers(state: State<AppState>) -> Result<Vec<Supplier>, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    listar_suppliers(&conn)
}

#[tauri::command]
pub fn create_supplier(input: SupplierInput, state: State<AppState>) -> Result<Supplier, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    crear_supplier(&conn, &input)
}

#[tauri::command]
pub fn update_supplier(
    supplier_id: i64,
    input: SupplierInput,
    state: State<AppState>,
) -> Result<Supplier, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    actualizar_supplier(&conn, supplier_id, &input)
}

#[tauri::command]
pub fn delete_supplier(supplier_id: i64, state: State<AppState>) -> Result<String, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    eliminar_supplier(&conn, supplier_id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::tests::migrar_in_memory(&mut conn);
        inicializar_datos_por_defecto(&conn).unwrap();
        conn
    }

    fn input(nombre: &str) -> SupplierInput {
        SupplierInput {
            name: nombre.to_string(),
            contact_name: Some("Carlos".into()),
            phone: Some("4431234567".into()),
            email: Some("x@y.com".into()),
            address: Some("Morelia".into()),
        }
    }

    #[test]
    fn siembra_el_proveedor_reservado_una_sola_vez() {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::tests::migrar_in_memory(&mut conn);

        inicializar_datos_por_defecto(&conn).unwrap();
        inicializar_datos_por_defecto(&conn).unwrap();

        let total: i64 = conn
            .query_row("SELECT COUNT(*) FROM suppliers WHERE name = 'Sin proveedor'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(total, 1);
    }

    #[test]
    fn crud_con_validaciones_del_oraculo() {
        let conn = db();

        // Crear
        let s = crear_supplier(&conn, &input("Distribuidora Nova")).unwrap();
        assert!(s.id > 0);

        // Nombre duplicado
        assert_eq!(
            crear_supplier(&conn, &input("Distribuidora Nova")).unwrap_err(),
            "Ya existe un proveedor con ese nombre."
        );

        // Editar: mismo nombre en otro proveedor
        crear_supplier(&conn, &input("Otro")).unwrap();
        assert_eq!(
            actualizar_supplier(&conn, s.id, &input("Otro")).unwrap_err(),
            "Ya existe un proveedor con ese nombre."
        );

        // Editar valido
        let editado = actualizar_supplier(&conn, s.id, &input("Distribuidora Nova Centro")).unwrap();
        assert_eq!(editado.name, "Distribuidora Nova Centro");

        // Eliminar
        assert_eq!(
            eliminar_supplier(&conn, s.id).unwrap(),
            "Proveedor eliminado correctamente."
        );
        assert_eq!(
            eliminar_supplier(&conn, s.id).unwrap_err(),
            "Proveedor no encontrado."
        );
    }

    #[test]
    fn el_proveedor_reservado_no_se_toca() {
        let conn = db();

        let reservado = listar_suppliers(&conn)
            .unwrap()
            .into_iter()
            .find(|s| s.name == PROVEEDOR_RESERVADO)
            .unwrap();

        assert_eq!(
            actualizar_supplier(&conn, reservado.id, &input("Nuevo nombre")).unwrap_err(),
            "El proveedor 'Sin proveedor' es un registro reservado del sistema."
        );

        assert_eq!(
            eliminar_supplier(&conn, reservado.id).unwrap_err(),
            "El proveedor 'Sin proveedor' es un registro reservado del sistema."
        );
    }

    #[test]
    fn nombre_vacio_se_rechaza() {
        let conn = db();
        assert_eq!(
            crear_supplier(&conn, &input("   ")).unwrap_err(),
            "El nombre del proveedor es obligatorio."
        );
    }
}
