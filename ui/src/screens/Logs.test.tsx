import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import '@/lib/i18n'
import type { ImportErrorGroupPayload, ImportErrorPayload } from '@/bindings'
import * as api from '@/lib/api'
import { Logs } from './Logs'

vi.mock('@/lib/api', () => ({
  countImportErrors: vi.fn(),
  getMaintenanceInfo: vi.fn(),
  ignoreImportError: vi.fn(),
  ignoreImportErrorGroup: vi.fn(),
  listImportErrorGroups: vi.fn(),
  listImportErrorsInGroup: vi.fn(),
  reparseImportError: vi.fn(),
  reparseImportErrorGroup: vi.fn(),
}))

const mocked = vi.mocked(api)

const FILE = 'C:\\winamax\\history\\20261201_Sample(1)_real_holdem_no-limit.txt'

const ERROR: ImportErrorPayload = {
  id: 7,
  file_path: FILE,
  line_no: 12,
  code: 'UNKNOWN_LINE',
  message: 'ligne inconnue',
  raw_excerpt: 'excerpt',
  status: 'OPEN',
  created_at: 1_765_800_000_000,
}

const GROUPS: ImportErrorGroupPayload[] = [
  { file_id: 3, file_path: FILE, code: 'CHIP_MISMATCH', count: 2, last_created_at: 1 },
  { file_id: 3, file_path: FILE, code: 'UNKNOWN_LINE', count: 120, last_created_at: 1 },
]

/** Deuxieme groupe du fichier (`UNKNOWN_LINE`, tri par code). */
function secondGroupButton(name: string): HTMLElement {
  const button = screen.getAllByRole('button', { name })[1]
  if (!button) throw new Error(`no second "${name}" button`)
  return button
}

function renderLogs() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(
    <QueryClientProvider client={queryClient}>
      <Logs />
    </QueryClientProvider>,
  )
}

/** M8-6 : l'ecran Logs affiche les erreurs d'import et leurs actions.
 * M9-2 : compteurs seuls a l'ouverture, liste groupee chargee a la demande. */
describe('Logs', () => {
  afterEach(cleanup)

  beforeEach(() => {
    vi.clearAllMocks()
    mocked.countImportErrors.mockResolvedValue([
      { code: 'CHIP_MISMATCH', status: 'OPEN', count: 2 },
      { code: 'UNKNOWN_LINE', status: 'OPEN', count: 120 },
      { code: 'UNKNOWN_LINE', status: 'IGNORED', count: 10_906 },
    ])
    mocked.listImportErrorGroups.mockResolvedValue(GROUPS)
    mocked.listImportErrorsInGroup.mockResolvedValue([ERROR])
    mocked.getMaintenanceInfo.mockResolvedValue({
      data_dir: 'C:\\data',
      logs_dir: 'C:\\data\\logs',
      database_size_bytes: 1,
    })
    mocked.reparseImportError.mockResolvedValue({
      kind: 'StillFailing',
      code: 'UNKNOWN_LINE',
      message: 'toujours inconnue',
    })
    mocked.ignoreImportError.mockResolvedValue()
    mocked.reparseImportErrorGroup.mockResolvedValue({ resolved: 3, still_failing: 1, ignored: 0 })
    mocked.ignoreImportErrorGroup.mockResolvedValue(120)
  })

  it('shows only the counters until the list is asked for', async () => {
    renderLogs()

    expect(await screen.findByText('122 ouvertes')).toBeInTheDocument()
    expect(screen.getByText(/10\s906 ignorées/)).toBeInTheDocument()
    expect(screen.getByText('Ligne non reconnue : 120')).toBeInTheDocument()
    expect(screen.getByText('Jetons incohérents dans la main : 2')).toBeInTheDocument()
    expect(await screen.findByText('C:\\data\\logs')).toBeInTheDocument()
    expect(mocked.listImportErrorGroups).not.toHaveBeenCalled()
    expect(mocked.listImportErrorsInGroup).not.toHaveBeenCalled()

    fireEvent.click(screen.getByRole('button', { name: 'Afficher les logs' }))
    expect(await screen.findByText('20261201_Sample(1)_real_holdem_no-limit.txt')).toBeInTheDocument()
    expect(mocked.listImportErrorGroups).toHaveBeenCalledWith('OPEN')
    expect(screen.getByText('122 erreurs')).toBeInTheDocument()
    expect(screen.getByText('120 erreurs')).toBeInTheDocument()
    expect(mocked.listImportErrorsInGroup).not.toHaveBeenCalled()
  })

  it('reparses or ignores a whole group', async () => {
    renderLogs()
    fireEvent.click(await screen.findByRole('button', { name: 'Afficher les logs' }))
    await screen.findByText('120 erreurs')

    fireEvent.click(secondGroupButton('Reparser le groupe'))
    expect(
      await screen.findByText('Résolues : 3 · toujours en échec : 1 · ignorées : 0'),
    ).toBeInTheDocument()
    expect(mocked.reparseImportErrorGroup).toHaveBeenCalledWith(3, 'UNKNOWN_LINE')

    fireEvent.click(secondGroupButton('Ignorer le groupe'))
    expect(await screen.findByText('120 erreurs ignorées')).toBeInTheDocument()
    expect(mocked.ignoreImportErrorGroup).toHaveBeenCalledWith(3, 'UNKNOWN_LINE')
  })

  it('pages through the errors of a group and acts on one of them', async () => {
    renderLogs()
    fireEvent.click(await screen.findByRole('button', { name: 'Afficher les logs' }))
    await screen.findByText('120 erreurs')

    fireEvent.click(secondGroupButton('Voir le détail'))
    expect(
      await screen.findByText('20261201_Sample(1)_real_holdem_no-limit.txt, ligne 12'),
    ).toBeInTheDocument()
    expect(mocked.listImportErrorsInGroup).toHaveBeenLastCalledWith(3, 'UNKNOWN_LINE', 'OPEN', 0, 50)
    expect(screen.getByText('Page 1 sur 3')).toBeInTheDocument()

    fireEvent.click(screen.getByRole('button', { name: 'Suivant' }))
    await waitFor(() =>
      expect(mocked.listImportErrorsInGroup).toHaveBeenLastCalledWith(
        3,
        'UNKNOWN_LINE',
        'OPEN',
        50,
        50,
      ),
    )

    fireEvent.click(await screen.findByRole('button', { name: 'Reparser' }))
    expect(await screen.findByText('Toujours en échec : Ligne non reconnue')).toBeInTheDocument()
    expect(mocked.reparseImportError).toHaveBeenCalledWith(7)

    fireEvent.click(screen.getByRole('button', { name: 'Ignorer' }))
    await waitFor(() => expect(mocked.ignoreImportError).toHaveBeenCalledWith(7))
  })

  it('says so when there is no import error', async () => {
    mocked.countImportErrors.mockResolvedValue([])
    renderLogs()

    expect(await screen.findByText("Aucune erreur d'import.")).toBeInTheDocument()
    expect(screen.queryByRole('button', { name: 'Afficher les logs' })).not.toBeInTheDocument()
  })
})
