import { useQuery, useQueryClient } from '@tanstack/react-query'
import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import type { ImportProgressPayload, ImportSummaryPayload } from '@/bindings'
import {
  IMPORT_ALREADY_RUNNING,
  cancelImport,
  detectWinamaxAccounts,
  folderExists,
  getWatchedRoots,
  importPaths,
  isImportRunning,
  onImportProgress,
  setWatchedRoots,
} from '@/lib/api'

export const WATCHED_ROOTS_QUERY_KEY = ['watched-roots']
const ACCOUNTS_QUERY_KEY = ['winamax-accounts']

function samePath(a: string, b: string) {
  return a.trim().toLowerCase() === b.trim().toLowerCase()
}

/** M8-1 (PRD §13.9, « Comptes ») : dossiers surveilles (ajout, retrait,
 * detection automatique des comptes Winamax) et import en masse avec
 * progression et annulation. L'import tourne cote Rust hors du thread de
 * la fenetre (M8-0) : l'ecran reste utilisable et `cancel_import` agit
 * pendant l'import. */
export function FoldersSection() {
  const { t } = useTranslation()
  const queryClient = useQueryClient()

  const rootsQuery = useQuery({ queryKey: WATCHED_ROOTS_QUERY_KEY, queryFn: getWatchedRoots })
  const accountsQuery = useQuery({ queryKey: ACCOUNTS_QUERY_KEY, queryFn: detectWinamaxAccounts })
  const roots = rootsQuery.data ?? []
  const suggestions = (accountsQuery.data ?? []).filter(
    (account) => !roots.some((root) => samePath(root, account.history_dir)),
  )

  const [manualPath, setManualPath] = useState('')
  const [error, setError] = useState<string | null>(null)
  const [importing, setImporting] = useState(false)
  const [cancelling, setCancelling] = useState(false)
  const [progress, setProgress] = useState<ImportProgressPayload | null>(null)
  const [result, setResult] = useState<ImportSummaryPayload | null>(null)
  const unlistenRef = useRef<(() => void) | null>(null)

  // Un import lance avant d'arriver sur l'ecran (ou avant un changement
  // d'ecran) continue cote Rust : on le reaffiche avec son bouton Annuler.
  useEffect(() => {
    let active = true
    void (async () => {
      if (!(await isImportRunning()) || !active) {
        return
      }
      setImporting(true)
      unlistenRef.current = await onImportProgress(setProgress)
    })()
    return () => {
      active = false
      unlistenRef.current?.()
      unlistenRef.current = null
    }
  }, [])

  function refreshRoots() {
    return queryClient.invalidateQueries({ queryKey: WATCHED_ROOTS_QUERY_KEY })
  }

  async function runImport(paths: string[]) {
    setError(null)
    setResult(null)
    setProgress(null)
    setCancelling(false)
    setImporting(true)
    unlistenRef.current?.()
    unlistenRef.current = await onImportProgress(setProgress)
    try {
      setResult(await importPaths(paths))
    } catch (err) {
      const message = err instanceof Error ? err.message : String(err)
      setError(
        message === IMPORT_ALREADY_RUNNING ? t('settings.folders.alreadyRunning') : message,
      )
    } finally {
      unlistenRef.current?.()
      unlistenRef.current = null
      setImporting(false)
      setCancelling(false)
      // Nouvelles mains : tous les ecrans (KPIs, mains, rapports) sont a rafraichir.
      void queryClient.invalidateQueries()
    }
  }

  async function addFolder(path: string) {
    setError(null)
    const trimmed = path.trim()
    if (!trimmed) {
      return
    }
    if (roots.some((root) => samePath(root, trimmed))) {
      setError(t('settings.folders.alreadyWatched'))
      return
    }
    if (!(await folderExists(trimmed))) {
      setError(t('settings.folders.notFound', { path: trimmed }))
      return
    }
    setManualPath('')
    // Meme ordre que l'assistant de premier lancement (M3-1) : import complet
    // (mains + summaries), puis surveillance temps reel. Le dossier est
    // surveille meme si l'import est annule : le watcher rattrape le reste.
    try {
      await runImport([trimmed])
    } finally {
      await setWatchedRoots([...roots, trimmed])
      await refreshRoots()
    }
  }

  async function removeFolder(path: string) {
    setError(null)
    try {
      await setWatchedRoots(roots.filter((root) => !samePath(root, path)))
      await refreshRoots()
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err))
    }
  }

  async function handleCancel() {
    setCancelling(true)
    await cancelImport()
  }

  const percent =
    progress && progress.files_total > 0
      ? Math.round((progress.files_done / progress.files_total) * 100)
      : 0

  return (
    <section className="flex flex-col gap-3 rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3">
      <h2 className="text-sm font-medium">{t('settings.folders.title')}</h2>
      <p className="text-xs text-[var(--color-text-secondary)]">{t('settings.folders.intro')}</p>

      {error && <p className="text-xs text-[var(--color-negative)]">{error}</p>}

      {rootsQuery.isSuccess && roots.length === 0 && (
        <p className="text-xs text-[var(--color-negative)]">{t('settings.folders.empty')}</p>
      )}
      <ul className="flex flex-col gap-1">
        {roots.map((root) => (
          <li key={root} className="flex items-center gap-2 text-xs">
            <span className="flex-1 break-all font-mono">{root}</span>
            <button
              type="button"
              disabled={importing}
              onClick={() => void removeFolder(root)}
              className="text-[var(--color-text-secondary)] underline disabled:opacity-40"
            >
              {t('settings.folders.remove')}
            </button>
          </li>
        ))}
      </ul>

      {suggestions.length > 0 && (
        <div className="flex flex-col gap-1">
          <h3 className="text-xs font-medium">{t('settings.folders.detectedTitle')}</h3>
          {suggestions.map((account) => (
            <div key={account.history_dir} className="flex items-center gap-2 text-xs">
              <span className="flex-1 break-all">
                {t('settings.folders.detectedItem', {
                  pseudo: account.pseudo,
                  count: account.hand_file_count,
                })}
                <span className="block font-mono text-[var(--color-text-secondary)]">
                  {account.history_dir}
                </span>
              </span>
              <button
                type="button"
                disabled={importing}
                onClick={() => void addFolder(account.history_dir)}
                className="rounded bg-[var(--color-surface-3)] px-2 py-1 disabled:opacity-40"
              >
                {t('settings.folders.add')}
              </button>
            </div>
          ))}
        </div>
      )}

      <div className="flex items-center gap-2">
        <input
          type="text"
          name="manual-folder"
          autoComplete="off"
          value={manualPath}
          onChange={(e) => setManualPath(e.target.value)}
          placeholder={t('settings.folders.manualPlaceholder')}
          className="flex-1 rounded border border-[var(--color-border)] bg-[var(--color-surface-1)] px-2 py-1 text-xs"
        />
        <button
          type="button"
          disabled={importing || !manualPath.trim()}
          onClick={() => void addFolder(manualPath)}
          className="rounded bg-[var(--color-surface-3)] px-2 py-1 text-xs disabled:opacity-40"
        >
          {t('settings.folders.add')}
        </button>
      </div>

      {importing ? (
        <div className="flex flex-col gap-2">
          <div
            role="progressbar"
            aria-valuemin={0}
            aria-valuemax={100}
            aria-valuenow={percent}
            className="h-1.5 w-full overflow-hidden rounded bg-[var(--color-surface-3)]"
          >
            <div className="h-full bg-[var(--color-accent)]" style={{ width: `${percent}%` }} />
          </div>
          <p className="text-xs text-[var(--color-text-secondary)] tabular-nums">
            {progress
              ? t('settings.folders.progress', {
                  done: progress.files_done,
                  total: progress.files_total,
                  inserted: progress.hands_inserted,
                  duplicate: progress.hands_duplicate,
                  failed: progress.hands_failed,
                })
              : t('settings.folders.importing')}
          </p>
          <button
            type="button"
            disabled={cancelling}
            onClick={() => void handleCancel()}
            className="self-start rounded bg-[var(--color-surface-3)] px-4 py-1.5 text-sm disabled:opacity-40"
          >
            {cancelling ? t('settings.folders.cancelling') : t('settings.folders.cancel')}
          </button>
        </div>
      ) : (
        <button
          type="button"
          disabled={roots.length === 0}
          onClick={() => void runImport(roots)}
          className="self-start rounded bg-[var(--color-accent)] px-4 py-1.5 text-sm text-[var(--color-bg)] disabled:opacity-40"
        >
          {t('settings.folders.importNow')}
        </button>
      )}

      {result && (
        <p className="text-xs text-[var(--color-text-secondary)] tabular-nums">
          {result.cancelled
            ? t('settings.folders.cancelled', { inserted: result.hands_inserted })
            : t('settings.folders.done', {
                inserted: result.hands_inserted,
                duplicate: result.hands_duplicate,
                failed: result.hands_failed,
                summaries: result.summaries_attached,
              })}
        </p>
      )}
    </section>
  )
}
