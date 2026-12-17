import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react'
import type { AnchorHTMLAttributes } from 'react'
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import '@/lib/i18n'
import type { TournamentListRowPayload } from '@/bindings'
import * as api from '@/lib/api'
import { resetSortCache } from '@/lib/sort'
import { Tournaments } from './Tournaments'

/** `Link` sans routeur : une ancre qui garde la classe et le style de ligne. */
vi.mock('@tanstack/react-router', () => ({
  Link: ({ children, className, style }: AnchorHTMLAttributes<HTMLAnchorElement>) => (
    <a data-testid="tournament-row" className={className} style={style}>
      {children}
    </a>
  ),
}))

vi.mock('@/lib/api', () => ({
  getTournamentsList: vi.fn(),
  getFilterState: vi.fn(),
  setFilterState: vi.fn(),
}))

const mocked = vi.mocked(api)

function tournament(id: number, name: string, startedAt: number, profitCents: number): TournamentListRowPayload {
  return {
    tournament_id: id,
    name,
    started_at: startedAt,
    speed: null,
    is_ko: true,
    is_freeroll: false,
    status: 'COMPLETE',
    buyin_prize_cents: 100,
    buyin_bounty_cents: 80,
    buyin_fee_cents: 20,
    paid_with_ticket: false,
    entries_count: 1,
    entrants: 100,
    finish_position: 50,
    prize_cents: 0,
    bounty_cents: 0,
    tickets_won_value_cents: 0,
    profit_cents: profitCents,
    hands_played: 10,
    played_seconds: 600,
    ev_diff_bb: 0,
  }
}

function renderTournaments() {
  const queryClient = new QueryClient({ defaultOptions: { queries: { retry: false } } })
  return render(
    <QueryClientProvider client={queryClient}>
      <Tournaments />
    </QueryClientProvider>,
  )
}

function rowNames(): string[] {
  return screen
    .getAllByTestId('tournament-row')
    .map((row) => within(row).getAllByText(/^T-/)[0]?.textContent ?? '')
}

/** M9-4 : liste du plus recent au plus ancien par defaut, quel que soit
 * l'ordre d'import ; en-tetes triables, tri numerique sur les euros. */
describe('Tournaments', () => {
  // jsdom ne mesure rien : la zone qui defile fait 600 px de haut.
  const sizes = ['offsetHeight', 'offsetWidth'] as const
  const originals = sizes.map((p) => Object.getOwnPropertyDescriptor(HTMLElement.prototype, p))
  beforeAll(() => {
    for (const p of sizes) {
      Object.defineProperty(HTMLElement.prototype, p, {
        configurable: true,
        get: () => (p === 'offsetHeight' ? 600 : 1200),
      })
    }
  })
  afterAll(() => {
    sizes.forEach((p, i) => {
      const original = originals[i]
      if (original) Object.defineProperty(HTMLElement.prototype, p, original)
    })
  })

  afterEach(cleanup)

  beforeEach(() => {
    vi.clearAllMocks()
    resetSortCache()
    // Importes dans le desordre : ids croissants, dates melangees.
    mocked.getTournamentsList.mockResolvedValue([
      tournament(1, 'T-middle', 2_000_000, 1000),
      tournament(2, 'T-oldest', 1_000_000, 250),
      tournament(3, 'T-newest', 3_000_000, -500),
    ])
    mocked.getFilterState.mockResolvedValue(null)
    mocked.setFilterState.mockResolvedValue()
  })

  it('lists the most recent tournament first by default', async () => {
    renderTournaments()
    await screen.findByText('T-newest')
    expect(rowNames()).toEqual(['T-newest', 'T-middle', 'T-oldest'])
    expect(screen.getByRole('columnheader', { name: /Date/ })).toHaveAttribute(
      'aria-sort',
      'descending',
    )
  })

  it('sorts a euro column by value, ascending then descending, and remembers it', async () => {
    renderTournaments()
    await screen.findByText('T-newest')

    fireEvent.click(screen.getByRole('button', { name: 'Profit' }))
    expect(rowNames()).toEqual(['T-newest', 'T-oldest', 'T-middle'])
    expect(mocked.setFilterState).toHaveBeenLastCalledWith(
      'sort.tournaments',
      JSON.stringify({ key: 'profit', dir: 'asc' }),
    )

    fireEvent.click(screen.getByRole('button', { name: 'Profit' }))
    expect(rowNames()).toEqual(['T-middle', 'T-oldest', 'T-newest'])
    expect(screen.getByRole('columnheader', { name: /Profit/ })).toHaveAttribute(
      'aria-sort',
      'descending',
    )
  })

  it('restores the sort saved for the screen', async () => {
    mocked.getFilterState.mockResolvedValue(JSON.stringify({ key: 'name', dir: 'asc' }))
    renderTournaments()
    await screen.findByText('T-newest')
    await vi.waitFor(() => expect(rowNames()).toEqual(['T-middle', 'T-newest', 'T-oldest']))
    expect(mocked.getFilterState).toHaveBeenCalledWith('sort.tournaments')
  })
})
