import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useTranslation } from 'react-i18next'
import { getMaintenanceInfo, vacuumDatabase } from '@/lib/api'
import { appLocale } from '@/lib/format'

const MAINTENANCE_QUERY_KEY = ['maintenance-info']

function formatMegabytes(bytes: number): string {
  return new Intl.NumberFormat(appLocale(), { maximumFractionDigits: 1 }).format(bytes / 1_048_576)
}

/** M8-1 (PRD §13.9 « Maintenance », ADR-007) : chemin des donnees, taille
 * de la base et compactage (VACUUM). */
export function MaintenanceSection() {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const infoQuery = useQuery({ queryKey: MAINTENANCE_QUERY_KEY, queryFn: getMaintenanceInfo })
  const vacuum = useMutation({
    mutationFn: () => vacuumDatabase(),
    onSuccess: (info) => queryClient.setQueryData(MAINTENANCE_QUERY_KEY, info),
  })
  const info = infoQuery.data

  return (
    <section className="flex flex-col gap-3 rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
      <h2 className="text-sm font-medium">{t('settings.maintenance.title')}</h2>
      {info && (
        <dl className="flex flex-col gap-1 text-xs">
          <div className="flex flex-col">
            <dt className="text-[var(--color-text-secondary)]">{t('settings.maintenance.dataDir')}</dt>
            <dd className="break-all font-mono">{info.data_dir}</dd>
          </div>
          <div className="flex gap-2">
            <dt className="text-[var(--color-text-secondary)]">{t('settings.maintenance.dbSize')}</dt>
            <dd className="tabular-nums">
              {t('settings.maintenance.megabytes', { size: formatMegabytes(info.database_size_bytes) })}
            </dd>
          </div>
        </dl>
      )}
      <p className="text-xs text-[var(--color-text-secondary)]">{t('settings.maintenance.vacuumIntro')}</p>
      <button
        type="button"
        disabled={vacuum.isPending}
        onClick={() => vacuum.mutate()}
        className="self-start rounded bg-[var(--color-surface-3)] px-4 py-1.5 text-sm disabled:opacity-40"
      >
        {vacuum.isPending ? t('settings.maintenance.vacuuming') : t('settings.maintenance.vacuum')}
      </button>
      {vacuum.isSuccess && (
        <p className="text-xs text-[var(--color-text-secondary)]">{t('settings.maintenance.vacuumDone')}</p>
      )}
      {vacuum.isError && (
        <p className="text-xs text-[var(--color-negative)]">
          {vacuum.error instanceof Error ? vacuum.error.message : String(vacuum.error)}
        </p>
      )}
    </section>
  )
}
