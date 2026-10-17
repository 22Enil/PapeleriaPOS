import "./sidebar.css";
import { renderUserInfo } from "../UserInfo/user-info";
import { emitPageChange, emitLogout } from "../../events/app-events";

// Diferencia con el oraculo Python: el sidebar recibe el nombre del
// usuario en sesion real (antes "Juan Pérez" estaba quemado) y gana
// un boton de cerrar sesion que no existia.

export function renderSidebar(username: string) {

  return `
    <aside class="sidebar">


      <div class="sidebar-header">

        <button
            type="button"
            class="sidebar-toggle"
            id="sidebar-toggle"
            title="Mostrar u ocultar menú"
        >
          <i class="bi bi-list"></i>
        </button>

        <div class="sidebar-brand">
            <h2>POS Papelería</h2>
        </div>

        ${renderUserInfo(username)}

      </div>


      <nav class="sidebar-menu">

        <button data-page="dashboard">
            <i class="bi bi-speedometer2"></i>
            <span>Dashboard</span>
        </button>

        <button data-page="sales">
            <i class="bi bi-cart3"></i>
            <span>Ventas</span>
        </button>

        <button data-page="products">
            <i class="bi bi-box-seam"></i>
            <span>Productos</span>
        </button>

        <button data-page="suppliers">
            <i class="bi bi-truck"></i>
            <span>Proveedores</span>
        </button>

        <button data-page="reports">
            <i class="bi bi-speedometer2"></i>
            <span>Reportes</span>
        </button>

        <button data-page="users">
            <i class="bi bi-people"></i>
            <span>Usuarios</span>
        </button>

        <button data-page="settings">
            <i class="bi bi-gear"></i>
            <span>Configuración</span>
        </button>

        <button id="sidebar-logout">
            <i class="bi bi-box-arrow-left"></i>
            <span>Cerrar sesión</span>
        </button>

      </nav>

    </aside>
  `;
}

export function initSidebarEvents() {

  const sidebar =
      document.querySelector(
          ".sidebar"
      );

  const toggle =
      document.querySelector(
          "#sidebar-toggle"
      );

  if (sidebar && toggle) {

    toggle.addEventListener(
        "click",
        () => {

          sidebar.classList.toggle(
              "collapsed"
          );

        }
    );

  }

  const logoutButton =
      document.querySelector(
          "#sidebar-logout"
      );

  logoutButton?.addEventListener(
      "click",
      () => {
        emitLogout();
      }
  );

  const buttons = document.querySelectorAll<HTMLElement>(
    ".sidebar-menu button[data-page]"
  );

  buttons.forEach(button => {

    button.addEventListener("click", () => {

      const page = button.dataset.page;

      if (page) {
        emitPageChange(page);
      }

    });

  });

}
