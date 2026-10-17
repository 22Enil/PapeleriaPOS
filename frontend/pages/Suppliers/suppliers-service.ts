import { invoke } from "@tauri-apps/api/core";

// Porte parcial del suppliers-service del oraculo: solo lo que la
// pagina de productos necesita (dropdown de proveedor del modal).
// El modulo suppliers completo llegara con su propio paso.

import { ProductSupplier, SupplierChange } from "../Products/products-service";

export interface Supplier {
  id: number;
  name: string;
  contact_name: string | null;
  phone: string | null;
  email: string | null;
  address: string | null;
}

export async function getSuppliers(): Promise<Supplier[]> {
  return await invoke<Supplier[]>("get_suppliers");
}

// Reexportados para que products.ts siga importandolos desde aqui,
// como en el oraculo.
export {
  getProductSuppliers,
  updateProductSupplier
} from "../Products/products-service";

export type { ProductSupplier, SupplierChange };
