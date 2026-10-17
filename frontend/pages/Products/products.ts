import {
  getProducts,
  createProduct,
  updateProduct,
  deleteProduct,
  suggestProductCode,
  uploadProductImage,
  Product,
  ProductSupplier
} from "./products-service";
import { getSuppliers, getProductSuppliers, updateProductSupplier } from "../Suppliers/suppliers-service";
import { normalizeText, capitalizeText } from "../../services/text-utils";
import { centsToPesos, centsToInput, pesosToCents } from "../../services/money";
import productPlaceholder from "../../assets/images/product-placeholder.png";
import { convertFileSrc } from "@tauri-apps/api/core";
import { appDataDir } from "@tauri-apps/api/path";
import { Modal } from "bootstrap";
import Swal from "sweetalert2";
import "./products.css";

// Puerto de la pagina de productos del oraculo, SIN el modo compra
// (carrito/abastecimiento): esa parte depende del modulo purchases y
// se agregara en su paso. Diferencias clave marcadas con comentarios.

let productsCache: Product[] = [];
let editingProductId: number | null = null;
let originalSupplierId: number | null = null;
let currentProductSuppliers: ProductSupplier[] = [];
let currentSortColumn = "";
let currentSortDirection: "asc" | "desc" = "asc";
let productModal: Modal | null = null;
let codeGeneratedAutomatically = false;
let currentProductImage: string | null = null;
let productsViewMode: "table" | "cards" = "table";

// Base del directorio de datos para resolver imagenes: la db guarda
// rutas relativas ("uploads/products/x.jpg") y el protocolo asset de
// Tauri las sirve con convertFileSrc. En el oraculo era API_URL + path.
let imageBaseDir = "";

async function ensureImageBase(): Promise<void> {
  if (imageBaseDir) return;

  const dir = await appDataDir();
  imageBaseDir =
    dir.endsWith("/") || dir.endsWith("\\") ? dir : dir + "/";
}

function imageSrc(image: string | null): string {
  if (!image || !imageBaseDir) {
    return productPlaceholder;
  }

  return convertFileSrc(imageBaseDir + image);
}

export function renderProductsPage() {

  return `

    <div class="products-page">

      <!-- Encabezado -->
      <div class="mb-4">

        <h1 class="mb-1">
          Productos
        </h1>

        <p class="text-muted mb-0">
          Gestión del catálogo de productos
        </p>

      </div>

      <!-- Acciones -->
      <div
        class="d-flex justify-content-between align-items-center mb-4 gap-3"
      >

        <div class="d-flex gap-2">

          <button
            class="btn btn-primary"
            id="btn-new-product"
          >
            Nuevo Producto
          </button>

          <div class="btn-group">

            <button class="btn btn-primary" id="btn-view-table">
              Tabla
            </button>

            <button class="btn btn-outline-primary" id="btn-view-cards">
              Tarjetas
            </button>

          </div>

        </div>

        <div style="max-width: 300px; width: 100%;">

          <input
            type="text"
            class="form-control"
            id="product-search"
            placeholder="Buscar producto..."
          >

        </div>

      </div>

      <!-- Tabla -->
      <div class="card">

        <div class="card-body">
          <div class="products-table-container">

            <table class="table table-hover align-middle">

              <thead class="products-table-header">

                <tr>
                  <th>#</th>
                  <th data-sort="code" data-title="Código"> Código ↕</th>
                  <th data-sort="name" data-title="Nombre"> Nombre ↕</th>
                  <th data-sort="brand" data-title="Marca"> Marca ↕</th>
                  <th data-sort="price_cents" data-title="Precio"> Precio ↕</th>
                  <th data-sort="stock" data-title="Stock"> Stock ↕</th>
                  <th>Imagen</th>
                  <th>Acciones</th>
                </tr>

              </thead>

              <tbody id="products-table-body">

                <tr>

                  <td colspan="8" class="text-center text-muted">
                    No existen productos registrados.
                  </td>

                </tr>

              </tbody>

            </table>

          </div>

          <div
            id="products-cards-container"
            class="products-cards-container row g-3 d-none"
          >
          </div>

        </div>

      </div>

      <!-- Modal Nuevo Producto -->

      <div class="modal fade" id="product-modal" tabindex="-1" aria-hidden="true">

        <div class="modal-dialog">

          <div class="modal-content">

            <div class="modal-header">

              <h5 
                class="modal-title"
                id="product-modal-title"
              >
                Nuevo Producto
              </h5>

              <button
                type="button"
                class="btn-close"
                id="btn-close-product-modal"
              ></button>

            </div>

            <div class="modal-body">

              <div class="mb-3">

                <label class="form-label">
                  Nombre
                </label>

                <input
                  type="text"
                  class="form-control"
                  id="product-name"
                >

              </div>

              <div class="mb-3">

                <label class="form-label">
                  Código
                </label>

                <input
                  type="text"
                  class="form-control"
                  id="product-code"
                >

              </div>


              <div class="mb-3">

                <label class="form-label">
                  Marca
                </label>

                <input
                  type="text"
                  class="form-control"
                  id="product-brand"
                >

              </div>

              <div class="mb-3">
                <label class="form-label">
                  Proveedor (opcional)
                </label>

                <select
                  class="form-select"
                  id="product-supplier"
                >
                  <option value="">
                    Sin proveedor
                  </option>
                </select>

                <small class="text-muted">
                  Puedes registrar el producto sin asociarlo a ningún proveedor.
                </small>

                <div
                  class="form-check mt-2"
                  id="previous-supplier-delete-container"
                  style="display: none;"
                >
                  <input
                    class="form-check-input"
                    type="checkbox"
                    id="delete-previous-supplier"
                  >

                  <label
                    class="form-check-label"
                    for="delete-previous-supplier"
                  >
                    ¿Deseas eliminar al proveedor anterior?
                  </label>
                </div>
              </div>

              <div class="mb-3">

                <label class="form-label">
                  Precio de compra
                </label>

                <input
                  type="number"
                  min="0"
                  step="0.01"
                  class="form-control"
                  id="product-purchase-price"
                >

                <small class="text-muted">
                  Precio al que adquirimos el producto.
                </small>

              </div>


              <div class="mb-3">

                <label class="form-label">
                  Precio de venta
                </label>

                <input
                  type="number"
                  min="0"
                  step="0.01"
                  class="form-control"
                  id="product-price"
                >

              </div>


              <div class="mb-3">

                <label class="form-label">
                  Stock
                </label>

                <input
                  type="number"
                  min="0"
                  step="1"
                  class="form-control"
                  id="product-stock"
                >

              </div>

              <div class="mb-3">

                <label class="form-label">
                  Imagen
                </label>

                <input
                  type="file"
                  class="form-control"
                  id="product-image"
                  accept="image/*"
                >

                <small class="text-muted">
                  Formatos permitidos: JPG, JPEG, PNG, WEBP.
                  Tamaño máximo: 5 MB.
                </small>

                <div
                  id="product-image-preview"
                  class="mt-2"
                >
                </div>

              </div>

            </div>  

            <div class="modal-footer">

              <button
                type="button"
                class="btn btn-secondary"
                id="btn-cancel-product-modal"
              >
                Cancelar
              </button>

              <button
                type="button"
                class="btn btn-primary"
                id="btn-save-product"
              >
                Guardar
              </button>

            </div>

          </div>

        </div>

      </div>

    </div>

  `;
}

function renderProductsTable(products: Product[]) {

  const tableBody =
    document.querySelector(
      "#products-table-body"
    );

  if (!tableBody) return;


  if (products.length === 0) {

    tableBody.innerHTML = `
      <tr>
        <td
          colspan="8"
          class="text-center text-muted"
        >
          No existen productos registrados.
        </td>
      </tr>
    `;

    return;
  }


  tableBody.innerHTML = products.map(
    (product, index) => `

      <tr>

        <td>${index + 1}</td>

        <td>${product.code}</td>

        <td>${product.name}</td>

        <td>${product.brand ?? ""}</td>

        <td>$${centsToPesos(product.price_cents)}</td>

        <td>${product.stock}</td>

        <td>

          <div class="product-image-container">

            <img
              class="product-thumbnail"
              src="${imageSrc(product.image)}"
              width="50"
              height="50"
            >

            <div class="product-image-preview-hover">
              <img src="${imageSrc(product.image)}">
            </div>

          </div>

        </td>

        <td>

          <button
            class="btn btn-sm btn-outline-primary btn-edit-product"
            data-id="${product.id}"
          >
            Editar
          </button>

          <button
            class="btn btn-sm btn-outline-danger btn-delete-product"
            data-id="${product.id}"
          >
            Eliminar
          </button>

        </td>

      </tr>

    `
  ).join("");

}


//Funciones auxiliares
export async function loadProducts() {

  await ensureImageBase();

  const products = await getProducts();

  productsCache = products;

  renderProductsTable(products);

  renderProductsCards(products);

}

function clearProductForm() {

  const code =
    document.querySelector(
      "#product-code"
    ) as HTMLInputElement;

  const name =
    document.querySelector(
      "#product-name"
    ) as HTMLInputElement;

  const brand =
    document.querySelector(
      "#product-brand"
    ) as HTMLInputElement;

  const supplier =
    document.querySelector(
      "#product-supplier"
    ) as HTMLSelectElement;

  const price =
    document.querySelector(
      "#product-price"
    ) as HTMLInputElement;

  const purchasePrice =
    document.querySelector(
      "#product-purchase-price"
    ) as HTMLInputElement;

  const stock =
    document.querySelector(
      "#product-stock"
    ) as HTMLInputElement;

  const image =
    document.querySelector(
      "#product-image"
    ) as HTMLInputElement;


  if (code) code.value = "";

  if (name) name.value = "";

  if (brand) brand.value = "";

  if (supplier) supplier.value = "";

  if (price) price.value = "";

  if (purchasePrice) purchasePrice.value = "";

  if (stock) stock.value = "";

  if (image) image.value = "";

  const imagePreview = document.querySelector("#product-image-preview");
  if (imagePreview) {
    imagePreview.innerHTML = "";
  }

}

function fillProductForm(product: Product, productSuppliers: ProductSupplier[] = []) {

  currentProductSuppliers = productSuppliers;

  const code =
    document.querySelector(
      "#product-code"
    ) as HTMLInputElement;


  const name =
    document.querySelector(
      "#product-name"
    ) as HTMLInputElement;


  const brand =
    document.querySelector(
      "#product-brand"
    ) as HTMLInputElement;


  const supplier =
    document.querySelector(
      "#product-supplier"
    ) as HTMLSelectElement;

  
  const supplierProduct = productSuppliers[0];

  const price =
    document.querySelector(
      "#product-price"
    ) as HTMLInputElement;


  const stock =
    document.querySelector(
      "#product-stock"
    ) as HTMLInputElement;


  const imagePreview =
    document.querySelector(
      "#product-image-preview"
    );

  const purchasePrice =
    document.querySelector(
      "#product-purchase-price"
    ) as HTMLInputElement;


  if (code) {
    code.value = product.code;
  }


  if (name) {
    name.value = product.name;
  }


  if (brand) {
    brand.value = product.brand ?? "";
  }

  if (supplier && supplierProduct) {

    supplier.value =
      String(supplierProduct.supplier_id);

    originalSupplierId =
      supplierProduct.supplier_id;
  }

  // El input muestra pesos; el dato viene en centavos
  if (purchasePrice && supplierProduct) {
    purchasePrice.value =
      centsToInput(supplierProduct.purchase_price_cents);
  }

  if (supplier && !supplierProduct) {
    supplier.value = "";
    originalSupplierId = null;
  }

  if (price) {
    price.value = centsToInput(product.price_cents);
  }

  if (stock) {
    stock.value = String(product.stock);
  }

  if (imagePreview) {

    if (product.image) {

      imagePreview.innerHTML = `
        <img
          src="${imageSrc(product.image)}"
          width="100"
          height="100"
          style="object-fit: cover; border-radius: 8px;"
        >
      `;

    } else {

      imagePreview.innerHTML = "";

    }

  }

}

function setProductModalMode(
  mode: "create" | "edit"
) {

  const title =
    document.querySelector(
      "#product-modal-title"
    );


  if (!title) return;


  if (mode === "edit") {

    title.textContent =
      "Editar Producto";

  } else {

    title.textContent =
      "Nuevo Producto";

  }

}

function updateSortHeader(
  column: string,
  direction: "asc" | "desc"
) {

  const headers =
    document.querySelectorAll(
      ".products-table-header th[data-sort]"
    );


  headers.forEach(
    (header) => {

      header.classList.remove(
        "active-sort"
      );


      const element =
        header as HTMLElement;


      const baseTitle =
        element.dataset.title;


      if (baseTitle) {

        element.innerHTML =
          baseTitle + " ↕";

      }


      if (
        element.dataset.sort === column
      ) {

        header.classList.add(
          "active-sort"
        );

        element.innerHTML =
          baseTitle +
          (
            direction === "asc"
              ? " ↑"
              : " ↓"
          );

      }

    }
  );

}

function renderProductsCards(products: Product[]) {

  const container =
    document.querySelector(
      "#products-cards-container"
    );

  if (!container) return;


  container.innerHTML =
    products.map(
      (product, index) => `

        <div class="col-md-6 col-lg-4 col-xl-20">

          <div class="card h-100">

            <div class="text-muted small px-2 pt-2">
              #${index + 1}
            </div>

            <img
              src="${imageSrc(product.image)}"
              class="card-img-top"
              style="
                height:180px;
                object-fit:cover;
              "
            >

            <div class="card-body d-flex flex-column">

              <h5 class="card-title">
                ${product.name}
              </h5>


              <p class="mb-1">
                Marca:
                ${product.brand ?? ""}
              </p>

              <p class="mb-1">
                Código:
                ${product.code}
              </p>


              <p class="mb-1">
                Precio:
                $${centsToPesos(product.price_cents)}
              </p>


              <p class="mb-0">
                Stock:
                ${product.stock}
              </p>

              <div class="d-flex gap-2 mt-3" style="margin-top: auto !important;">
                <button
                  class="btn btn-sm btn-primary btn-edit-product"
                  data-id="${product.id}"
                >
                  Editar
                </button>

                <button
                  class="btn btn-sm btn-danger btn-delete-product"
                  data-id="${product.id}"
                >
                  Eliminar
                </button>
              </div>

            </div>

          </div>

        </div>

      `
    )
    .join("");
}

function setProductsView(
  mode: "table" | "cards"
) {

  const tableView =
    document.querySelector(
      ".products-table-container"
    );

  const cardsView =
    document.querySelector(
      ".products-cards-container"
    );


  if (!tableView || !cardsView) {
    return;
  }


  if (mode === "table") {

    tableView.classList.remove(
      "d-none"
    );

    cardsView.classList.add(
      "d-none"
    );

  } else {

    tableView.classList.add(
      "d-none"
    );

    cardsView.classList.remove(
      "d-none"
    );

  }

  productsViewMode = mode;
  updateViewButtons();

  if (mode === "table") {

    renderProductsTable(
      productsCache
    );

  } else {

    renderProductsCards(
      productsCache
    );

  }

}

function updateViewButtons() {

  const tableButton =
    document.querySelector(
      "#btn-view-table"
    );

  const cardsButton =
    document.querySelector(
      "#btn-view-cards"
    );


  if (
    !tableButton ||
    !cardsButton
  ) {
    return;
  }


  tableButton.classList.remove(
    "btn-primary"
  );

  tableButton.classList.add(
    "btn-outline-primary"
  );


  cardsButton.classList.remove(
    "btn-primary"
  );

  cardsButton.classList.add(
    "btn-outline-primary"
  );


  if (
    productsViewMode === "table"
  ) {

    tableButton.classList.remove(
      "btn-outline-primary"
    );

    tableButton.classList.add(
      "btn-primary"
    );

  } else {

    cardsButton.classList.remove(
      "btn-outline-primary"
    );

    cardsButton.classList.add(
      "btn-primary"
    );

  }

}

async function loadSupplierOptions() {

  const supplierSelect =
    document.querySelector(
      "#product-supplier"
    ) as HTMLSelectElement | null;

  if (!supplierSelect) return;

  try {

    const suppliers =
      await getSuppliers();

    supplierSelect.innerHTML =
      '<option value="">Sin proveedor</option>';

    suppliers.forEach(
      (supplier) => {
        supplierSelect.innerHTML += `
          <option value="${supplier.id}">
            ${supplier.name}
          </option>
        `;
      }
    );

  } catch (error) {

    console.error(
      "Error cargando proveedores:",
      error
    );

  }

}

// End Funciones auxiliares

export function initProductsEvents() {

  const searchInput =document.querySelector("#product-search") as HTMLInputElement;

  if (searchInput) {

    searchInput.addEventListener("input",
      () => {

        const search = normalizeText( searchInput.value);
        const searchTerms =search.split(" ").filter(term => term);

        if (!search) {
          renderProductsTable(productsCache);
          return;
        }


        const filteredProducts = productsCache.filter(
            (product) => {
              const searchableText =
                normalizeText(
                  `
                  ${product.code}
                  ${product.name}
                  ${product.brand ?? ""}
                  `
                );
              return searchTerms.every(term =>searchableText.includes(term));
            }
          );

        if (productsViewMode === "table") {

          renderProductsTable(
            filteredProducts
          );

        } else {

          renderProductsCards(
            filteredProducts
          );

        }
      }
    );

  }

  const button = document.querySelector("#btn-new-product");

  if (!button) return;

  button.addEventListener(
    "click",
    async () => {

      editingProductId = null;
      originalSupplierId = null;
      currentProductImage = null;
      codeGeneratedAutomatically = false;
      clearProductForm();
      await loadSupplierOptions();

      const supplierSelect =
        document.querySelector(
          "#product-supplier"
        ) as HTMLSelectElement | null;

      if (supplierSelect) {

        const noSupplierOption =
          Array.from(
            supplierSelect.options
          ).find(
            (option) =>
              option.textContent?.trim() ===
              "Sin proveedor"
          );

        if (noSupplierOption) {
          supplierSelect.value =
            noSupplierOption.value;
        }

      }
      setProductModalMode("create");
      const modal = getProductModal();
      if (!modal) return;
      modal.show();

    }
  );

  const supplierSelect =
    document.querySelector(
      "#product-supplier"
    ) as HTMLSelectElement | null;

  const deletePreviousSupplierContainer =
    document.querySelector(
      "#previous-supplier-delete-container"
    ) as HTMLElement | null;

  const deletePreviousSupplier =
    document.querySelector(
      "#delete-previous-supplier"
    ) as HTMLInputElement | null;

  if (
    supplierSelect &&
    deletePreviousSupplierContainer &&
    deletePreviousSupplier
  ) {

    supplierSelect.addEventListener(
      "change",
      () => {

        const selectedSupplierId =
          supplierSelect.value
            ? Number(supplierSelect.value)
            : null;

        const supplierChanged =
          selectedSupplierId !==
          originalSupplierId;

        const canDeletePreviousSupplier =
          editingProductId !== null &&
          originalSupplierId !== null &&
          supplierChanged;

        deletePreviousSupplierContainer.style.display =
          canDeletePreviousSupplier
            ? "block"
            : "none";

        if (!canDeletePreviousSupplier) {
          deletePreviousSupplier.checked = false;
        }

        const purchasePrice =
          document.querySelector(
            "#product-purchase-price"
          ) as HTMLInputElement | null;

        if (!purchasePrice) {
          return;
        }

        if (selectedSupplierId === null) {

          purchasePrice.value = "";

          return;
        }

        const selectedSupplierProduct =
          currentProductSuppliers.find(
            (item) =>
              item.supplier_id ===
              selectedSupplierId
          );

        if (selectedSupplierProduct) {

          // centavos -> pesos para el input
          purchasePrice.value =
            centsToInput(
              selectedSupplierProduct.purchase_price_cents
            );

        } else {

          purchasePrice.value = "";

        }

      }
    );

  }

  const tableButton = document.querySelector("#btn-view-table");
  const cardsButton = document.querySelector("#btn-view-cards");

  if (tableButton) {

    tableButton.addEventListener(
      "click",
      () => {

        setProductsView(
          "table"
        );

      }
    );

  }


  if (cardsButton) {

    cardsButton.addEventListener(
      "click",
      () => {

        setProductsView(
          "cards"
        );

      }
    );

  }

  const imageInput = document.querySelector("#product-image") as HTMLInputElement;
  const imagePreview =document.querySelector("#product-image-preview");

  if (imageInput && imagePreview) {

    imageInput.addEventListener(
      "change",
      () => {

        const file =
          imageInput.files?.[0];


        if (!file) {
          return;
        }


        const allowedTypes = [
          "image/jpeg",
          "image/png",
          "image/webp"
        ];


        if (!allowedTypes.includes(file.type)) {

          Swal.fire({

            icon: "warning",

            title: "Formato no permitido",

            text:
              "Solo se permiten imágenes JPG, JPEG, PNG o WEBP."

          });


          imageInput.value = "";
          imagePreview.innerHTML = "";

          return;

        }


        const maxSize =
          5 * 1024 * 1024;


        if (file.size > maxSize) {

          Swal.fire({

            icon: "warning",

            title: "Imagen demasiado grande",

            text:
              "La imagen no puede superar los 5 MB."

          });


          imageInput.value = "";
          imagePreview.innerHTML = "";

          return;

        }


        const imageURL =
          URL.createObjectURL(file);


        imagePreview.innerHTML = `
          <img
            src="${imageURL}"
            width="100"
            height="100"
            style="
              object-fit: cover;
              border-radius: 8px;
            "
          >
        `;

      }
    );

  }

  const nameInput = document.querySelector("#product-name") as HTMLInputElement;
  const codeInput =document.querySelector("#product-code") as HTMLInputElement;

  if (codeInput) {

    codeInput.addEventListener("input",
      () => {
        codeGeneratedAutomatically = false;
      }
    );

  }

  if (nameInput && codeInput) {

    nameInput.addEventListener("blur",
      async () => {

        if (editingProductId !== null) {
          return;
        }

        if (
          !codeGeneratedAutomatically &&
          codeInput.value.trim()
        ) {
          return;
        }

        const name = nameInput.value.trim();

        if (!name) {
          return;
        }

        try {

          // El comando devuelve el codigo directo (antes {code})
          const code = await suggestProductCode(name);

          if (code) {

            codeInput.value = code;
            codeGeneratedAutomatically = true;

          }

        } catch (error) {

          console.error(
            "Error generando código sugerido:",
            error
          );

        }

      }
    );

  }

  const tableHeader =document.querySelector(".products-table-header");

  if (tableHeader) {

    tableHeader.addEventListener(
      "click",
      (event) => {

        const target =
          event.target as HTMLElement;


        const column =
          target.dataset.sort;


        if (!column) return;


        if (currentSortColumn === column) {

          currentSortDirection =
            currentSortDirection === "asc"
              ? "desc"
              : "asc";

        } else {

          currentSortColumn = column;
          currentSortDirection = "asc";

        }


        const sortedProducts =
          [...productsCache].sort(
            (a, b) => {

              const valueA =
                (a[column as keyof Product] ?? "") as string | number;
              const valueB =
                (b[column as keyof Product] ?? "") as string | number;


              if (valueA < valueB) {
                return currentSortDirection === "asc"
                  ? -1
                  : 1;
              }


              if (valueA > valueB) {
                return currentSortDirection === "asc"
                  ? 1
                  : -1;
              }


              return 0;

            }
          );

        updateSortHeader(column,currentSortDirection);

        renderProductsTable(
          sortedProducts
        );

      }
    );

  }


  const tableBody = document.querySelector("#products-table-body");
  const cardsContainer = document.querySelector("#products-cards-container");

  if (!tableBody) return;

  async function handleProductActions(
  event: Event
  ) {

    const target =
      event.target as HTMLElement;

    const editButton =
      target.closest(
        ".btn-edit-product"
      );

    const deleteButton =
      target.closest(
        ".btn-delete-product"
      );

    if (
      !editButton &&
      !deleteButton
    ) {
      return;
    }

    if (deleteButton) {

      const id =
        Number(
          (deleteButton as HTMLElement)
            .dataset.id
        );

      const result =
        await Swal.fire({

          title: "¿Eliminar producto?",
          text: "Esta acción no se puede deshacer.",
          icon: "warning",
          showCancelButton: true,
          confirmButtonText: "Sí, eliminar",
          cancelButtonText: "Cancelar"

        });

      if (!result.isConfirmed) {
        return;
      }

      await deleteProduct(id);

      await loadProducts();

      await Swal.fire({

        icon: "success",
        title: "Eliminado",
        text: "El producto se eliminó correctamente."

      });

      return;

    }


    const id =
      Number(
        (editButton as HTMLElement)
          .dataset.id
      );

    const product =
      productsCache.find(
        (item) => item.id === id
      );

    if (!product) return;

    editingProductId = product.id;
    currentProductImage = product.image;

    const productSuppliers =
      await getProductSuppliers(product.id);

    await loadSupplierOptions();
    fillProductForm(product,  productSuppliers);
    setProductModalMode("edit");

    const modal = getProductModal();
    if (!modal) return;

    modal.show();

  }

  tableBody.addEventListener( "click",
    handleProductActions
  );

  if (cardsContainer) {

    cardsContainer.addEventListener(
      "click",
      handleProductActions
    );

  }

  const saveButton = document.querySelector("#btn-save-product");

  if (saveButton) {

    saveButton.addEventListener(
      "click",
      async () => {

        (document.activeElement as HTMLElement)?.blur();

        const code =
          (
            document.querySelector(
              "#product-code"
            ) as HTMLInputElement
          ).value;


        const name =
          (
            document.querySelector(
              "#product-name"
            ) as HTMLInputElement
          ).value;


        const brand =
          (
            document.querySelector(
              "#product-brand"
            ) as HTMLInputElement
          ).value;


        const price =
          (
            document.querySelector(
              "#product-price"
            ) as HTMLInputElement
          ).value;


        const stock =
          (
            document.querySelector(
              "#product-stock"
            ) as HTMLInputElement
          ).value;


        const supplier =
          (
            document.querySelector(
              "#product-supplier"
            ) as HTMLSelectElement
          ).value;


        const purchasePrice =
          (
            document.querySelector(
              "#product-purchase-price"
            ) as HTMLInputElement
          ).value;


        const deletePreviousSupplier =
          (
            document.querySelector(
              "#delete-previous-supplier"
            ) as HTMLInputElement
          ).checked;


        const imageInput =
          document.querySelector(
            "#product-image"
          ) as HTMLInputElement;

        const imageFile =
          imageInput?.files?.[0] ?? null;

        const validationError =
          validateProductForm(
            code,
            name,
            price,
            stock
          );


        if (validationError) {

          await Swal.fire({

            icon: "warning",

            title: "Datos inválidos",

            text: validationError

          });

          return;

        }


        try {

          let savedProduct;

          // El payload viaja en centavos: Math.round(pesos * 100)
          if (editingProductId === null) {

            savedProduct =
              await createProduct({
                code,
                name,
                brand: capitalizeText(brand),
                price_cents: pesosToCents(price),
                stock: Number(stock),
                image: null
              });

            if (imageFile) {
              savedProduct = await uploadProductImage(savedProduct.id, imageFile);
            }

            if (
              supplier !== "" &&
              purchasePrice !== ""
            ) {
              await updateProductSupplier(
                savedProduct.id,
                {
                  supplier_id: Number(supplier),
                  purchase_price_cents: pesosToCents(purchasePrice),
                  remove_previous_supplier: false,
                  previous_supplier_id: null
                }
              );
            }

          } else {

            savedProduct =
              await updateProduct(editingProductId,{
                code,
                name,
                brand: capitalizeText(brand),
                price_cents: pesosToCents(price),
                stock: Number(stock),
                image: currentProductImage
              });

          }

          if (
            editingProductId !== null &&
            supplier !== "" &&
            purchasePrice !== ""
          ) {
            await updateProductSupplier(
              editingProductId,
              {
                supplier_id: Number(supplier),
                purchase_price_cents: pesosToCents(purchasePrice),
                remove_previous_supplier:
                  deletePreviousSupplier,
                previous_supplier_id:
                  originalSupplierId
              }
            );
          }

          if (
            editingProductId !== null &&
            imageFile
          ) {

            savedProduct =
              await uploadProductImage(
                editingProductId,
                imageFile
              );

          }

          await loadProducts();


          await Swal.fire({

            icon: "success",

            title:
              editingProductId === null
                ? "Producto creado"
                : "Producto actualizado",

            text:
              editingProductId === null
                ? "El producto se registró correctamente."
                : "El producto se editó correctamente."

          });


          if (editingProductId !== null) {

            const modal =
              getProductModal();

            if (modal) {
              modal.hide();
            }

          }

          clearProductForm();


        } catch (error) {

          console.error(
            "Error guardando producto:",
            error
          );

          await Swal.fire({
            icon: "error",
            title: "Error",
            text: error instanceof Error ? error.message : String(error)
          });

        }

      }
    );

  }

  const closeButton =
  document.querySelector(
    "#btn-close-product-modal"
  ) as HTMLElement | null;

  if (closeButton) {

    closeButton.addEventListener(
      "click",
      () => {

        const modal =
          getProductModal();

        if (!modal) return;

        closeButton.blur();

        modal.hide();

      }
    );

  }

  const cancelButton =
    document.querySelector(
      "#btn-cancel-product-modal"
    ) as HTMLElement | null;

  if (cancelButton) {

    cancelButton.addEventListener(
      "click",
      () => {

        const modal =
          getProductModal();

        if (!modal) return;

        cancelButton.blur();

        modal.hide();

      }
    );

  }

}

function getProductModal() {

  const modalElement =
    document.querySelector(
      "#product-modal"
    );


  if (!modalElement) return null;


  if (!productModal) {

    productModal =
      new Modal(modalElement);

  }


  return productModal;

}

function validateProductForm(
  code: string,
  name: string,
  price: string,
  stock: string
) {

  if (!code.trim()) {

    return "El código es obligatorio.";

  }


  if (!name.trim()) {

    return "El nombre es obligatorio.";

  }


  if (!price) {

    return "El precio es obligatorio.";

  }


  if (!stock) {

    return "El stock es obligatorio.";

  }


  const numericPrice = Number(price);

  if (
    isNaN(numericPrice) ||
    numericPrice < 0
  ) {

    return "El precio debe ser un número válido.";

  }


  const numericStock = Number(stock);

  if (
    isNaN(numericStock) ||
    numericStock < 0 ||
    !Number.isInteger(numericStock)
  ) {

    return "El stock debe ser un número entero mayor o igual a cero.";

  }


  return null;

}
