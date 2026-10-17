# Registro de decisiones — papeleria-tpos

## Qué es este archivo

La memoria del proyecto. **Leerlo primero en cualquier sesión nueva** antes de tocar código: aquí vive el contexto que no está en el código.

## Estado del proyecto (2026-10-17)

Reescritura completa del POS de papelería. Antecesor: `../papeleria-pos`
(Tauri 2 + FastAPI/SQLAlchemy/Python), **congelado como oráculo** — lógica
correcta, pero el .exe empaquetado nunca funcionó porque Tauri no empaqueta
Python. Este proyecto es su sucesor: **un solo ejecutable, sin Python, sin
servidor HTTP, sin puertos ni CORS**.

**Los 6 módulos están hechos** (auth, products, sales, suppliers, purchases,
reports), 29 tests en `cargo test`, todo verificado contra el oráculo y con
datos reales migrados.

| Módulo | Commit que lo cerró | Notas |
|---|---|---|
| auth | 27338f0 | login/get_session/logout; sesión vive en Rust (AppState), bcrypt coste 12 compatible con hashes de Python |
| db/dinero | c9dd358 | migración v1 versionada (PRAGMA user_version): todas las columnas de dinero → INTEGER centavos |
| products | 0db7b3d + dabbe20 | 8 comandos; generador de códigos idéntico (acentos preservados); imágenes con convertFileSrc |
| sales | 988dbdd | create_sale transaccional (validar-todo → escribir); user_id de la sesión (el oráculo lo tenía quemado en 1) |
| suppliers | 786e5e5 | CRUD + protección del registro reservado "Sin proveedor" |
| purchases | 05ed2f8 + 4f4aab7 | compra transaccional; compra esporádica sin proveedor → registro reservado |
| reports | 5a72187 + 7cd9a3d | **módulo nuevo**: el oráculo solo tenía cascarón; capa de datos completa con agregaciones SQL |

## Stack y reglas vigentes

- Tauri 2 + Vanilla TS (frontend) + comandos Tauri + `rusqlite` (bundled) + `bcrypt` + `chrono`.
- **Dinero: SIEMPRE centavos enteros (i64/number)**. En SQLite no existen
  decimales exactos (NUMERIC es float64 disfrazado). El único punto del
  frontend que divide/multiplica por 100 es `frontend/services/money.ts`.
- Timestamps en formato SQLAlchemy (`%Y-%m-%d %H:%M:%S%.6f`, UTC naive) para
  que datos viejos y nuevos convivan en ORDER BY.
- La db vive en `%APPDATA%/com.papeleria.tpos/papeleria.db`; imágenes en
  `uploads/products/` del mismo directorio con ruta relativa en la db.
- Patrón de módulo Rust: funciones puras sobre `&Connection` (testeables con
  db en memoria vía `crate::db::tests::migrar_in_memory`) + comandos Tauri
  delgados. El lock del Mutex vive DENTRO del comando (macro `con_conn!` en
  reports.rs — un MutexGuard no puede escapar de un helper).
- Transacciones: patrón validar-todo-primero → escribir-después; soltar la
  transacción sin commit = rollback.
- Items de venta/compra congelan nombre y precio (snapshot): los reportes no
  cambian porque después se renombre un producto.
- **Compra sin proveedor** (decisión de negocio): `supplier_id: null` se
  resuelve en Rust contra el registro reservado "Sin proveedor" (sembrado en
  cada arranque, no editable ni eliminable). El reservado nunca valida
  asociación ni actualiza precios. Precio > 0 siempre obligatorio.
- `fetch` del oráculo → `invoke`; el user_id nunca lo manda el frontend.

## Protocolo de trabajo acordado

- Por pasos con commits pequeños; "sin romper nada": cada paso compila y
  deja la app funcional antes del siguiente.
- El agente porta el código completo con comentarios en español marcando
  diferencias contra el oráculo; el usuario revisa, pregunta y verifica
  manualmente cada módulo antes de cerrarlo.
- Decisiones de negocio (alcance, comportamiento): acordar ANTES de
  programar, formato objetivo/alcance/formato breve.
- `tauri dev` corriendo recompila y relanza al guardar archivos Rust: los
  cambios (incluidas migraciones) se aplican sobre la db real al instante.

## Pendientes

1. **Verificación manual de reports por parte del usuario** (último módulo).
2. **Distribución**: `npm run tauri build` → instalador único. El objetivo
   original del proyecto. Luego actualizar este archivo con el cierre.
3. Backlog diferido: gráficas para reportes (acordado "después"), activar el
   buscador de la página de ventas (decorativo, como en el oráculo), páginas
   Dashboard/Usuarios/Configuración del sidebar (placeholders).

## Oráculo

`../papeleria-pos` congelado (git limpio, db fuera del control de versiones).
Para comparar comportamientos: `conda activate pos-tauri` y levantar su
backend. Su `DECISIONES.md` registra la historia completa de decisiones.
