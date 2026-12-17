import { useMutation, useQueries, useQuery, useQueryClient } from '@tanstack/react-query'
import { useNavigate } from '@tanstack/react-router'
import { useCallback, useMemo, useState } from 'react'
import { useTranslation } from 'react-i18next'
import type { HandListRowPayload } from '@/bindings'
import { GlossaryTip } from '@/components/Tooltip'
import { VirtualTable, type VirtualTableColumn } from '@/components/VirtualTable'
import { getHandsCount, getHandsPage, listTags, tagHands } from '@/lib/api'
import { resolveDateRange, useFilterStore } from '@/lib/filters'
import { useSortState } from '@/lib/sort'
import { formatBbAmount, formatBbDelta, formatCount, formatDate, signedValueClassName } from '@/lib/format'

/** Taille de page cote frontend (pas liee a une valeur backend) : assez
 * grande pour couvrir plusieurs ecrans de defilement sans multiplier les
 * appels IPC, assez petite pour rester rapide a charger par page (M6-5,
 * NFR-P7 : "premier affichage < 500 ms"). */
const PAGE_SIZE = 100
const ROW_HEIGHT_PX = 32

function pageIndexOf(rowIndex: number): number {
  return Math.floor(rowIndex / PAGE_SIZE)
}

/** Ecran Mains (M6-5, PRD §13.4) : tableau virtualise du profil Hero actif,
 * paginee cote backend (le volume vise 1M+ mains, NFR-P7 : "premier
 * affichage < 500 ms" — pas de fetch-all comme M6-3/M6-4, quelques
 * milliers de tournois tiennent en memoire mais pas des millions de
 * mains). Selection multiple -> tag en masse (les 9 tags predefinis,
 * `docs/BACKLOG.md` : creer un tag libre reste le perimetre de M7-4).
 * Double-clic -> Replayer (M7-3, `/replayer/$handId`). */
export function Hands() {
  const { t } = useTranslation()
  const navigate = useNavigate()
  const queryClient = useQueryClient()
  const [selected, setSelected] = useState<Set<number>>(new Set())

  const range = useFilterStore((s) => s.perScreen.hands)
  // M9-4 : seule la Date est triable ici, cote serveur (index existant) ;
  // les autres colonnes le deviendront avec le tri serveur complet (M9-13).
  const [sort, toggleSort] = useSortState('hands', { key: 'date', dir: 'desc' })
  const oldestFirst = sort?.dir === 'asc'

  const countQuery = useQuery({
    queryKey: ['hands', 'count', range],
    queryFn: () => getHandsCount(resolveDateRange(range, Date.now())),
  })
  const total = countQuery.data ?? 0

  const tagsQuery = useQuery({ queryKey: ['tags'], queryFn: listTags })

  // M9-6 : lignes rendues par `VirtualTable`, pour charger les bonnes pages.
  const [visible, setVisible] = useState({ start: 0, end: -1 })
  const onRangeChange = useCallback((start: number, end: number) => setVisible({ start, end }), [])
  const neededPages = useMemo(() => {
    if (visible.end < visible.start) return []
    const pages: number[] = []
    for (let page = pageIndexOf(visible.start); page <= pageIndexOf(visible.end); page += 1) {
      pages.push(page)
    }
    return pages
  }, [visible])

  const pageQueries = useQueries({
    queries: neededPages.map((pageIndex) => ({
      queryKey: ['hands', 'page', range, oldestFirst, pageIndex],
      queryFn: () =>
        getHandsPage(
          PAGE_SIZE,
          pageIndex * PAGE_SIZE,
          resolveDateRange(range, Date.now()),
          oldestFirst,
        ),
      staleTime: 60_000,
    })),
  })

  const rowsByIndex = useMemo(() => {
    const map = new Map<number, HandListRowPayload>()
    neededPages.forEach((pageIndex, i) => {
      const rows = pageQueries[i]?.data
      if (!rows) return
      rows.forEach((row, offsetInPage) => {
        map.set(pageIndex * PAGE_SIZE + offsetInPage, row)
      })
    })
    return map
  }, [neededPages, pageQueries])

  const tagMutation = useMutation({
    mutationFn: (tagId: number) => tagHands(Array.from(selected), tagId, Date.now()),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ['hands', 'page'] })
      setSelected(new Set())
    },
  })

  function toggleSelected(handId: number) {
    setSelected((prev) => {
      const next = new Set(prev)
      if (next.has(handId)) {
        next.delete(handId)
      } else {
        next.add(handId)
      }
      return next
    })
  }

  /** M9-6 : tournoi, board et tags prennent la largeur restante ; les
   * chiffres gardent la leur. */
  const columns: VirtualTableColumn[] = [
    { key: 'select', header: null, width: '28px' },
    { key: 'date', header: t('hands.columns.date'), width: '150px', sortable: true },
    { key: 'tournament', header: t('hands.columns.tournament'), width: 'minmax(160px, 2fr)' },
    { key: 'level', header: t('hands.columns.level'), width: '60px', align: 'right' },
    { key: 'position', header: t('hands.columns.position'), width: '60px' },
    { key: 'depth', header: t('hands.columns.depth'), width: '80px', align: 'right' },
    { key: 'cards', header: t('hands.columns.cards'), width: '90px' },
    {
      key: 'line',
      header: <GlossaryTip term="preflopLine">{t('hands.columns.preflopLine')}</GlossaryTip>,
      width: '90px',
    },
    { key: 'board', header: t('hands.columns.board'), width: 'minmax(130px, 1fr)' },
    { key: 'result', header: t('hands.columns.result'), width: '80px', align: 'right' },
    { key: 'evDiff', header: t('hands.columns.evDiff'), width: '80px', align: 'right' },
    { key: 'tags', header: t('hands.columns.tags'), width: 'minmax(120px, 1fr)' },
  ]

  return (
    <div className="flex h-full flex-col gap-3 p-6">
      <div className="flex items-center justify-between gap-3">
        <h1 className="text-sm font-medium">{t('nav.hands')}</h1>
        {selected.size > 0 && (
          <div className="flex flex-wrap items-center gap-2">
            <span className="text-xs text-[var(--color-text-secondary)]">
              {t('hands.selectedCount', { count: selected.size })}
            </span>
            {(tagsQuery.data ?? []).map((tag) => (
              <button
                key={tag.id}
                type="button"
                disabled={tagMutation.isPending}
                onClick={() => tagMutation.mutate(tag.id)}
                className="rounded bg-[var(--color-surface-3)] px-2 py-1 text-xs disabled:opacity-40"
              >
                {t(tag.label_key)}
              </button>
            ))}
          </div>
        )}
      </div>

      {total === 0 ? (
        <p className="text-xs text-[var(--color-text-secondary)]">{t('hands.empty')}</p>
      ) : (
        <VirtualTable
          columns={columns}
          rowCount={total}
          rowHeight={ROW_HEIGHT_PX}
          overscan={20}
          onRangeChange={onRangeChange}
          sort={sort}
          onSort={toggleSort}
          renderRow={(index, rowProps) => {
            const row = rowsByIndex.get(index)
            return (
              <div
                {...rowProps}
                onDoubleClick={() => {
                  if (row) {
                    void navigate({
                      to: '/replayer/$handId',
                      params: { handId: String(row.hand_id) },
                    })
                  }
                }}
              >
                {row ? (
                  <>
                    <input
                      type="checkbox"
                      checked={selected.has(row.hand_id)}
                      onChange={() => toggleSelected(row.hand_id)}
                      onClick={(e) => e.stopPropagation()}
                    />
                    <div className="truncate">{formatDate(row.played_at)}</div>
                    <div className="truncate">{row.tournament_name ?? '—'}</div>
                    <div className="text-right">{formatCount(row.level)}</div>
                    <div>{row.position ?? '—'}</div>
                    <div className="text-right">{formatBbAmount(row.eff_stack_bb)}</div>
                    <div className="truncate">{row.hole_cards ?? '—'}</div>
                    <div className="truncate">{row.preflop_line ?? '—'}</div>
                    <div className="truncate">{row.board || '—'}</div>
                    <div className={`text-right ${signedValueClassName(row.net_bb ?? 0)}`}>
                      {formatBbDelta(row.net_bb)}
                    </div>
                    <div className="text-right">{formatBbDelta(row.allin_ev_diff_bb)}</div>
                    <div className="truncate">
                      {row.tag_label_keys.map((key) => t(key)).join(', ')}
                    </div>
                  </>
                ) : (
                  <div className="text-[var(--color-text-secondary)]" style={{ gridColumn: '1 / -1' }}>
                    {t('hands.loadingRow')}
                  </div>
                )}
              </div>
            )
          }}
        />
      )}
    </div>
  )
}
