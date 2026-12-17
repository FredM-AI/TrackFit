import { useQuery, useQueryClient } from '@tanstack/react-query'
import { Link } from '@tanstack/react-router'
import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import type { PeriodKpis } from '@/bindings'
import { LowSample } from '@/components/LowSample'
import { ProfitCurveChart } from '@/components/ProfitCurveChart'
import { GlossaryTip } from '@/components/Tooltip'
import { getHomeSnapshot, onHandsNew } from '@/lib/api'
import { resolveDateRange, useFilterStore } from '@/lib/filters'
import type { GlossaryTerm } from '@/lib/glossary'
import {
  formatBbDelta,
  formatCentsAmount,
  formatCentsDelta,
  formatCentsPerHourDelta,
  formatCount,
  formatDurationMs,
  formatPercentDelta,
  formatPercentRate,
  signedValueClassName,
} from '@/lib/format'

function emptyPeriod(): PeriodKpis {
  return {
    tournaments_count: 0,
    cost_cents: 0,
    fees_cents: 0,
    profit_cents: 0,
    roi: null,
    itm_rate: null,
    abi_cents: null,
    allin_ev_diff_bb: 0,
    dollars_per_hour_cents: null,
  }
}

interface KpiCardProps {
  label: string
  /** Entree du Glossaire expliquee au survol du titre (M9-7). */
  term: GlossaryTerm
  valueText: string
  previousValueText?: string
  signedValue?: number
  /** Nombre de tournois de la periode, pour griser un ROI, un ITM ou un
   * €/h sous le seuil d'echantillon (M9-7) ; absent = jamais grise. */
  sampleTournaments?: number
}

function KpiCard({
  label,
  term,
  valueText,
  previousValueText,
  signedValue,
  sampleTournaments,
}: KpiCardProps) {
  const { t } = useTranslation()
  const value = (
    <span
      className={`text-lg [font-variant-numeric:tabular-nums] ${
        signedValue == null ? '' : signedValueClassName(signedValue)
      }`}
    >
      {valueText}
    </span>
  )
  return (
    <div className="flex flex-col gap-1 rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
      <span className="text-xs text-[var(--color-text-secondary)]">
        <GlossaryTip term={term}>{label}</GlossaryTip>
      </span>
      {sampleTournaments == null ? (
        value
      ) : (
        <LowSample tournaments={sampleTournaments}>{value}</LowSample>
      )}
      {previousValueText != null && (
        <span className="text-xs text-[var(--color-text-secondary)] [font-variant-numeric:tabular-nums]">
          {t('home.previousPeriod', { value: previousValueText })}
        </span>
      )}
    </div>
  )
}

/** Ecran Accueil (M6-2, PRD §13.1) : cartes KPI (periode courante vs
 * precedente, filtrable depuis M6-1 — par defaut les 30 derniers jours),
 * graphe G1 en format reduit (non filtre), derniere session, etat de
 * l'import. Sparklines et "top 3 leaks" differes (perimetre convenu avec
 * Frederic, 29/09 : historique par periode et moteur de benchmarks/leaks,
 * M7-2, pas encore construits). */
export function Home() {
  const { t } = useTranslation()
  const queryClient = useQueryClient()

  const range = useFilterStore((s) => s.perScreen.home)

  const snapshotQuery = useQuery({
    queryKey: ['home', 'snapshot', range],
    queryFn: () => getHomeSnapshot(resolveDateRange(range, Date.now())),
  })

  useEffect(() => {
    // Hors contexte Tauri (tests, apercu navigateur), `listen` rejette : on
    // degrade silencieusement, meme convention que AppShell.tsx.
    const unlisten = onHandsNew(() => {
      void queryClient.invalidateQueries({ queryKey: ['home', 'snapshot'] })
    }).catch(() => undefined)
    return () => {
      void unlisten.then((fn) => fn?.())
    }
  }, [queryClient])

  const snapshot = snapshotQuery.data
  const current = snapshot?.current_period ?? emptyPeriod()
  const previous = snapshot?.previous_period ?? undefined

  const kpis: KpiCardProps[] = [
    {
      label: t('home.kpis.profit'),
      term: 'profit',
      valueText: formatCentsDelta(current.profit_cents),
      previousValueText: previous && formatCentsDelta(previous.profit_cents),
      signedValue: current.profit_cents,
    },
    {
      label: t('home.kpis.roi'),
      term: 'roi',
      sampleTournaments: current.tournaments_count,
      valueText: formatPercentDelta(current.roi),
      previousValueText: previous && formatPercentDelta(previous.roi),
      signedValue: current.roi ?? undefined,
    },
    {
      label: t('home.kpis.itm'),
      term: 'itm',
      sampleTournaments: current.tournaments_count,
      valueText: formatPercentRate(current.itm_rate),
      previousValueText: previous && formatPercentRate(previous.itm_rate),
    },
    {
      label: t('home.kpis.abi'),
      term: 'abi',
      valueText: formatCentsAmount(current.abi_cents),
      previousValueText: previous && formatCentsAmount(previous.abi_cents),
    },
    {
      label: t('home.kpis.tournamentsCount'),
      term: 'tournaments',
      valueText: formatCount(current.tournaments_count),
      previousValueText: previous && formatCount(previous.tournaments_count),
    },
    {
      label: t('home.kpis.fees'),
      term: 'fees',
      valueText: formatCentsAmount(current.fees_cents),
      previousValueText: previous && formatCentsAmount(previous.fees_cents),
    },
    {
      label: t('home.kpis.allinEvDiff'),
      term: 'allinEvDiff',
      valueText: formatBbDelta(current.allin_ev_diff_bb),
      previousValueText: previous && formatBbDelta(previous.allin_ev_diff_bb),
      signedValue: current.allin_ev_diff_bb,
    },
    {
      label: t('home.kpis.dollarsPerHour'),
      term: 'dollarsPerHour',
      sampleTournaments: current.tournaments_count,
      valueText: formatCentsPerHourDelta(current.dollars_per_hour_cents),
      previousValueText: previous && formatCentsPerHourDelta(previous.dollars_per_hour_cents),
      signedValue: current.dollars_per_hour_cents ?? undefined,
    },
  ]

  const lastSession = snapshot?.last_session
  const importStatus = snapshot?.import_status

  return (
    <div className="flex flex-col gap-6 p-6">
      <div className="grid grid-cols-2 gap-3 sm:grid-cols-4">
        {kpis.map((kpi) => (
          <KpiCard key={kpi.label} {...kpi} />
        ))}
      </div>

      <div className="grid grid-cols-1 gap-4 lg:grid-cols-3">
        <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3 lg:col-span-2">
          <h2 className="mb-2 text-sm font-medium">{t('home.profitCurve.title')}</h2>
          <ProfitCurveChart points={snapshot?.profit_curve ?? []} />
        </div>

        <div className="flex flex-col gap-4">
          <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
            <h2 className="mb-2 text-sm font-medium">{t('home.lastSession.title')}</h2>
            {lastSession ? (
              <ul className="flex flex-col gap-1 text-xs text-[var(--color-text-secondary)] [font-variant-numeric:tabular-nums]">
                <li>
                  {t('home.lastSession.duration', {
                    value: formatDurationMs(lastSession.ended_at - lastSession.started_at),
                  })}
                </li>
                <li>
                  {t('home.lastSession.tournamentsCount', { count: lastSession.tournaments })}
                </li>
                <li>{t('home.lastSession.handsCount', { count: lastSession.hands })}</li>
                <li className={signedValueClassName(lastSession.profit_cents)}>
                  {t('home.lastSession.profit', { value: formatCentsDelta(lastSession.profit_cents) })}
                </li>
                {lastSession.best_tournament_name != null && (
                  <li>
                    {t('home.lastSession.best', {
                      name: lastSession.best_tournament_name,
                      value: formatCentsDelta(lastSession.best_tournament_profit_cents),
                    })}
                  </li>
                )}
                {lastSession.worst_tournament_name != null && (
                  <li>
                    {t('home.lastSession.worst', {
                      name: lastSession.worst_tournament_name,
                      value: formatCentsDelta(lastSession.worst_tournament_profit_cents),
                    })}
                  </li>
                )}
              </ul>
            ) : (
              <p className="text-xs text-[var(--color-text-secondary)]">
                {t('home.lastSession.none')}
              </p>
            )}
          </div>

          <div className="rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
            <h2 className="mb-2 text-sm font-medium">{t('home.importStatus.title')}</h2>
            <ul className="flex flex-col gap-1 text-xs text-[var(--color-text-secondary)] [font-variant-numeric:tabular-nums]">
              <li>
                {t('home.importStatus.watchedRoots', {
                  count: importStatus?.watched_roots_count ?? 0,
                })}
              </li>
              <li>
                {t('home.importStatus.totalHands', { count: importStatus?.total_hands ?? 0 })}
              </li>
              <li>
                {/* M9-2 : le compteur mene a l'ecran Logs. */}
                <Link to="/logs" className="underline">
                  {t('home.importStatus.unresolvedErrors', {
                    count: importStatus?.unresolved_errors_count ?? 0,
                  })}
                </Link>
              </li>
            </ul>
          </div>
        </div>
      </div>
    </div>
  )
}
