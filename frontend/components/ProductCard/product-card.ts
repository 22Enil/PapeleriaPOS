import { Product } from "../../pages/Products/products-service";
import { centsToPesos } from "../../services/money";
import { getProductImage } from "../../services/images";

// Puerto del componente ProductCard del oraculo. Diferencias:
// imagen via protocolo asset (antes API_URL) y precio en centavos.
// En el oraculo las tarjetas de la pagina de ventas renderizaban
// inline; aqui el componente queda reutilizable.

type ProductCardAction =
  | "add"
  | "edit"
  | "delete";

interface ProductCardOptions {
  actions?: ProductCardAction[];
  showQuantity?: boolean;
}

export { getProductImage };

export function renderProductCard(
  product: Product,
  options: ProductCardOptions = {}
): string {

  const actions =
    options.actions ?? [];

  let actionsHTML = "";

  if (actions.includes("add")) {

    actionsHTML += `
      <button
        type="button"
        class="btn btn-primary btn-add-to-cart"
        data-id="${product.id}"
      >
        Agregar
      </button>
    `;

  }

  if (actions.includes("edit")) {

    actionsHTML += `
      <button
        type="button"
        class="btn btn-sm btn-primary btn-edit-product"
        data-id="${product.id}"
      >
        Editar
      </button>
    `;

  }

  if (actions.includes("delete")) {

    actionsHTML += `
      <button
        type="button"
        class="btn btn-sm btn-danger btn-delete-product"
        data-id="${product.id}"
      >
        Eliminar
      </button>
    `;

  }


    return `

    <div class="card h-100">

        <img
        src="${getProductImage(product.image)}"
        class="card-img-top"
        style="
            height: 180px;
            object-fit: cover;
        "
        alt="${product.name}"
        >

        <div class="card-body d-flex flex-column">

            <h5 class="card-title">
                ${product.name}
            </h5>

            <p class="text-muted small mb-1">
                Precio:
                $${centsToPesos(product.price_cents)}
            </p>

            <p class="text-muted small mb-2">
                Stock:
                ${product.stock}
            </p>

            <div class="flex-grow-1"></div>

            ${
            options.showQuantity
                ? `
                <div class="mb-1">

                    <label
                    class="form-label"
                    for="product-quantity-${product.id}"
                    >
                    Cantidad
                    </label>

                    <input
                    type="number"
                    class="form-control product-quantity"
                    id="product-quantity-${product.id}"
                    data-product-id="${product.id}"
                    min="1"
                    max="${product.stock}"
                    step="1"
                    value="1"
                    >

                </div>
                `
                : ""
            }

        </div>

        ${
        actionsHTML
            ? `
            <div class="card-footer bg-transparent border-0">
                <div class="d-flex justify-content-start gap-2">
                    ${actionsHTML}
                </div>
            </div>
            `
            : ""
        }

    </div>

    `;
}


export function renderProductCards(
  products: Product[],
  containerSelector: string,
  options: ProductCardOptions = {}
): void {

  const container =
    document.querySelector(
      containerSelector
    );

  if (!container) return;

  container.innerHTML =
    products
      .map(
        (product) => `
          <div class="col-md-3">
            ${renderProductCard(
              product,
              options
            )}
          </div>
        `
      )
      .join("");
}
