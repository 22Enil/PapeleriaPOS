import { invoke } from "@tauri-apps/api/core";

export interface AuthUser {
  user_id: number;
  username: string;
}

// Diferencia con el oraculo Python: los fetch a FastAPI
// (http://127.0.0.1:8000/api/login) se vuelven invoke directo
// al backend Rust embebido. Sin red, sin puertos, sin CORS.

export async function login(
  username: string,
  password: string
): Promise<AuthUser> {
  return await invoke<AuthUser>("login", {
    username,
    password
  });
}

// Sustituye al getCurrentUser que leia sessionStorage:
// la sesion vive en el estado de la app Rust.
export async function getCurrentUser(): Promise<AuthUser | null> {
  return await invoke<AuthUser | null>("get_session");
}

export async function logout(): Promise<void> {
  await invoke("logout");
}
