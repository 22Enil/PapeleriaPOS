import "./report-controls.css";

// Puerto de ReportControls del oraculo. Diferencia: las fechas ya no
// vienen quemadas en agosto 2026 — reciben el rango por seccion
// (desde reports.ts se pasa el mes actual por defecto).

export function renderReportControls(
  section: string,
  fechaInicio: string,
  fechaFin: string
) {
  return `
    <div class="report-controls-card">

      <div class="report-controls-grid">

        <div class="report-control-group">
          <label>Agrupación</label>

          <select
            class="form-select report-grouping"
            data-section="${section}"
          >
            <option>Anual</option>
            <option selected>Mensual</option>
            <option>Semanal</option>
          </select>
        </div>

        <div class="report-control-group">
          <label>Fecha inicial</label>

          <input
            class="form-control report-date-start"
            type="date"
            value="${fechaInicio}"
            data-section="${section}"
          >
        </div>

        <div class="report-control-group">
          <label>Fecha final</label>

          <input
            class="form-control report-date-end"
            type="date"
            value="${fechaFin}"
            data-section="${section}"
          >
        </div>

        <div class="report-control-group report-sync-group">
          <label>Sincronizar</label>

          <div class="form-check form-switch">
            <input
              class="form-check-input report-sync-switch"
              type="checkbox"
              data-section="${section}"
            >
          </div>
        </div>

      </div>

    </div>
  `;
}

function emitReportControlChange(
  section: string,
  field: string,
  value: string
) {

  window.dispatchEvent(
    new CustomEvent(
      "report-control-change",
      {
        detail: {
          section,
          field,
          value
        }
      }
    )
  );

}

export function initReportControls(section: string) {

  const controls =
    document.querySelectorAll(
      `[data-section="${section}"]`
    );

  controls.forEach(control => {

    control.addEventListener(
      "change",
      () => {

        const element =
          control as
          HTMLInputElement |
          HTMLSelectElement;

        if (element.classList.contains("report-sync-switch")) {

          window.dispatchEvent(
            new CustomEvent(
              "report-sync-change",
              {
                detail: {
                  section,
                  enabled: (element as HTMLInputElement).checked
                }
              }
            )
          );

          return;
        }

        const field =
          element.classList.contains("report-grouping")
            ? "agrupacion"
            : element.classList.contains("report-date-start")
              ? "fechaInicio"
              : element.classList.contains("report-date-end")
                ? "fechaFin"
                : "";

        if (!field) {
          return;
        }

        emitReportControlChange(
          section,
          field,
          element.value
        );

      }
    );

  });

}
