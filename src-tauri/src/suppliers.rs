use rusqlite::Connection;
use serde::Serialize;
use tauri::State;

use crate::auth::AppState;

// Porte parcial del modulo suppliers: solo el listado que consume el
// modal de productos. El CRUD completo de proveedores llega con su paso.

#[derive(Serialize, Debug)]
pub struct Supplier {
    pub id: i64,
    pub name: String,
    pub contact_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
}

pub fn listar_suppliers(conn: &Connection) -> Result<Vec<Supplier>, String> {
    let mut stmt = conn
        .prepare("SELECT id, name, contact_name, phone, email, address FROM suppliers ORDER BY id")
        .map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map([], |row| {
            Ok(Supplier {
                id: row.get(0)?,
                name: row.get(1)?,
                contact_name: row.get(2)?,
                phone: row.get(3)?,
                email: row.get(4)?,
                address: row.get(5)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(filas)
}

#[tauri::command]
pub fn get_suppliers(state: State<AppState>) -> Result<Vec<Supplier>, String> {
    let conn = state.db.lock().map_err(|_| "Error de base de datos".to_string())?;
    listar_suppliers(&conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lista_proveedores() {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::tests::migrar_in_memory(&mut conn);

        conn.execute("INSERT INTO suppliers (name) VALUES ('Prov A')", [])
            .unwrap();

        let lista = listar_suppliers(&conn).unwrap();
        assert_eq!(lista.len(), 1);
        assert_eq!(lista[0].name, "Prov A");
        assert_eq!(lista[0].contact_name, None);
    }
}
