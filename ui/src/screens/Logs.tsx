import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useMemo, useState } from 'react'
import { useTranslation } from 'react-i18next'
import type {
  ImportErrorCountPayload,
  ImportErrorGroupPayload,
  ImportErrorPayload,
} from '@/bindings'
import {
  countImportErrors,
  getMaintenanceInfo,
  ignoreImportError,
  ignoreImportErrorGroup,
  listImportErrorGroups,
  listImportErrorsInGroup,
  reparseImportError,
  reparseImportErrorGroup,
} from '@/lib/api'
import { formatCount, formatDate } from '@/lib/format'

/** Codes enregistres par `gr-ingest` (parser et lecture de fichier). */
const IMPORT_ERROR_CODES = ['UNKNOWN_LINE', 'CHIP_MISMATCH', 'IO_ERROR']

const STATUSES = ['OPEN', 'RESOLVED', 'IGNORED'] as const

/** M9-2 : fichiers par page de la liste, et erreurs par page d'un groupe.
 * Les deux listes restent courtes (pas de virtualisation necessaire). */
const FILES_PAGE_SIZE = 50
const ERRORS_PAGE_SIZE = 50

const linkButton = 'underline disabled:opacity-40'

function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path
}

interface FileGroups {
  fileId: number
  path: string
  total: number
  groups: ImportErrorGroupPayload[]
}

/** Regroupe les groupes (deja tries par chemin puis code) par fichier. */
function byFile(groups: ImportErrorGroupPayload[]): FileGroups[] {
  const files: FileGroups[] = []
  for (const group of groups) {
    const last = files[files.length - 1]
    if (last?.fileId === group.file_id) {
      last.groups.push(group)
      last.total += group.count
    } else {
      files.push({
        fileId: group.file_id,
        path: group.file_path,
        total: group.count,
        groups: [group],
      })
    }
  }
  return files
}

function useImportErrorLabels() {
  const { t } = useTranslation()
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
  return { importErrorLabel, statusLabel }
}

/** Une erreur action (reparse, ignore) ajoute une main ou change un compteur :
 * tous les ecrans sont concernes. */
function useRefreshAll() {
  const queryClient = useQueryClient()
  return () => void queryClient.invalidateQueries()
}

function Pager({
  page,
  pages,
  onChange,
}: {
  page: number
  pages: number
  onChange: (page: number) => void
}) {
  const { t } = useTranslation()
  if (pages <= 1) return null
  return (
    <div className="flex items-center gap-3 text-xs">
      <button
        type="button"
        disabled={page === 0}
        onClick={() => onChange(page - 1)}
        className={linkButton}
      >
        {t('logs.previous')}
      </button>
      <span className="tabular-nums text-[var(--color-text-secondary)]">
        {t('logs.page', { page: page + 1, pages })}
      </span>
      <button
        type="button"
        disabled={page >= pages - 1}
        onClick={() => onChange(page + 1)}
        className={linkButton}
      >
        {t('logs.next')}
      </button>
    </div>
  )
}

/** Detail pagine d'un groupe, avec les actions par erreur (M2-5). */
function GroupErrors({ group, status }: { group: ImportErrorGroupPayload; status?: string }) {
  const { t } = useTranslation()
  const refresh = useRefreshAll()
  const { importErrorLabel, statusLabel } = useImportErrorLabels()
  const [page, setPage] = useState(0)
  const [feedback, setFeedback] = useState<Record<number, string>>({})
  const pages = Math.max(1, Math.ceil(group.count / ERRORS_PAGE_SIZE))
  const currentPage = Math.min(page, pages - 1)

  const errorsQuery = useQuery({
    queryKey: ['import-errors', group.file_id, group.code, status ?? null, currentPage],
    queryFn: () =>
      listImportErrorsInGroup(
        group.file_id,
        group.code,
        status,
        currentPage * ERRORS_PAGE_SIZE,
        ERRORS_PAGE_SIZE,
      ),
  })

  const reparse = useMutation({
    mutationFn: (error: ImportErrorPayload) => reparseImportError(error.id),
    onSuccess: (outcome, error) => {
      const message =
        outcome.kind === 'Resolved'
          ? t('logs.reparseResolved')
          : outcome.kind === 'Ignored'
            ? t('logs.reparseIgnored')
            : t('logs.reparseStillFailing', { label: importErrorLabel(outcome.code) })
      setFeedback((prev) => ({ ...prev, [error.id]: message }))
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

  const busy = reparse.isPending || ignore.isPending

  return (
    <div className="flex flex-col gap-2 pl-3">
      {errorsQuery.isPending && (
        <p className="text-[var(--color-text-secondary)]">{t('logs.loading')}</p>
      )}
      <ul className="flex flex-col gap-2">
        {(errorsQuery.data ?? []).map((error) => (
          <li
            key={error.id}
            className="flex flex-col gap-1 rounded border border-[var(--color-border)] bg-[var(--color-surface-1)] p-2"
          >
            <div className="flex flex-wrap items-center gap-2">
              <span className="tabular-nums text-[var(--color-text-secondary)]">
                {formatDate(error.created_at)}
              </span>
              <span>
                {t('logs.location', {
                  file: fileName(error.file_path),
                  line: error.line_no ?? '—',
                })}
              </span>
              <span className="text-[var(--color-text-secondary)]">
                {statusLabel(error.status)}
              </span>
            </div>
            <div className="flex gap-3">
              {error.status === 'OPEN' && (
                <>
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => reparse.mutate(error)}
                    className={linkButton}
                  >
                    {t('logs.reparse')}
                  </button>
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => ignore.mutate(error)}
                    className={linkButton}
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
      <Pager page={currentPage} pages={pages} onChange={setPage} />
    </div>
  )
}

/** Un groupe (fichier, code) : nombre d'erreurs, actions de groupe, detail. */
function GroupRow({ group, status }: { group: ImportErrorGroupPayload; status?: string }) {
  const { t } = useTranslation()
  const refresh = useRefreshAll()
  const { importErrorLabel } = useImportErrorLabels()
  const [open, setOpen] = useState(false)
  const [feedback, setFeedback] = useState<string | null>(null)

  const reparseGroup = useMutation({
    mutationFn: () => reparseImportErrorGroup(group.file_id, group.code),
    onSuccess: (report) => {
      setFeedback(
        t('logs.groupReparsed', {
          resolved: report.resolved,
          stillFailing: report.still_failing,
          ignored: report.ignored,
        }),
      )
      refresh()
    },
  })
  const ignoreGroup = useMutation({
    mutationFn: () => ignoreImportErrorGroup(group.file_id, group.code),
    onSuccess: (count) => {
      setFeedback(t('logs.groupIgnored', { count }))
      refresh()
    },
  })
  const busy = reparseGroup.isPending || ignoreGroup.isPending

  return (
    <li className="flex flex-col gap-2">
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
        <span className="font-medium">{importErrorLabel(group.code)}</span>
        <span className="tabular-nums text-[var(--color-text-secondary)]">
          {t('logs.groupCount', { count: group.count })}
        </span>
        <button type="button" onClick={() => setOpen((v) => !v)} className="underline">
          {open ? t('logs.hideDetail') : t('logs.showDetail')}
        </button>
        <button
          type="button"
          disabled={busy}
          onClick={() => reparseGroup.mutate()}
          className={linkButton}
        >
          {t('logs.reparseGroup')}
        </button>
        <button
          type="button"
          disabled={busy}
          onClick={() => ignoreGroup.mutate()}
          className={linkButton}
        >
          {t('logs.ignoreGroup')}
        </button>
        {busy && <span className="text-[var(--color-text-secondary)]">{t('logs.loading')}</span>}
      </div>
      {feedback && <p className="text-[var(--color-text-secondary)]">{feedback}</p>}
      {open && <GroupErrors group={group} status={status} />}
    </li>
  )
}

function Counts({ counts }: { counts: ImportErrorCountPayload[] }) {
  const { t } = useTranslation()
  const { importErrorLabel } = useImportErrorLabels()
  const byStatus = STATUSES.map((status) => ({
    status,
    count: counts.filter((c) => c.status === status).reduce((sum, c) => sum + c.count, 0),
  }))
  const openByCode = counts.filter((c) => c.status === 'OPEN' && c.count > 0)

  return (
    <div className="grid gap-3 rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3 text-xs sm:grid-cols-2">
      <div className="flex flex-col gap-1">
        <h2 className="font-medium">{t('logs.countsByStatus')}</h2>
        <ul className="flex flex-col gap-0.5 tabular-nums text-[var(--color-text-secondary)]">
          {byStatus.map(({ status, count }) => (
            <li key={status}>{t(`logs.countsStatus.${status}`, { count })}</li>
          ))}
        </ul>
      </div>
      {openByCode.length > 0 && (
        <div className="flex flex-col gap-1">
          <h2 className="font-medium">{t('logs.countsByCode')}</h2>
          <ul className="flex flex-col gap-0.5 tabular-nums text-[var(--color-text-secondary)]">
            {openByCode.map((c) => (
              <li key={c.code}>
                {t('logs.codeCount', { label: importErrorLabel(c.code), count: formatCount(c.count) })}
              </li>
            ))}
          </ul>
        </div>
      )}
    </div>
  )
}

/** Ecran Logs (M2-5, realise en M8-6). M9-2 : rien n'est precharge ; a
 * l'ouverture, seulement les compteurs ; la liste, regroupee par fichier puis
 * par code et paginee, se charge a la demande. Emplacement du journal de
 * l'application (fichiers quotidiens, M8-7). */
export function Logs() {
  const { t } = useTranslation()
  const [listShown, setListShown] = useState(false)
  const [showAll, setShowAll] = useState(false)
  const [filesPage, setFilesPage] = useState(0)
  const status = showAll ? undefined : 'OPEN'

  const countsQuery = useQuery({ queryKey: ['import-error-counts'], queryFn: countImportErrors })
  const groupsQuery = useQuery({
    queryKey: ['import-error-groups', status ?? null],
    queryFn: () => listImportErrorGroups(status),
    enabled: listShown,
  })
  const maintenanceQuery = useQuery({ queryKey: ['maintenance-info'], queryFn: getMaintenanceInfo })

  const counts = countsQuery.data ?? []
  const total = counts.reduce((sum, c) => sum + c.count, 0)
  const files = useMemo(() => byFile(groupsQuery.data ?? []), [groupsQuery.data])
  const pages = Math.max(1, Math.ceil(files.length / FILES_PAGE_SIZE))
  const currentPage = Math.min(filesPage, pages - 1)
  const visibleFiles = files.slice(
    currentPage * FILES_PAGE_SIZE,
    (currentPage + 1) * FILES_PAGE_SIZE,
  )

  return (
    <div className="mx-auto flex max-w-4xl flex-col gap-4 p-6">
      <section className="flex flex-col gap-3">
        <h1 className="text-base font-semibold">{t('logs.importErrorsTitle')}</h1>
        <p className="text-xs text-[var(--color-text-secondary)]">{t('logs.importErrorsIntro')}</p>

        {countsQuery.isPending && (
          <p className="text-xs text-[var(--color-text-secondary)]">{t('logs.loading')}</p>
        )}
        {countsQuery.isSuccess && total === 0 && (
          <p className="text-xs text-[var(--color-text-secondary)]">{t('logs.empty')}</p>
        )}
        {total > 0 && (
          <>
            <Counts counts={counts} />
            <div className="flex flex-wrap items-center justify-between gap-2">
              <button
                type="button"
                onClick={() => setListShown((v) => !v)}
                className="rounded bg-[var(--color-surface-3)] px-4 py-1.5 text-sm"
              >
                {listShown ? t('logs.hideList') : t('logs.showList')}
              </button>
              {listShown && (
                <label className="flex items-center gap-2 text-xs text-[var(--color-text-secondary)]">
                  <input
                    type="checkbox"
                    name="show-all-import-errors"
                    checked={showAll}
                    onChange={(e) => {
                      setShowAll(e.target.checked)
                      setFilesPage(0)
                    }}
                  />
                  {t('logs.showAll')}
                </label>
              )}
            </div>
          </>
        )}

        {listShown && (
          <div className="flex flex-col gap-3 text-xs">
            {groupsQuery.isPending && (
              <p className="text-[var(--color-text-secondary)]">{t('logs.loading')}</p>
            )}
            {groupsQuery.isSuccess && files.length === 0 && (
              <p className="text-[var(--color-text-secondary)]">{t('logs.empty')}</p>
            )}
            <ul className="flex flex-col gap-2">
              {visibleFiles.map((file) => (
                <li
                  key={file.fileId}
                  className="flex flex-col gap-2 rounded border border-[var(--color-border)] bg-[var(--color-surface-2)] p-3"
                >
                  <div className="flex flex-wrap items-baseline gap-2">
                    <span className="break-all font-medium">{fileName(file.path)}</span>
                    <span className="tabular-nums text-[var(--color-text-secondary)]">
                      {t('logs.groupCount', { count: file.total })}
                    </span>
                  </div>
                  <ul className="flex flex-col gap-2">
                    {file.groups.map((group) => (
                      <GroupRow
                        key={`${group.file_id}-${group.code}`}
                        group={group}
                        status={status}
                      />
                    ))}
                  </ul>
                </li>
              ))}
            </ul>
            <Pager page={currentPage} pages={pages} onChange={setFilesPage} />
          </div>
        )}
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
