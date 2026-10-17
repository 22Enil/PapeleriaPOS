export const PAGE_CHANGE_EVENT = "page-change";

export const AUTH_LOGOUT_EVENT = "auth-logout";


export function emitPageChange(page: string) {

  const event = new CustomEvent(PAGE_CHANGE_EVENT, {
    detail: {
      page
    }
  });


  window.dispatchEvent(event);

}


export function emitLogout() {

  window.dispatchEvent(
    new CustomEvent(AUTH_LOGOUT_EVENT)
  );

}
