import { invoke } from "@tauri-apps/api/core";

// Puerto completo de suppliers-service.ts: fetch -> invoke.
// Los endpoints /suppliers/{id}/products/* del oraculo eran codigo
// muerto (ningun frontend los llamaba) y no se portan.

import { ProductSupplier, SupplierChange } from "../Products/products-service";

export interface Supplier {
  id: number;
  name: string;
  contact_name: string | null;
  phone: string | null;
  email: string | null;
  address: string | null;
}

export interface SupplierInput {
  name: string;
  contact_name: string;
  phone: string;
  email: string;
  address: string;
}

export async function getSuppliers(): Promise<Supplier[]> {
  return await invoke<Supplier[]>("get_suppliers");
}

export async function createSupplier(
  supplier: SupplierInput
): Promise<Supplier> {
  return await invoke<Supplier>("create_supplier", { input: supplier });
}

export async function updateSupplier(
  id: number,
  supplier: SupplierInput
): Promise<Supplier> {
  return await invoke<Supplier>("update_supplier", {
    supplierId: id,
    input: supplier
  });
}

export async function deleteSupplier(id: number): Promise<string> {
  return await invoke<string>("delete_supplier", { supplierId: id });
}

// Reexportados para que products.ts siga importandolos desde aqui,
// como en el oraculo.
export {
  getProductSuppliers,
  updateProductSupplier
} from "../Products/products-service";

export type { ProductSupplier, SupplierChange };
