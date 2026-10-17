import Swal from "sweetalert2";

export async function showSuccessToast(
    message: string
) {

    await Swal.fire({

        toast: true,

        position: "top-end",

        icon: "success",

        title: message,

        showConfirmButton: false,

        timer: 2000,

        timerProgressBar: true

    });

}

export async function showSuccessAlert(
  title: string,
  text: string
) {
  await Swal.fire({
    icon: "success",
    title,
    text,
    confirmButtonText: "Aceptar"
  });
}

export async function showConfirmAlert(
  title: string,
  text: string
) {

  const result =
    await Swal.fire({

      icon: "warning",

      title,

      text,

      showCancelButton: true,

      confirmButtonText: "Sí, eliminar",

      cancelButtonText: "Cancelar"

    });

  return result.isConfirmed;

}