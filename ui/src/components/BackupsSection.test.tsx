import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import '@/lib/i18n'
import type { BackupPayload } from '@/bindings'
import * as api from '@/lib/api'
import { BackupsSection } from './BackupsSection'

vi.mock('@/lib/api', () => ({
  INVALID_SETTING: 'invalid_setting',
  backupNow: vi.fn(),
  getAppSettings: vi.fn(),
  listBackups: vi.fn(),
  onBackupDone: vi.fn(),
  restoreBackup: vi.fn(),
  updateAppSetting: vi.fn(),
}))

const SETTINGS = {
  realtime_import: true,
  close_to_tray: true,
  session_gap_minutes: 30,
  min_sample_size: 30,
  ticket_valuation: 'face',
  final_table_seats: 9,
  backup_retention: 4,
  backup_day: 1,
  backup_hour: 12,
}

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
    mocked.getAppSettings.mockResolvedValue(SETTINGS)
    mocked.updateAppSetting.mockResolvedValue({ ...SETTINGS, backup_day: 15 })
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

  it('shows the configured schedule and saves a new day of the month', async () => {
    renderSection()

    expect(await screen.findByText(/le 1er de chaque mois à 12 h/)).toBeInTheDocument()
    const day = screen.getByRole('spinbutton', { name: 'Jour du mois (1 à 28)' })
    fireEvent.change(day, { target: { value: '15' } })
    fireEvent.blur(day)
    await waitFor(() => expect(mocked.updateAppSetting).toHaveBeenCalledWith('backup_day', '15'))
  })
})
