import { renderProductCards, getProductImage } from "../../components/ProductCard/product-card";
import { getProducts, Product } from "../Products/products-service";
import { createSale } from "./sales-service";
import { ensureImageBase } from "../../services/images";
import { centsToPesos } from "../../services/money";
import Swal from "sweetalert2";
import { showSuccessToast } from "../../services/notifications";
import "./sales.css";

// Puerto de la pagina de ventas del oraculo. Diferencias:
// 1) el total del carrito se calcula en centavos enteros (antes float),
// 2) el payload ya no lleva user_id quemado: Rust lo toma de la sesion,
// 3) el input de busqueda existia en el oraculo pero no hacia nada
//    (sin listener); se porta igual pendiente de decision.

interface SaleItem {product: Product;quantity: number;}

let salesProducts: Product[] = [];
const salesCart: SaleItem[] = [];
let salesEventsController: AbortController | null = null;

export function renderSalesPage(): string {

  return `
    <div class="container-fluid">

        <div class="mb-4">

            <h1 class="mb-1">
                Ventas
            </h1>

            <p class="text-muted mb-0">
                Registro y gestión de ventas
            </p>

            <div class="row g-4">

                <div class="col-lg-8">

                    <div class="card h-100">

                    <div class="card-body">

                        <h5 class="card-title mb-3">
                        Productos
                        </h5>

                        <div class="mb-3">

                            <input
                                type="text"
                                class="form-control"
                                id="sales-product-search"
                                placeholder="Buscar producto..."
                            >

                        </div>

                        <div id="sales-products-container" class="row g-3 sales-products-scroll"> </div>

                    </div>

                    </div>

                </div>


                <div class="col-lg-4">

                    <div class="card h-100">

                        <div class="card-body d-flex flex-column">

                            <h5 class="card-title mb-3">
                                Carrito
                            </h5>

                            <div class="table-responsive flex-grow-1">

                                <table class="table table-sm align-middle">

                                    <thead>

                                        <tr>

                                            <th>Img</th>
                                            <th>Producto</th>
                                            <th>Cant.</th>
                                            <th>Subtotal</th>
                                            <th>Acción</th>

                                        </tr>

                                    </thead>

                                    <tbody id="sales-cart-body">

                                        <tr>

                                            <td
                                                colspan="4"
                                                class="text-center text-muted"
                                            >
                                                No hay productos en el carrito.
                                            </td>

                                        </tr>

                                    </tbody>

                                </table>

                            </div>

                        </div>

                        <div class="border-top pt-3">

                            <div
                                class="d-flex justify-content-between align-items-center mb-3"
                            >

                                <strong>
                                    Total:
                                </strong>

                                <span id="sales-total">
                                    $0.00
                                </span>

                            </div>

                            <button
                                class="btn btn-success w-100"
                                id="btn-finish-sale"
                            >
                                Finalizar venta
                            </button>

                        </div>

                    </div>

                </div>

            </div>

        </div>

    </div>
  `;

}

async function loadSalesProducts() {

  await ensureImageBase();

  const products =
    await getProducts();

  salesProducts = products;


    renderProductCards(
        products,
        "#sales-products-container",
        {
            actions: ["add"],
            showQuantity: true
        }
    );

}

function initSalesEvents() {


    if (salesEventsController) {
        salesEventsController.abort();
    }

    salesEventsController = new AbortController();

    document.addEventListener(
        "click",
        async (event) => {

            const target =
                event.target as HTMLElement;

            const addButton =
                target.closest(
                    ".btn-add-to-cart"
                );

            if (!addButton) return;

            const productId =
                Number(
                    (addButton as HTMLElement).getAttribute(
                        "data-id"
                    )
                );

            const product =
                salesProducts.find(
                    (item) =>
                        item.id === productId
                );

            const quantityInput =
                document.querySelector(
                    `#product-quantity-${productId}`
                ) as HTMLInputElement;

            const quantity =
                Number(
                    quantityInput?.value ?? 1
                );

            if (!product) return;

            const existingItem =
                salesCart.find(
                    (item) =>
                        item.product.id ===
                        product.id
                );

            if (existingItem) {

                existingItem.quantity +=
                    quantity;

            } else {

                salesCart.push({
                    product,
                    quantity
                });

            }

            renderSalesCart();

            await showSuccessToast(
                `${product.name} agregado al carrito`
            );

        },
        {
            signal:
                salesEventsController.signal
        }
    );

}


function renderSalesCart() {

    const container = document.querySelector("#sales-cart-body");

    if (!container) return;

    if (salesCart.length === 0) {

        container.innerHTML = `

        <tr>

            <td
            colspan="4"
            class="text-center text-muted"
            >
            No hay productos en el carrito.
            </td>

        </tr>

        `;

        renderSalesTotal();

        return;
    }

    container.innerHTML =
        salesCart
        .map(
            (item) => `

            <tr>

                <td>

                <img
                    src="${getProductImage(item.product.image)}"
                    alt="${item.product.name}"
                    style="
                    width: 45px;
                    height: 45px;
                    object-fit: cover;
                    "
                >

                </td>

                <td>

                ${item.product.name}

                </td>

                <td>

                ${item.quantity}

                </td>

                <td>

                $${centsToPesos(item.product.price_cents * item.quantity)}

                </td>

                <td>

                    <button
                        type="button"
                        class="btn btn-sm btn-danger btn-remove-from-cart"
                        data-id="${item.product.id}"
                        title="Eliminar producto"
                    >
                        <i class="bi bi-trash"></i>
                    </button>

                </td>


            </tr>

            `
        )
        .join("");

        renderSalesTotal();
}

function renderSalesTotal() {

    const totalElement =
        document.querySelector(
            "#sales-total"
        );

    if (!totalElement) return;

    // Suma en centavos enteros: exacta (antes float *.toFixed(2))
    const total =
        salesCart.reduce(
            (sum, item) =>
                sum +
                item.product.price_cents *
                item.quantity,
            0
        );

    totalElement.textContent =
        `$${centsToPesos(total)}`;

}

function initSalesCartEvents() {

    const cartContainer =
        document.querySelector(
            "#sales-cart-body"
        );

    if (!cartContainer) return;

    cartContainer.addEventListener(
        "click",
        (event) => {

            const target =
                event.target as HTMLElement;

            const button =
                target.closest(
                    ".btn-remove-from-cart"
                );

            if (!button) return;

            const productId =
                Number(
                    (button as HTMLElement).getAttribute(
                        "data-id"
                    )
                );


            const index =
                salesCart.findIndex(
                    (item) =>
                        item.product.id === productId
                );

            if (index === -1) return;

            salesCart.splice(
                index,
                1
            );

            renderSalesCart();

        }
    );

}


export async function initSalesPage() {

  await loadSalesProducts();

  initSalesCartEvents();

  initSalesEvents();

  initFinishSaleEvent();

}

async function handleFinishSale() {

    if (salesCart.length === 0) {
        await Swal.fire({
            icon: "warning",
            title: "Carrito vacío",
            text: "Agrega al menos un producto para finalizar la venta."
        });
        return;
    }

    // Sin user_id: lo aporta la sesion en Rust
    const items =
        salesCart.map(
            (item) => ({
                product_id:
                    item.product.id,

                quantity:
                    item.quantity
            })
        );

    try {

        const result = await createSale(items);

        await Swal.fire({

            icon: "success",

            title: "Venta realizada",

            text: `La venta #${result.id} se registró correctamente.`

        });

        salesCart.length = 0;

        renderSalesCart();

        await loadSalesProducts();

    } catch (error) {

        await Swal.fire({

            icon: "error",

            title: "No fue posible registrar la venta",

            text: error instanceof Error ? error.message : "Ocurrió un error inesperado."

        });

    }

}

function initFinishSaleEvent() {

    const finishButton =
        document.querySelector(
            "#btn-finish-sale"
        );

    if (!finishButton) return;

    finishButton.addEventListener(
        "click",
        () => {

            handleFinishSale();

        }
    );

}
