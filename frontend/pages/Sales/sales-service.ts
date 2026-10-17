import { invoke } from "@tauri-apps/api/core";

// Puerto de sales-service.ts: fetch -> invoke. Ya no envia user_id:
// el comando lo toma de la sesion real en Rust (en el oraculo venia
// quemado en 1 dentro de sales.ts).

import { Product } from "../Products/products-service";

export interface SaleItemInput {
  product_id: number;
  quantity: number;
}

export interface SaleItemResponse {
  id: number;
  product_id: number | null;
  product_name: string;
  quantity: number;
  unit_price_cents: number;
  subtotal_cents: number;
}

export interface SaleResponse {
  id: number;
  user_id: number;
  created_at: string;
  total_cents: number;
  items: SaleItemResponse[];
}

export async function createSale(
  items: SaleItemInput[]
): Promise<SaleResponse> {
  return await invoke<SaleResponse>("create_sale", { items });
}

// Reexport para que sales.ts siga importando getProducts desde aqui,
// como en el oraculo.
export { getProducts } from "../Products/products-service";
export type { Product };
