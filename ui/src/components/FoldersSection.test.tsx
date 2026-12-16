import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import '@/lib/i18n'
import type { ImportProgressPayload, ImportSummaryPayload } from '@/bindings'
import * as api from '@/lib/api'
import { FoldersSection } from './FoldersSection'

vi.mock('@/lib/api', () => ({
  IMPORT_ALREADY_RUNNING: 'import_already_running',
  cancelImport: vi.fn(),
  detectWinamaxAccounts: vi.fn(),
  folderExists: vi.fn(),
  getWatchedRoots: vi.fn(),
  importPaths: vi.fn(),
  isImportRunning: vi.fn(),
  onImportProgress: vi.fn(),
  setWatchedRoots: vi.fn(),
}))

const mocked = vi.mocked(api)

const SUMMARY: ImportSummaryPayload = {
  files_scanned: 2,
  files_imported: 1,
  hands_inserted: 40,
  hands_duplicate: 0,
  hands_failed: 0,
  summaries_attached: 1,
  summaries_failed: 0,
  cancelled: true,
}

function renderSection() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(
    <QueryClientProvider client={queryClient}>
      <FoldersSection />
    </QueryClientProvider>,
  )
}

describe('FoldersSection', () => {
  afterEach(cleanup)

  beforeEach(() => {
    vi.resetAllMocks()
    mocked.getWatchedRoots.mockResolvedValue(['C:\\winamax\\Fred\\history'])
    mocked.detectWinamaxAccounts.mockResolvedValue([
      { pseudo: 'Fred', history_dir: 'c:\\winamax\\FRED\\history', hand_file_count: 3 },
      { pseudo: 'Alt', history_dir: 'C:\\winamax\\Alt\\history', hand_file_count: 1 },
    ])
    mocked.isImportRunning.mockResolvedValue(false)
    mocked.onImportProgress.mockResolvedValue(() => {})
    mocked.setWatchedRoots.mockResolvedValue()
    mocked.cancelImport.mockResolvedValue()
  })

  it('lists watched folders and only suggests detected accounts not already watched', async () => {
    renderSection()

    expect(await screen.findByText('C:\\winamax\\Fred\\history')).toBeInTheDocument()
    expect(await screen.findByText('C:\\winamax\\Alt\\history')).toBeInTheDocument()
    expect(screen.queryByText('c:\\winamax\\FRED\\history')).not.toBeInTheDocument()
  })

  it('shows progress during an import and cancels it on demand', async () => {
    let emitProgress: (p: ImportProgressPayload) => void = () => {}
    mocked.onImportProgress.mockImplementation(async (callback) => {
      emitProgress = callback
      return () => {}
    })
    let finishImport: (s: ImportSummaryPayload) => void = () => {}
    mocked.importPaths.mockReturnValue(
      new Promise((resolve) => {
        finishImport = resolve
      }),
    )
    renderSection()

    await screen.findByText('C:\\winamax\\Fred\\history')
    fireEvent.click(screen.getByRole('button', { name: 'Importer maintenant' }))
    await waitFor(() =>
      expect(mocked.importPaths).toHaveBeenCalledWith(['C:\\winamax\\Fred\\history']),
    )
    act(() =>
      emitProgress({
        files_total: 2,
        files_done: 1,
        hands_inserted: 40,
        hands_duplicate: 0,
        hands_failed: 0,
      }),
    )
    expect(await screen.findByRole('progressbar')).toHaveAttribute('aria-valuenow', '50')

    fireEvent.click(screen.getByRole('button', { name: "Annuler l'import" }))
    expect(mocked.cancelImport).toHaveBeenCalledTimes(1)

    await act(async () => finishImport(SUMMARY))
    expect(
      await screen.findByText("Import annulé : 40 nouvelles mains importées avant l'arrêt."),
    ).toBeInTheDocument()
  })

  it('refuses a manual folder that does not exist', async () => {
    mocked.folderExists.mockResolvedValue(false)
    renderSection()

    fireEvent.change(await screen.findByPlaceholderText("Chemin d'un autre dossier"), {
      target: { value: 'D:\\nope' },
    })
    fireEvent.click(screen.getAllByRole('button', { name: 'Ajouter' }).at(-1)!)

    expect(await screen.findByText('Dossier introuvable : D:\\nope')).toBeInTheDocument()
    expect(mocked.setWatchedRoots).not.toHaveBeenCalled()
    expect(mocked.importPaths).not.toHaveBeenCalled()
  })

  it('imports a detected account, then watches it', async () => {
    mocked.folderExists.mockResolvedValue(true)
    mocked.importPaths.mockResolvedValue({ ...SUMMARY, cancelled: false })
    renderSection()

    await screen.findByText('C:\\winamax\\Alt\\history')
    fireEvent.click(screen.getAllByRole('button', { name: 'Ajouter' })[0]!)

    await waitFor(() =>
      expect(mocked.setWatchedRoots).toHaveBeenCalledWith([
        'C:\\winamax\\Fred\\history',
        'C:\\winamax\\Alt\\history',
      ]),
    )
    expect(mocked.importPaths).toHaveBeenCalledWith(['C:\\winamax\\Alt\\history'])
    expect(mocked.importPaths.mock.invocationCallOrder[0]!).toBeLessThan(
      mocked.setWatchedRoots.mock.invocationCallOrder[0]!,
    )
  })
})
