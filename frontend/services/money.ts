// Conversion de dinero para la frontera UI <-> Rust.
// El backend guarda y habla centavos enteros; la UI muestra pesos.
// Este es el UNICO lugar del frontend donde se divide/multiplica por 100.

export function centsToPesos(cents: number): string {
  return (cents / 100).toFixed(2);
}

export function centsToInput(cents: number): string {
  return String(cents / 100);
}

export function pesosToCents(pesos: string | number): number {
  return Math.round(Number(pesos) * 100);
}
