import { invoke } from "@tauri-apps/api/core";

// Capa de datos de reportes (modulo nuevo: el oraculo no la tenia).
// Todo en centavos; el rango de fechas viaja como YYYY-MM-DD.

import { centsToPesos } from "../../services/money";

export interface ReporteGeneral {
  ventas_cents: number;
  compras_cents: number;
  balance_cents: number;
  inventario_cents: number;
}

export interface Operacion {
  id: number;
  fecha: string;
  usuario: string;
  items: number;
  total_cents: number;
}

export interface PuntoEvolucion {
  periodo: string;
  operaciones: number;
  total_cents: number;
}

export interface FilaProducto {
  nombre: string;
  cantidad: number;
  total_cents: number;
}

export interface FilaUsuario {
  usuario: string;
  operaciones: number;
  total_cents: number;
}

export interface FilaProveedor {
  proveedor: string;
  cantidad: number;
  total_cents: number;
}

export async function getReporteGeneral(
  fechaInicio: string,
  fechaFin: string
): Promise<ReporteGeneral> {
  return await invoke("reporte_general_cmd", {
    fechaInicio,
    fechaFin
  });
}

export async function getReporteVentasOperaciones(
  fechaInicio: string,
  fechaFin: string
): Promise<Operacion[]> {
  return await invoke("reporte_ventas_operaciones_cmd", {
    fechaInicio,
    fechaFin
  });
}

export async function getReporteVentasEvolucion(
  fechaInicio: string,
  fechaFin: string,
  agrupacion: string
): Promise<PuntoEvolucion[]> {
  return await invoke("reporte_ventas_evolucion_cmd", {
    fechaInicio,
    fechaFin,
    agrupacion
  });
}

export async function getReporteVentasPorProducto(
  fechaInicio: string,
  fechaFin: string
): Promise<FilaProducto[]> {
  return await invoke("reporte_ventas_por_producto_cmd", {
    fechaInicio,
    fechaFin
  });
}

export async function getReporteVentasPorUsuario(
  fechaInicio: string,
  fechaFin: string
): Promise<FilaUsuario[]> {
  return await invoke("reporte_ventas_por_usuario_cmd", {
    fechaInicio,
    fechaFin
  });
}

export async function getReporteComprasOperaciones(
  fechaInicio: string,
  fechaFin: string
): Promise<Operacion[]> {
  return await invoke("reporte_compras_operaciones_cmd", {
    fechaInicio,
    fechaFin
  });
}

export async function getReporteComprasEvolucion(
  fechaInicio: string,
  fechaFin: string,
  agrupacion: string
): Promise<PuntoEvolucion[]> {
  return await invoke("reporte_compras_evolucion_cmd", {
    fechaInicio,
    fechaFin,
    agrupacion
  });
}

export async function getReporteComprasPorProducto(
  fechaInicio: string,
  fechaFin: string
): Promise<FilaProducto[]> {
  return await invoke("reporte_compras_por_producto_cmd", {
    fechaInicio,
    fechaFin
  });
}

export async function getReporteComprasPorProveedor(
  fechaInicio: string,
  fechaFin: string
): Promise<FilaProveedor[]> {
  return await invoke("reporte_compras_por_proveedor_cmd", {
    fechaInicio,
    fechaFin
  });
}

export async function getReporteComprasPorUsuario(
  fechaInicio: string,
  fechaFin: string
): Promise<FilaUsuario[]> {
  return await invoke("reporte_compras_por_usuario_cmd", {
    fechaInicio,
    fechaFin
  });
}

export { centsToPesos };
