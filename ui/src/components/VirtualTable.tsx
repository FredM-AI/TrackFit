import { useVirtualizer } from '@tanstack/react-virtual'
import { type CSSProperties, Fragment, type Key, type ReactNode, useEffect, useRef } from 'react'
import { SortButton } from '@/components/SortButton'
import { ariaSort, type SortState } from '@/lib/sort'

/** Une colonne : en-tete et piste de grille CSS. Les colonnes de texte
 * s'elargissent (`minmax(160px, 2fr)`), celles de chiffres gardent une
 * largeur fixe (`90px`). */
export interface VirtualTableColumn {
  key: string
  header: ReactNode
  width: string
  align?: 'right'
  /** En-tete triable (M9-4). */
  sortable?: boolean
}

/** Proprietes a poser sur l'element racine de chaque ligne (`div`, `Link`...)
 * pour qu'il prenne sa place dans la grille virtualisee. */
export interface VirtualRowProps {
  className: string
  style: CSSProperties
}

interface VirtualTableProps {
  columns: VirtualTableColumn[]
  rowCount: number
  rowHeight?: number
  overscan?: number
  /** Cle React d'une ligne (par defaut, son index). */
  getRowKey?: (index: number) => Key
  renderRow: (index: number, rowProps: VirtualRowProps) => ReactNode
  /** Tri courant et clic sur un en-tete triable (M9-4). */
  sort?: SortState | null
  onSort?: (key: string) => void
  /** Premiere et derniere ligne rendues, a chaque changement (pagination
   * des Mains). */
  onRangeChange?: (start: number, end: number) => void
}

/** Tableau virtualise commun aux ecrans Tournois et Mains (M9-6) : un seul
 * conteneur defile dans les deux sens, l'en-tete est colle en haut a
 * l'interieur (toujours aligne sur les lignes), la grille occupe toute la
 * largeur disponible. Seules les lignes visibles sont dans le DOM. */
export function VirtualTable({
  columns,
  rowCount,
  rowHeight = 32,
  overscan = 12,
  getRowKey,
  renderRow,
  onRangeChange,
  sort = null,
  onSort,
}: VirtualTableProps) {
  const parentRef = useRef<HTMLDivElement>(null)
  const gridTemplateColumns = columns.map((c) => c.width).join(' ')

  const rowVirtualizer = useVirtualizer({
    count: rowCount,
    getScrollElement: () => parentRef.current,
    estimateSize: () => rowHeight,
    overscan,
  })
  const virtualItems = rowVirtualizer.getVirtualItems()
  const first = virtualItems[0]?.index ?? 0
  const last = virtualItems[virtualItems.length - 1]?.index ?? -1

  useEffect(() => {
    onRangeChange?.(first, last)
  }, [first, last, onRangeChange])

  return (
    <div ref={parentRef} data-virtual-table-scroll className="min-h-0 flex-1 overflow-auto">
      <div style={{ minWidth: 'max-content', width: '100%' }}>
        <div
          role="row"
          className="sticky top-0 z-10 grid gap-2 border-b border-[var(--color-border)] bg-[var(--color-bg)] px-2 py-1 text-xs text-[var(--color-text-secondary)]"
          style={{ gridTemplateColumns }}
        >
          {columns.map((col) => (
            <div
              key={col.key}
              role="columnheader"
              aria-sort={col.sortable ? ariaSort(sort, col.key) : undefined}
              // Pas de `truncate` sur la cellule : il couperait l'infobulle
              // d'un en-tete (M9-7) ; le texte est tronque a l'interieur.
              className={col.align === 'right' ? 'min-w-0 text-right' : 'min-w-0'}
            >
              {col.sortable && onSort ? (
                <SortButton
                  label={col.header}
                  sortKey={col.key}
                  sort={sort}
                  onSort={onSort}
                  alignRight={col.align === 'right'}
                />
              ) : (
                typeof col.header === 'string' ? (
                  <span className="block truncate">{col.header}</span>
                ) : (
                  col.header
                )
              )}
            </div>
          ))}
        </div>
        <div style={{ height: rowVirtualizer.getTotalSize(), position: 'relative' }}>
          {virtualItems.map((virtualRow) => (
            <Fragment key={getRowKey ? getRowKey(virtualRow.index) : virtualRow.index}>
              {renderRow(virtualRow.index, {
                className:
                  'grid items-center gap-2 border-b border-[var(--color-border)] px-2 text-xs [font-variant-numeric:tabular-nums] hover:bg-[var(--color-surface-2)]',
                style: {
                  gridTemplateColumns,
                  position: 'absolute',
                  top: 0,
                  left: 0,
                  width: '100%',
                  height: rowHeight,
                  transform: `translateY(${virtualRow.start}px)`,
                },
              })}
            </Fragment>
          ))}
        </div>
      </div>
    </div>
  )
}

