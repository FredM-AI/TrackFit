import { useMemo, useState } from 'react'
import { useQuery } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { LowSample } from '@/components/LowSample'
import { SortButton } from '@/components/SortButton'
import { GlossaryTip } from '@/components/Tooltip'
import type {
  DayOfWeekPivotRowPayload,
  HourPivotRowPayload,
  MonthPivotRowPayload,
  PivotKpisPayload,
  PivotRowPayload,
  SpeedPivotRowPayload,
} from '@/bindings'
import { ChipCurveChart } from '@/components/ChipCurveChart'
import { FinishDistributionChart } from '@/components/FinishDistributionChart'
import { ProfitCurveChart } from '@/components/ProfitCurveChart'
import { RoiByBuyinChart } from '@/components/RoiByBuyinChart'
import { VolumeChart } from '@/components/VolumeChart'
import { getResultsSnapshot } from '@/lib/api'
import { resolveDateRange, useFilterStore } from '@/lib/filters'
import type { GlossaryTerm } from '@/lib/glossary'
import { ariaSort, type SortValue, sortRows, useSortState } from '@/lib/sort'
import { formatCentsAmount, formatCentsDelta, formatCount, formatPercentDelta, formatPercentRate } from '@/lib/format'

function downloadCsv(csv: string, filename: string) {
  const blob = new Blob([csv], { type: 'text/csv;charset=utf-8;' })
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = filename
  document.body.appendChild(link)
  link.click()
  document.body.removeChild(link)
  URL.revokeObjectURL(url)
}

type PivotDimension = 'buyinKo' | 'speed' | 'dayOfWeek' | 'hour' | 'month'

interface PivotDisplayRow {
  key: string
  label: string
  kpis: PivotKpisPayload
}

/** Colonnes du pivot, dans l'ordre d'affichage (M9-4 : toutes triables). */
const PIVOT_COLUMNS: { key: string; labelKey: string; term?: GlossaryTerm }[] = [
  { key: 'label', labelKey: '' },
  { key: 'tournaments', labelKey: 'results.pivot.tournamentsColumn', term: 'tournaments' },
  { key: 'cost', labelKey: 'results.pivot.costColumn', term: 'cost' },
  { key: 'fees', labelKey: 'results.pivot.feesColumn', term: 'fees' },
  { key: 'profit', labelKey: 'results.pivot.profitColumn', term: 'profit' },
  { key: 'roi', labelKey: 'results.pivot.roiColumn', term: 'roi' },
  { key: 'itm', labelKey: 'results.pivot.itmColumn', term: 'itm' },
  { key: 'abi', labelKey: 'results.pivot.abiColumn', term: 'abi' },
]

/** Valeur de tri d'une colonne du pivot : la dimension garde son ordre
 * naturel (tranches de buy-in, jours, heures, mois), les mesures sont
 * comparees par valeur. */
function pivotSortValue(row: PivotDisplayRow & { order: number }, key: string): SortValue {
  switch (key) {
    case 'label':
      return row.order
    case 'tournaments':
      return row.kpis.tournaments_count
    case 'cost':
      return row.kpis.cost_cents
    case 'fees':
      return row.kpis.fees_cents
    case 'profit':
      return row.kpis.profit_cents
    case 'roi':
      return row.kpis.roi
    case 'itm':
      return row.kpis.itm_rate
    case 'abi':
      return row.kpis.abi_cents
    default:
      return null
  }
}

function buyinKoRows(rows: PivotRowPayload[], t: (key: string) => string): PivotDisplayRow[] {
  return rows.map((row) => ({
    key: `${row.buyin_min_cents}-${row.is_ko}`,
    label: `${formatCentsAmount(row.buyin_min_cents)}${row.buyin_max_cents == null ? '+' : `–${formatCentsAmount(row.buyin_max_cents)}`} · ${row.is_ko ? t('results.pivot.ko') : t('results.pivot.nonKo')}`,
    kpis: {
      tournaments_count: row.tournaments_count,
      cost_cents: row.cost_cents,
      fees_cents: row.fees_cents,
      profit_cents: row.profit_cents,
      roi: row.roi,
      itm_rate: row.itm_rate,
      abi_cents: row.abi_cents,
    },
  }))
}

function speedLabel(speed: string | null, t: (key: string) => string): string {
  switch (speed) {
    case 'turbo':
      return t('results.pivot.speedTurbo')
    case 'semiturbo':
      return t('results.pivot.speedSemiturbo')
    case 'normal':
      return t('results.pivot.speedNormal')
    default:
      return speed ?? t('results.pivot.speedUnknown')
  }
}

function speedRows(rows: SpeedPivotRowPayload[], t: (key: string) => string): PivotDisplayRow[] {
  return rows.map((row) => ({
    key: row.speed ?? 'unknown',
    label: speedLabel(row.speed, t),
    kpis: row.kpis,
  }))
}

function dayOfWeekRows(rows: DayOfWeekPivotRowPayload[], t: (key: string) => string): PivotDisplayRow[] {
  return rows.map((row) => ({
    key: `${row.weekday}`,
    label: t(`results.pivot.weekday.${row.weekday}`),
    kpis: row.kpis,
  }))
}

function hourRows(rows: HourPivotRowPayload[]): PivotDisplayRow[] {
  return rows.map((row) => ({
    key: `${row.hour}`,
    label: `${row.hour}h`,
    kpis: row.kpis,
  }))
}

function monthRows(rows: MonthPivotRowPayload[], t: (key: string) => string): PivotDisplayRow[] {
  return rows.map((row) => ({
    key: `${row.month}`,
    label: t(`results.pivot.month.${row.month}`),
    kpis: row.kpis,
  }))
}

/** Ecran Resultats (M6-3, PRD §9.2/§13.2) : G1 (repris de M6-2), G2 (reel vs
 * EV all-in), G3 (ROI par buy-in), G6 (volume par jour), G5 (distribution
 * des places, sans la mise en evidence de "la bulle" — bloquee, voir
 * docs/BACKLOG.md), pivot complet (buy-in x format, vitesse, jour de
 * semaine, heure, mois) + export CSV. G4 (ROI par format complet) reste
 * bloque en permanence (docs/BACKLOG.md). */
export function Results() {
  const { t } = useTranslation()
  const [pivotDimension, setPivotDimension] = useState<PivotDimension>('buyinKo')

  const range = useFilterStore((s) => s.perScreen.results)

  const snapshotQuery = useQuery({
    queryKey: ['results', 'snapshot', range],
    queryFn: () => getResultsSnapshot(resolveDateRange(range, Date.now())),
  })

  const snapshot = snapshotQuery.data
  // M9-7 : nombre de tournois de la periode (chaque tournoi a un mois).
  const periodTournaments = (snapshot?.pivot_month ?? []).reduce(
    (sum, row) => sum + row.kpis.tournaments_count,
    0,
  )

  const [pivotSort, togglePivotSort] = useSortState('results', null)

  const unsortedPivotRows = useMemo<PivotDisplayRow[]>(() => {
    if (!snapshot) return []
    switch (pivotDimension) {
      case 'buyinKo':
        return buyinKoRows(snapshot.pivot, t)
      case 'speed':
        return speedRows(snapshot.pivot_speed, t)
      case 'dayOfWeek':
        return dayOfWeekRows(snapshot.pivot_day_of_week, t)
      case 'hour':
        return hourRows(snapshot.pivot_hour)
      case 'month':
        return monthRows(snapshot.pivot_month, t)
      default:
        return []
    }
  }, [snapshot, pivotDimension, t])

  const pivotRows = useMemo(
    () =>
      sortRows(
        unsortedPivotRows.map((row, order) => ({ ...row, order })),
        pivotSort,
        pivotSortValue,
      ),
    [unsortedPivotRows, pivotSort],
  )

  const pivotCsv = useMemo(() => {
    if (!snapshot) return ''
    switch (pivotDimension) {
      case 'buyinKo':
        return snapshot.pivot_csv
      case 'speed':
        return snapshot.pivot_speed_csv
      case 'dayOfWeek':
        return snapshot.pivot_day_of_week_csv
      case 'hour':
        return snapshot.pivot_hour_csv
      case 'month':
        return snapshot.pivot_month_csv
      default:
        return ''
    }
  }, [snapshot, pivotDimension])

  const dimensionButtons: { id: PivotDimension; labelKey: string }[] = [
    { id: 'buyinKo', labelKey: 'results.pivot.dimension.buyinKo' },
    { id: 'speed', labelKey: 'results.pivot.dimension.speed' },
    { id: 'dayOfWeek', labelKey: 'results.pivot.dimension.dayOfWeek' },
    { id: 'hour', labelKey: 'results.pivot.dimension.hour' },
    { id: 'month', labelKey: 'results.pivot.dimension.month' },
  ]

  return (
    <div className="flex flex-col gap-6 p-6">
      <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
          <h2 className="mb-2 text-sm font-medium">{t('results.profitCurveTitle')}</h2>
          <ProfitCurveChart points={snapshot?.profit_curve ?? []} />
        </div>

        <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
          <h2 className="mb-2 text-sm font-medium">{t('results.chipCurve.title')}</h2>
          <ChipCurveChart points={snapshot?.chip_curve ?? []} />
        </div>
      </div>

      <div className="grid grid-cols-1 gap-4 lg:grid-cols-2">
        <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
          <h2 className="mb-2 text-sm font-medium">{t('results.roiByBuyin.title')}</h2>
          <RoiByBuyinChart rows={snapshot?.roi_by_buyin ?? []} />
        </div>

        <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
          <h2 className="mb-2 text-sm font-medium">{t('results.finishDistribution.title')}</h2>
          <FinishDistributionChart buckets={snapshot?.finish_percentile_distribution ?? []} />
        </div>
      </div>

      <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
        <h2 className="mb-2 text-sm font-medium">{t('results.volume.title')}</h2>
        <VolumeChart points={snapshot?.volume ?? []} />
      </div>

      <div className="grid grid-cols-2 gap-4 sm:grid-cols-4">
        <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
          <p className="text-xs text-[var(--color-text-secondary)]">
            <GlossaryTip term="avgFinishPosition">
              {t('results.additionalKpis.avgFinishPosition')}
            </GlossaryTip>
          </p>
          <p className="mt-1 text-lg font-semibold [font-variant-numeric:tabular-nums]">
            <LowSample tournaments={periodTournaments}>
              {snapshot?.additional_kpis.avg_finish_position == null
                ? '—'
                : formatCount(Math.round(snapshot.additional_kpis.avg_finish_position))}
            </LowSample>
          </p>
        </div>
        <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
          <p className="text-xs text-[var(--color-text-secondary)]">
            <GlossaryTip term="finalTableRate">{t('results.additionalKpis.finalTableRate')}</GlossaryTip>
          </p>
          <p className="mt-1 text-lg font-semibold [font-variant-numeric:tabular-nums]">
            <LowSample tournaments={periodTournaments}>
              {formatPercentRate(snapshot?.additional_kpis.final_table_rate)}
            </LowSample>
          </p>
        </div>
        <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
          <p className="text-xs text-[var(--color-text-secondary)]">{t('results.additionalKpis.bestWin')}</p>
          <p className="mt-1 text-lg font-semibold [font-variant-numeric:tabular-nums]">
            {formatCentsAmount(snapshot?.additional_kpis.best_win_cents ?? 0)}
          </p>
        </div>
        <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
          <p className="text-xs text-[var(--color-text-secondary)]">
            {t('results.additionalKpis.biggestTournament')}
          </p>
          <p className="mt-1 text-lg font-semibold [font-variant-numeric:tabular-nums]">
            {formatCount(snapshot?.additional_kpis.biggest_tournament_entrants)}
          </p>
        </div>
      </div>

      <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
        <div className="mb-2 flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-2">
            <h2 className="text-sm font-medium">{t('results.pivot.title')}</h2>
            <div className="flex gap-1">
              {dimensionButtons.map((dimension) => (
                <button
                  key={dimension.id}
                  type="button"
                  onClick={() => setPivotDimension(dimension.id)}
                  className={`rounded px-2 py-1 text-xs ${
                    pivotDimension === dimension.id
                      ? 'bg-[var(--color-accent)] text-[var(--color-bg)]'
                      : 'bg-[var(--color-surface-1)] text-[var(--color-text-secondary)]'
                  }`}
                >
                  {t(dimension.labelKey)}
                </button>
              ))}
            </div>
          </div>
          <button
            type="button"
            disabled={pivotRows.length === 0}
            onClick={() => downloadCsv(pivotCsv, `resultats-${pivotDimension}.csv`)}
            className="rounded bg-[var(--color-accent)] px-3 py-1 text-xs text-[var(--color-bg)] disabled:opacity-40"
          >
            {t('results.pivot.exportCsv')}
          </button>
        </div>

        {pivotRows.length > 0 ? (
          <table className="w-full text-xs [font-variant-numeric:tabular-nums]">
            <thead>
              <tr className="text-left text-[var(--color-text-secondary)]">
                {PIVOT_COLUMNS.map((col, i) => {
                  const first = i === 0
                  const label = first
                    ? t(dimensionButtons.find((d) => d.id === pivotDimension)?.labelKey ?? '')
                    : t(col.labelKey)
                  return (
                    <th
                      key={col.key}
                      aria-sort={ariaSort(pivotSort, col.key)}
                      className={`py-1 ${i < PIVOT_COLUMNS.length - 1 ? 'pr-3' : ''} ${first ? '' : 'text-right'}`}
                    >
                      {col.term ? (
                        <span className="inline-flex items-center justify-end gap-1">
                          <GlossaryTip term={col.term}>{label}</GlossaryTip>
                          <SortButton
                            label={label}
                            sortKey={col.key}
                            sort={pivotSort}
                            onSort={togglePivotSort}
                            iconOnly={t('sort.by', { label })}
                          />
                        </span>
                      ) : (
                        <SortButton
                          label={label}
                          sortKey={col.key}
                          sort={pivotSort}
                          onSort={togglePivotSort}
                          alignRight={!first}
                        />
                      )}
                    </th>
                  )
                })}
              </tr>
            </thead>
            <tbody>
              {pivotRows.map((row) => (
                <tr key={row.key} className="border-t border-[var(--color-border)]">
                  <td className="py-1 pr-3">{row.label}</td>
                  <td className="py-1 pr-3 text-right">{formatCount(row.kpis.tournaments_count)}</td>
                  <td className="py-1 pr-3 text-right">{formatCentsAmount(row.kpis.cost_cents)}</td>
                  <td className="py-1 pr-3 text-right">{formatCentsAmount(row.kpis.fees_cents)}</td>
                  <td className="py-1 pr-3 text-right">{formatCentsDelta(row.kpis.profit_cents)}</td>
                  <td className="py-1 pr-3 text-right">
                    <LowSample tournaments={row.kpis.tournaments_count}>
                      {formatPercentDelta(row.kpis.roi)}
                    </LowSample>
                  </td>
                  <td className="py-1 pr-3 text-right">
                    <LowSample tournaments={row.kpis.tournaments_count}>
                      {formatPercentRate(row.kpis.itm_rate)}
                    </LowSample>
                  </td>
                  <td className="py-1 text-right">{formatCentsAmount(row.kpis.abi_cents)}</td>
                </tr>
              ))}
            </tbody>
          </table>
        ) : (
          <p className="text-xs text-[var(--color-text-secondary)]">{t('results.pivot.empty')}</p>
        )}
      </div>
    </div>
  )
}
