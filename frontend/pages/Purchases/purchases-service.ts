import { invoke } from "@tauri-apps/api/core";

// Puerto de purchases-service.ts: fetch -> invoke, dinero en centavos
// y SIN user_id (lo aporta la sesion en Rust; el oraculo lo leia de
// un sessionStorage falsificable).

export interface PurchaseItemInput {
  product_id: number;
  supplier_id: number | null;
  quantity: number;
  unit_price_cents: number;
}

export interface PurchaseItemResponse {
  id: number;
  purchase_id: number;
  product_id: number;
  product_name: string;
  supplier_id: number;
  supplier_name: string;
  quantity: number;
  unit_price_cents: number;
  subtotal_cents: number;
}

export interface PurchaseResponse {
  id: number;
  user_id: number;
  created_at: string;
  total_cents: number;
  items: PurchaseItemResponse[];
}

export async function createPurchase(
  items: PurchaseItemInput[]
): Promise<PurchaseResponse> {
  return await invoke<PurchaseResponse>("create_purchase", { items });
}
