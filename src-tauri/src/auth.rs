use std::sync::Mutex;

use rusqlite::Connection;
use serde::Serialize;
use tauri::State;

/// Estado global de la app: la conexion a SQLite y la sesion activa.
///
/// Diferencia con el oraculo Python: alla la "sesion" era un
/// sessionStorage del navegador que cualquiera podia escribir;
/// aqui vive en memoria del proceso Rust y solo los comandos la cambian.
pub struct AppState {
    pub db: Mutex<Connection>,
    pub session: Mutex<Option<SessionInfo>>,
}

#[derive(Clone, Serialize)]
pub struct SessionInfo {
    pub user_id: i64,
    pub username: String,
}

/// Puerto del POST /api/login del oraculo (backend/api/routes/auth.py).
/// Mismos mensajes de error para que el frontend no note la diferencia.
#[tauri::command]
pub fn login(
    username: String,
    password: String,
    state: State<AppState>,
) -> Result<SessionInfo, String> {
    let conn = state
        .db
        .lock()
        .map_err(|_| "Error accediendo a la base de datos".to_string())?;

    let row = conn
        .query_row(
            "SELECT id, username, password FROM users WHERE username = ?1",
            [&username],
            |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?, row.get::<_, String>(2)?)),
        )
        .map_err(|_| "Usuario o contraseña incorrectos".to_string())?;

    let (user_id, db_username, hashed) = row;

    // bcrypt con coste 12, igual que passlib en Python: los hashes
    // de papeleria.db migran tal cual y verifican sin cambios.
    let ok = bcrypt::verify(&password, &hashed)
        .map_err(|_| "Credenciales incorrectas".to_string())?;

    if !ok {
        return Err("Credenciales incorrectos".to_string());
    }

    let session = SessionInfo {
        user_id,
        username: db_username,
    };

    *state
        .session
        .lock()
        .map_err(|_| "Error de estado de sesion".to_string())? = Some(session.clone());

    Ok(session)
}

/// Sustituye al getCurrentUser que leia sessionStorage.
#[tauri::command]
pub fn get_session(state: State<AppState>) -> Option<SessionInfo> {
    state
        .session
        .lock()
        .ok()
        .and_then(|s| s.clone())
}

#[tauri::command]
pub fn logout(state: State<AppState>) -> Result<(), String> {
    *state
        .session
        .lock()
        .map_err(|_| "Error de estado de sesion".to_string())? = None;

    Ok(())
}

#[cfg(test)]
mod tests {
    /// El hash real del usuario 'admin' generado por passlib (Python)
    /// en papeleria.db. Si este test pasa, el nuevo backend Rust lee
    /// la base migrada tal cual, sin re-hashear nada.
    #[test]
    fn verifica_hash_del_oraculo_python() {
        let hash = "$2b$12$K4cMjbmaMwcSo78SJB2gBO7Xrox26qA2lquHN5GVXHbobe6rgitxa";

        assert!(bcrypt::verify("Prueba123", hash).unwrap());
        assert!(!bcrypt::verify("Incorrecta123", hash).unwrap());
    }
}
