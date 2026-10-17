export function normalizeText(value: string): string {

  return value
    .trim()
    .toLowerCase()
    .replace(/\s+/g, " ")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "");

}


export function capitalizeText(value: string): string {

  return value
    .trim()
    .toLowerCase()
    .replace(/\b\w/g, char => char.toUpperCase());

}