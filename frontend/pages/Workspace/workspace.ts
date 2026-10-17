import { renderSidebar, initSidebarEvents } from "../../components/Sidebar/sidebar";
import { PAGE_CHANGE_EVENT } from "../../events/app-events";

// Version inicial del workspace: cascaron con sidebar + area de
// contenido. Cada modulo futuro (sales, products, suppliers,
// reports) se conectara al PAGE_CHANGE_EVENT igual que en el
// oraculo Python (frontend/pages/Workspace/workspace.ts).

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
