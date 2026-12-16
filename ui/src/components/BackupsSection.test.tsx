import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import '@/lib/i18n'
import type { BackupPayload } from '@/bindings'
import * as api from '@/lib/api'
import { BackupsSection } from './BackupsSection'

vi.mock('@/lib/api', () => ({
  backupNow: vi.fn(),
  listBackups: vi.fn(),
  onBackupDone: vi.fn(),
  restoreBackup: vi.fn(),
}))

const mocked = vi.mocked(api)

const MONTHLY: BackupPayload = {
  file_name: 'graphite-1765800000000-monthly.db.zst',
  created_at_ms: 1765800000000,
  kind: 'monthly',
  size_bytes: 52_428_800,
}

function renderSection() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(
    <QueryClientProvider client={queryClient}>
      <BackupsSection />
    </QueryClientProvider>,
  )
}

describe('BackupsSection', () => {
  afterEach(cleanup)

  beforeEach(() => {
    vi.resetAllMocks()
    mocked.listBackups.mockResolvedValue([MONTHLY])
    mocked.onBackupDone.mockResolvedValue(() => {})
    mocked.backupNow.mockResolvedValue({ ...MONTHLY, kind: 'manual' })
    mocked.restoreBackup.mockResolvedValue()
  })

  it('lists backups and runs a manual backup', async () => {
    renderSection()

    expect(await screen.findByText(/mensuelle · 50 Mo/)).toBeInTheDocument()
    fireEvent.click(screen.getByRole('button', { name: 'Sauvegarder maintenant' }))
    await waitFor(() => expect(mocked.backupNow).toHaveBeenCalledTimes(1))
  })

  it('asks for confirmation before restoring, and can be cancelled', async () => {
    renderSection()

    fireEvent.click(await screen.findByRole('button', { name: 'Restaurer…' }))
    expect(mocked.restoreBackup).not.toHaveBeenCalled()
    fireEvent.click(screen.getByRole('button', { name: 'Annuler' }))
    expect(screen.queryByRole('button', { name: 'Restaurer et redémarrer' })).not.toBeInTheDocument()

    fireEvent.click(screen.getByRole('button', { name: 'Restaurer…' }))
    fireEvent.click(screen.getByRole('button', { name: 'Restaurer et redémarrer' }))
    await waitFor(() => expect(mocked.restoreBackup).toHaveBeenCalledWith(MONTHLY.file_name))
  })
})
