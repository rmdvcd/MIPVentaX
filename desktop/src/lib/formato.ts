// ARQ-06 — Utilidades de formateo y parseo con aritmética entera exacta (centavos / milésimas).
// No realiza cálculos monetarios en punto flotante.

/**
 * Formatea centavos enteros `CUP` en formato `es-CU` (ej. `25075` → `250.75 CUP`).
 */
export function formatearCup(centavos: number, conSufijo = true): string {
  const entero = Math.trunc(centavos);
  const negativo = entero < 0;
  const abs = Math.abs(entero);
  const pesos = Math.floor(abs / 100);
  const dec = String(abs % 100).padStart(2, '0');
  const pesosStr = String(pesos).replace(/\B(?=(\d{3})+(?!\d))/g, ' ');
  const signo = negativo ? '−' : '';
  return conSufijo ? `${signo}${pesosStr}.${dec} CUP` : `${signo}${pesosStr}.${dec}`;
}

/**
 * Parsea una cadena decimal CUP a centavos enteros exactos (`null` si es inválida).
 * Acepta punto o coma decimal, espacios de miles y hasta 2 decimales.
 */
export function parsearCupEntero(entrada: string): number | null {
  const limpia = entrada.trim().replace(/\s+/g, '').replace(/cup$/i, '').replace(',', '.');
  if (!limpia) return null;
  const match = /^(\d+)(?:\.(\d{1,2}))?$/.exec(limpia);
  if (!match) return null;
  const pesos = BigInt(match[1]);
  const frac = BigInt((match[2] ?? '').padEnd(2, '0'));
  const total = pesos * 100n + frac;
  if (total > BigInt(Number.MAX_SAFE_INTEGER)) return null;
  return Number(total);
}

/**
 * Formatea milésimas enteras (`10_000` → `10`, `2_500` → `2.5`, `1_255` → `1.255`).
 */
export function formatearCantidad(milesimas: number): string {
  const entero = Math.trunc(milesimas);
  const negativo = entero < 0;
  const abs = Math.abs(entero);
  const u = Math.floor(abs / 1000);
  const frac = abs % 1000;
  const signo = negativo ? '−' : '';
  if (frac === 0) return `${signo}${u}`;
  const fracStr = String(frac).padStart(3, '0').replace(/0+$/, '');
  return `${signo}${u}.${fracStr}`;
}

/**
 * Parsea cantidad con hasta 3 decimales a milésimas enteras (`null` si inválida).
 */
export function parsearCantidadMilesimas(entrada: string): number | null {
  const limpia = entrada.trim().replace(/\s+/g, '').replace(',', '.');
  if (!limpia) return null;
  const match = /^(\d+)(?:\.(\d{1,3}))?$/.exec(limpia);
  if (!match) return null;
  const unidades = BigInt(match[1]);
  const frac = BigInt((match[2] ?? '').padEnd(3, '0'));
  const total = unidades * 1000n + frac;
  if (total > BigInt(Number.MAX_SAFE_INTEGER)) return null;
  return Number(total);
}

/**
 * Multiplica precio unitario en centavos por cantidad en milésimas usando `BigInt`
 * (redondeo *half-away-from-zero* exacto, sin punto flotante).
 */
export function multiplicarCupPorMilesimas(
  precioCentavos: number,
  cantidadMilesimas: number,
): number {
  const p = BigInt(Math.trunc(precioCentavos));
  const q = BigInt(Math.trunc(cantidadMilesimas));
  const prod = p * q;
  const ajuste = prod >= 0n ? 500n : -500n;
  return Number((prod + ajuste) / 1000n);
}

/**
 * Aplica ajuste porcentual en puntos básicos (`100` bps = `1%`, entero) con `BigInt`.
 */
export function aplicarPorcentajeEntero(centavos: number, porcentajeEntero: number): number {
  const base = BigInt(Math.trunc(centavos));
  const factor = BigInt(100 + Math.trunc(porcentajeEntero));
  if (factor <= 0n) return 0;
  return Number((base * factor + 50n) / 100n);
}

const fmtFechaCorta = new Intl.DateTimeFormat('es-CU', {
  timeZone: 'America/Havana',
  day: '2-digit',
  month: '2-digit',
  year: 'numeric',
});

const fmtFechaHora = new Intl.DateTimeFormat('es-CU', {
  timeZone: 'America/Havana',
  day: '2-digit',
  month: '2-digit',
  year: 'numeric',
  hour: '2-digit',
  minute: '2-digit',
  hour12: true,
});

export function formatearFecha(epochMs: number): string {
  return fmtFechaCorta.format(new Date(epochMs));
}

export function formatearFechaHora(epochMs: number): string {
  return fmtFechaHora.format(new Date(epochMs));
}

export function formatearBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${Math.round((bytes * 10) / 1024) / 10} KiB`;
  return `${Math.round((bytes * 10) / (1024 * 1024)) / 10} MiB`;
}

/**
 * Extrae el número de transacción y canal de un SMS bancario cubano (`Transfermóvil` / `EnZona`).
 */
export function extraerDatosSmsCuba(texto: string): {
  numero: string | null;
  canal: 'Transfermóvil' | 'EnZona' | null;
  telefono: string | null;
} {
  const limpio = texto.trim();
  const canal = /enzona/i.test(limpio)
    ? 'EnZona'
    : /transferm[oó]vil|bpa|bandec|metropolitano|pago|tm\d/i.test(limpio)
      ? 'Transfermóvil'
      : null;

  const rxTrans =
    /(?:transacci[oó]n|trans\.?|id|nro\.?|ref\.?|codigo|c[oó]digo)\s*[:#]?\s*([A-Z0-9-]{6,24})/i;
  const rxPrefijo = /\b((?:TM|EZ|BN|BP|BM)[A-Z0-9]{6,20})\b/i;
  const mTrans = rxTrans.exec(limpio) ?? rxPrefijo.exec(limpio);

  const rxTel = /(?:\+?53\s*)?(5\d{7})\b/;
  const mTel = rxTel.exec(limpio);

  return {
    numero: mTrans ? mTrans[1].toUpperCase() : null,
    canal,
    telefono: mTel ? mTel[1] : null,
  };
}

/**
 * Genera una matriz visual determinista 21×21 (patrón QR v1 con 3 *finder patterns*)
 * completamente offline para mostrar referencia visual de cobro en mostrador (`MOD-11`).
 */
export function generarMatrizQrVisual(contenido: string): boolean[][] {
  const n = 21;
  const m: boolean[][] = Array.from({ length: n }, () => Array<boolean>(n).fill(false));

  const ponerFinder = (r0: number, c0: number) => {
    for (let r = 0; r < 7; r++) {
      for (let c = 0; c < 7; c++) {
        const borde = r === 0 || r === 6 || c === 0 || c === 6;
        const centro = r >= 2 && r <= 4 && c >= 2 && c <= 4;
        m[r0 + r][c0 + c] = borde || centro;
      }
    }
  };
  ponerFinder(0, 0);
  ponerFinder(0, n - 7);
  ponerFinder(n - 7, 0);

  const esReservado = (r: number, c: number) =>
    (r < 8 && c < 8) || (r < 8 && c >= n - 8) || (r >= n - 8 && c < 8) || r === 6 || c === 6;

  for (let i = 8; i < n - 8; i++) {
    m[6][i] = i % 2 === 0;
    m[i][6] = i % 2 === 0;
  }

  let hash = 2166136261 >>> 0;
  for (let i = 0; i < contenido.length; i++) {
    hash ^= contenido.charCodeAt(i);
    hash = Math.imul(hash, 16777619) >>> 0;
  }
  let estado = hash || 0x9e3779b9;
  for (let r = 0; r < n; r++) {
    for (let c = 0; c < n; c++) {
      if (esReservado(r, c)) continue;
      estado ^= estado << 13;
      estado ^= estado >>> 17;
      estado ^= estado << 5;
      m[r][c] = ((estado >>> 0) & 1) === 1;
    }
  }
  return m;
}

export function generarUuidV4(): string {
  if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
    return crypto.randomUUID();
  }
  const seg = (len: number) =>
    Array.from({ length: len }, () => Math.floor(Math.random() * 16).toString(16)).join('');
  return `${seg(8)}-${seg(4)}-4${seg(3)}-8${seg(3)}-${seg(12)}`;
}
