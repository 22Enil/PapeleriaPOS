mod auth;
mod db;
mod products;
mod purchases;
mod reports;
mod sales;
mod suppliers;

use std::sync::Mutex;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let conn = db::init(&app.handle())?;

            app.manage(auth::AppState {
                db: Mutex::new(conn),
                session: Mutex::new(None),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            auth::login,
            auth::get_session,
            auth::logout,
            products::get_products,
            products::suggest_product_code,
            products::create_product,
            products::update_product,
            products::delete_product,
            products::get_product_suppliers,
            products::change_product_supplier,
            products::save_product_image,
            suppliers::get_suppliers,
            suppliers::create_supplier,
            suppliers::update_supplier,
            suppliers::delete_supplier,
            sales::create_sale,
            purchases::create_purchase,
            reports::reporte_general_cmd,
            reports::reporte_ventas_operaciones_cmd,
            reports::reporte_ventas_evolucion_cmd,
            reports::reporte_ventas_por_producto_cmd,
            reports::reporte_ventas_por_usuario_cmd,
            reports::reporte_compras_operaciones_cmd,
            reports::reporte_compras_evolucion_cmd,
            reports::reporte_compras_por_producto_cmd,
            reports::reporte_compras_por_proveedor_cmd,
            reports::reporte_compras_por_usuario_cmd
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
