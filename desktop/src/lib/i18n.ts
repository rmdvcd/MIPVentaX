// ARQ-09 — Catálogo único de textos es-CU generado desde `shared/i18n/strings.es-CU.json`.
import catalogo from '@generated/i18n/strings.es-CU.json';

export type ClaveI18n = keyof typeof catalogo;

/**
 * Obtiene un texto oficial en español (Cuba) interpolando `{marcadores}`.
 */
export function t(clave: ClaveI18n, params?: Record<string, string | number>): string {
  let texto: string = catalogo[clave];
  if (!params) return texto;
  for (const [k, v] of Object.entries(params)) {
    texto = texto.replaceAll(`{${k}}`, String(v));
  }
  return texto;
}
