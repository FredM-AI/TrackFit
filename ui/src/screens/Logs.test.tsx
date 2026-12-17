import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import '@/lib/i18n'
import type { ImportErrorPayload } from '@/bindings'
import * as api from '@/lib/api'
import { Logs } from './Logs'

vi.mock('@/lib/api', () => ({
  getMaintenanceInfo: vi.fn(),
  ignoreImportError: vi.fn(),
  listImportErrors: vi.fn(),
  reparseImportError: vi.fn(),
}))

const mocked = vi.mocked(api)

const ERROR: ImportErrorPayload = {
  id: 7,
  file_path: 'C:\\winamax\\history\\20261201_Sample(1)_real_omaha_pot-limit.txt',
  line_no: 12,
  code: 'UNKNOWN_LINE',
  message: 'ligne inconnue',
  raw_excerpt: 'excerpt',
  status: 'OPEN',
  created_at: 1_765_800_000_000,
}

function renderLogs() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(
    <QueryClientProvider client={queryClient}>
      <Logs />
    </QueryClientProvider>,
  )
}

/** M8-6 : l'ecran Logs (differe depuis M2-5) affiche les erreurs d'import
 * et leurs actions. */
describe('Logs', () => {
  afterEach(cleanup)

  beforeEach(() => {
    vi.clearAllMocks()
    mocked.listImportErrors.mockResolvedValue([ERROR])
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
  })

  it('lists open import errors and reparses or ignores them', async () => {
    renderLogs()

    expect(
      await screen.findByText('20261201_Sample(1)_real_omaha_pot-limit.txt, ligne 12'),
    ).toBeInTheDocument()
    expect(mocked.listImportErrors).toHaveBeenCalledWith('OPEN')
    expect(await screen.findByText('C:\\data\\logs')).toBeInTheDocument()

    fireEvent.click(screen.getByRole('button', { name: 'Reparser' }))
    expect(await screen.findByText('Toujours en échec : Ligne non reconnue')).toBeInTheDocument()
    expect(mocked.reparseImportError).toHaveBeenCalledWith(7)

    fireEvent.click(screen.getByRole('button', { name: 'Ignorer' }))
    await waitFor(() => expect(mocked.ignoreImportError).toHaveBeenCalledWith(7))
  })

  it('says so when there is no import error', async () => {
    mocked.listImportErrors.mockResolvedValue([])
    renderLogs()

    expect(await screen.findByText("Aucune erreur d'import.")).toBeInTheDocument()
  })
})
