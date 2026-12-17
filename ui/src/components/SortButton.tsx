import { ArrowDown, ArrowUp } from 'lucide-react'
import type { ReactNode } from 'react'
import type { SortState } from '@/lib/sort'

/** Libelle d'en-tete cliquable avec la fleche du sens courant (M9-4). */
export function SortButton({
  label,
  sortKey,
  sort,
  onSort,
  alignRight = false,
  iconOnly,
}: {
  label: ReactNode
  sortKey: string
  sort: SortState | null
  onSort: (key: string) => void
  alignRight?: boolean
  /** Fleche seule (le libelle est affiche a cote, avec son infobulle,
   * M9-7) : `iconOnly` est alors le nom accessible du bouton. */
  iconOnly?: string
}) {
  const active = sort?.key === sortKey
  const Icon = active && sort.dir === 'desc' ? ArrowDown : ArrowUp
  if (iconOnly) {
    return (
      <button
        type="button"
        aria-label={iconOnly}
        title={iconOnly}
        onClick={() => onSort(sortKey)}
        className={`inline-flex shrink-0 items-center hover:text-[var(--color-text-primary)] ${
          active ? 'text-[var(--color-text-primary)]' : 'opacity-40'
        }`}
      >
        <Icon aria-hidden className="size-3" />
      </button>
    )
  }
  return (
    <button
      type="button"
      onClick={() => onSort(sortKey)}
      className={`inline-flex max-w-full items-center gap-0.5 hover:text-[var(--color-text-primary)] ${
        alignRight ? 'flex-row-reverse' : ''
      } ${active ? 'text-[var(--color-text-primary)]' : ''}`}
    >
      <span className="truncate">{label}</span>
      <Icon aria-hidden className={`size-3 shrink-0 ${active ? '' : 'invisible'}`} />
    </button>
  )
}
