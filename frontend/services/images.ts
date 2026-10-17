import { convertFileSrc } from "@tauri-apps/api/core";
import { appDataDir } from "@tauri-apps/api/path";
import productPlaceholder from "../assets/images/product-placeholder.png";

// Resolucion de imagenes de producto: la db guarda rutas relativas
// ("uploads/products/x.jpg") y el protocolo asset de Tauri las sirve
// con convertFileSrc. En el oraculo era API_URL + path de FastAPI.

let imageBaseDir = "";

export async function ensureImageBase(): Promise<void> {
  if (imageBaseDir) return;

  const dir = await appDataDir();
  imageBaseDir =
    dir.endsWith("/") || dir.endsWith("\\") ? dir : dir + "/";
}

export function getProductImage(image: string | null): string {
  if (!image || !imageBaseDir) {
    return productPlaceholder;
  }

  return convertFileSrc(imageBaseDir + image);
}
