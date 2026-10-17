import { invoke } from "@tauri-apps/api/core";

// Puerto de products-service.ts del oraculo: cada fetch a FastAPI
// es ahora un invoke al comando Rust equivalente. El dinero viaja
// en centavos (price -> price_cents).

export interface Product {
  id: number;
  code: string;
  name: string;
  brand: string;
  price_cents: number;
  stock: number;
  image: string | null;
  active: boolean;
  created_at: string;
  updated_at: string;
}

export interface ProductInput {
  code: string;
  name: string;
  brand: string;
  price_cents: number;
  stock: number;
  image: string | null;
}

export interface ProductSupplier {
  id: number;
  supplier_id: number;
  product_id: number;
  supplier_name: string;
  purchase_price_cents: number;
  last_purchase_price_cents: number;
}

export interface SupplierChange {
  supplier_id: number;
  purchase_price_cents: number;
  remove_previous_supplier: boolean;
  previous_supplier_id: number | null;
}

export async function getProducts(): Promise<Product[]> {
  try {
    return await invoke<Product[]>("get_products");
  } catch (error) {
    console.error("Error obteniendo productos:", error);
    return [];
  }
}

export async function createProduct(product: ProductInput): Promise<Product> {
  return await invoke<Product>("create_product", { input: product });
}

export async function updateProduct(
  id: number,
  product: ProductInput
): Promise<Product> {
  return await invoke<Product>("update_product", {
    productId: id,
    input: product
  });
}

export async function deleteProduct(id: number): Promise<string> {
  return await invoke<string>("delete_product", { productId: id });
}

export async function suggestProductCode(name: string): Promise<string> {
  return await invoke<string>("suggest_product_code", { name });
}

// Antes era multipart/FormData a FastAPI; ahora los bytes del archivo
// cruzan directo al comando Rust que los escribe en el directorio de datos.
export async function uploadProductImage(
  productId: number,
  file: File
): Promise<Product> {
  const bytes = new Uint8Array(await file.arrayBuffer());

  return await invoke<Product>("save_product_image", {
    productId,
    bytes
  });
}

export async function getProductSuppliers(
  productId: number
): Promise<ProductSupplier[]> {
  try {
    return await invoke<ProductSupplier[]>("get_product_suppliers", {
      productId
    });
  } catch (error) {
    console.error("Error obteniendo proveedores del producto:", error);
    return [];
  }
}

export async function updateProductSupplier(
  productId: number,
  cambio: SupplierChange
): Promise<ProductSupplier> {
  return await invoke<ProductSupplier>("change_product_supplier", {
    productId,
    cambio
  });
}
