import type { ReportRowPayload } from '@/bindings'

/** Ordre fixe des rapports (M9-4, decision du 17/12 : pas de tri par
 * colonne). Groupes de positions dans l'ordre de la table (PRD §10.4), puis
 * les valeurs absentes ; positions brutes dans l'ordre de parole. */
const POSITION_ORDER = [
  'EP',
  'MP',
  'LP',
  'Blinds',
  'UTG',
  'UTG+1',
  'UTG+2',
  'LJ',
  'HJ',
  'CO',
  'BTN',
  'SB',
  'BB',
]

/** Rang d'une valeur de dimension : position connue, tranche de profondeur
 * (D24 : `<10`, `10-15`... `100+`, par borne basse), sinon a la fin. */
function dimensionRank(value: string | null): [number, number, string] {
  if (value === null || value === '' || value === '—' || value === '?') {
    return [3, 0, '']
  }
  const position = POSITION_ORDER.indexOf(value)
  if (position >= 0) return [0, position, '']
  const below = /^<(\d+(?:\.\d+)?)$/.exec(value)
  if (below) return [1, Number(below[1]) - 0.5, '']
  const range = /^(\d+(?:\.\d+)?)(?:-\d+(?:\.\d+)?|\+)$/.exec(value)
  if (range) return [1, Number(range[1]), '']
  return [2, 0, value]
}

function compareDimension(a: string | null, b: string | null): number {
  const [ka, na, sa] = dimensionRank(a)
  const [kb, nb, sb] = dimensionRank(b)
  return ka - kb || na - nb || sa.localeCompare(sb)
}

/** Lignes d'un rapport dans l'ordre fixe, dimension par dimension. */
export function orderReportRows(rows: readonly ReportRowPayload[]): ReportRowPayload[] {
  return [...rows].sort((a, b) => {
    const length = Math.max(a.dimension_values.length, b.dimension_values.length)
    for (let i = 0; i < length; i += 1) {
      const order = compareDimension(a.dimension_values[i] ?? null, b.dimension_values[i] ?? null)
      if (order !== 0) return order
    }
    return 0
  })
}
