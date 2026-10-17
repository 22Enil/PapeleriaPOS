use rusqlite::{Connection, Result as SqlResult};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::auth::AppState;

// MODULO NUEVO — el oraculo nunca lo construyo: su pagina de reportes
// era un cascaron con controles funcionales y KPIs de mentira ("$0.00"
// escritos en el HTML), sin endpoints ni consultas. Aqui se implementa
// la capa de datos que le faltaba, siguiendo los analisis que sus
// propios botones anunciaban. Todas las agregaciones en centavos i64.
//
// Los nombres de producto/proveedor salen de los SNAPSHOTS congelados
// en los items (no de las tablas vivas): un reporte no cambia porque
// despues se renombre un producto — decision de disenio del oraculo.

const FILTRO_FECHA: &str = "date(created_at) BETWEEN date(?1) AND date(?2)";

#[derive(Serialize, Debug, PartialEq)]
pub struct ReporteGeneral {
    pub ventas_cents: i64,
    pub compras_cents: i64,
    pub balance_cents: i64,
    pub inventario_cents: i64,
}

#[derive(Serialize, Debug)]
pub struct Operacion {
    pub id: i64,
    pub fecha: String,
    pub usuario: String,
    pub items: i64,
    pub total_cents: i64,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct PuntoEvolucion {
    pub periodo: String,
    pub operaciones: i64,
    pub total_cents: i64,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct FilaProducto {
    pub nombre: String,
    pub cantidad: i64,
    pub total_cents: i64,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct FilaUsuario {
    pub usuario: String,
    pub operaciones: i64,
    pub total_cents: i64,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct FilaProveedor {
    pub proveedor: String,
    pub cantidad: i64,
    pub total_cents: i64,
}

/// Agrupacion temporal. Opciones del select del oraculo:
/// Anual / Mensual (default) / Semanal. %W = semana del ano (lunes).
fn formato_periodo(agrupacion: &str) -> &'static str {
    match agrupacion {
        "Anual" => "%Y",
        "Semanal" => "%Y-W%W",
        _ => "%Y-%m",
    }
}

pub fn reporte_general(
    conn: &Connection,
    fecha_inicio: &str,
    fecha_fin: &str,
) -> Result<ReporteGeneral, String> {
    let ventas: i64 = conn
        .query_row(
            &format!("SELECT COALESCE(SUM(total_cents), 0) FROM sales WHERE {FILTRO_FECHA}"),
            [fecha_inicio, fecha_fin],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    let compras: i64 = conn
        .query_row(
            &format!("SELECT COALESCE(SUM(total_cents), 0) FROM purchases WHERE {FILTRO_FECHA}"),
            [fecha_inicio, fecha_fin],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Valor del inventario SIEMPRE al dia de hoy (no por periodo):
    // es el stock actual valorizado a precio de venta
    let inventario: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(price_cents * stock), 0) FROM products WHERE active = 1",
            [],
            |r| r.get(0),
        )
        .map_err(|e| e.to_string())?;

    Ok(ReporteGeneral {
        ventas_cents: ventas,
        compras_cents: compras,
        balance_cents: ventas - compras,
        inventario_cents: inventario,
    })
}

fn listar_operaciones(
    conn: &Connection,
    tabla: &str,
    fecha_inicio: &str,
    fecha_fin: &str,
) -> Result<Vec<Operacion>, String> {
    // "sales" -> sale_items/sale_id; "purchases" -> purchase_items/purchase_id
    let (tabla_items, fk) = if tabla == "sales" {
        ("sale_items", "sale_id")
    } else {
        ("purchase_items", "purchase_id")
    };

    // tabla/fk solo vienen de literales del codigo, nunca del cliente
    let sql = format!(
        "SELECT t.id, t.created_at, u.username,
                (SELECT COUNT(*) FROM {tabla_items} i WHERE i.{fk} = t.id),
                t.total_cents
         FROM {tabla} t
         JOIN users u ON u.id = t.user_id
         WHERE date(t.created_at) BETWEEN date(?1) AND date(?2)
         ORDER BY t.id"
    );

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map([fecha_inicio, fecha_fin], |row| {
            Ok(Operacion {
                id: row.get(0)?,
                fecha: row.get(1)?,
                usuario: row.get(2)?,
                items: row.get(3)?,
                total_cents: row.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(filas)
}

pub fn reporte_ventas_operaciones(
    conn: &Connection,
    fecha_inicio: &str,
    fecha_fin: &str,
) -> Result<Vec<Operacion>, String> {
    listar_operaciones(conn, "sales", fecha_inicio, fecha_fin)
}

pub fn reporte_compras_operaciones(
    conn: &Connection,
    fecha_inicio: &str,
    fecha_fin: &str,
) -> Result<Vec<Operacion>, String> {
    listar_operaciones(conn, "purchases", fecha_inicio, fecha_fin)
}

fn evolucion(
    conn: &Connection,
    tabla: &str,
    fecha_inicio: &str,
    fecha_fin: &str,
    agrupacion: &str,
) -> Result<Vec<PuntoEvolucion>, String> {
    let fmt = formato_periodo(agrupacion);

    let sql = format!(
        "SELECT strftime('{fmt}', created_at) AS periodo,
                COUNT(*),
                SUM(total_cents)
         FROM {tabla}
         WHERE {FILTRO_FECHA}
         GROUP BY periodo
         ORDER BY periodo"
    );

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map([fecha_inicio, fecha_fin], |row| {
            Ok(PuntoEvolucion {
                periodo: row.get(0)?,
                operaciones: row.get(1)?,
                total_cents: row.get::<_, Option<i64>>(2)?.unwrap_or(0),
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(filas)
}

pub fn reporte_ventas_evolucion(
    conn: &Connection,
    fecha_inicio: &str,
    fecha_fin: &str,
    agrupacion: &str,
) -> Result<Vec<PuntoEvolucion>, String> {
    evolucion(conn, "sales", fecha_inicio, fecha_fin, agrupacion)
}

pub fn reporte_compras_evolucion(
    conn: &Connection,
    fecha_inicio: &str,
    fecha_fin: &str,
    agrupacion: &str,
) -> Result<Vec<PuntoEvolucion>, String> {
    evolucion(conn, "purchases", fecha_inicio, fecha_fin, agrupacion)
}

fn por_producto(
    conn: &Connection,
    tabla_items: &str,
    fecha_inicio: &str,
    fecha_fin: &str,
) -> Result<Vec<FilaProducto>, String> {
    // sale_items se une a sales (FK sale_id); purchase_items a purchases
    let (tabla_padre, fk) = if tabla_items == "sale_items" {
        ("sales", "sale_id")
    } else {
        ("purchases", "purchase_id")
    };

    let sql = format!(
        "SELECT i.product_name AS nombre,
                SUM(i.quantity) AS cantidad,
                SUM(i.subtotal_cents) AS total
         FROM {tabla_items} i
         JOIN {tabla_padre} t ON t.id = i.{fk}
         WHERE date(t.created_at) BETWEEN date(?1) AND date(?2)
         GROUP BY nombre
         ORDER BY total DESC"
    );

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map([fecha_inicio, fecha_fin], |row| {
            Ok(FilaProducto {
                nombre: row.get(0)?,
                cantidad: row.get::<_, Option<i64>>(1)?.unwrap_or(0),
                total_cents: row.get::<_, Option<i64>>(2)?.unwrap_or(0),
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(filas)
}

pub fn reporte_ventas_por_producto(
    conn: &Connection,
    fecha_inicio: &str,
    fecha_fin: &str,
) -> Result<Vec<FilaProducto>, String> {
    por_producto(conn, "sale_items", fecha_inicio, fecha_fin)
}

pub fn reporte_compras_por_producto(
    conn: &Connection,
    fecha_inicio: &str,
    fecha_fin: &str,
) -> Result<Vec<FilaProducto>, String> {
    por_producto(conn, "purchase_items", fecha_inicio, fecha_fin)
}

fn por_usuario(
    conn: &Connection,
    tabla: &str,
    fecha_inicio: &str,
    fecha_fin: &str,
) -> Result<Vec<FilaUsuario>, String> {
    let sql = format!(
        "SELECT u.username AS usuario,
                COUNT(*) AS operaciones,
                SUM(t.total_cents) AS total
         FROM {tabla} t
         JOIN users u ON u.id = t.user_id
         WHERE {FILTRO_FECHA}
         GROUP BY usuario
         ORDER BY total DESC"
    );

    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map([fecha_inicio, fecha_fin], |row| {
            Ok(FilaUsuario {
                usuario: row.get(0)?,
                operaciones: row.get(1)?,
                total_cents: row.get::<_, Option<i64>>(2)?.unwrap_or(0),
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(filas)
}

pub fn reporte_ventas_por_usuario(
    conn: &Connection,
    fecha_inicio: &str,
    fecha_fin: &str,
) -> Result<Vec<FilaUsuario>, String> {
    por_usuario(conn, "sales", fecha_inicio, fecha_fin)
}

pub fn reporte_compras_por_usuario(
    conn: &Connection,
    fecha_inicio: &str,
    fecha_fin: &str,
) -> Result<Vec<FilaUsuario>, String> {
    por_usuario(conn, "purchases", fecha_inicio, fecha_fin)
}

/// Por proveedor usa el SNAPSHOT supplier_name de los items: las
/// compras esporadicas aparecen como "Sin proveedor" sin casos
/// especiales (decision de negocio del modulo purchases).
pub fn reporte_compras_por_proveedor(
    conn: &Connection,
    fecha_inicio: &str,
    fecha_fin: &str,
) -> Result<Vec<FilaProveedor>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT i.supplier_name AS proveedor,
                    SUM(i.quantity) AS cantidad,
                    SUM(i.subtotal_cents) AS total
             FROM purchase_items i
             JOIN purchases t ON t.id = i.purchase_id
             WHERE date(t.created_at) BETWEEN date(?1) AND date(?2)
             GROUP BY proveedor
             ORDER BY total DESC",
        )
        .map_err(|e| e.to_string())?;

    let filas = stmt
        .query_map([fecha_inicio, fecha_fin], |row| {
            Ok(FilaProveedor {
                proveedor: row.get(0)?,
                cantidad: row.get::<_, Option<i64>>(1)?.unwrap_or(0),
                total_cents: row.get::<_, Option<i64>>(2)?.unwrap_or(0),
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(filas)
}

// -----------------------------------------------------------
// Comandos Tauri
// -------------------------------------------------------------

/// El lock vive DENTRO del comando (el guard no puede escapar de la
/// funcion: presta del parametro state). Cada comando lo invoca y pasa
/// &conn a la funcion pura.
macro_rules! con_conn {
    ($state:ident, $cuerpo:expr) => {{
        let conn = $state
            .db
            .lock()
            .map_err(|_| "Error de base de datos".to_string())?;
        $cuerpo(&conn)
    }};
}

#[tauri::command]
pub fn reporte_general_cmd(
    fecha_inicio: String,
    fecha_fin: String,
    state: State<AppState>,
) -> Result<ReporteGeneral, String> {
    con_conn!(state, |conn| reporte_general(conn, &fecha_inicio, &fecha_fin))
}

#[tauri::command]
pub fn reporte_ventas_operaciones_cmd(
    fecha_inicio: String,
    fecha_fin: String,
    state: State<AppState>,
) -> Result<Vec<Operacion>, String> {
    con_conn!(state, |conn| reporte_ventas_operaciones(conn, &fecha_inicio, &fecha_fin))
}

#[tauri::command]
pub fn reporte_ventas_evolucion_cmd(
    fecha_inicio: String,
    fecha_fin: String,
    agrupacion: String,
    state: State<AppState>,
) -> Result<Vec<PuntoEvolucion>, String> {
    con_conn!(state, |conn| reporte_ventas_evolucion(conn, &fecha_inicio, &fecha_fin, &agrupacion))
}

#[tauri::command]
pub fn reporte_ventas_por_producto_cmd(
    fecha_inicio: String,
    fecha_fin: String,
    state: State<AppState>,
) -> Result<Vec<FilaProducto>, String> {
    con_conn!(state, |conn| reporte_ventas_por_producto(conn, &fecha_inicio, &fecha_fin))
}

#[tauri::command]
pub fn reporte_ventas_por_usuario_cmd(
    fecha_inicio: String,
    fecha_fin: String,
    state: State<AppState>,
) -> Result<Vec<FilaUsuario>, String> {
    con_conn!(state, |conn| reporte_ventas_por_usuario(conn, &fecha_inicio, &fecha_fin))
}

#[tauri::command]
pub fn reporte_compras_operaciones_cmd(
    fecha_inicio: String,
    fecha_fin: String,
    state: State<AppState>,
) -> Result<Vec<Operacion>, String> {
    con_conn!(state, |conn| reporte_compras_operaciones(conn, &fecha_inicio, &fecha_fin))
}

#[tauri::command]
pub fn reporte_compras_evolucion_cmd(
    fecha_inicio: String,
    fecha_fin: String,
    agrupacion: String,
    state: State<AppState>,
) -> Result<Vec<PuntoEvolucion>, String> {
    con_conn!(state, |conn| reporte_compras_evolucion(conn, &fecha_inicio, &fecha_fin, &agrupacion))
}

#[tauri::command]
pub fn reporte_compras_por_producto_cmd(
    fecha_inicio: String,
    fecha_fin: String,
    state: State<AppState>,
) -> Result<Vec<FilaProducto>, String> {
    con_conn!(state, |conn| reporte_compras_por_producto(conn, &fecha_inicio, &fecha_fin))
}

#[tauri::command]
pub fn reporte_compras_por_proveedor_cmd(
    fecha_inicio: String,
    fecha_fin: String,
    state: State<AppState>,
) -> Result<Vec<FilaProveedor>, String> {
    con_conn!(state, |conn| reporte_compras_por_proveedor(conn, &fecha_inicio, &fecha_fin))
}

#[tauri::command]
pub fn reporte_compras_por_usuario_cmd(
    fecha_inicio: String,
    fecha_fin: String,
    state: State<AppState>,
) -> Result<Vec<FilaUsuario>, String> {
    con_conn!(state, |conn| reporte_compras_por_usuario(conn, &fecha_inicio, &fecha_fin))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Datos conocidos: 2 ventas (agosto y septiembre), 1 compra con
    /// item real y item esporadico, inventario valorizable.
    fn db_de_prueba() -> Connection {
        let mut conn = Connection::open_in_memory().unwrap();
        crate::db::tests::migrar_in_memory(&mut conn);

        conn.execute_batch("
            INSERT INTO users (username, password) VALUES ('ana', 'x'), ('beto', 'x');

            INSERT INTO suppliers (id, name) VALUES (3, 'Distribuidora');

            INSERT INTO products (code, name, brand, price_cents, stock, active) VALUES
              ('A', 'Lapiz', 'BIC', 500, 10, 1),
              ('B', 'Regla', 'Norma', 1200, 2, 1),
              ('C', 'Inactivo', 'X', 9900, 50, 0);

            -- Venta 1: agosto, ana, 2x Lapiz = 1000
            INSERT INTO sales (id, user_id, created_at, total_cents) VALUES (1, 1, '2026-08-05 10:00:00.000000', 1000);
            INSERT INTO sale_items (sale_id, product_id, product_name, quantity, unit_price_cents, subtotal_cents)
              VALUES (1, 1, 'Lapiz', 2, 500, 1000);

            -- Venta 2: septiembre, beto, 1x Regla = 1200
            INSERT INTO sales (id, user_id, created_at, total_cents) VALUES (2, 2, '2026-09-12 16:30:00.000000', 1200);
            INSERT INTO sale_items (sale_id, product_id, product_name, quantity, unit_price_cents, subtotal_cents)
              VALUES (2, 2, 'Regla', 1, 1200, 1200);

            -- Compra: agosto, ana; item real (Distribuidora) + esporadico
            INSERT INTO purchases (id, user_id, created_at, total_cents) VALUES (1, 1, '2026-08-20 12:00:00.000000', 7000);
            INSERT INTO purchase_items (purchase_id, product_id, product_name, supplier_id, supplier_name, quantity, unit_price_cents, subtotal_cents) VALUES
              (1, 1, 'Lapiz', 3, 'Distribuidora', 20, 300, 6000),
              (1, 2, 'Regla', NULL, 'Sin proveedor', 1, 1000, 1000);
        ")
        .unwrap();

        conn
    }

    #[test]
    fn reporte_general_suma_periodo_e_inventario_actual() {
        let conn = db_de_prueba();

        let r = reporte_general(&conn, "2026-08-01", "2026-09-30").unwrap();

        assert_eq!(r.ventas_cents, 2200); // 1000 + 1200
        assert_eq!(r.compras_cents, 7000);
        assert_eq!(r.balance_cents, 2200 - 7000);

        // Inventario: productos activos unicamente (C inactivo excluido)
        // Lapiz 10 x 500 + Regla 2 x 1200 = 7400
        assert_eq!(r.inventario_cents, 7400);

        // Filtro por fecha: solo agosto
        let agosto = reporte_general(&conn, "2026-08-01", "2026-08-31").unwrap();
        assert_eq!(agosto.ventas_cents, 1000);
        assert_eq!(agosto.compras_cents, 7000);
    }

    #[test]
    fn evolucion_agrupa_por_periodo() {
        let conn = db_de_prueba();

        let mensual = reporte_ventas_evolucion(&conn, "2026-08-01", "2026-09-30", "Mensual").unwrap();
        assert_eq!(
            mensual,
            vec![
                PuntoEvolucion { periodo: "2026-08".into(), operaciones: 1, total_cents: 1000 },
                PuntoEvolucion { periodo: "2026-09".into(), operaciones: 1, total_cents: 1200 },
            ]
        );

        let anual = reporte_ventas_evolucion(&conn, "2026-08-01", "2026-09-30", "Anual").unwrap();
        assert_eq!(anual.len(), 1);
        assert_eq!(anual[0].total_cents, 2200);
    }

    #[test]
    fn operaciones_listan_con_usuario_y_items() {
        let conn = db_de_prueba();

        let ventas = reporte_ventas_operaciones(&conn, "2026-08-01", "2026-09-30").unwrap();
        assert_eq!(ventas.len(), 2);
        assert_eq!(ventas[0].usuario, "ana");
        assert_eq!(ventas[0].items, 1);
        assert_eq!(ventas[1].total_cents, 1200);

        let compras = reporte_compras_operaciones(&conn, "2026-08-01", "2026-08-31").unwrap();
        assert_eq!(compras.len(), 1);
        assert_eq!(compras[0].items, 2);
    }

    #[test]
    fn por_producto_y_usuario_ordenan_por_total() {
        let conn = db_de_prueba();

        let productos = reporte_ventas_por_producto(&conn, "2026-08-01", "2026-09-30").unwrap();
        assert_eq!(productos[0].nombre, "Regla"); // 1200 > 1000
        assert_eq!(productos[1].cantidad, 2);

        let usuarios = reporte_ventas_por_usuario(&conn, "2026-08-01", "2026-09-30").unwrap();
        assert_eq!(usuarios[0].usuario, "beto");
        assert_eq!(usuarios[1].operaciones, 1);
    }

    #[test]
    fn por_proveedor_incluye_sin_proveedor_del_snapshot() {
        let conn = db_de_prueba();

        let filas = reporte_compras_por_proveedor(&conn, "2026-08-01", "2026-08-31").unwrap();

        assert_eq!(filas[0].proveedor, "Distribuidora");
        assert_eq!(filas[0].total_cents, 6000);
        assert_eq!(filas[1].proveedor, "Sin proveedor");
        assert_eq!(filas[1].cantidad, 1);
        assert_eq!(filas[1].total_cents, 1000);
    }
}
