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
}: {
  label: ReactNode
  sortKey: string
  sort: SortState | null
  onSort: (key: string) => void
  alignRight?: boolean
}) {
  const active = sort?.key === sortKey
  const Icon = active && sort.dir === 'desc' ? ArrowDown : ArrowUp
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
