import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { createMemoryHistory, createRouter, RouterProvider } from '@tanstack/react-router'
import { cleanup, render, screen } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import type { TournamentDetailPayload } from '@/bindings'
import * as api from '@/lib/api'
import '@/lib/i18n'
import { routeTree } from '@/routeTree.gen'

vi.mock('@/lib/api', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/lib/api')>()),
  getTournamentDetail: vi.fn().mockResolvedValue(null),
  getTournamentsList: vi.fn().mockResolvedValue([]),
}))

/** M8-9 (16/12) : `/tournaments/$tournamentId` est une route enfant de
 * `/tournaments` ; sans `<Outlet />` dans la route parente, le clic sur un
 * tournoi changeait l'URL mais laissait la liste affichee (meme bug que le
 * Replayer en M7-3). */
describe('tournament detail route', () => {
  afterEach(cleanup)

  it('renders the detail screen, not the list, at /tournaments/$tournamentId', async () => {
    const router = createRouter({
      routeTree,
      history: createMemoryHistory({ initialEntries: ['/tournaments/42'] }),
    })
    render(
      <QueryClientProvider client={new QueryClient()}>
        <RouterProvider router={router} />
      </QueryClientProvider>,
    )

    // Ecran charge a la demande (code splitting) : delai plus large que le
    // 1 s par defaut, depasse quand toute la suite tourne en parallele.
    expect(
      await screen.findByText('Tournoi introuvable.', undefined, { timeout: 5000 }),
    ).toBeInTheDocument()
  })

  /** M9-1 (A-1) : un buy-in est un montant, pas un ecart : pas de « + ».
   * Le profit, lui, reste signe. */
  it('shows the buy-in without a plus sign and the profit with one', async () => {
    const detail: TournamentDetailPayload = {
      tournament_id: 42,
      name: 'Test KO',
      started_at: 1_790_000_000_000,
      speed: 'turbo',
      is_ko: true,
      is_freeroll: false,
      status: 'COMPLETE',
      buyin_prize_cents: 225,
      buyin_bounty_cents: 225,
      buyin_fee_cents: 50,
      paid_with_ticket: false,
      entries_count: 1,
      entrants: 8031,
      finish_position: 1002,
      prize_cents: 525,
      bounty_cents: 100,
      tickets_won_value_cents: 0,
      profit_cents: 125,
      played_seconds: 9660,
      stack_curve: [],
      all_ins: [],
      opponents: [],
    }
    vi.mocked(api.getTournamentDetail).mockResolvedValueOnce(detail)
    const router = createRouter({
      routeTree,
      history: createMemoryHistory({ initialEntries: ['/tournaments/42'] }),
    })
    render(
      <QueryClientProvider client={new QueryClient()}>
        <RouterProvider router={router} />
      </QueryClientProvider>,
    )

    const nbsp = /[\u00a0\u202f]/g
    expect(await screen.findByText('Test KO', undefined, { timeout: 5000 })).toBeInTheDocument()
    const texts = screen.getAllByText(/€/).map((el) => el.textContent?.replace(nbsp, ' '))
    expect(texts).toContain('5,00 €')
    expect(texts).toContain('+1,25 €')
    expect(texts.some((s) => s?.startsWith('+5,00'))).toBe(false)
  })
})
