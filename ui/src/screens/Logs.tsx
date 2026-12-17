import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import type { ImportErrorPayload } from '@/bindings'
import {
  getMaintenanceInfo,
  ignoreImportError,
  listImportErrors,
  reparseImportError,
} from '@/lib/api'
import { formatDate } from '@/lib/format'

/** Codes enregistres par `gr-ingest` (parser et lecture de fichier). */
const IMPORT_ERROR_CODES = ['UNKNOWN_LINE', 'CHIP_MISMATCH', 'IO_ERROR']

const IMPORT_ERRORS_QUERY_KEY = 'import-errors'

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path
}

/** Ecran Logs (M2-5, realise en M8-6) : erreurs d'import avec les actions
 * Reparser / Ignorer / Copier, et emplacement du journal de l'application
 * (fichiers quotidiens, M8-7). */
export function Logs() {
  const { t } = useTranslation()
  const queryClient = useQueryClient()
  const [showAll, setShowAll] = useState(false)
  const [feedback, setFeedback] = useState<Record<number, string>>({})

  const errorsQuery = useQuery({
    queryKey: [IMPORT_ERRORS_QUERY_KEY, showAll],
    queryFn: () => listImportErrors(showAll ? undefined : 'OPEN'),
  })
  const maintenanceQuery = useQuery({ queryKey: ['maintenance-info'], queryFn: getMaintenanceInfo })
  const errors = errorsQuery.data ?? []

  function refresh() {
    // Une erreur resolue ajoute une main : tous les ecrans sont concernes.
    void queryClient.invalidateQueries()
  }

  const reparse = useMutation({
    mutationFn: (error: ImportErrorPayload) => reparseImportError(error.id),
    onSuccess: (outcome, error) => {
      setFeedback((prev) => ({
        ...prev,
        [error.id]:
          outcome.kind === 'Resolved'
            ? t('logs.reparseResolved')
            : t('logs.reparseStillFailing', { label: importErrorLabel(outcome.code) }),
      }))
      refresh()
    },
  })
  const ignore = useMutation({
    mutationFn: (error: ImportErrorPayload) => ignoreImportError(error.id),
    onSuccess: refresh,
  })

  async function copy(error: ImportErrorPayload) {
    const text = [error.file_path, `${error.code} — ${error.message}`, error.raw_excerpt ?? '']
      .filter(Boolean)
      .join('\n\n')
    try {
      await navigator.clipboard.writeText(text)
      setFeedback((prev) => ({ ...prev, [error.id]: t('logs.copied') }))
    } catch {
      setFeedback((prev) => ({ ...prev, [error.id]: t('logs.copyFailed') }))
    }
  }

  /** M9-5 : libelle traduit du code d'erreur d'import ; le detail technique
   * (en francais, issu du parser) reste disponible via « Copier ». */
  function importErrorLabel(code: string) {
    return IMPORT_ERROR_CODES.includes(code) ? t(`logs.codes.${code}`) : t('logs.codes.other')
  }

  function statusLabel(status: string) {
    switch (status) {
      case 'RESOLVED':
        return t('logs.status.resolved')
      case 'IGNORED':
        return t('logs.status.ignored')
      default:
        return t('logs.status.open')
    }
  }

  const busy = reparse.isPending || ignore.isPending

  return (
    <div className="mx-auto flex max-w-4xl flex-col gap-4 p-6">
      <section className="flex flex-col gap-3">
        <div className="flex items-center justify-between gap-2">
          <h1 className="text-base font-semibold">{t('logs.importErrorsTitle')}</h1>
          <label className="flex items-center gap-2 text-xs text-[var(--color-text-secondary)]">
            <input
              type="checkbox"
              name="show-all-import-errors"
              checked={showAll}
              onChange={(e) => setShowAll(e.target.checked)}
            />
            {t('logs.showAll')}
          </label>
        </div>
        <p className="text-xs text-[var(--color-text-secondary)]">{t('logs.importErrorsIntro')}</p>

        {errorsQuery.isSuccess && errors.length === 0 && (
          <p className="text-xs text-[var(--color-text-secondary)]">{t('logs.empty')}</p>
        )}
        <ul className="flex flex-col gap-2">
          {errors.map((error) => (
            <li
              key={error.id}
              className="flex flex-col gap-1 rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3 text-xs"
            >
              <div className="flex flex-wrap items-center gap-2">
                <span className="tabular-nums text-[var(--color-text-secondary)]">
                  {formatDate(error.created_at)}
                </span>
                <span className="font-mono">{error.code}</span>
                <span className="text-[var(--color-text-secondary)]">
                  {statusLabel(error.status)}
                </span>
              </div>
              <p className="break-all">
                {t('logs.location', {
                  file: fileName(error.file_path),
                  line: error.line_no ?? '—',
                })}
              </p>
              <p>{importErrorLabel(error.code)}</p>
              <div className="flex gap-3">
                {error.status === 'OPEN' && (
                  <>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => reparse.mutate(error)}
                      className="underline disabled:opacity-40"
                    >
                      {t('logs.reparse')}
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => ignore.mutate(error)}
                      className="underline disabled:opacity-40"
                    >
                      {t('logs.ignore')}
                    </button>
                  </>
                )}
                <button type="button" onClick={() => void copy(error)} className="underline">
                  {t('logs.copy')}
                </button>
              </div>
              {feedback[error.id] && (
                <p className="text-[var(--color-text-secondary)]">{feedback[error.id]}</p>
              )}
            </li>
          ))}
        </ul>
      </section>

      <section className="flex flex-col gap-1 text-xs">
        <h2 className="text-sm font-medium">{t('logs.appLogTitle')}</h2>
        <p className="text-[var(--color-text-secondary)]">{t('logs.appLogIntro')}</p>
        {maintenanceQuery.data && (
          <p className="break-all font-mono">{maintenanceQuery.data.logs_dir}</p>
        )}
      </section>
    </div>
  )
}
