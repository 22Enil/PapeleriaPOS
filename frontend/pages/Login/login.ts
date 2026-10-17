import { login } from "../../services/auth-service";

let loginEventsInitialized = false;

function initLoginEvents(
  onLoginSuccess: () => void
) {
  if (loginEventsInitialized) return;

  loginEventsInitialized = true;

  const form =
    document.querySelector(
      "#login-form"
    ) as HTMLFormElement | null;

  if (!form) return;

  form.addEventListener(
    "submit",
    async (event) => {
      event.preventDefault();

      const usernameInput =
        document.querySelector(
          "#login-username"
        ) as HTMLInputElement | null;

      const passwordInput =
        document.querySelector(
          "#login-password"
        ) as HTMLInputElement | null;

      const errorElement =
        document.querySelector(
          "#login-error"
        ) as HTMLElement | null;

      if (
        !usernameInput ||
        !passwordInput
      ) {
        return;
      }

      if (errorElement) {
        errorElement.textContent = "";
      }

      try {
        await login(
          usernameInput.value.trim(),
          passwordInput.value
        );

        onLoginSuccess();
      } catch (error) {
        console.error(
          "Error en el login:",
          error
        );

        if (errorElement) {
          errorElement.textContent =
            error instanceof Error
              ? error.message
              : "Error al iniciar sesión";
        }
      }
    }
  );
}

export function renderLogin(
  onLoginSuccess: () => void
) {
  const appContainer =
    document.querySelector(
      ".container"
    );

  if (!appContainer) return;

  appContainer.innerHTML = `
    <div class="d-flex justify-content-center align-items-center min-vh-100">

      <div class="card shadow-sm" style="width: 380px;">

        <div class="card-body p-4">

          <h2 class="text-center mb-4">
            Papeleria TPOS
          </h2>

          <form id="login-form">

            <div class="mb-3">

              <label
                for="login-username"
                class="form-label"
              >
                Usuario
              </label>

              <input
                type="text"
                id="login-username"
                class="form-control"
                autocomplete="username"
                required
              >

            </div>

            <div class="mb-3">

              <label
                for="login-password"
                class="form-label"
              >
                Contraseña
              </label>

              <input
                type="password"
                id="login-password"
                class="form-control"
                autocomplete="current-password"
                required
              >

            </div>

            <div
              id="login-error"
              class="text-danger mb-3"
            ></div>

            <button
              type="submit"
              class="btn btn-primary w-100"
            >
              Iniciar sesión
            </button>

          </form>

        </div>

      </div>

    </div>
  `;

  loginEventsInitialized = false;
  initLoginEvents(onLoginSuccess);
}
