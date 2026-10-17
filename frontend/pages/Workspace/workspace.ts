import { renderSidebar, initSidebarEvents } from "../../components/Sidebar/sidebar";
import { PAGE_CHANGE_EVENT } from "../../events/app-events";
import { renderProductsPage, loadProducts, initProductsEvents } from "../Products/products";
import { renderSalesPage, initSalesPage } from "../Sales/sales";
import { renderSuppliersPage, initSuppliersPage } from "../Suppliers/suppliers";
import { renderReportsPage, initReportsPage } from "../Reports/reports";

// Cascaron del workspace: cada modulo (sales, suppliers, reports)
// se conectara al PAGE_CHANGE_EVENT igual que en el oraculo Python.

let workspaceEventsInitialized = false;

function initWorkspaceEvents() {

  if (workspaceEventsInitialized) return;

  workspaceEventsInitialized = true;

  window.addEventListener(
    PAGE_CHANGE_EVENT,
    (event) => {

      const customEvent = event as CustomEvent;

      const page = customEvent.detail.page;

      const content =
        document.querySelector("#workspace-content");

      if (!content) return;

      if (page === "products") {
        content.innerHTML =
          renderProductsPage();
        loadProducts();
        initProductsEvents();

        return;
      }

      if (page === "sales") {
        content.innerHTML =
          renderSalesPage();
        initSalesPage();

        return;
      }

      if (page === "suppliers") {
        content.innerHTML =
          renderSuppliersPage();
        initSuppliersPage();

        return;
      }

      if (page === "reports") {
        content.innerHTML =
          renderReportsPage();
        initReportsPage();

        return;
      }

      content.textContent = `Página seleccionada: ${page}`;

    }
  );

}

export function renderWorkspace(username: string) {

  const appContainer = document.querySelector(".container");

  if (!appContainer) return;

  appContainer.innerHTML = `

    <div class="workspace">

      ${renderSidebar(username)}

      <main class="content">

        <div id="workspace-content">

          Área de trabajo

        </div>

      </main>

    </div>

  `;

  initSidebarEvents();

  initWorkspaceEvents();

}
