import { useCallback, useEffect, useState } from 'react'
import { getFilterState, setFilterState } from '@/lib/api'

/** Tri par colonne des ecrans Tournois, Mains et du pivot de Resultats
 * (M9-4) : un clic trie dans l'ordre croissant, un second dans l'ordre
 * decroissant. Le tri est memorise par ecran dans `settings` (meme
 * mecanisme que l'etat des filtres, cle `filter_state_sort.<ecran>`). */
export type SortDir = 'asc' | 'desc'

export interface SortState {
  key: string
  dir: SortDir
}

export type SortScreen = 'tournaments' | 'hands' | 'results'

export type SortValue = number | string | null | undefined

/** Clic sur l'en-tete `key` : croissant, puis decroissant, puis de nouveau
 * croissant. */
export function nextSort(current: SortState | null, key: string): SortState {
  if (current?.key === key) {
    return { key, dir: current.dir === 'asc' ? 'desc' : 'asc' }
  }
  return { key, dir: 'asc' }
}

/** Valeur `aria-sort` d'un en-tete triable. */
export function ariaSort(sort: SortState | null, key: string): 'ascending' | 'descending' | 'none' {
  if (sort?.key !== key) return 'none'
  return sort.dir === 'asc' ? 'ascending' : 'descending'
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: 'base' })

/** Compare deux valeurs : nombres par valeur (jamais par leur texte
 * formate), textes dans l'ordre naturel ; une valeur absente va toujours
 * en dernier, quel que soit le sens. */
function compareValues(a: SortValue, b: SortValue, dir: SortDir): number {
  const aMissing = a === null || a === undefined || (typeof a === 'number' && Number.isNaN(a))
  const bMissing = b === null || b === undefined || (typeof b === 'number' && Number.isNaN(b))
  if (aMissing || bMissing) return aMissing === bMissing ? 0 : aMissing ? 1 : -1
  const order =
    typeof a === 'number' && typeof b === 'number' ? a - b : collator.compare(String(a), String(b))
  return dir === 'asc' ? order : -order
}

/** Copie triee de `rows` (tri stable) ; `rows` tel quel sans tri. */
export function sortRows<T>(
  rows: readonly T[],
  sort: SortState | null,
  value: (row: T, key: string) => SortValue,
): T[] {
  if (!sort) return [...rows]
  return rows
    .map((row, index) => ({ row, index }))
    .sort(
      (a, b) =>
        compareValues(value(a.row, sort.key), value(b.row, sort.key), sort.dir) || a.index - b.index,
    )
    .map(({ row }) => row)
}

const cache = new Map<SortScreen, SortState | null>()

function isSortState(value: unknown): value is SortState {
  if (typeof value !== 'object' || value === null) return false
  const v = value as Record<string, unknown>
  return typeof v.key === 'string' && (v.dir === 'asc' || v.dir === 'desc')
}

/** Tri courant de `screen`, memorise entre deux visites et deux lancements.
 * `initial` s'applique tant que rien n'a ete enregistre. */
export function useSortState(
  screen: SortScreen,
  initial: SortState | null,
): [SortState | null, (key: string) => void] {
  const [sort, setSort] = useState<SortState | null>(() =>
    cache.has(screen) ? (cache.get(screen) ?? null) : initial,
  )

  useEffect(() => {
    if (cache.has(screen)) return
    let cancelled = false
    getFilterState(`sort.${screen}`)
      .then((json) => {
        if (cancelled || !json || cache.has(screen)) return
        const parsed: unknown = JSON.parse(json)
        if (isSortState(parsed)) {
          cache.set(screen, parsed)
          setSort(parsed)
        }
      })
      .catch(() => {
        // Hors Tauri (tests, apercu) : tri par defaut.
      })
    return () => {
      cancelled = true
    }
  }, [screen])

  const toggle = useCallback(
    (key: string) => {
      const next = nextSort(sort, key)
      cache.set(screen, next)
      setSort(next)
      setFilterState(`sort.${screen}`, JSON.stringify(next)).catch(() => {
        // Hors Tauri (tests, apercu) : tri garde pour la session seulement.
      })
    },
    [screen, sort],
  )

  return [sort, toggle]
}

/** Remet a zero le cache des tris (tests). */
export function resetSortCache() {
  cache.clear()
}
