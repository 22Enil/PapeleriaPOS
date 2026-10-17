import "./reports.css";
import { renderReportControls, initReportControls } from "../../components/ReportControls/report-controls";
import {
  getReporteGeneral,
  getReporteVentasOperaciones,
  getReporteVentasEvolucion,
  getReporteVentasPorProducto,
  getReporteVentasPorUsuario,
  getReporteComprasOperaciones,
  getReporteComprasEvolucion,
  getReporteComprasPorProducto,
  getReporteComprasPorProveedor,
  getReporteComprasPorUsuario,
  centsToPesos
} from "./reports-service";

// Puerto del cascaron de reportes del oraculo (maquina de estados de
// controles y sincronizacion tal cual) + la capa de datos que le faltaba:
// KPIs reales y una tabla por analisis. Solo tablas, sin graficas
// (acordado; las graficas van despues).

type ReportSection =
  "general"
  | "sales"
  | "purchases";

type SeccionDatos = "sales" | "purchases";

interface ReportContext {
  agrupacion: string;
  fechaInicio: string;
  fechaFin: string;
}

interface ReportState {
  contexts: Record<ReportSection, ReportContext>;
  syncOrder: ReportSection[];
}

/// Mes actual por defecto (acordado: nada de fechas quemadas)
function rangoMesActual(): { inicio: string; fin: string } {
  const hoy = new Date();
  const formato = (d: Date) =>
    `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;

  return {
    inicio: formato(new Date(hoy.getFullYear(), hoy.getMonth(), 1)),
    fin: formato(new Date(hoy.getFullYear(), hoy.getMonth() + 1, 0))
  };
}

const mesActual = rangoMesActual();

const reportState: ReportState = {

  contexts: {
    general: {
      agrupacion: "Mensual",
      fechaInicio: mesActual.inicio,
      fechaFin: mesActual.fin
    },
    sales: {
      agrupacion: "Mensual",
      fechaInicio: mesActual.inicio,
      fechaFin: mesActual.fin
    },
    purchases: {
      agrupacion: "Mensual",
      fechaInicio: mesActual.inicio,
      fechaFin: mesActual.fin
    }
  },

  syncOrder: []

};

// Analisis que anunciaban los botones del oraculo (ahora funcionan)
const analisisActivo: Record<SeccionDatos, string> = {
  sales: "operaciones",
  purchases: "operaciones"
};

const etiquetaAnalisis: Record<string, string> = {
  operaciones: "Operaciones",
  evolucion: "Evolución temporal",
  productos: "Productos",
  usuarios: "Usuarios",
  proveedores: "Proveedores"
};

function updateReportControls(
  section: ReportSection,
  context: ReportContext
) {

  const grouping =
    document.querySelector(
      `.report-grouping[data-section="${section}"]`
    ) as HTMLSelectElement | null;

  const dateStart =
    document.querySelector(
      `.report-date-start[data-section="${section}"]`
    ) as HTMLInputElement | null;

  const dateEnd =
    document.querySelector(
      `.report-date-end[data-section="${section}"]`
    ) as HTMLInputElement | null;

  if (grouping) {
    grouping.value = context.agrupacion;
  }

  if (dateStart) {
    dateStart.value = context.fechaInicio;
  }

  if (dateEnd) {
    dateEnd.value = context.fechaFin;
  }

}

function setReportControlsEnabled(
  section: ReportSection,
  enabled: boolean
) {

  const controls =
    document.querySelectorAll(
      `[data-section="${section}"]`
    );

  controls.forEach(control => {

    const element =
      control as
      HTMLInputElement |
      HTMLSelectElement;

    if (
      element.classList.contains(
        "report-sync-switch"
      )
    ) {
      return;
    }

    element.disabled = !enabled;

  });

}

// -------------------------------------------------------------
// Carga de datos
// ---------------------------------------------------------------

async function cargarGeneral() {
  const ctx = reportState.contexts.general;

  try {
    const datos = await getReporteGeneral(ctx.fechaInicio, ctx.fechaFin);

    const poner = (id: string, cents: number) => {
      const el = document.querySelector(id);
      if (el) {
        el.textContent = `$${centsToPesos(cents)}`;
      }
    };

    poner("#kpi-ventas", datos.ventas_cents);
    poner("#kpi-compras", datos.compras_cents);
    poner("#kpi-balance", datos.balance_cents);
    poner("#kpi-inventario", datos.inventario_cents);
  } catch (error) {
    console.error("Error cargando reporte general:", error);
  }
}

function tablaVacia(): string {
  return `
    <p class="text-muted mb-0">
      Sin datos en el periodo seleccionado.
    </p>
  `;
}

function tabla(
  columnas: string[],
  filas: string[][]
): string {
  return `
    <div class="table-responsive">
      <table class="table table-hover align-middle">
        <thead>
          <tr>
            ${columnas.map(c => `<th>${c}</th>`).join("")}
          </tr>
        </thead>
        <tbody>
          ${
            filas.length === 0
              ? `<tr><td colspan="${columnas.length}" class="text-center text-muted">Sin datos en el periodo seleccionado.</td></tr>`
              : filas
                  .map(
                    f => `<tr>${f.map(c => `<td>${c}</td>`).join("")}</tr>`
                  )
                  .join("")
          }
        </tbody>
      </table>
    </div>
  `;
}

function fechaCorta(fecha: string): string {
  return fecha.replace("T", " ").slice(0, 16);
}

async function cargarSeccion(seccion: SeccionDatos) {
  const ctx = reportState.contexts[seccion];
  const contenedor = document.querySelector(`#report-content-${seccion}`);

  if (!contenedor) return;

  const titulo = contenedor.querySelector(".report-analisis-titulo");
  const cuerpo = contenedor.querySelector(".report-analisis-cuerpo");

  if (!cuerpo) return;

  if (titulo) {
    titulo.textContent = `${etiquetaAnalisis[analisisActivo[seccion]]} · ${ctx.fechaInicio} a ${ctx.fechaFin}`;
  }

  cuerpo.innerHTML = `<p class="text-muted mb-0">Cargando…</p>`;

  try {
    let html = "";

    if (analisisActivo[seccion] === "operaciones") {
      const datos =
        seccion === "sales"
          ? await getReporteVentasOperaciones(ctx.fechaInicio, ctx.fechaFin)
          : await getReporteComprasOperaciones(ctx.fechaInicio, ctx.fechaFin);

      html = tabla(
        ["#", "Fecha", "Usuario", "Items", "Total"],
        datos.map(op => [
          String(op.id),
          fechaCorta(op.fecha),
          op.usuario,
          String(op.items),
          `$${centsToPesos(op.total_cents)}`
        ])
      );
    } else if (analisisActivo[seccion] === "evolucion") {
      const datos =
        seccion === "sales"
          ? await getReporteVentasEvolucion(ctx.fechaInicio, ctx.fechaFin, ctx.agrupacion)
          : await getReporteComprasEvolucion(ctx.fechaInicio, ctx.fechaFin, ctx.agrupacion);

      html = tabla(
        ["Periodo", "Operaciones", "Total"],
        datos.map(p => [
          p.periodo,
          String(p.operaciones),
          `$${centsToPesos(p.total_cents)}`
        ])
      );
    } else if (analisisActivo[seccion] === "productos") {
      const datos =
        seccion === "sales"
          ? await getReporteVentasPorProducto(ctx.fechaInicio, ctx.fechaFin)
          : await getReporteComprasPorProducto(ctx.fechaInicio, ctx.fechaFin);

      html = tabla(
        ["Producto", "Cantidad", "Total"],
        datos.map(f => [
          f.nombre,
          String(f.cantidad),
          `$${centsToPesos(f.total_cents)}`
        ])
      );
    } else if (
      analisisActivo[seccion] === "usuarios"
    ) {
      const datos =
        seccion === "sales"
          ? await getReporteVentasPorUsuario(ctx.fechaInicio, ctx.fechaFin)
          : await getReporteComprasPorUsuario(ctx.fechaInicio, ctx.fechaFin);

      html = tabla(
        ["Usuario", "Operaciones", "Total"],
        datos.map(f => [
          f.usuario,
          String(f.operaciones),
          `$${centsToPesos(f.total_cents)}`
        ])
      );
    } else if (
      seccion === "purchases" &&
      analisisActivo[seccion] === "proveedores"
    ) {
      const datos = await getReporteComprasPorProveedor(
        ctx.fechaInicio,
        ctx.fechaFin
      );

      html = tabla(
        ["Proveedor", "Cantidad", "Total"],
        datos.map(f => [
          f.proveedor,
          String(f.cantidad),
          `$${centsToPesos(f.total_cents)}`
        ])
      );
    }

    cuerpo.innerHTML = html || tablaVacia();
  } catch (error) {
    console.error(`Error cargando analisis de ${seccion}:`, error);
    cuerpo.innerHTML = `
      <div class="alert alert-danger mb-0">
        No se pudo cargar el análisis.
      </div>
    `;
  }
}

function cargarReportes() {
  cargarGeneral();
  cargarSeccion("sales");
  cargarSeccion("purchases");
}

// ------------------------------------------------------------------
// Eventos
// ---------------------------------------------------------------------

function initReportsEvents() {

  window.addEventListener(
    "report-control-change",
    (event) => {

      const customEvent =
        event as CustomEvent<{
          section: ReportSection;
          field: "agrupacion" | "fechaInicio" | "fechaFin";
          value: string;
        }>;

      const {
        section,
        field,
        value
      } = customEvent.detail;

      reportState.contexts[section][field] = value;

      const source =
        reportState.syncOrder[0];

      if (source === section) {

        reportState.syncOrder
          .filter(
            syncedSection =>
              syncedSection !== source
          )
          .forEach(
            syncedSection => {

              reportState.contexts[syncedSection] = {
                ...reportState.contexts[source]
              };

              updateReportControls(
                syncedSection,
                reportState.contexts[syncedSection]
              );

            }
          );

      }

      // Los datos siguen al estado: cualquier cambio recarga
      cargarReportes();

    }
  );

  window.addEventListener(
    "report-sync-change",
    (event) => {

      const customEvent =
        event as CustomEvent<{
          section: ReportSection;
          enabled: boolean;
        }>;

      const {
        section,
        enabled
      } = customEvent.detail;

      if (
        section !== "general" &&
        section !== "sales" &&
        section !== "purchases"
      ) {
        return;
      }

      if (enabled) {

        if (!reportState.syncOrder.includes(section)) {

          reportState.syncOrder.push(section);

          const source =
            reportState.syncOrder[0];

          if (source && source !== section) {

            reportState.contexts[section] = {
              ...reportState.contexts[source]
            };

            updateReportControls(
              section,
              reportState.contexts[section]
            );

            setReportControlsEnabled(
              section,
              false
            );

          } else {

            setReportControlsEnabled(
              section,
              true
            );

          }

        }

      } else {

        const index =
          reportState.syncOrder.indexOf(section);

        if (index !== -1) {

          reportState.syncOrder.splice(
            index,
            1
          );

        }

        setReportControlsEnabled(
          section,
          true
        );

        const source =
          reportState.syncOrder[0];

        if (source) {

          setReportControlsEnabled(
            source,
            true
          );

          reportState.syncOrder
            .slice(1)
            .forEach(
              syncedSection => {

                setReportControlsEnabled(
                  syncedSection,
                  false
                );

              }
            );

        }

      }

      // Sincronizar copio contextos: los datos deben seguir
      cargarReportes();

    }
  );

  // Botones de analisis del sidebar (decorativos en el oraculo)
  document.addEventListener(
    "click",
    (event) => {

      const target =
        event.target as HTMLElement;

      const boton =
        target.closest(
          ".report-sidebar-button"
        ) as HTMLElement | null;

      if (!boton) return;

      const seccion = boton.dataset.section as SeccionDatos | undefined;
      const analisis = boton.dataset.analysis;

      if (!seccion || !analisis) return;

      analisisActivo[seccion] = analisis;

      document
        .querySelectorAll(
          `.report-sidebar-button[data-section="${seccion}"]`
        )
        .forEach(b => b.classList.remove("active"));

      boton.classList.add("active");

      cargarSeccion(seccion);

    }
  );

}

export function initReportsPage() {

  initReportsEvents();

  initReportControls("general");
  initReportControls("sales");
  initReportControls("purchases");

  cargarReportes();

}

function botonesAnalisis(
  seccion: SeccionDatos,
  analisis: string[]
) {
  return analisis
    .map(
      (a, i) => `
        <button
          class="report-sidebar-button${i === 0 ? " active" : ""}"
          data-section="${seccion}"
          data-analysis="${a}"
        >
          ${etiquetaAnalisis[a]}
        </button>
      `
    )
    .join("");
}

export function renderReportsPage() {
  const html = `
    <div class="reports-page">

      <!-- Encabezado -->
      <div class="reports-header mb-4">
        <h1 class="mb-1">Reportes</h1>
        <p class="text-muted mb-0">
          Explora el comportamiento del negocio mediante ventas, compras e inventario.
        </p>
      </div>

      <!-- ========================================================= -->
      <!-- SECCIÓN 1 · INFORMACIÓN GENERAL -->
      <!-- ========================================================= -->
      <section class="report-section">

        <div class="report-section-header">
          <div>
            <h2>Información general</h2>
            <p class="text-muted">
              Indicadores principales del periodo seleccionado.
            </p>
          </div>
        </div>

        ${renderReportControls("general", mesActual.inicio, mesActual.fin)}

        <div class="report-kpi-grid">

          <div class="report-kpi-card">

            <span class="report-kpi-label">
              Ventas del periodo
            </span>

            <h3 class="report-kpi-value" id="kpi-ventas">
              —
            </h3>

            <small class="text-muted">
              Total vendido
            </small>

          </div>

          <div class="report-kpi-card">

            <span class="report-kpi-label">
              Compras del periodo
            </span>

            <h3 class="report-kpi-value" id="kpi-compras">
              —
            </h3>

            <small class="text-muted">
              Total invertido
            </small>

          </div>

          <div class="report-kpi-card">

            <span class="report-kpi-label">
              Balance ventas − compras
            </span>

            <h3 class="report-kpi-value" id="kpi-balance">
              —
            </h3>

            <small class="text-muted">
              Diferencia entre ventas y compras del periodo
            </small>

          </div>

          <div class="report-kpi-card">

            <span class="report-kpi-label">
              Inventario
            </span>

            <h3 class="report-kpi-value" id="kpi-inventario">
              —
            </h3>

            <small class="text-muted">
              Valor a precio de venta
            </small>

          </div>

        </div>

      </section>

      <!-- ========================================================= -->
      <!-- SECCIÓN 2 · VENTAS -->
      <!-- ========================================================= -->
      <section class="report-section">

        <div class="report-section-header">
          <div>
            <h2>Ventas</h2>
            <p class="text-muted">
              Analiza las ventas según el periodo y el tipo de análisis.
            </p>
          </div>
        </div>

        ${renderReportControls("sales", mesActual.inicio, mesActual.fin)}

        <div class="report-analysis-container">

          <div class="report-analysis-layout">

            <!-- Contenido principal -->
            <div class="report-main-content" id="report-content-sales">

              <h6 class="report-analisis-titulo mb-3"></h6>

              <div class="report-analisis-cuerpo">
                <p class="text-muted mb-0">
                  Cargando…
                </p>
              </div>

            </div>

            <!-- Sidebar -->
            <aside class="report-sidebar">

              <h5>Analizar ventas</h5>

              ${botonesAnalisis("sales", ["operaciones", "evolucion", "productos", "usuarios"])}

            </aside>

          </div>

        </div>

      </section>

      <!-- ========================================================= -->
      <!-- SECCIÓN 3 · COMPRAS -->
      <!-- ========================================================= -->
      <section class="report-section">

        <div class="report-section-header">
          <div>
            <h2>Compras</h2>
            <p class="text-muted">
              Analiza abastecimiento, proveedores y gastos por periodo.
            </p>
          </div>
        </div>

        ${renderReportControls("purchases", mesActual.inicio, mesActual.fin)}

        <div class="report-analysis-container">

          <div class="report-analysis-layout">

            <!-- Contenido principal -->
            <div class="report-main-content" id="report-content-purchases">

              <h6 class="report-analisis-titulo mb-3"></h6>

              <div class="report-analisis-cuerpo">
                <p class="text-muted mb-0">
                  Cargando…
                </p>
              </div>

            </div>

            <!-- Sidebar -->
            <aside class="report-sidebar">

              <h5>Analizar compras</h5>

              ${botonesAnalisis("purchases", ["operaciones", "evolucion", "productos", "proveedores", "usuarios"])}

            </aside>

          </div>

        </div>

      </section>

    </div>
  `;

  return html;
}
