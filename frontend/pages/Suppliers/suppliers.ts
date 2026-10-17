import {
  getSuppliers,
  createSupplier,
  updateSupplier,
  deleteSupplier,
  Supplier
} from "./suppliers-service";

import { showSuccessAlert, showConfirmAlert } from "../../services/notifications";
import { Modal } from "bootstrap";
import Swal from "sweetalert2";

// Puerto de la pagina de proveedores del oraculo. Diferencias:
// import estatico de bootstrap.Modal (antes import() dinamico) y los
// alert() nativos del catch se muestran con Swal incluyendo el mensaje
// real del backend (p. ej. el proveedor reservado).

let suppliers: Supplier[] = [];

let editingSupplierId: number | null = null;

let supplierModal: Modal | null = null;

function getSupplierModal(): Modal | null {
  const modalElement = document.querySelector("#supplierModal");

  if (!modalElement) return null;

  if (!supplierModal) {
    supplierModal = new Modal(modalElement);
  }

  return supplierModal;
}

export function renderSuppliersPage(): string {

  return `
    <div class="container-fluid">

      <div class="mb-4">

        <h1 class="mb-1">
          Proveedores
        </h1>

        <p class="text-muted mb-0">
          Registro y gestión de proveedores
        </p>

      </div>


      <div class="card">

        <div class="card-body">

          <div class="d-flex justify-content-between align-items-center mb-3">

            <h5 class="card-title mb-0">
              Proveedores
            </h5>

            <button
              type="button"
              class="btn btn-primary"
              id="btn-new-supplier"
            >
              <i class="bi bi-plus-lg"></i>
              Nuevo proveedor
            </button>

          </div>


          <div
            id="suppliers-container"
          >

            <p class="text-muted mb-0">
              Cargando proveedores...
            </p>

          </div>

        </div>

      </div>

      <!-- Modal Nuevo Proveedor -->
        <div
        class="modal fade"
        id="supplierModal"
        tabindex="-1"
        aria-labelledby="supplierModalLabel"
        aria-hidden="true"
        >

            <div class="modal-dialog modal-lg">

                <div class="modal-content">

                    <div class="modal-header">

                        <h5
                        class="modal-title"
                        id="supplierModalLabel"
                        >
                        Nuevo proveedor
                        </h5>

                        <button
                        type="button"
                        class="btn-close"
                        data-bs-dismiss="modal"
                        ></button>

                    </div>

                    <div class="modal-body">

                        <form id="supplier-form">

                        <div class="mb-3">

                            <label class="form-label">
                            Nombre del proveedor
                            </label>

                            <input
                            class="form-control"
                            id="supplier-name"
                            required
                            >

                        </div>

                        <div class="mb-3">

                            <label class="form-label">
                            Persona de contacto
                            </label>

                            <input
                            class="form-control"
                            id="supplier-contact"
                            >

                        </div>

                        <div class="row">

                            <div class="col-md-6 mb-3">

                            <label class="form-label">
                                Teléfono
                            </label>

                            <input
                            class="form-control"
                            id="supplier-phone"
                            >

                            </div>

                            <div class="col-md-6 mb-3">

                            <label class="form-label">
                                Email
                            </label>

                            <input
                            type="email"
                            class="form-control"
                            id="supplier-email"
                            >

                            </div>

                        </div>

                        <div class="mb-3">

                            <label class="form-label">
                            Dirección
                            </label>

                            <textarea
                            class="form-control"
                            id="supplier-address"
                            rows="2"
                            ></textarea>

                        </div>

                        </form>

                    </div>

                    <div class="modal-footer">

                        <button
                        class="btn btn-secondary"
                        data-bs-dismiss="modal"
                        >
                        Cancelar
                        </button>

                        <button
                        class="btn btn-success"
                        id="btn-save-supplier"
                        >
                        Guardar proveedor
                        </button>

                    </div>

                </div>

            </div>

        </div>

    </div>
  `;

}


async function loadSuppliers() {

  try {

    suppliers =
      await getSuppliers();

    renderSuppliersTable(
      suppliers
    );

  } catch (error) {

    console.error(
      "Error cargando proveedores:",
      error
    );

    const container =
      document.querySelector(
        "#suppliers-container"
      );

    if (container) {

      container.innerHTML = `
        <div class="alert alert-danger mb-0">
          No se pudieron cargar los proveedores.
        </div>
      `;

    }

  }

}

function renderSuppliersTable(lista: Supplier[]) {

  const container =
    document.querySelector(
      "#suppliers-container"
    );

  if (!container) return;

  if (lista.length === 0) {

    container.innerHTML = `

      <p class="text-muted mb-0">
        No hay proveedores registrados.
      </p>

    `;

    return;

  }

  container.innerHTML = `

    <div class="table-responsive">

      <table class="table table-hover align-middle">

        <thead>

          <tr>

            <th>Nombre</th>
            <th>Contacto</th>
            <th>Teléfono</th>
            <th>Email</th>
            <th>Dirección</th>
            <th>Acciones</th>

          </tr>

        </thead>

        <tbody>

          ${lista.map(
            (supplier) => `

              <tr>

                <td>
                  ${supplier.name}
                </td>

                <td>
                  ${supplier.contact_name || "—"}
                </td>

                <td>
                  ${supplier.phone || "—"}
                </td>

                <td>
                  ${supplier.email || "—"}
                </td>

                <td>
                  ${supplier.address || "—"}
                </td>

                <td>

                    <button
                        type="button"
                        class="btn btn-sm btn-primary btn-edit-supplier"
                        data-id="${supplier.id}"
                        title="Editar proveedor"
                    >
                        <i class="bi bi-pencil"></i>
                    </button>

                    <button
                        type="button"
                        class="btn btn-sm btn-danger btn-delete-supplier"
                        data-id="${supplier.id}"
                        title="Eliminar proveedor"
                    >
                        <i class="bi bi-trash"></i>
                    </button>

                </td>

              </tr>

            `
          ).join("")}

        </tbody>

      </table>

    </div>

  `;
}

function initSuppliersEvents() {


  // --------------------------------------------------
  // NUEVO PROVEEDOR
  // --------------------------------------------------

  const newButton =
    document.querySelector(
      "#btn-new-supplier"
    );

  if (!newButton) return;

  newButton.addEventListener(
    "click",
    async () => {

        editingSupplierId =
        null;


        const form =
        document.querySelector(
            "#supplier-form"
        ) as HTMLFormElement | null;

        if (form) {

        form.reset();

        }


        const modalTitle =
        document.querySelector(
            "#supplierModalLabel"
        );

        if (modalTitle) {

        modalTitle.textContent =
            "Nuevo proveedor";

        }


        const modal = getSupplierModal();

        if (!modal) return;

        modal.show();

    });


  // --------------------------------------------------
  // EDITAR / ELIMINAR PROVEEDOR
  // --------------------------------------------------

    const suppliersContainer =
        document.querySelector(
        "#suppliers-container"
        );

    if (suppliersContainer) {

        suppliersContainer.addEventListener(
        "click",
        async (event) => {

            const target =
            event.target as HTMLElement;

            const editButton =
            target.closest(
                ".btn-edit-supplier"
            ) as HTMLButtonElement | null;

            const deleteButton =
            target.closest(
                ".btn-delete-supplier"
            ) as HTMLButtonElement | null;

            if (!editButton && !deleteButton) {
            return;
            }

            if (deleteButton) {

                const supplierId =
                    Number(
                        deleteButton.getAttribute(
                            "data-id"
                        )
                    );

                const supplier =
                    suppliers.find(
                        (item) =>
                            item.id === supplierId
                    );

                if (!supplier) return;

                const confirmed =
                    await showConfirmAlert(
                        "Eliminar proveedor",
                        `¿Deseas eliminar al proveedor "${supplier.name}"?`
                    );

                if (!confirmed) return;

                try {

                    await deleteSupplier(
                        supplier.id
                    );

                    await showSuccessAlert(
                        "Proveedor eliminado",
                        "El proveedor se eliminó correctamente."
                    );

                    await loadSuppliers();

                } catch (error) {

                    console.error(
                        "Error eliminando proveedor:",
                        error
                    );

                    await Swal.fire({
                        icon: "error",
                        title: "No se pudo eliminar el proveedor",
                        text: error instanceof Error ? error.message : String(error)
                    });

                }

                return;
            }

            if (!editButton) {
                return;
            }

            const supplierId =
            Number(
                editButton.getAttribute(
                "data-id"
                )
            );


            const supplier =
            suppliers.find(
                (item) =>
                item.id === supplierId
            );

            if (!supplier) return;


            editingSupplierId =
            supplier.id;


            const nameInput =
            document.querySelector(
                "#supplier-name"
            ) as HTMLInputElement;

            const contactInput =
            document.querySelector(
                "#supplier-contact"
            ) as HTMLInputElement;

            const phoneInput =
            document.querySelector(
                "#supplier-phone"
            ) as HTMLInputElement;

            const emailInput =
            document.querySelector(
                "#supplier-email"
            ) as HTMLInputElement;

            const addressInput =
            document.querySelector(
                "#supplier-address"
            ) as HTMLTextAreaElement;


            nameInput.value =
            supplier.name ?? "";

            contactInput.value =
            supplier.contact_name ?? "";

            phoneInput.value =
            supplier.phone ?? "";

            emailInput.value =
            supplier.email ?? "";

            addressInput.value =
            supplier.address ?? "";


            const modalTitle =
            document.querySelector(
                "#supplierModalLabel"
            );

            if (modalTitle) {

            modalTitle.textContent =
            "Editar proveedor";

            }


            const modal = getSupplierModal();

            if (!modal) return;

            modal.show();

        }
        );

    }


  // --------------------------------------------------
  // GUARDAR PROVEEDOR
  // --------------------------------------------------

  const saveButton =
    document.querySelector(
      "#btn-save-supplier"
    );

  if (!saveButton) return;


  saveButton.addEventListener(
    "click",
    async () => {

      const supplier = {

        name:
          (
            document.querySelector(
              "#supplier-name"
            ) as HTMLInputElement
          ).value.trim(),

        contact_name:
          (
            document.querySelector(
              "#supplier-contact"
            ) as HTMLInputElement
          ).value.trim(),

        phone:
          (
            document.querySelector(
              "#supplier-phone"
            ) as HTMLInputElement
          ).value.trim(),

        email:
          (
            document.querySelector(
              "#supplier-email"
            ) as HTMLInputElement
          ).value.trim(),

        address:
          (
            document.querySelector(
              "#supplier-address"
            ) as HTMLTextAreaElement
          ).value.trim()

      };


      if (!supplier.name) {

        await Swal.fire({
          icon: "warning",
          title: "Datos inválidos",
          text: "El nombre del proveedor es obligatorio."
        });

        return;

      }


      try {

        if (
          editingSupplierId === null
        ) {

          await createSupplier(
            supplier
          );


          await showSuccessAlert(
            "Proveedor creado",
            "El proveedor se registró correctamente."
          );

        } else {

          await updateSupplier(
            editingSupplierId,
            supplier
          );


          await showSuccessAlert(
            "Proveedor actualizado",
            "El proveedor se actualizó correctamente."
          );

        }


        const modal = getSupplierModal();

        modal?.hide();


        (
          document.querySelector(
            "#supplier-form"
          ) as HTMLFormElement
        ).reset();

        editingSupplierId =
        null;

        await loadSuppliers();


      } catch (error) {

        console.error(
          "Error guardando proveedor:",
        error
        );


        await Swal.fire({
          icon: "error",
          title: "No se pudo guardar el proveedor",
          text: error instanceof Error ? error.message : String(error)
        });

      }

    }
  );

}

export async function initSuppliersPage() {

  await loadSuppliers();

  initSuppliersEvents();

}
