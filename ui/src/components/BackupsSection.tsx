import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { backupNow, listBackups, onBackupDone, restoreBackup } from '@/lib/api'
import { NumberSetting } from '@/components/SettingFields'
import { appLocale, formatDate } from '@/lib/format'
import { useAppSettings } from '@/lib/settings'

const BACKUPS_QUERY_KEY = ['backups']

function formatMegabytes(bytes: number): string {
  return new Intl.NumberFormat(appLocale(), { maximumFractionDigits: 1 }).format(bytes / 1_048_576)
}

/** M8-2 (PRD §17.2, §13.9 « Sauvegardes ») : sauvegardes presentes,
 * « Sauvegarder maintenant » et restauration avec confirmation (l'app
 * redemarre ; la base courante est conservee a cote). La sauvegarde
 * mensuelle automatique tourne cote Rust. */
export function BackupsSection() {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const backupsQuery = useQuery({ queryKey: BACKUPS_QUERY_KEY, queryFn: listBackups })
  const backups = backupsQuery.data ?? []
  const settings = useAppSettings().data
  const [confirming, setConfirming] = useState<string | null>(null)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    const unlisten = onBackupDone(() => {
      void queryClient.invalidateQueries({ queryKey: BACKUPS_QUERY_KEY })
    })
    return () => {
      void unlisten.then((fn) => fn())
    }
  }, [queryClient])

  const backupMutation = useMutation({
    mutationFn: () => backupNow(),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: BACKUPS_QUERY_KEY }),
    onError: (err) => setError(err instanceof Error ? err.message : String(err)),
  })

  const restoreMutation = useMutation({
    mutationFn: (fileName: string) => restoreBackup(fileName),
    onError: (err) => setError(err instanceof Error ? err.message : String(err)),
  })

  function kindLabel(kind: string) {
    switch (kind) {
      case 'monthly':
      case 'weekly':
        return t('settings.backups.kind.monthly')
      case 'premigration':
        return t('settings.backups.kind.premigration')
      default:
        return t('settings.backups.kind.manual')
    }
  }

  return (
    <section className="flex flex-col gap-3 rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
      <h2 className="text-sm font-medium">{t('settings.backups.title')}</h2>
      {settings && (
        <>
          <p className="text-xs text-[var(--color-text-secondary)]">
            {t('settings.backups.intro', {
              day: settings.backup_day,
              hour: settings.backup_hour,
              retention: settings.backup_retention,
            })}
          </p>
          <NumberSetting
            settingKey="backup_day"
            value={settings.backup_day}
            label={t('settings.backups.day')}
            min={1}
            max={28}
          />
          <NumberSetting
            settingKey="backup_hour"
            value={settings.backup_hour}
            label={t('settings.backups.hour')}
            min={0}
            max={23}
          />
          <NumberSetting
            settingKey="backup_retention"
            value={settings.backup_retention}
            label={t('settings.backups.retention')}
            min={1}
            max={50}
          />
        </>
      )}

      {error && <p className="text-xs text-[var(--color-negative)]">{error}</p>}

      <button
        type="button"
        disabled={backupMutation.isPending || restoreMutation.isPending}
        onClick={() => {
          setError(null)
          backupMutation.mutate()
        }}
        className="self-start rounded bg-[var(--color-surface-3)] px-4 py-1.5 text-sm disabled:opacity-40"
      >
        {backupMutation.isPending ? t('settings.backups.backingUp') : t('settings.backups.backupNow')}
      </button>

      {backupsQuery.isSuccess && backups.length === 0 && (
        <p className="text-xs text-[var(--color-text-secondary)]">{t('settings.backups.empty')}</p>
      )}
      <ul className="flex flex-col gap-2">
        {backups.map((backup) => (
          <li key={backup.file_name} className="flex flex-col gap-1 text-xs">
            <div className="flex items-center gap-2">
              <span className="flex-1 tabular-nums">
                {t('settings.backups.item', {
                  date: formatDate(backup.created_at_ms),
                  kind: kindLabel(backup.kind),
                  size: formatMegabytes(backup.size_bytes),
                })}
              </span>
              {confirming !== backup.file_name && (
                <button
                  type="button"
                  disabled={restoreMutation.isPending}
                  onClick={() => setConfirming(backup.file_name)}
                  className="text-[var(--color-text-secondary)] underline disabled:opacity-40"
                >
                  {t('settings.backups.restore')}
                </button>
              )}
            </div>
            {confirming === backup.file_name && (
              <div className="flex flex-col gap-2 rounded border border-[var(--color-border)] p-2">
                <p>{t('settings.backups.confirmText')}</p>
                <div className="flex gap-2">
                  <button
                    type="button"
                    disabled={restoreMutation.isPending}
                    onClick={() => {
                      setError(null)
                      restoreMutation.mutate(backup.file_name)
                    }}
                    className="rounded bg-[var(--color-accent)] px-3 py-1 text-[var(--color-bg)] disabled:opacity-40"
                  >
                    {restoreMutation.isPending
                      ? t('settings.backups.restoring')
                      : t('settings.backups.confirmRestore')}
                  </button>
                  <button
                    type="button"
                    disabled={restoreMutation.isPending}
                    onClick={() => setConfirming(null)}
                    className="underline disabled:opacity-40"
                  >
                    {t('settings.backups.cancel')}
                  </button>
                </div>
              </div>
            )}
          </li>
        ))}
      </ul>
    </section>
  )
}
