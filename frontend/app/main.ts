import { renderWorkspace } from "../pages/Workspace/workspace";
import { renderLogin } from "../pages/Login/login";
import {
  getCurrentUser,
  logout
} from "../services/auth-service";
import { AUTH_LOGOUT_EVENT } from "../events/app-events";

// Muere checkBackend: no hay servidor al que conectar.
// La app arranca y pregunta la sesion directamente a Rust.

async function showApplication() {
  const currentUser = await getCurrentUser();

  if (currentUser) {
    renderWorkspace(currentUser.username);
    return;
  }

  renderLogin(showApplication);
}

window.addEventListener(AUTH_LOGOUT_EVENT, async () => {
  await logout();
  await showApplication();
});

window.addEventListener(
  "DOMContentLoaded",
  () => {
    showApplication();
  }
);
