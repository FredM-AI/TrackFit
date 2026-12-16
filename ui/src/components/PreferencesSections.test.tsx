import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react'
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import '@/lib/i18n'
import * as api from '@/lib/api'
import { PreferencesSections } from './PreferencesSections'

vi.mock('@/lib/api', () => ({
  INVALID_SETTING: 'invalid_setting',
  getAppSettings: vi.fn(),
  setUiLanguage: vi.fn().mockResolvedValue(undefined),
  updateAppSetting: vi.fn(),
}))

const mocked = vi.mocked(api)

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

function renderSections() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(
    <QueryClientProvider client={queryClient}>
      <PreferencesSections />
    </QueryClientProvider>,
  )
}

/** M8-1 : sections Import, Stats, Resultats et Affichage des Parametres. */
describe('PreferencesSections', () => {
  afterEach(cleanup)

  beforeEach(() => {
    vi.clearAllMocks()
    mocked.getAppSettings.mockResolvedValue(SETTINGS)
    mocked.updateAppSetting.mockResolvedValue(SETTINGS)
  })

  it('saves a toggle, a selection and a number as soon as they change', async () => {
    renderSections()

    fireEvent.click(await screen.findByRole('checkbox', { name: /temps réel/ }))
    await waitFor(() =>
      expect(mocked.updateAppSetting).toHaveBeenCalledWith('realtime_import', 'false'),
    )

    fireEvent.change(screen.getByRole('combobox', { name: 'Valeur des tickets' }), {
      target: { value: 'zero' },
    })
    await waitFor(() =>
      expect(mocked.updateAppSetting).toHaveBeenCalledWith('ticket_valuation', 'zero'),
    )

    const seats = screen.getByRole('spinbutton', { name: 'Joueurs en table finale' })
    fireEvent.change(seats, { target: { value: '6' } })
    fireEvent.keyDown(seats, { key: 'Enter' })
    await waitFor(() =>
      expect(mocked.updateAppSetting).toHaveBeenCalledWith('final_table_seats', '6'),
    )
  })

  it('shows a translated message when a value is refused', async () => {
    mocked.updateAppSetting.mockRejectedValue('invalid_setting')
    renderSections()

    const gap = await screen.findByRole('spinbutton', { name: /Fin de session/ })
    fireEvent.change(gap, { target: { value: '1' } })
    fireEvent.blur(gap)

    expect(await screen.findByText(/Valeur refusée/)).toBeInTheDocument()
  })
})
